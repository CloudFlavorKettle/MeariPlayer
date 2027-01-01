//! 명령어를 하나씩 읽어 실행하는 해석기.
//!
//! 지원하는 명령어는 테스트 앱이 쓰는 것들부터 늘려 간다. 지원하지 않는 명령어를
//! 만나면 건너뛰지 않고 이름을 담은 오류로 멈춘다.

use meari_dex::insn::Instruction;
use meari_dex::Code;

use super::Executor;
use crate::class::LoadedDex;
use crate::{Body, ClassId, ErrorKind, Kind, MethodId, ObjRef, Result, Runtime, Value};

pub struct Interpreter;

/// 레지스터 한 칸. Dalvik의 레지스터는 타입이 없는 32비트 칸이지만, 나중의 쓰레기
/// 수집을 위해 객체 참조는 구분해 둔다. 숫자 0은 null로도 읽힌다
/// (`const/4 v0, 0`이 정수 0과 null 둘 다에 쓰이기 때문).
#[derive(Clone, Copy)]
enum Slot {
    /// int, 또는 float의 비트.
    Int(i32),
    Ref(ObjRef),
}

struct Frame {
    registers: Vec<Slot>,
    /// 방금 부른 메서드의 반환값. 바로 다음의 move-result가 가져간다.
    result: Option<Value>,
}

fn invalid(why: impl Into<String>) -> crate::Error {
    ErrorKind::InvalidCode(why.into()).into()
}

impl Frame {
    /// 레지스터를 준비하고 인자를 맨 뒤쪽 칸들에 놓는다.
    fn new(code: &Code, args: &[Value]) -> Result<Frame> {
        let mut frame = Frame {
            registers: vec![Slot::Int(0); code.registers_size as usize],
            result: None,
        };
        if args.len() != code.ins_size as usize {
            // long·double 인자는 두 칸을 차지하는데, 아직 지원하지 않는다.
            if args
                .iter()
                .any(|v| matches!(v, Value::Long(_) | Value::Double(_)))
            {
                return Err(ErrorKind::Unsupported("long·double 인자".into()).into());
            }
            return Err(invalid("인자 수가 메서드의 선언과 맞지 않습니다"));
        }
        let first = (code.registers_size - code.ins_size) as u32;
        for (i, &value) in args.iter().enumerate() {
            frame.set_value(first + i as u32, value)?;
        }
        Ok(frame)
    }

    fn get(&self, register: u32) -> Result<Slot> {
        self.registers
            .get(register as usize)
            .copied()
            .ok_or_else(|| invalid(format!("레지스터 v{register}가 없습니다")))
    }

    fn set(&mut self, register: u32, slot: Slot) -> Result<()> {
        let place = self
            .registers
            .get_mut(register as usize)
            .ok_or_else(|| invalid(format!("레지스터 v{register}가 없습니다")))?;
        *place = slot;
        Ok(())
    }

    fn int(&self, register: u32) -> Result<i32> {
        match self.get(register)? {
            Slot::Int(value) => Ok(value),
            Slot::Ref(_) => Err(invalid(format!(
                "v{register}에 숫자가 아니라 객체가 있습니다"
            ))),
        }
    }

    fn reference(&self, register: u32) -> Result<Option<ObjRef>> {
        match self.get(register)? {
            Slot::Ref(object) => Ok(Some(object)),
            Slot::Int(0) => Ok(None),
            Slot::Int(_) => Err(invalid(format!(
                "v{register}에 객체가 아니라 숫자가 있습니다"
            ))),
        }
    }

    /// 레지스터를 주어진 종류의 값으로 읽는다.
    fn value(&self, register: u32, kind: Kind) -> Result<Value> {
        match kind {
            Kind::Int => Ok(Value::Int(self.int(register)?)),
            Kind::Float => Ok(Value::Float(f32::from_bits(self.int(register)? as u32))),
            Kind::Ref => Ok(Value::Ref(self.reference(register)?)),
            Kind::Long | Kind::Double => {
                Err(ErrorKind::Unsupported("long·double 값".into()).into())
            }
        }
    }

    fn set_value(&mut self, register: u32, value: Value) -> Result<()> {
        let slot = match value {
            Value::Int(i) => Slot::Int(i),
            Value::Float(f) => Slot::Int(f.to_bits() as i32),
            Value::Ref(Some(object)) => Slot::Ref(object),
            Value::Ref(None) => Slot::Int(0),
            Value::Long(_) | Value::Double(_) => {
                return Err(ErrorKind::Unsupported("long·double 값".into()).into())
            }
        };
        self.set(register, slot)
    }
}

/// 실행 중인 메서드에 대해 알아야 하는 것.
struct Context<'a> {
    class: ClassId,
    ret: Option<Kind>,
    dex: &'a LoadedDex,
    code: &'a Code,
}

impl Executor for Interpreter {
    fn execute(
        &self,
        runtime: &mut Runtime,
        method: MethodId,
        args: &[Value],
    ) -> Result<Option<Value>> {
        let info = runtime.method(method);
        let Body::Bytecode { dex, code } = &info.body else {
            return Err(invalid("바이트코드가 없는 메서드를 해석기에 넘겼습니다"));
        };
        let (dex, code) = (dex.clone(), code.clone());
        let context = Context {
            class: info.class,
            ret: info.ret,
            dex: &dex,
            code: &code,
        };
        let mut pc = 0;
        Frame::new(&code, args)
            .and_then(|mut frame| run(runtime, &context, &mut frame, &mut pc))
            .map_err(|e| e.at(format!("{} +{pc:#06x}", runtime.method_display(method))))
    }
}

/// 메서드가 끝날 때까지 명령어를 실행한다. `pc`는 오류 보고를 위해 바깥에 둔다.
fn run(
    runtime: &mut Runtime,
    context: &Context,
    frame: &mut Frame,
    pc: &mut usize,
) -> Result<Option<Value>> {
    loop {
        let insn =
            Instruction::decode(&context.code.insns, *pc).map_err(|e| invalid(e.to_string()))?;
        let (a, b, c) = (insn.a, insn.b, insn.c);
        match insn.opcode.0 {
            // nop
            0x00 => {}

            // move-result vA / move-result-object vA
            0x0a | 0x0c => {
                let wants_object = insn.opcode.0 == 0x0c;
                match frame.result.take() {
                    Some(value) if matches!(value, Value::Ref(_)) == wants_object => {
                        frame.set_value(a, value)?
                    }
                    _ => {
                        return Err(invalid(
                            "move-result가 받을 반환값이 없거나 종류가 다릅니다",
                        ))
                    }
                }
            }

            // return-void
            0x0e => return Ok(None),
            // return vA
            0x0f => {
                return match context.ret {
                    Some(kind @ (Kind::Int | Kind::Float)) => Ok(Some(frame.value(a, kind)?)),
                    _ => Err(invalid("return이 메서드의 반환 타입과 맞지 않습니다")),
                }
            }
            // return-object vA
            0x11 => {
                return match context.ret {
                    Some(Kind::Ref) => Ok(Some(frame.value(a, Kind::Ref)?)),
                    _ => Err(invalid(
                        "return-object가 메서드의 반환 타입과 맞지 않습니다",
                    )),
                }
            }

            // const/4 vA, #lit
            0x12 => frame.set(a, Slot::Int(insn.literal as i32))?,

            // const-string vA, string@B
            0x1a => {
                let text = context
                    .dex
                    .dex
                    .string(b)
                    .ok_or_else(|| invalid(format!("문자열 번호 {b}가 없습니다")))?;
                let object = runtime.intern_string(text)?;
                frame.set(a, Slot::Ref(object))?;
            }

            // new-instance vA, type@B
            0x22 => {
                let descriptor = context
                    .dex
                    .dex
                    .type_descriptor(b)
                    .ok_or_else(|| invalid(format!("타입 번호 {b}가 없습니다")))?;
                let class = runtime.find_class(descriptor)?;
                let object = runtime.new_object(class)?;
                frame.set(a, Slot::Ref(object))?;
            }

            // iget vA, vB, field@C / iget-object vA, vB, field@C
            0x52 | 0x54 => {
                let (object, slot) = resolve_field(runtime, context, frame, b, c)?;
                let value = runtime.object(object).fields[slot];
                let ok = match insn.opcode.0 {
                    0x52 => matches!(value, Value::Int(_) | Value::Float(_)),
                    _ => matches!(value, Value::Ref(_)),
                };
                if !ok {
                    return Err(invalid("필드의 타입이 명령어와 맞지 않습니다"));
                }
                frame.set_value(a, value)?;
            }

            // iput vA, vB, field@C / iput-object vA, vB, field@C
            0x59 | 0x5b => {
                let (object, slot) = resolve_field(runtime, context, frame, b, c)?;
                // 필드에는 항상 그 타입의 값이 들어 있으므로, 지금 값으로 종류를 안다.
                let kind = match (insn.opcode.0, runtime.object(object).fields[slot]) {
                    (0x59, Value::Int(_)) => Kind::Int,
                    (0x59, Value::Float(_)) => Kind::Float,
                    (0x5b, Value::Ref(_)) => Kind::Ref,
                    _ => return Err(invalid("필드의 타입이 명령어와 맞지 않습니다")),
                };
                let value = frame.value(a, kind)?;
                runtime.object_mut(object).fields[slot] = value;
            }

            // invoke-virtual / invoke-super / invoke-direct / invoke-static
            0x6e..=0x71 => frame.result = invoke(runtime, context, frame, &insn)?,

            // add-int/lit8 vA, vB, #lit
            0xd8 => {
                let sum = frame.int(b)?.wrapping_add(insn.literal as i32);
                frame.set(a, Slot::Int(sum))?;
            }

            _ => return Err(ErrorKind::UnsupportedInstruction(insn.opcode.name()).into()),
        }
        *pc += insn.size();
    }
}

/// 필드 명령어의 대상 객체와, 그 객체 안에서 필드의 자리를 찾는다.
fn resolve_field(
    runtime: &mut Runtime,
    context: &Context,
    frame: &Frame,
    object_register: u32,
    field_index: u32,
) -> Result<(ObjRef, usize)> {
    let field = context
        .dex
        .field_refs
        .get(field_index as usize)
        .ok_or_else(|| invalid(format!("필드 번호 {field_index}가 없습니다")))?;
    let name = || format!("{}->{}", field.class, field.key);
    let object = frame
        .reference(object_register)?
        .ok_or_else(|| ErrorKind::NullPointer(format!("{} 필드 접근", name())))?;
    let class = runtime.find_class(&field.class)?;
    let slot = runtime
        .find_field(class, &field.key)
        .ok_or_else(|| ErrorKind::FieldNotFound(name()))?;
    if !runtime.is_subclass(runtime.class_of(object), class) {
        return Err(invalid(format!("{} 필드가 없는 객체입니다", name())));
    }
    Ok((object, slot))
}

fn invoke(
    runtime: &mut Runtime,
    context: &Context,
    frame: &Frame,
    insn: &Instruction,
) -> Result<Option<Value>> {
    let method = context
        .dex
        .method_refs
        .get(insn.b as usize)
        .ok_or_else(|| invalid(format!("메서드 번호 {}가 없습니다", insn.b)))?;
    let name = || format!("{}->{}", method.class, method.key);
    let is_static = insn.opcode.0 == 0x71;

    // 레지스터에서 인자를 모은다. static이 아니면 첫 인자가 this다.
    let mut registers = insn.arg_registers();
    let mut next = || {
        registers
            .next()
            .ok_or_else(|| invalid("invoke의 인자가 모자랍니다"))
    };
    let mut args = Vec::with_capacity(insn.a as usize);
    let mut receiver = None;
    if !is_static {
        let object = frame
            .reference(next()?)?
            .ok_or_else(|| ErrorKind::NullPointer(format!("{} 호출", name())))?;
        receiver = Some(object);
        args.push(object.into());
    }
    for &kind in &method.params {
        args.push(frame.value(next()?, kind)?);
    }
    if registers.next().is_some() {
        return Err(invalid("invoke의 인자가 남습니다"));
    }

    // 어느 클래스에서부터 메서드를 찾을지는 invoke의 종류에 따라 다르다.
    let start = match (insn.opcode.0, receiver) {
        // invoke-virtual: 객체의 실제 클래스 (재정의된 메서드가 불린다).
        (0x6e, Some(object)) => runtime.class_of(object),
        // invoke-super: 지금 실행 중인 클래스의 상위 클래스.
        (0x6f, _) => runtime
            .class(context.class)
            .superclass
            .ok_or_else(|| invalid("상위 클래스가 없는데 invoke-super를 썼습니다"))?,
        // invoke-direct, invoke-static: 이름표에 적힌 클래스.
        _ => runtime.find_class(&method.class)?,
    };
    let target = runtime
        .find_method(start, &method.key)
        .ok_or_else(|| ErrorKind::MethodNotFound(name()))?;
    if runtime.method(target).is_static() != is_static {
        return Err(invalid(format!(
            "{}의 static 여부가 호출과 맞지 않습니다",
            name()
        )));
    }
    runtime.invoke(target, &args)
}
