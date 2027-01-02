//! 명령어를 하나씩 읽어 실행하는 해석기.
//!
//! Dalvik 명령어를 모두 실행한다. 예외는 메서드 핸들이 필요한 넷
//! (`invoke-polymorphic`, `invoke-custom`, `const-method-handle`, `const-method-type`)
//! 으로, 만나면 건너뛰지 않고 이름을 담은 오류로 멈춘다.
//!
//! 자바 메서드가 자바 메서드를 부를 때 Rust 함수를 다시 부르지 않고, 호출 기록
//! ([`Frame`])을 목록에 쌓는다. 그래서 자바 쪽의 깊은 재귀가 Rust 스택을 넘치게
//! 하지 않는다.

use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Rem, Sub};
use std::rc::Rc;

use meari_dex::insn::{array_data, switch_table, Instruction};
use meari_dex::{access, Code};

use super::cache::{peek, remember, Decoded, Quick};
use super::{Executor, Progress, Task};
use crate::class::InitState;
use crate::class::LoadedDex;
use crate::java::names;
use crate::{
    ArrayData, Body, ClassId, Element, Error, ErrorKind, Kind, MethodId, ObjRef, Result, Runtime,
    Value,
};

pub struct Interpreter;

/// 레지스터 한 칸. Dalvik의 레지스터는 타입이 없는 32비트 칸이지만, 나중의 쓰레기
/// 수집을 위해 객체 참조는 구분해 둔다. 숫자 0은 null로도 읽힌다
/// (`const/4 v0, 0`이 정수 0과 null 둘 다에 쓰이기 때문).
/// long과 double은 이웃한 두 칸에 아래 32비트, 위 32비트 순서로 나눠 담는다.
#[derive(Clone, Copy)]
pub(crate) enum Slot {
    /// int, float의 비트, 또는 long·double의 절반.
    Int(i32),
    Ref(ObjRef),
}

/// 실행 중인 메서드 하나의 상태.
struct Frame {
    method: MethodId,
    class: ClassId,
    ret: Option<Kind>,
    dex: Rc<LoadedDex>,
    code: Rc<Code>,
    /// 이 메서드의 명령어들을 풀어 둔 것.
    decoded: Rc<Decoded>,
    /// 이 DEX의 기억 자리 번호 ([`crate::exec::cache`]).
    cache: u32,
    registers: Vec<Slot>,
    /// 지금 실행할 명령어의 위치.
    pc: usize,
    /// 방금 부른 메서드의 반환값. 바로 다음의 move-result가 가져간다.
    result: Option<Value>,
    /// 방금 잡은 예외. catch 블록 첫머리의 move-exception이 가져간다.
    exception: Option<ObjRef>,
    /// 마지막으로 실행한 호출 명령어의 위치. 그 호출에서 멈췄다가(잠들기 등) 깨어날 때
    /// 예외를 받게 되면, 이 위치를 감싼 try 블록이 받아야 한다.
    call_pc: usize,
}

/// 명령어 실행이 멈춘 이유.
enum Exit {
    /// 메서드가 끝났다.
    Return(Option<Value>),
    /// 바이트코드 메서드를 부른다. 인자는 검사를 마친 상태다.
    Call(MethodId, Vec<Value>),
    /// 바이트코드 메서드를 부른다. 호출 기록까지 만들어 둔 상태다 (지름길).
    Enter(Frame),
    /// 스레드가 잠시 멈춘다. 기록은 그대로 두었다가 나중에 이어 간다.
    Pause,
}

fn invalid(why: impl Into<String>) -> Error {
    ErrorKind::InvalidCode(why.into()).into()
}

impl Frame {
    /// 레지스터를 준비하고 인자를 맨 뒤쪽 칸들에 놓는다.
    fn new(runtime: &mut Runtime, method: MethodId, args: &[Value]) -> Result<Frame> {
        let info = runtime.method(method);
        let Body::Bytecode { dex, code } = &info.body else {
            return Err(invalid("바이트코드가 없는 메서드를 해석기에 넘겼습니다"));
        };
        let (class, ret, dex, code) = (info.class, info.ret, dex.clone(), code.clone());
        let decoded = runtime
            .exec_cache
            .decoded(method, code.insns.len(), dex.uid);
        let cache = decoded.cache;
        let (registers_size, ins_size) = (code.registers_size, code.ins_size);
        let mut registers = runtime.exec_cache.spare_registers.pop().unwrap_or_default();
        registers.clear();
        registers.resize(registers_size as usize, Slot::Int(0));
        let mut frame = Frame {
            method,
            class,
            ret,
            dex,
            code,
            decoded,
            cache,
            registers,
            pc: 0,
            result: None,
            exception: None,
            call_pc: 0,
        };
        // long과 double은 두 칸을 차지한다.
        let width = |value: &Value| match value {
            Value::Long(_) | Value::Double(_) => 2,
            _ => 1,
        };
        if args.iter().map(width).sum::<u32>() != ins_size as u32 {
            return Err(invalid("인자 수가 메서드의 선언과 맞지 않습니다"));
        }
        let mut register = (registers_size - ins_size) as u32;
        for value in args {
            frame.set_value(register, *value)?;
            register += width(value);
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

    fn set_int(&mut self, register: u32, value: i32) -> Result<()> {
        self.set(register, Slot::Int(value))
    }

    /// 두 칸에 걸친 64비트 값.
    fn long(&self, register: u32) -> Result<i64> {
        let low = self.int(register)? as u32 as u64;
        let high = self.int(register + 1)? as u32 as u64;
        Ok((low | (high << 32)) as i64)
    }

    fn set_long(&mut self, register: u32, value: i64) -> Result<()> {
        self.set(register, Slot::Int(value as i32))?;
        self.set(register + 1, Slot::Int((value >> 32) as i32))
    }

    fn float(&self, register: u32) -> Result<f32> {
        Ok(f32::from_bits(self.int(register)? as u32))
    }

    fn set_float(&mut self, register: u32, value: f32) -> Result<()> {
        self.set_int(register, value.to_bits() as i32)
    }

    fn double(&self, register: u32) -> Result<f64> {
        Ok(f64::from_bits(self.long(register)? as u64))
    }

    fn set_double(&mut self, register: u32, value: f64) -> Result<()> {
        self.set_long(register, value.to_bits() as i64)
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

    fn set_reference(&mut self, register: u32, object: Option<ObjRef>) -> Result<()> {
        self.set(register, object.map_or(Slot::Int(0), Slot::Ref))
    }

    /// 레지스터를 주어진 종류의 값으로 읽는다.
    fn value(&self, register: u32, kind: Kind) -> Result<Value> {
        Ok(match kind {
            Kind::Int => Value::Int(self.int(register)?),
            Kind::Float => Value::Float(self.float(register)?),
            Kind::Long => Value::Long(self.long(register)?),
            Kind::Double => Value::Double(self.double(register)?),
            Kind::Ref => Value::Ref(self.reference(register)?),
        })
    }

    fn set_value(&mut self, register: u32, value: Value) -> Result<()> {
        match value {
            Value::Int(v) => self.set_int(register, v),
            Value::Float(v) => self.set_float(register, v),
            Value::Long(v) => self.set_long(register, v),
            Value::Double(v) => self.set_double(register, v),
            Value::Ref(v) => self.set_reference(register, v),
        }
    }

    /// null이 아닌 객체를 읽는다. null이면 NullPointerException을 던진다.
    fn object(&self, runtime: &mut Runtime, register: u32, doing: &str) -> Result<ObjRef> {
        match self.reference(register)? {
            Some(object) => Ok(object),
            None => Err(runtime.throw(names::NULL_POINTER_EXCEPTION, doing)),
        }
    }

    /// 오류 위치 표시: `Lcls;->name(sig)ret +0x0012`.
    fn location(&self, runtime: &Runtime) -> String {
        format!("{} +{:#06x}", runtime.method_display(self.method), self.pc)
    }

    /// 지금 위치에서 난 예외를 받을 catch 블록의 위치를 찾는다.
    fn handler_for(&self, runtime: &mut Runtime, exception: ObjRef) -> Option<usize> {
        let pc = self.pc as u64;
        let block = self
            .code
            .tries
            .iter()
            .find(|t| (t.start as u64..t.start as u64 + t.count as u64).contains(&pc))?;
        let thrown = runtime.class_of(exception);
        for handler in &block.handlers {
            // 런타임에 없는 예외 클래스의 catch는 맞을 수 없으므로 지나간다.
            let caught = self
                .dex
                .dex
                .type_descriptor(handler.type_)
                .and_then(|descriptor| runtime.find_class(descriptor).ok());
            if caught.is_some_and(|caught| runtime.is_subclass(thrown, caught)) {
                return Some(handler.address as usize);
            }
        }
        block.catch_all.map(|address| address as usize)
    }
}

impl Executor for Interpreter {
    fn execute(
        &self,
        runtime: &mut Runtime,
        method: MethodId,
        args: &[Value],
    ) -> Result<Option<Value>> {
        // 맨 아래 기록은 Runtime::invoke가 이미 세었다. 그 위에 쌓는 것만 여기서 센다.
        let mut frames = vec![Frame::new(runtime, method, args)?];
        match drive(runtime, &mut frames, false, None)? {
            Progress::Done(value) => Ok(value),
            Progress::Paused => Err(invalid("멈출 수 없는 실행이 멈췄습니다")),
        }
    }

    fn spawn(
        &self,
        runtime: &mut Runtime,
        method: MethodId,
        args: &[Value],
    ) -> Result<Box<dyn Task>> {
        runtime.check_call(method, args)?;
        Ok(Box::new(InterpreterTask {
            frames: vec![Frame::new(runtime, method, args)?],
        }))
    }
}

/// 멈췄다가 이어 갈 수 있는 실행: 호출 기록을 통째로 쥐고 있다.
struct InterpreterTask {
    frames: Vec<Frame>,
}

impl Task for InterpreterTask {
    fn resume(&mut self, runtime: &mut Runtime) -> Result<Progress> {
        if self.frames.is_empty() {
            return Ok(Progress::Done(None));
        }
        // 멈춰 있는 동안 누가 깨웠으면(interrupt) 멈췄던 호출이 예외를 던진 것처럼 이어 간다.
        let injected = runtime.take_wake_exception();
        if injected.is_some() {
            if let Some(frame) = self.frames.last_mut() {
                frame.pc = frame.call_pc;
            }
        }
        drive(runtime, &mut self.frames, true, injected)
    }

    fn trace(&self, visit: &mut dyn FnMut(ObjRef)) {
        for frame in &self.frames {
            let Frame {
                method: _,
                class: _,
                ret: _,
                dex: _,
                code: _,
                decoded: _,
                cache: _,
                registers,
                pc: _,
                result,
                exception,
                call_pc: _,
            } = frame;
            for register in registers {
                if let Slot::Ref(object) = register {
                    visit(*object);
                }
            }
            if let Some(Value::Ref(Some(object))) = result {
                visit(*object);
            }
            if let Some(object) = exception {
                visit(*object);
            }
        }
    }
}

/// 호출 기록의 맨 위 메서드부터 실행해 나간다. `pausable`이면 런타임이 멈추라고 할 때
/// 기록을 그대로 둔 채 돌아온다. `injected`가 있으면 맨 위 메서드에서 그 오류가 난
/// 것으로 시작한다.
/// 고칠 때 쓰는 것: 환경 변수 `MEARI_SPIN`이 있으면, 메서드 호출 2천만 번마다 지금 어디를 돌고
/// 있는지(맨 위 호출 기록 여덟)를 표준 오류에 적는다. 끝나지 않는 앱이 어디서 도는지 찾는 데 쓴다.
fn spin_check(runtime: &Runtime, frames: &[Frame]) {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::OnceLock;
    static ON: OnceLock<bool> = OnceLock::new();
    static CALLS: AtomicU64 = AtomicU64::new(0);
    if !*ON.get_or_init(|| std::env::var_os("MEARI_SPIN").is_some()) {
        return;
    }
    let calls = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    if calls.is_multiple_of(20_000_000) {
        eprintln!("[SPIN] 호출 {calls}번째:");
        for frame in frames.iter().rev().take(8) {
            eprintln!("[SPIN]   {}", frame.location(runtime));
        }
    }
}

fn drive(
    runtime: &mut Runtime,
    frames: &mut Vec<Frame>,
    pausable: bool,
    mut injected: Option<Error>,
) -> Result<Progress> {
    loop {
        let top = frames.len() - 1;
        let outcome = match injected.take() {
            Some(error) => Err(error),
            None => run(runtime, &mut frames[top], pausable),
        };
        let mut error = match outcome {
            Ok(Exit::Return(value)) => {
                if let Some(done) = frames.pop() {
                    recycle(runtime, done.registers);
                }
                let Some(caller) = frames.last_mut() else {
                    return Ok(Progress::Done(value));
                };
                runtime.leave_frame();
                caller.result = value;
                // invoke 명령어는 모두 3단위다.
                caller.pc += 3;
                continue;
            }
            Ok(Exit::Call(target, args)) => {
                spin_check(runtime, frames);
                let entered = runtime.enter_frame().and_then(|()| {
                    Frame::new(runtime, target, &args).inspect_err(|_| runtime.leave_frame())
                });
                recycle_args(runtime, args);
                match entered {
                    Ok(frame) => {
                        frames.push(frame);
                        continue;
                    }
                    Err(error) => error,
                }
            }
            Ok(Exit::Enter(frame)) => {
                spin_check(runtime, frames);
                match runtime.enter_frame() {
                    Ok(()) => {
                        frames.push(frame);
                        continue;
                    }
                    Err(error) => error,
                }
            }
            Ok(Exit::Pause) => return Ok(Progress::Paused),
            Err(error) => error,
        };

        // 오류가 났다. 자바 예외라면 받을 catch 블록이 나올 때까지 호출 기록을
        // 거슬러 올라간다. 그 밖의 오류는 아무도 받지 못한다.
        loop {
            let top = frames.len() - 1;
            let frame = &mut frames[top];
            if let ErrorKind::Exception { object, .. } = error.kind {
                if let Some(address) = frame.handler_for(runtime, object) {
                    runtime.remember_caught(object, std::mem::take(&mut error.trace));
                    frame.exception = Some(object);
                    frame.result = None;
                    frame.pc = address;
                    break;
                }
            }
            error = error.at(frame.location(runtime));
            frames.pop();
            if frames.is_empty() {
                return Err(error);
            }
            runtime.leave_frame();
        }
    }
}

/// 끝난 호출의 레지스터 칸들을 다음 호출이 쓰게 모아 둔다.
fn recycle(runtime: &mut Runtime, registers: Vec<Slot>) {
    let spare = &mut runtime.exec_cache.spare_registers;
    if spare.len() < 64 {
        spare.push(registers);
    }
}

fn recycle_args(runtime: &mut Runtime, args: Vec<Value>) {
    let spare = &mut runtime.exec_cache.spare_args;
    if spare.len() < 16 {
        spare.push(args);
    }
}

/// 분기할 위치를 계산한다.
fn branch(pc: usize, offset: i64) -> Result<usize> {
    (pc as i64)
        .checked_add(offset)
        .and_then(|target| usize::try_from(target).ok())
        .ok_or_else(|| invalid("분기 위치가 코드 밖입니다"))
}

fn compare<T: PartialOrd>(x: T, y: T, unordered: i32) -> i32 {
    match x.partial_cmp(&y) {
        Some(Ordering::Less) => -1,
        Some(Ordering::Equal) => 0,
        Some(Ordering::Greater) => 1,
        // NaN이 끼면 명령어에 따라 -1(cmpl) 또는 1(cmpg).
        None => unordered,
    }
}

fn divide_by_zero(runtime: &mut Runtime) -> Error {
    runtime.throw(names::ARITHMETIC_EXCEPTION, "divide by zero")
}

/// int 연산. `which`는 add, sub, mul, div, rem, and, or, xor, shl, shr, ushr 순서.
/// 넘치면 자바처럼 아래 32비트만 남기고, 시프트는 아래 5비트만 쓴다.
fn int_op(runtime: &mut Runtime, which: u8, x: i32, y: i32) -> Result<i32> {
    Ok(match which {
        0 => x.wrapping_add(y),
        1 => x.wrapping_sub(y),
        2 => x.wrapping_mul(y),
        3 | 4 if y == 0 => return Err(divide_by_zero(runtime)),
        3 => x.wrapping_div(y),
        4 => x.wrapping_rem(y),
        5 => x & y,
        6 => x | y,
        7 => x ^ y,
        8 => x.wrapping_shl(y as u32),
        9 => x.wrapping_shr(y as u32),
        _ => (x as u32).wrapping_shr(y as u32) as i32,
    })
}

/// long 연산. 순서는 [`int_op`]와 같다. 시프트는 아래 6비트만 쓴다.
fn long_op(runtime: &mut Runtime, which: u8, x: i64, y: i64) -> Result<i64> {
    Ok(match which {
        0 => x.wrapping_add(y),
        1 => x.wrapping_sub(y),
        2 => x.wrapping_mul(y),
        3 | 4 if y == 0 => return Err(divide_by_zero(runtime)),
        3 => x.wrapping_div(y),
        4 => x.wrapping_rem(y),
        5 => x & y,
        6 => x | y,
        7 => x ^ y,
        8 => x.wrapping_shl(y as u32),
        9 => x.wrapping_shr(y as u32),
        _ => (x as u64).wrapping_shr(y as u32) as i64,
    })
}

/// float·double 연산. `which`는 add, sub, mul, div, rem 순서. 0으로 나누면 예외가
/// 아니라 무한대나 NaN이 된다.
fn real_op<T>(which: u8, x: T, y: T) -> T
where
    T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Div<Output = T> + Rem<Output = T>,
{
    match which {
        0 => x + y,
        1 => x - y,
        2 => x * y,
        3 => x / y,
        _ => x % y,
    }
}

/// 필드·배열 명령어의 변형(plain, wide, object, boolean, byte, char, short 순서)이
/// 값의 종류와 맞는가.
fn variant_fits(variant: u8, value: Value) -> bool {
    match variant {
        0 => matches!(value, Value::Int(_) | Value::Float(_)),
        1 => matches!(value, Value::Long(_) | Value::Double(_)),
        2 => matches!(value, Value::Ref(_)),
        _ => matches!(value, Value::Int(_)),
    }
}

/// 메서드가 끝나거나 다른 바이트코드 메서드를 부를 때까지 명령어를 실행한다.
///
/// 런타임의 부품(네이티브 메서드)이 자바 메서드를 다시 부르면 이 함수가 Rust 스택에
/// 겹쳐 쌓인다. 그래서 이 함수는 작게 두고, 명령어별 처리는 [`step`]에 맡긴다.
/// 메서드 호출만은 여기서 한다: 호출하는 동안 `step`이 스택에 남지 않게 하려는 것이다.
fn run(runtime: &mut Runtime, frame: &mut Frame, pausable: bool) -> Result<Exit> {
    let (dex, code, decoded) = (frame.dex.clone(), frame.code.clone(), frame.decoded.clone());
    loop {
        // 흔하고 단순한 명령어들은 지름길로 잇달아 실행한다. 스레드 하나가 차례를 너무 오래
        // 쥐지 않게 명령어를 센다.
        let limit = runtime.instructions_left();
        let done = quick_run(
            &mut frame.registers,
            &decoded,
            &code.insns,
            &mut frame.pc,
            limit,
        );
        if done > 0 && runtime.count_instructions(done) && pausable {
            runtime.end_turn();
            return Ok(Exit::Pause);
        }
        if runtime.count_instruction() && pausable {
            runtime.end_turn();
            return Ok(Exit::Pause);
        }
        let pc = frame.pc;
        let q = decoded.quick(&code.insns, pc);
        match q.kind {
            super::cache::quick::FIELD => {
                if quick_field(runtime, frame, q) {
                    continue;
                }
            }
            super::cache::quick::ARRAY => {
                if quick_array(runtime, frame, q).is_some() {
                    continue;
                }
            }
            super::cache::quick::STATIC => {
                if quick_static(runtime, frame, q).is_some() {
                    continue;
                }
            }
            super::cache::quick::MOVE_RESULT => {
                if quick_move_result(frame, q) {
                    continue;
                }
            }
            super::cache::quick::RETURN => {
                if let Some(value) = quick_return(frame, q) {
                    return Ok(Exit::Return(value));
                }
            }
            super::cache::quick::INVOKE => {
                if let Ok(insn) = decoded.get(&code.insns, pc) {
                    if let Some(callee) = quick_call(runtime, frame, &insn) {
                        return Ok(Exit::Enter(callee));
                    }
                }
            }
            _ => {}
        }
        let insn = decoded
            .get(&code.insns, pc)
            .map_err(|e| invalid(e.to_string()))?;
        let op = insn.opcode.0;
        // invoke-virtual, -super, -direct, -static, -interface (과 /range)
        if matches!(op, 0x6e..=0x72 | 0x74..=0x78) {
            let kind = if op >= 0x74 { op - 0x74 } else { op - 0x6e };
            let (target, args) = resolve_call(runtime, &dex, frame, &insn, kind)?;
            if matches!(runtime.method(target).body, Body::Bytecode { .. }) {
                runtime.check_call(target, &args)?;
                return Ok(Exit::Call(target, args));
            }
            frame.call_pc = pc;
            let result = runtime.invoke(target, &args);
            recycle_args(runtime, args);
            frame.result = result?;
            frame.pc = pc + insn.size();
            // 방금 부른 것이 잠들기나 기다리기였으면 여기서 멈춘다.
            if pausable && runtime.pause_requested() {
                return Ok(Exit::Pause);
            }
            continue;
        }
        // monitor-enter, monitor-exit (synchronized).
        if matches!(op, 0x1d | 0x1e) {
            let object = frame.object(runtime, insn.a, "synchronized")?;
            if op == 0x1d {
                // 다른 스레드가 쥐고 있으면 풀릴 때까지 기다렸다가 다시 해 본다.
                while !runtime.monitor_enter(object) {
                    if pausable {
                        runtime.pause_for_monitor(object);
                        return Ok(Exit::Pause);
                    }
                    runtime.wait_for_monitor(object)?;
                }
            } else {
                runtime.monitor_exit(object)?;
            }
            frame.pc = pc + insn.size();
            continue;
        }
        // 클래스의 정적 초기화를 일으킬 수 있는 명령어들도 같은 이유로 따로 둔다.
        if matches!(op, 0x22 | 0x60..=0x6d) {
            class_step(runtime, frame, &dex, &insn)?;
            frame.pc = pc + insn.size();
            continue;
        }
        if let Some(value) = step(runtime, frame, &dex, &code.insns, &insn)? {
            return Ok(Exit::Return(value));
        }
    }
}

/// 지름길: 흔하고 단순한 명령어(옮기기, 상수, 분기, 정수 셈)를 잇달아 실행한다. 레지스터만
/// 건드리는 것들이라 런타임 없이 돌고, 그래서 위치와 레지스터를 손에 쥔 채 빠르게 돈다.
///
/// 지름길이 없는 명령어를 만나거나, 조금이라도 평범하지 않으면(없는 레지스터, 종류가 다른 값,
/// 코드 밖으로 가는 분기) 그 명령어를 건드리지 않고 멈춘다. 그러면 [`run`]이 그 명령어를 보통
/// 길([`step`])로 처음부터 실행하며 제대로 된 오류를 낸다. 그래서 여기의 결과는 `step`의 것과
/// 언제나 같아야 한다. 실행한 명령어 수(`limit` 이하)를 돌려준다.
fn quick_run(
    registers: &mut [Slot],
    decoded: &Decoded,
    insns: &[u16],
    position: &mut usize,
    limit: u32,
) -> u32 {
    use super::cache::quick::*;
    let mut pc = *position;
    let mut count = 0;
    while count < limit {
        let q = decoded.quick(insns, pc);
        let (a, b, c) = (q.a as usize, q.b as usize, q.c as usize);
        let next = pc + q.size as usize;
        let value = match q.kind {
            MOVE => match registers.get(b) {
                Some(&Slot::Int(value)) => Slot::Int(value),
                _ => break,
            },
            MOVE_OBJECT => match registers.get(b) {
                Some(&slot @ (Slot::Ref(_) | Slot::Int(0))) => slot,
                _ => break,
            },
            CONST => Slot::Int(q.literal),
            GOTO..=17 => {
                let taken = match q.kind {
                    GOTO => true,
                    IF..=11 => match (registers.get(a), registers.get(b)) {
                        (Some(&Slot::Int(x)), Some(&Slot::Int(y))) => match q.kind - IF {
                            0 => x == y,
                            1 => x != y,
                            2 => x < y,
                            3 => x >= y,
                            4 => x > y,
                            _ => x <= y,
                        },
                        (Some(&Slot::Ref(x)), Some(&Slot::Ref(y))) if q.kind <= IF + 1 => {
                            (x == y) == (q.kind == IF)
                        }
                        _ => break,
                    },
                    _ => match registers.get(a) {
                        Some(&Slot::Int(x)) => match q.kind - IFZ {
                            0 => x == 0,
                            1 => x != 0,
                            2 => x < 0,
                            3 => x >= 0,
                            4 => x > 0,
                            _ => x <= 0,
                        },
                        // 객체는 null(0)이 아니다.
                        Some(&Slot::Ref(_)) if q.kind <= IFZ + 1 => q.kind == IFZ + 1,
                        _ => break,
                    },
                };
                if taken {
                    match usize::try_from(pc as i64 + q.literal as i64) {
                        Ok(to) => pc = to,
                        Err(_) => break,
                    }
                } else {
                    pc = next;
                }
                count += 1;
                continue;
            }
            INT..=26 => match (registers.get(b), registers.get(c)) {
                (Some(&Slot::Int(x)), Some(&Slot::Int(y))) => {
                    Slot::Int(quick_int_op(q.kind - INT, x, y))
                }
                _ => break,
            },
            INT_LIT..=35 => match registers.get(b) {
                Some(&Slot::Int(x)) => Slot::Int(quick_int_op(q.kind - INT_LIT, x, q.literal)),
                _ => break,
            },
            RSUB => match registers.get(b) {
                Some(&Slot::Int(x)) => Slot::Int(q.literal.wrapping_sub(x)),
                _ => break,
            },
            _ => break,
        };
        match registers.get_mut(a) {
            Some(place) => *place = value,
            None => break,
        }
        pc = next;
        count += 1;
    }
    *position = pc;
    count
}

/// 나누기와 나머지를 뺀 정수 셈 ([`int_op`]과 결과가 같아야 한다).
#[inline(always)]
fn quick_int_op(which: u8, x: i32, y: i32) -> i32 {
    match which {
        0 => x.wrapping_add(y),
        1 => x.wrapping_sub(y),
        2 => x.wrapping_mul(y),
        3 => x & y,
        4 => x | y,
        5 => x ^ y,
        6 => x.wrapping_shl(y as u32),
        7 => x.wrapping_shr(y as u32),
        _ => (x as u32).wrapping_shr(y as u32) as i32,
    }
}

/// 지름길: 전에 찾아 둔 인스턴스 필드를 읽고 쓴다 (long·double은 빼고). [`quick`]처럼
/// 평범하지 않으면 아무것도 바꾸지 않고 `false`를 돌려준다.
fn quick_field(runtime: &mut Runtime, frame: &mut Frame, q: Quick) -> bool {
    let op = q.op;
    let (a, b) = (q.a as usize, q.b as usize);
    let Some(&Slot::Ref(object)) = frame.registers.get(b) else {
        return false;
    };
    let known = peek(
        &runtime.exec_cache.dexes[frame.cache as usize].fields,
        q.c as u32,
    );
    let Some((class, slot)) = known else {
        return false;
    };
    if !runtime.is_subclass(runtime.class_of(object), class) {
        return false;
    }
    let Some(&current) = runtime.object(object).fields.get(slot as usize) else {
        return false;
    };
    if op <= 0x58 {
        let value = match (op, current) {
            (0x52 | 0x55..=0x58, Value::Int(value)) => Slot::Int(value),
            (0x52, Value::Float(value)) => Slot::Int(value.to_bits() as i32),
            (0x54, Value::Ref(value)) => value.map_or(Slot::Int(0), Slot::Ref),
            _ => return false,
        };
        let Some(place) = frame.registers.get_mut(a) else {
            return false;
        };
        *place = value;
    } else {
        let value = match (op, current, frame.registers.get(a)) {
            (0x59 | 0x5c..=0x5f, Value::Int(_), Some(&Slot::Int(value))) => Value::Int(value),
            (0x59, Value::Float(_), Some(&Slot::Int(bits))) => {
                Value::Float(f32::from_bits(bits as u32))
            }
            (0x5b, Value::Ref(_), Some(&Slot::Ref(value))) => Value::Ref(Some(value)),
            (0x5b, Value::Ref(_), Some(&Slot::Int(0))) => Value::NULL,
            _ => return false,
        };
        runtime.object_mut(object).fields[slot as usize] = value;
    }
    frame.pc += q.size as usize;
    true
}

/// 지름길: 배열의 길이, 원소 읽기, 원소 쓰기 (long·double과 객체 쓰기는 빼고). [`quick_run`]처럼
/// 평범하지 않으면(null, 범위 밖, 종류가 다름) 아무것도 바꾸지 않고 `None`을 돌려준다.
fn quick_array(runtime: &mut Runtime, frame: &mut Frame, q: Quick) -> Option<()> {
    let (a, b, c) = (q.a as usize, q.b as usize, q.c as usize);
    let &Slot::Ref(array) = frame.registers.get(b)? else {
        return None;
    };
    if q.op == 0x21 {
        let length = runtime.array(array)?.len();
        *frame.registers.get_mut(a)? = Slot::Int(length as i32);
        frame.pc += q.size as usize;
        return Some(());
    }
    let &Slot::Int(index) = frame.registers.get(c)? else {
        return None;
    };
    let index = usize::try_from(index).ok()?;
    if q.op <= 0x4a {
        let value = match (q.op, runtime.array(array)?) {
            (0x44, ArrayData::Int(v)) => Slot::Int(*v.get(index)?),
            (0x44, ArrayData::Float(v)) => Slot::Int(v.get(index)?.to_bits() as i32),
            (0x46, ArrayData::Ref(v)) => v.get(index)?.map_or(Slot::Int(0), Slot::Ref),
            (0x47 | 0x48, ArrayData::Boolean(v)) => Slot::Int(*v.get(index)? as i32),
            (0x47 | 0x48, ArrayData::Byte(v)) => Slot::Int(*v.get(index)? as i32),
            (0x49, ArrayData::Char(v)) => Slot::Int(*v.get(index)? as i32),
            (0x4a, ArrayData::Short(v)) => Slot::Int(*v.get(index)? as i32),
            _ => return None,
        };
        *frame.registers.get_mut(a)? = value;
    } else {
        let &Slot::Int(value) = frame.registers.get(a)? else {
            return None;
        };
        match (q.op, runtime.array_mut(array)?) {
            (0x4b, ArrayData::Int(v)) => *v.get_mut(index)? = value,
            (0x4b, ArrayData::Float(v)) => *v.get_mut(index)? = f32::from_bits(value as u32),
            (0x4e | 0x4f, ArrayData::Boolean(v)) => *v.get_mut(index)? = value as u8,
            (0x4e | 0x4f, ArrayData::Byte(v)) => *v.get_mut(index)? = value as i8,
            (0x50, ArrayData::Char(v)) => *v.get_mut(index)? = value as u16,
            (0x51, ArrayData::Short(v)) => *v.get_mut(index)? = value as i16,
            _ => return None,
        }
    }
    frame.pc += q.size as usize;
    Some(())
}

/// 지름길: 전에 찾아 둔(그래서 클래스의 초기화가 끝난) static 필드를 읽고 쓴다
/// (long·double은 빼고).
fn quick_static(runtime: &mut Runtime, frame: &mut Frame, q: Quick) -> Option<()> {
    let a = q.a as usize;
    let statics = &runtime.exec_cache.dexes[frame.cache as usize].statics;
    let (class, slot) = peek(statics, q.b as u32)?;
    let current = *runtime.class(class).statics.get(slot as usize)?;
    if q.op <= 0x66 {
        let value = match (q.op, current) {
            (0x60 | 0x63..=0x66, Value::Int(value)) => Slot::Int(value),
            (0x60, Value::Float(value)) => Slot::Int(value.to_bits() as i32),
            (0x62, Value::Ref(value)) => value.map_or(Slot::Int(0), Slot::Ref),
            _ => return None,
        };
        *frame.registers.get_mut(a)? = value;
    } else {
        let value = match (q.op, current, *frame.registers.get(a)?) {
            (0x67 | 0x6a..=0x6d, Value::Int(_), Slot::Int(value)) => Value::Int(value),
            (0x67, Value::Float(_), Slot::Int(bits)) => Value::Float(f32::from_bits(bits as u32)),
            (0x69, Value::Ref(_), Slot::Ref(value)) => Value::Ref(Some(value)),
            (0x69, Value::Ref(_), Slot::Int(0)) => Value::NULL,
            _ => return None,
        };
        runtime.set_static_field(class, slot as usize, value);
    }
    frame.pc += q.size as usize;
    Some(())
}

/// 지름길: 방금 부른 메서드의 반환값을 받는다 (long·double은 빼고).
fn quick_move_result(frame: &mut Frame, q: Quick) -> bool {
    let value = match (q.op, frame.result) {
        (0x0a, Some(Value::Int(value))) => Slot::Int(value),
        (0x0a, Some(Value::Float(value))) => Slot::Int(value.to_bits() as i32),
        (0x0c, Some(Value::Ref(value))) => value.map_or(Slot::Int(0), Slot::Ref),
        _ => return false,
    };
    let Some(place) = frame.registers.get_mut(q.a as usize) else {
        return false;
    };
    *place = value;
    frame.result = None;
    frame.pc += q.size as usize;
    true
}

/// 지름길: 메서드를 끝낸다 (long·double은 빼고). 돌려줄 값(`Some(None)`은 void).
fn quick_return(frame: &Frame, q: Quick) -> Option<Option<Value>> {
    let slot = frame.registers.get(q.a as usize);
    match (q.op, frame.ret, slot) {
        (0x0e, None, _) => Some(None),
        (0x0f, Some(Kind::Int), Some(&Slot::Int(value))) => Some(Some(Value::Int(value))),
        (0x0f, Some(Kind::Float), Some(&Slot::Int(bits))) => {
            Some(Some(Value::Float(f32::from_bits(bits as u32))))
        }
        (0x11, Some(Kind::Ref), Some(&Slot::Ref(object))) => Some(Some(Value::Ref(Some(object)))),
        (0x11, Some(Kind::Ref), Some(&Slot::Int(0))) => Some(Some(Value::NULL)),
        _ => None,
    }
}

/// 지름길: 전에 찾아 둔 바이트코드 메서드를 부를 호출 기록을 만든다. 인자를 값 목록으로
/// 바꾸지 않고 부르는 쪽의 레지스터에서 불리는 쪽의 레지스터로 바로 옮긴다.
///
/// 처음 부르는 메서드이거나 조금이라도 평범하지 않으면(null인 객체, 종류가 다른 인자, 아직
/// 초기화되지 않은 클래스, 네이티브 메서드) `None`: 보통 길([`resolve_call`])이 처음부터 다시
/// 하며 제대로 된 오류를 낸다.
fn quick_call(runtime: &mut Runtime, frame: &Frame, insn: &Instruction) -> Option<Frame> {
    const STATIC: u8 = 3;
    const DIRECT: u8 = 2;
    let op = insn.opcode.0;
    let kind = if op >= 0x74 { op - 0x74 } else { op - 0x6e };
    let dex_cache = &runtime.exec_cache.dexes[frame.cache as usize];
    let receiver = match kind {
        STATIC => None,
        _ => match frame.registers.get(insn.arg_registers().next()? as usize) {
            Some(&Slot::Ref(object)) => Some(object),
            _ => return None,
        },
    };
    let target = match (kind, receiver) {
        (STATIC, _) => peek(&dex_cache.direct, insn.b)?.0,
        (DIRECT, Some(object)) => {
            let (target, named) = peek(&dex_cache.direct, insn.b)?;
            if !runtime.is_subclass(runtime.class_of(object), named) {
                return None;
            }
            target
        }
        (_, Some(object)) => *dex_cache
            .virtuals
            .get(&(runtime.class_of(object).0, insn.b))?,
        _ => return None,
    };

    let mut registers = runtime.exec_cache.spare_registers.pop().unwrap_or_default();
    let info = runtime.method(target);
    let filled = (|| {
        let Body::Bytecode { dex, code } = &info.body else {
            return None;
        };
        if info.is_static() != (kind == STATIC) || insn.a != code.ins_size as u32 {
            return None;
        }
        if info.is_static() && !matches!(runtime.class(info.class).init, InitState::Done) {
            return None;
        }
        registers.clear();
        registers.resize(code.registers_size as usize, Slot::Int(0));
        let first = (code.registers_size as usize).checked_sub(code.ins_size as usize)?;
        let mut sources = insn.arg_registers();
        let mut at = first;
        if receiver.is_some() {
            // 위에서 이미 객체인 것을 확인했다.
            *registers.get_mut(at)? = *frame.registers.get(sources.next()? as usize)?;
            at += 1;
        }
        for &param in &info.params {
            let words = if matches!(param, Kind::Long | Kind::Double) {
                2
            } else {
                1
            };
            for _ in 0..words {
                let slot = *frame.registers.get(sources.next()? as usize)?;
                let fits = match (param, slot) {
                    (Kind::Ref, Slot::Ref(_) | Slot::Int(0)) => true,
                    (Kind::Ref, _) => false,
                    (_, Slot::Int(_)) => true,
                    (_, Slot::Ref(_)) => false,
                };
                if !fits {
                    return None;
                }
                *registers.get_mut(at)? = slot;
                at += 1;
            }
        }
        if sources.next().is_some() {
            return None;
        }
        Some((info.class, info.ret, dex.clone(), code.clone()))
    })();
    let Some((class, ret, dex, code)) = filled else {
        recycle(runtime, registers);
        return None;
    };
    let decoded = runtime
        .exec_cache
        .decoded(target, code.insns.len(), dex.uid);
    let cache = decoded.cache;
    Some(Frame {
        method: target,
        class,
        ret,
        dex,
        code,
        decoded,
        cache,
        registers,
        pc: 0,
        result: None,
        exception: None,
        call_pc: 0,
    })
}

/// 타입 번호가 가리키는 클래스. 한 번 찾은 것은 기억해 둔다.
fn class_at(runtime: &mut Runtime, cache: u32, dex: &LoadedDex, index: u32) -> Result<ClassId> {
    if let Some(class) = peek(&runtime.exec_cache.dexes[cache as usize].types, index) {
        return Ok(class);
    }
    let class = runtime.find_class(type_at(dex, index)?)?;
    remember(
        &mut runtime.exec_cache.dexes[cache as usize].types,
        index,
        class,
    );
    Ok(class)
}

fn type_at(dex: &LoadedDex, index: u32) -> Result<&str> {
    dex.dex
        .type_descriptor(index)
        .ok_or_else(|| invalid(format!("타입 번호 {index}가 없습니다")))
}

/// new-instance와 static 필드 명령어. 클래스를 처음 쓰는 것이면 정적 초기화가 돈다.
fn class_step(
    runtime: &mut Runtime,
    frame: &mut Frame,
    dex: &LoadedDex,
    insn: &Instruction,
) -> Result<()> {
    let (a, b) = (insn.a, insn.b);
    let op = insn.opcode.0;
    match op {
        // new-instance vA, type@B
        0x22 => {
            let class = class_at(runtime, frame.cache, dex, b)?;
            let object = runtime.new_object(class)?;
            frame.set_reference(a, Some(object))?;
        }
        // sget… vA, field@B
        0x60..=0x66 => {
            let (class, slot) = static_field(runtime, frame.cache, dex, b)?;
            let value = runtime.static_field(class, slot);
            if !variant_fits(op - 0x60, value) {
                return Err(invalid("필드의 타입이 명령어와 맞지 않습니다"));
            }
            frame.set_value(a, value)?;
        }
        // sput… vA, field@B
        _ => {
            let (class, slot) = static_field(runtime, frame.cache, dex, b)?;
            let current = runtime.static_field(class, slot);
            if !variant_fits(op - 0x67, current) {
                return Err(invalid("필드의 타입이 명령어와 맞지 않습니다"));
            }
            let value = frame.value(a, kind_of(current))?;
            runtime.set_static_field(class, slot, value);
        }
    }
    Ok(())
}

/// 호출이 아닌 명령어 하나를 실행하고 `frame.pc`를 다음 위치로 옮긴다.
/// 메서드가 끝났으면 반환값(`Some(None)`은 void)을 돌려준다.
fn step(
    runtime: &mut Runtime,
    frame: &mut Frame,
    dex: &LoadedDex,
    insns: &[u16],
    insn: &Instruction,
) -> Result<Option<Option<Value>>> {
    let pc = frame.pc;
    let (a, b, c) = (insn.a, insn.b, insn.c);
    let op = insn.opcode.0;
    {
        match op {
            // nop
            0x00 => {}

            // move, move/from16, move/16: 숫자 한 칸
            0x01..=0x03 => frame.set_int(a, frame.int(b)?)?,
            // move-wide…: 두 칸
            0x04..=0x06 => frame.set_long(a, frame.long(b)?)?,
            // move-object…
            0x07..=0x09 => frame.set_reference(a, frame.reference(b)?)?,

            // move-result, move-result-wide, move-result-object
            0x0a..=0x0c => match frame.result.take() {
                Some(value) if variant_fits(op - 0x0a, value) => frame.set_value(a, value)?,
                _ => {
                    return Err(invalid(
                        "move-result가 받을 반환값이 없거나 종류가 다릅니다",
                    ))
                }
            },
            // move-exception
            0x0d => match frame.exception.take() {
                Some(exception) => frame.set_reference(a, Some(exception))?,
                None => return Err(invalid("move-exception이 받을 예외가 없습니다")),
            },

            // return-void, return, return-wide, return-object
            0x0e => {
                return match frame.ret {
                    None => Ok(Some(None)),
                    Some(_) => Err(invalid("return-void가 메서드의 반환 타입과 맞지 않습니다")),
                }
            }
            0x0f..=0x11 => {
                return match (op, frame.ret) {
                    (0x0f, Some(kind @ (Kind::Int | Kind::Float)))
                    | (0x10, Some(kind @ (Kind::Long | Kind::Double)))
                    | (0x11, Some(kind @ Kind::Ref)) => Ok(Some(Some(frame.value(a, kind)?))),
                    _ => Err(invalid("return이 메서드의 반환 타입과 맞지 않습니다")),
                }
            }

            // const/4, const/16, const, const/high16
            0x12..=0x15 => frame.set_int(a, insn.literal as i32)?,
            // const-wide/16, const-wide/32, const-wide, const-wide/high16
            0x16..=0x19 => frame.set_long(a, insn.literal)?,
            // const-string, const-string/jumbo
            0x1a | 0x1b => {
                let known = peek(&runtime.exec_cache.dexes[frame.cache as usize].strings, b);
                let object = match known {
                    Some(object) => object,
                    None => {
                        let text = dex
                            .dex
                            .string(b)
                            .ok_or_else(|| invalid(format!("문자열 번호 {b}가 없습니다")))?;
                        let object = runtime.intern_string(text)?;
                        let strings = &mut runtime.exec_cache.dexes[frame.cache as usize].strings;
                        remember(strings, b, object);
                        object
                    }
                };
                frame.set_reference(a, Some(object))?;
            }
            // const-class
            0x1c => {
                let class = class_at(runtime, frame.cache, dex, b)?;
                let object = runtime.class_object(class)?;
                frame.set_reference(a, Some(object))?;
            }

            // check-cast vA, type@B
            0x1f => {
                if let Some(object) = frame.reference(a)? {
                    let target = class_at(runtime, frame.cache, dex, b)?;
                    let actual = runtime.class_of(object);
                    if !runtime.is_subclass(actual, target) {
                        let message = format!(
                            "{} cannot be cast to {}",
                            crate::runtime::binary_name(&runtime.class(actual).descriptor),
                            crate::runtime::binary_name(&runtime.class(target).descriptor),
                        );
                        return Err(runtime.throw(names::CLASS_CAST_EXCEPTION, &message));
                    }
                }
            }
            // instance-of vA, vB, type@C
            0x20 => {
                let is_instance = match frame.reference(b)? {
                    Some(object) => {
                        let target = class_at(runtime, frame.cache, dex, c)?;
                        runtime.is_subclass(runtime.class_of(object), target)
                    }
                    None => false,
                };
                frame.set_int(a, is_instance as i32)?;
            }

            // array-length vA, vB
            0x21 => {
                let array = frame.object(runtime, b, "배열의 길이")?;
                let length = array_of(runtime, array)?.len();
                frame.set_int(a, length as i32)?;
            }

            // new-array vA, vB, type@C
            0x23 => {
                let class = class_at(runtime, frame.cache, dex, c)?;
                let array = runtime.new_array(class, frame.int(b)?)?;
                frame.set_reference(a, Some(array))?;
            }
            // filled-new-array {vC…}, type@B (과 /range): 값들로 채운 새 배열
            0x24 | 0x25 => {
                let class = class_at(runtime, frame.cache, dex, b)?;
                let data = match runtime.class(class).element {
                    Some(Element::Int) => ArrayData::Int(
                        insn.arg_registers()
                            .map(|register| frame.int(register))
                            .collect::<Result<_>>()?,
                    ),
                    Some(Element::Ref(_)) => ArrayData::Ref(
                        insn.arg_registers()
                            .map(|register| frame.reference(register))
                            .collect::<Result<_>>()?,
                    ),
                    Some(_) => {
                        return Err(ErrorKind::Unsupported(
                            "int와 객체가 아닌 원소의 filled-new-array".into(),
                        )
                        .into())
                    }
                    None => return Err(invalid("filled-new-array의 타입이 배열이 아닙니다")),
                };
                let array = runtime.new_array(class, 0)?;
                if let Some(place) = runtime.array_mut(array) {
                    *place = data;
                }
                frame.result = Some(array.into());
            }
            // fill-array-data vA, +offset: 코드에 적힌 값들로 배열을 채운다
            0x26 => {
                let array = frame.object(runtime, a, "fill-array-data")?;
                let (width, bytes) = array_data(insns, branch(pc, insn.literal)?)
                    .map_err(|e| invalid(e.to_string()))?;
                fill_array(runtime, array, width, &bytes)?;
            }

            // throw vA
            0x27 => {
                let exception = frame.object(runtime, a, "throw")?;
                let throwable = runtime.find_class(names::THROWABLE)?;
                if !runtime.is_subclass(runtime.class_of(exception), throwable) {
                    return Err(invalid("Throwable이 아닌 객체를 던졌습니다"));
                }
                return Err(runtime.exception(exception));
            }

            // goto, goto/16, goto/32
            0x28..=0x2a => {
                frame.pc = branch(pc, insn.literal)?;
                return Ok(None);
            }
            // packed-switch, sparse-switch vA, +offset
            0x2b | 0x2c => {
                let value = frame.int(a)?;
                let table = switch_table(insns, branch(pc, insn.literal)?)
                    .map_err(|e| invalid(e.to_string()))?;
                if let Some(&(_, offset)) = table.iter().find(|(key, _)| *key == value) {
                    frame.pc = branch(pc, offset as i64)?;
                    return Ok(None);
                }
            }

            // cmpl-float, cmpg-float, cmpl-double, cmpg-double, cmp-long
            0x2d => frame.set_int(a, compare(frame.float(b)?, frame.float(c)?, -1))?,
            0x2e => frame.set_int(a, compare(frame.float(b)?, frame.float(c)?, 1))?,
            0x2f => frame.set_int(a, compare(frame.double(b)?, frame.double(c)?, -1))?,
            0x30 => frame.set_int(a, compare(frame.double(b)?, frame.double(c)?, 1))?,
            0x31 => frame.set_int(a, compare(frame.long(b)?, frame.long(c)?, 0))?,

            // if-eq, if-ne vA, vB: 숫자끼리 또는 객체끼리
            0x32 | 0x33 => {
                let equal = match (frame.get(a)?, frame.get(b)?) {
                    (Slot::Int(x), Slot::Int(y)) => x == y,
                    (Slot::Ref(x), Slot::Ref(y)) => x == y,
                    // 객체와 null(0)은 다르다.
                    (Slot::Ref(_), Slot::Int(0)) | (Slot::Int(0), Slot::Ref(_)) => false,
                    _ => return Err(invalid("객체와 숫자를 비교했습니다")),
                };
                if equal == (op == 0x32) {
                    frame.pc = branch(pc, insn.literal)?;
                    return Ok(None);
                }
            }
            // if-lt, if-ge, if-gt, if-le vA, vB
            0x34..=0x37 => {
                let (x, y) = (frame.int(a)?, frame.int(b)?);
                let taken = match op {
                    0x34 => x < y,
                    0x35 => x >= y,
                    0x36 => x > y,
                    _ => x <= y,
                };
                if taken {
                    frame.pc = branch(pc, insn.literal)?;
                    return Ok(None);
                }
            }
            // if-eqz, if-nez vA: 0 또는 null인가
            0x38 | 0x39 => {
                let zero = matches!(frame.get(a)?, Slot::Int(0));
                if zero == (op == 0x38) {
                    frame.pc = branch(pc, insn.literal)?;
                    return Ok(None);
                }
            }
            // if-ltz, if-gez, if-gtz, if-lez vA
            0x3a..=0x3d => {
                let x = frame.int(a)?;
                let taken = match op {
                    0x3a => x < 0,
                    0x3b => x >= 0,
                    0x3c => x > 0,
                    _ => x <= 0,
                };
                if taken {
                    frame.pc = branch(pc, insn.literal)?;
                    return Ok(None);
                }
            }

            // aget… vA, vB(배열), vC(위치)
            0x44..=0x4a => {
                let (array, index) = array_index(runtime, frame, b, c)?;
                let value = match (op, array_of(runtime, array)?) {
                    (0x44, ArrayData::Int(v)) => Value::Int(v[index]),
                    (0x44, ArrayData::Float(v)) => Value::Float(v[index]),
                    (0x45, ArrayData::Long(v)) => Value::Long(v[index]),
                    (0x45, ArrayData::Double(v)) => Value::Double(v[index]),
                    (0x46, ArrayData::Ref(v)) => Value::Ref(v[index]),
                    // boolean과 byte 배열은 같은 명령어로 읽히기도 한다.
                    (0x47 | 0x48, ArrayData::Boolean(v)) => Value::Int(v[index] as i32),
                    (0x47 | 0x48, ArrayData::Byte(v)) => Value::Int(v[index] as i32),
                    (0x49, ArrayData::Char(v)) => Value::Int(v[index] as i32),
                    (0x4a, ArrayData::Short(v)) => Value::Int(v[index] as i32),
                    _ => return Err(invalid("배열의 원소 타입이 명령어와 맞지 않습니다")),
                };
                frame.set_value(a, value)?;
            }
            // aput… vA(값), vB(배열), vC(위치)
            0x4b..=0x51 => {
                let (array, index) = array_index(runtime, frame, b, c)?;
                if op == 0x4d {
                    let value = frame.reference(a)?;
                    check_array_store(runtime, array, value)?;
                    match runtime.array_mut(array) {
                        Some(ArrayData::Ref(v)) => v[index] = value,
                        _ => return Err(invalid("배열의 원소 타입이 명령어와 맞지 않습니다")),
                    }
                } else {
                    let wide = if op == 0x4c { frame.long(a)? } else { 0 };
                    let narrow = if op == 0x4c { 0 } else { frame.int(a)? };
                    match (op, runtime.array_mut(array)) {
                        (0x4b, Some(ArrayData::Int(v))) => v[index] = narrow,
                        (0x4b, Some(ArrayData::Float(v))) => {
                            v[index] = f32::from_bits(narrow as u32)
                        }
                        (0x4c, Some(ArrayData::Long(v))) => v[index] = wide,
                        (0x4c, Some(ArrayData::Double(v))) => {
                            v[index] = f64::from_bits(wide as u64)
                        }
                        (0x4e | 0x4f, Some(ArrayData::Boolean(v))) => v[index] = narrow as u8,
                        (0x4e | 0x4f, Some(ArrayData::Byte(v))) => v[index] = narrow as i8,
                        (0x50, Some(ArrayData::Char(v))) => v[index] = narrow as u16,
                        (0x51, Some(ArrayData::Short(v))) => v[index] = narrow as i16,
                        _ => return Err(invalid("배열의 원소 타입이 명령어와 맞지 않습니다")),
                    }
                }
            }

            // iget… vA, vB(객체), field@C
            0x52..=0x58 => {
                let (object, slot) = instance_field(runtime, dex, frame, b, c)?;
                let value = runtime.object(object).fields[slot];
                if !variant_fits(op - 0x52, value) {
                    return Err(invalid("필드의 타입이 명령어와 맞지 않습니다"));
                }
                frame.set_value(a, value)?;
            }
            // iput… vA(값), vB(객체), field@C
            0x59..=0x5f => {
                let (object, slot) = instance_field(runtime, dex, frame, b, c)?;
                // 필드에는 항상 그 타입의 값이 들어 있으므로, 지금 값으로 종류를 안다.
                let current = runtime.object(object).fields[slot];
                if !variant_fits(op - 0x59, current) {
                    return Err(invalid("필드의 타입이 명령어와 맞지 않습니다"));
                }
                let value = frame.value(a, kind_of(current))?;
                runtime.object_mut(object).fields[slot] = value;
            }
            // neg-int, not-int, neg-long, not-long, neg-float, neg-double
            0x7b => frame.set_int(a, frame.int(b)?.wrapping_neg())?,
            0x7c => frame.set_int(a, !frame.int(b)?)?,
            0x7d => frame.set_long(a, frame.long(b)?.wrapping_neg())?,
            0x7e => frame.set_long(a, !frame.long(b)?)?,
            0x7f => frame.set_float(a, -frame.float(b)?)?,
            0x80 => frame.set_double(a, -frame.double(b)?)?,

            // 숫자 변환. 실수를 정수로 바꿀 때 범위를 넘으면 가장 가까운 값이 되고
            // NaN은 0이 된다 (Rust의 `as`가 자바와 같다).
            0x81 => frame.set_long(a, frame.int(b)? as i64)?,
            0x82 => frame.set_float(a, frame.int(b)? as f32)?,
            0x83 => frame.set_double(a, frame.int(b)? as f64)?,
            0x84 => frame.set_int(a, frame.long(b)? as i32)?,
            0x85 => frame.set_float(a, frame.long(b)? as f32)?,
            0x86 => frame.set_double(a, frame.long(b)? as f64)?,
            0x87 => frame.set_int(a, frame.float(b)? as i32)?,
            0x88 => frame.set_long(a, frame.float(b)? as i64)?,
            0x89 => frame.set_double(a, frame.float(b)? as f64)?,
            0x8a => frame.set_int(a, frame.double(b)? as i32)?,
            0x8b => frame.set_long(a, frame.double(b)? as i64)?,
            0x8c => frame.set_float(a, frame.double(b)? as f32)?,
            // int-to-byte, int-to-char, int-to-short
            0x8d => frame.set_int(a, frame.int(b)? as i8 as i32)?,
            0x8e => frame.set_int(a, frame.int(b)? as u16 as i32)?,
            0x8f => frame.set_int(a, frame.int(b)? as i16 as i32)?,

            // 두 값의 연산. 0x90~0xaf는 vA = vB op vC, 0xb0~0xcf는 vA = vA op vB.
            // int 11종, long 11종, float 5종, double 5종 순서다.
            0x90..=0xcf => {
                let (index, x, y) = if op < 0xb0 {
                    (op - 0x90, b, c)
                } else {
                    (op - 0xb0, a, b)
                };
                match index {
                    0..=10 => {
                        let value = int_op(runtime, index, frame.int(x)?, frame.int(y)?)?;
                        frame.set_int(a, value)?;
                    }
                    11..=21 => {
                        let which = index - 11;
                        // 시프트할 칸 수는 long이 아니라 int다.
                        let rhs = if which >= 8 {
                            frame.int(y)? as i64
                        } else {
                            frame.long(y)?
                        };
                        let value = long_op(runtime, which, frame.long(x)?, rhs)?;
                        frame.set_long(a, value)?;
                    }
                    22..=26 => {
                        let value = real_op(index - 22, frame.float(x)?, frame.float(y)?);
                        frame.set_float(a, value)?;
                    }
                    _ => {
                        let value = real_op(index - 27, frame.double(x)?, frame.double(y)?);
                        frame.set_double(a, value)?;
                    }
                }
            }

            // int와 상수의 연산: vA = vB op #lit. 0xd0~0xd7은 16비트 상수(add, rsub,
            // mul, div, rem, and, or, xor), 0xd8~0xe2는 8비트 상수(거기에 shl, shr, ushr).
            0xd0..=0xe2 => {
                let which = if op < 0xd8 { op - 0xd0 } else { op - 0xd8 };
                let (x, literal) = (frame.int(b)?, insn.literal as i32);
                let value = match which {
                    // rsub: 상수에서 레지스터를 뺀다.
                    1 => literal.wrapping_sub(x),
                    _ => int_op(runtime, which, x, literal)?,
                };
                frame.set_int(a, value)?;
            }

            // 쓰이지 않는 번호와, 메서드 핸들이 필요한 명령어들.
            _ => return Err(ErrorKind::UnsupportedInstruction(insn.opcode.name()).into()),
        }
        frame.pc = pc + insn.size();
    }
    Ok(None)
}

fn kind_of(value: Value) -> Kind {
    match value {
        Value::Int(_) => Kind::Int,
        Value::Long(_) => Kind::Long,
        Value::Float(_) => Kind::Float,
        Value::Double(_) => Kind::Double,
        Value::Ref(_) => Kind::Ref,
    }
}

fn array_of(runtime: &Runtime, object: ObjRef) -> Result<&ArrayData> {
    runtime
        .array(object)
        .ok_or_else(|| invalid("배열이 아닌 객체를 배열로 썼습니다"))
}

/// 배열 명령어의 대상 배열과 위치를 읽고, 위치가 범위 안인지 확인한다.
fn array_index(
    runtime: &mut Runtime,
    frame: &Frame,
    array_register: u32,
    index_register: u32,
) -> Result<(ObjRef, usize)> {
    let array = frame.object(runtime, array_register, "배열 원소 접근")?;
    let index = frame.int(index_register)?;
    let length = array_of(runtime, array)?.len();
    match usize::try_from(index) {
        Ok(index) if index < length => Ok((array, index)),
        _ => Err(runtime.throw(
            names::ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION,
            &format!("length={length}; index={index}"),
        )),
    }
}

/// 객체 배열에 넣으려는 값이 원소 타입에 맞는지 확인한다.
fn check_array_store(runtime: &mut Runtime, array: ObjRef, value: Option<ObjRef>) -> Result<()> {
    let (Some(value), Some(Element::Ref(element))) =
        (value, runtime.class(runtime.class_of(array)).element)
    else {
        return Ok(());
    };
    let actual = runtime.class_of(value);
    if runtime.is_subclass(actual, element) {
        return Ok(());
    }
    let name = crate::runtime::binary_name(&runtime.class(actual).descriptor);
    Err(runtime.throw(names::ARRAY_STORE_EXCEPTION, &name))
}

/// 코드에 적힌 바이트들로 배열의 앞부분을 채운다.
fn fill_array(runtime: &mut Runtime, array: ObjRef, width: usize, bytes: &[u8]) -> Result<()> {
    let count = bytes.len() / width;
    let length = array_of(runtime, array)?.len();
    if count > length {
        return Err(runtime.throw(
            names::ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION,
            &format!("length={length}; index={length}"),
        ));
    }
    // 원소 하나를 리틀엔디언 정수로 읽는다.
    let element = |i: usize| -> u64 {
        bytes[i * width..(i + 1) * width]
            .iter()
            .rev()
            .fold(0, |value, &byte| (value << 8) | byte as u64)
    };
    match (width, runtime.array_mut(array)) {
        (1, Some(ArrayData::Boolean(v))) => (0..count).for_each(|i| v[i] = element(i) as u8),
        (1, Some(ArrayData::Byte(v))) => (0..count).for_each(|i| v[i] = element(i) as i8),
        (2, Some(ArrayData::Char(v))) => (0..count).for_each(|i| v[i] = element(i) as u16),
        (2, Some(ArrayData::Short(v))) => (0..count).for_each(|i| v[i] = element(i) as i16),
        (4, Some(ArrayData::Int(v))) => (0..count).for_each(|i| v[i] = element(i) as i32),
        (4, Some(ArrayData::Float(v))) => {
            (0..count).for_each(|i| v[i] = f32::from_bits(element(i) as u32))
        }
        (8, Some(ArrayData::Long(v))) => (0..count).for_each(|i| v[i] = element(i) as i64),
        (8, Some(ArrayData::Double(v))) => {
            (0..count).for_each(|i| v[i] = f64::from_bits(element(i)))
        }
        _ => {
            return Err(invalid(
                "fill-array-data의 데이터가 배열의 타입과 맞지 않습니다",
            ))
        }
    }
    Ok(())
}

/// 인스턴스 필드 명령어의 대상 객체와, 그 객체 안에서 필드의 자리를 찾는다.
fn instance_field(
    runtime: &mut Runtime,
    dex: &LoadedDex,
    frame: &Frame,
    object_register: u32,
    field_index: u32,
) -> Result<(ObjRef, usize)> {
    let field = dex
        .field_refs
        .get(field_index as usize)
        .ok_or_else(|| invalid(format!("필드 번호 {field_index}가 없습니다")))?;
    let object = match frame.reference(object_register)? {
        Some(object) => object,
        None => {
            let doing = format!("{} 필드 접근", field.display());
            return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, &doing));
        }
    };
    let known = peek(
        &runtime.exec_cache.dexes[frame.cache as usize].fields,
        field_index,
    );
    let (class, slot) = match known {
        Some((class, slot)) => (class, slot as usize),
        None => {
            let class = runtime.find_class(&field.class)?;
            let slot = runtime
                .find_field(class, &field.key)
                .ok_or_else(|| ErrorKind::FieldNotFound(field.display()))?;
            let fields = &mut runtime.exec_cache.dexes[frame.cache as usize].fields;
            remember(fields, field_index, (class, slot as u32));
            (class, slot)
        }
    };
    if !runtime.is_subclass(runtime.class_of(object), class) {
        return Err(invalid(format!(
            "{} 필드가 없는 객체입니다",
            field.display()
        )));
    }
    Ok((object, slot))
}

/// static 필드 명령어의 대상: 필드가 선언된 클래스와 그 안의 자리.
/// 그 클래스의 정적 초기화가 아직이면 먼저 한다.
fn static_field(
    runtime: &mut Runtime,
    cache: u32,
    dex: &LoadedDex,
    field_index: u32,
) -> Result<(ClassId, usize)> {
    let known = peek(
        &runtime.exec_cache.dexes[cache as usize].statics,
        field_index,
    );
    if let Some((owner, slot)) = known {
        return Ok((owner, slot as usize));
    }
    let field = dex
        .field_refs
        .get(field_index as usize)
        .ok_or_else(|| invalid(format!("필드 번호 {field_index}가 없습니다")))?;
    let class = runtime.find_class(&field.class)?;
    let (owner, slot) = runtime
        .find_static_field(class, &field.key)
        .ok_or_else(|| ErrorKind::FieldNotFound(field.display()))?;
    runtime.ensure_initialized(owner)?;
    // 초기화가 다 끝난 클래스만 기억한다: 초기화 도중에는 다른 스레드가 기다려야 할 수 있다.
    if matches!(runtime.class(owner).init, InitState::Done) {
        let statics = &mut runtime.exec_cache.dexes[cache as usize].statics;
        remember(statics, field_index, (owner, slot as u32));
    }
    Ok((owner, slot))
}

/// invoke 명령어가 실제로 부를 메서드와 인자를 정한다.
/// `kind`는 virtual, super, direct, static, interface 순서.
fn resolve_call(
    runtime: &mut Runtime,
    dex: &LoadedDex,
    frame: &Frame,
    insn: &Instruction,
    kind: u8,
) -> Result<(MethodId, Vec<Value>)> {
    const VIRTUAL: u8 = 0;
    const SUPER: u8 = 1;
    const STATIC: u8 = 3;
    const INTERFACE: u8 = 4;

    let method = dex
        .method_refs
        .get(insn.b as usize)
        .ok_or_else(|| invalid(format!("메서드 번호 {}가 없습니다", insn.b)))?;
    let is_static = kind == STATIC;

    // 레지스터에서 인자를 모은다. static이 아니면 첫 인자가 this다.
    let mut registers = insn.arg_registers();
    let mut next = || {
        registers
            .next()
            .ok_or_else(|| invalid("invoke의 인자가 모자랍니다"))
    };
    let mut args = runtime.exec_cache.spare_args.pop().unwrap_or_default();
    args.clear();
    let mut receiver = None;
    if !is_static {
        let object = match frame.reference(next()?)? {
            Some(object) => object,
            None => {
                let doing = format!("{} 호출", method.display());
                return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, &doing));
            }
        };
        receiver = Some(object);
        args.push(object.into());
    }
    for &kind in &method.params {
        args.push(frame.value(next()?, kind)?);
        // long과 double은 레지스터 두 칸을 쓴다.
        if matches!(kind, Kind::Long | Kind::Double) {
            next()?;
        }
    }
    if registers.next().is_some() {
        return Err(invalid("invoke의 인자가 남습니다"));
    }

    // 전에 찾아 둔 것이 있으면 그대로 쓴다.
    let known = match (kind, receiver) {
        (VIRTUAL | INTERFACE, Some(object)) => {
            let key = (runtime.class_of(object).0, insn.b);
            let dex_cache = &runtime.exec_cache.dexes[frame.cache as usize];
            dex_cache.virtuals.get(&key).copied()
        }
        (SUPER, _) => None,
        _ => match peek(
            &runtime.exec_cache.dexes[frame.cache as usize].direct,
            insn.b,
        ) {
            Some((target, named)) => match receiver {
                Some(object) if !runtime.is_subclass(runtime.class_of(object), named) => None,
                _ => Some(target),
            },
            None => None,
        },
    };
    if let Some(target) = known {
        if runtime.method(target).is_static() == is_static {
            return Ok((target, args));
        }
    }

    let named = runtime.find_class(&method.class)?;
    let named_is_interface = runtime.class(named).access_flags & access::INTERFACE != 0;
    if let Some(object) = receiver {
        if !runtime.is_subclass(runtime.class_of(object), named) {
            if kind == INTERFACE {
                let name = crate::runtime::binary_name(&runtime.class(named).descriptor);
                return Err(runtime.throw(names::INCOMPATIBLE_CLASS_CHANGE_ERROR, &name));
            }
            return Err(invalid(format!(
                "{}를 가질 수 없는 객체입니다",
                method.display()
            )));
        }
    }

    // 어디서부터 메서드를 찾을지는 invoke의 종류에 따라 다르다.
    let target = match (kind, receiver) {
        // invoke-virtual, invoke-interface: 객체의 실제 클래스 (재정의된 것이 불린다).
        (VIRTUAL | INTERFACE, Some(object)) => {
            runtime.find_virtual(runtime.class_of(object), &method.key)
        }
        // invoke-super: 인터페이스의 default 메서드를 가리키면 그 인터페이스에서,
        // 아니면 지금 실행 중인 클래스의 상위 클래스에서.
        (SUPER, _) if named_is_interface => runtime.find_default(&[named], &method.key, 0),
        (SUPER, _) => {
            let superclass = runtime
                .class(frame.class)
                .superclass
                .ok_or_else(|| invalid("상위 클래스가 없는데 invoke-super를 썼습니다"))?;
            runtime.find_method(superclass, &method.key)
        }
        // invoke-direct, invoke-static: 이름표에 적힌 클래스.
        _ => runtime.find_method(named, &method.key),
    };
    let target = target.ok_or_else(|| ErrorKind::MethodNotFound(method.display()))?;
    match (kind, receiver) {
        (VIRTUAL | INTERFACE, Some(object)) => {
            let key = (runtime.class_of(object).0, insn.b);
            let dex_cache = &mut runtime.exec_cache.dexes[frame.cache as usize];
            dex_cache.virtuals.insert(key, target);
        }
        (SUPER, _) => {}
        _ => {
            let direct = &mut runtime.exec_cache.dexes[frame.cache as usize].direct;
            remember(direct, insn.b, (target, named));
        }
    }
    if runtime.method(target).is_static() != is_static {
        return Err(invalid(format!(
            "{}의 static 여부가 호출과 맞지 않습니다",
            method.display()
        )));
    }
    Ok((target, args))
}

/// 자바 컴파일러가 좀처럼 내놓지 않는 명령어들은 바이트코드를 손으로 짜서 확인한다.
/// (나머지는 `tests/interp.rs`가 진짜 자바와 결과를 비교한다.)
#[cfg(test)]
mod tests {
    use super::*;
    use meari_dex::Dex;

    const CASES: &str = "Ldev/meari/interp/Cases;";

    /// 주어진 명령어들을 레지스터 320칸짜리 메서드로 실행한다.
    fn exec(ret: Kind, insns: Vec<u16>) -> Result<(Runtime, Option<Value>)> {
        let path = format!(
            "{}/../../tests/fixtures/interp.dex",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut runtime = Runtime::new()?;
        runtime.load_dex(Dex::parse(&std::fs::read(path).unwrap())?)?;
        // 아무 메서드의 호출 기록을 만든 뒤 코드만 바꿔 끼운다.
        let class = runtime.find_class(CASES)?;
        let method = runtime.find_method(class, "fib(I)I").unwrap();
        let mut frame = Frame::new(&mut runtime, method, &[Value::Int(0)])?;
        frame.ret = Some(ret);
        frame.registers = vec![Slot::Int(0); 320];
        frame.decoded = Rc::new(Decoded::new(insns.len(), frame.cache));
        frame.code = Rc::new(Code {
            registers_size: 320,
            ins_size: 0,
            outs_size: 0,
            insns,
            tries: Vec::new(),
        });
        match run(&mut runtime, &mut frame, false)? {
            Exit::Return(value) => Ok((runtime, value)),
            Exit::Call(..) | Exit::Enter(..) | Exit::Pause => panic!("호출이나 멈춤이 없어야 한다"),
        }
    }

    fn value(ret: Kind, insns: Vec<u16>) -> Value {
        exec(ret, insns).unwrap().1.unwrap()
    }

    /// `const/4 vA, #lit`
    fn const4(a: u16, literal: u16) -> u16 {
        (literal << 12) | (a << 8) | 0x12
    }

    #[test]
    fn far_registers_and_far_jumps() {
        let insns = vec![
            0x0013,
            1234, // const/16 v0, 1234
            0x0003,
            260,
            0, // move/16 v260, v0
            0x0003,
            1,
            260, // move/16 v1, v260
            const4(2, 6),
            0x0397,
            0x0201, // xor-int v3, v1, v2
            0x002a,
            4,
            0,      // goto/32 +4 (다음의 잘못된 명령어를 건너뛴다)
            0x003e, // 쓰이지 않는 번호
            0x030f, // return v3
        ];
        assert_eq!(value(Kind::Int, insns), Value::Int(1234 ^ 6));
    }

    #[test]
    fn far_wide_and_object_registers() {
        let insns = vec![
            0x0016, 0xFFFB, // const-wide/16 v0, -5
            0x0006, 300, 0, // move-wide/16 v300, v0
            0x0006, 2, 300,    // move-wide/16 v2, v300
            0x0210, // return-wide v2
        ];
        assert_eq!(value(Kind::Long, insns), Value::Long(-5));

        let insns = vec![
            0x001b, 0, 0, // const-string/jumbo v0, string@0
            0x0009, 270, 0, // move-object/16 v270, v0
            0x0009, 1, 270,    // move-object/16 v1, v270
            0x0111, // return-object v1
        ];
        let (mut runtime, result) = exec(Kind::Ref, insns).unwrap();
        let class = runtime.find_class(CASES).unwrap();
        let method = runtime.find_method(class, "fib(I)I").unwrap();
        let Body::Bytecode { dex, .. } = &runtime.method(method).body else {
            panic!("바이트코드 메서드여야 한다");
        };
        let first = dex.dex.string(0).unwrap().to_string();
        let expected = runtime.intern_string(&first).unwrap();
        assert_eq!(result, Some(expected.into()));
    }

    #[test]
    fn real_two_address_operations() {
        let (a, b) = (1.5f32.to_bits(), 2.25f32.to_bits());
        let insns = vec![
            0x0014,
            a as u16,
            (a >> 16) as u16, // const v0, 1.5f
            0x0114,
            b as u16,
            (b >> 16) as u16, // const v1, 2.25f
            0x10c6,           // add-float/2addr v0, v1
            0x10c6,           // add-float/2addr v0, v1
            0x10c7,           // sub-float/2addr v0, v1
            0x000f,           // return v0
        ];
        assert_eq!(value(Kind::Float, insns), Value::Float(3.75));

        let wide = |register: u16, value: f64| {
            let bits = value.to_bits();
            let mut units = vec![0x0018 | (register << 8)]; // const-wide
            units.extend((0..4).map(|i| (bits >> (16 * i)) as u16));
            units
        };
        let mut insns = wide(0, 1.5);
        insns.extend(wide(2, 2.25));
        insns.extend([
            0x20cb, // add-double/2addr v0, v2
            0x20cb, // add-double/2addr v0, v2
            0x20cc, // sub-double/2addr v0, v2
            0x0010, // return-wide v0
        ]);
        assert_eq!(value(Kind::Double, insns), Value::Double(3.75));
    }

    #[test]
    fn filled_new_array_range() {
        let path = format!(
            "{}/../../tests/fixtures/interp.dex",
            env!("CARGO_MANIFEST_DIR")
        );
        let dex = Dex::parse(&std::fs::read(path).unwrap()).unwrap();
        let int_array = (0..dex.type_count() as u32)
            .find(|&index| dex.type_descriptor(index) == Some("[I"))
            .expect("[I 타입") as u16;

        let mut insns: Vec<u16> = (0..6).map(|i| const4(i, i + 1)).collect(); // v0..v5 = 1..6
        insns.extend([
            0x0625,
            int_array,
            0,      // filled-new-array/range {v0 .. v5}, [I
            0x060c, // move-result-object v6
            0x6721, // array-length v7, v6
            const4(8, 5),
            0x0944,
            0x0806, // aget v9, v6, v8
            0x0790,
            0x0907, // add-int v7, v7, v9
            0x070f, // return v7
        ]);
        assert_eq!(value(Kind::Int, insns), Value::Int(6 + 6));
    }

    /// 메서드 핸들이 필요한 명령어는 이름을 찍고 멈춘다.
    #[test]
    fn method_handle_instructions_are_reported_by_name() {
        for (op, name) in [
            (0xfa, "invoke-polymorphic"),
            (0xfc, "invoke-custom"),
            (0xfe, "const-method-handle"),
        ] {
            let error = exec(Kind::Int, vec![op, 0, 0, 0]).err().unwrap();
            assert_eq!(error.kind, ErrorKind::UnsupportedInstruction(name));
        }
    }

    /// 잘못된 코드는 패닉이 아니라 오류가 된다.
    #[test]
    fn broken_code_is_an_error() {
        for insns in [
            vec![],                             // 끝없이 비어 있다
            vec![0x0028],                       // goto +0은 되지만…
            vec![0xff28],                       // goto -1: 코드 밖
            vec![0x002b, 0x7fff, 0x7fff],       // packed-switch: 표가 코드 밖
            vec![0x0026, 1, 0],                 // fill-array-data: null 배열
            vec![0x000a],                       // move-result: 받을 값이 없다
            vec![0x000d],                       // move-exception: 받을 예외가 없다
            vec![0x000e],                       // return-void: int를 돌려줘야 한다
            vec![0x0001 | (0xf << 12), 0x0111], // return-object: 타입이 다르다
            vec![0x0013, 400],                  // const/16 v0 뒤에 코드가 끝난다
        ] {
            if insns == [0x0028] {
                continue; // 끝나지 않는 반복이라 돌리지 않는다
            }
            assert!(exec(Kind::Int, insns.clone()).is_err(), "{insns:04x?}");
        }
    }
}
