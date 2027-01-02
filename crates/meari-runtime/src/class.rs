use std::collections::HashMap;
use std::rc::Rc;

use meari_dex::{access, Code, Dex};

use crate::{ErrorKind, Result, Runtime, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassId(pub(crate) u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MethodId(pub(crate) u32);

/// 값의 종류. 디스크립터의 첫 글자로 정해진다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// boolean, byte, short, char, int.
    Int,
    Long,
    Float,
    Double,
    /// 객체나 배열.
    Ref,
}

impl Kind {
    /// 타입 디스크립터의 종류. `V`(void)나 잘못된 디스크립터면 `None`.
    pub fn of(descriptor: &str) -> Option<Kind> {
        match descriptor.as_bytes().first()? {
            b'Z' | b'B' | b'S' | b'C' | b'I' => Some(Kind::Int),
            b'J' => Some(Kind::Long),
            b'F' => Some(Kind::Float),
            b'D' => Some(Kind::Double),
            b'L' | b'[' => Some(Kind::Ref),
            _ => None,
        }
    }

    /// 이 종류의 필드가 처음에 갖는 값 (0 또는 null).
    pub fn default_value(self) -> Value {
        match self {
            Kind::Int => Value::Int(0),
            Kind::Long => Value::Long(0),
            Kind::Float => Value::Float(0.0),
            Kind::Double => Value::Double(0.0),
            Kind::Ref => Value::NULL,
        }
    }

    pub fn matches(self, value: Value) -> bool {
        matches!(
            (self, value),
            (Kind::Int, Value::Int(_))
                | (Kind::Long, Value::Long(_))
                | (Kind::Float, Value::Float(_))
                | (Kind::Double, Value::Double(_))
                | (Kind::Ref, Value::Ref(_))
        )
    }
}

/// 메서드 디스크립터 `(매개변수들)반환`을 종류로 풀어낸다.
pub(crate) fn parse_method_descriptor(descriptor: &str) -> Result<(Vec<Kind>, Option<Kind>)> {
    let bad =
        || ErrorKind::InvalidCode(format!("메서드 디스크립터가 잘못되었습니다: {descriptor}"));
    let inner = descriptor.strip_prefix('(').ok_or_else(bad)?;
    let (mut rest, ret) = inner.split_once(')').ok_or_else(bad)?;
    let mut params = Vec::new();
    while !rest.is_empty() {
        params.push(Kind::of(rest).ok_or_else(bad)?);
        // 타입 하나만큼 건너뛴다: 배열 표시([)들 + (L…; 또는 한 글자).
        let element = rest.trim_start_matches('[');
        let len = match element.as_bytes().first() {
            Some(b'L') => element.find(';').ok_or_else(bad)? + 1,
            Some(_) => 1,
            None => return Err(bad().into()),
        };
        rest = &element[len..];
    }
    let ret = match ret {
        "V" => None,
        other => Some(Kind::of(other).ok_or_else(bad)?),
    };
    Ok((params, ret))
}

/// 네이티브(런타임이 Rust로 구현한) 메서드.
/// 인스턴스 메서드라면 `args[0]`이 `this`다. void면 `None`을 돌려준다.
pub type NativeFn = Rc<dyn Fn(&mut Runtime, &[Value]) -> Result<Option<Value>>>;

/// 런타임에 올라온 클래스.
pub struct Class {
    pub descriptor: String,
    pub superclass: Option<ClassId>,
    pub interfaces: Vec<ClassId>,
    pub access_flags: u32,
    /// 이 클래스에 선언된 메서드. 키는 `name(sig)ret`.
    pub(crate) methods: HashMap<String, MethodId>,
    /// 이 클래스에 선언된 인스턴스 필드. 키는 `name:type`, 값은 객체 안의 자리.
    pub(crate) fields: HashMap<String, usize>,
    /// 이 클래스에 선언된 인스턴스 필드 가운데 `transient`인 것들의 키 (저장할 때 빼는 것).
    pub(crate) transient_fields: Vec<String>,
    /// 이 클래스에 선언된 필드(static 포함)의 접근 표시 (`public`, `volatile` 등). 키는 `name:type`.
    /// 런타임이 Rust로 구현한 클래스에는 없다.
    pub(crate) field_flags: HashMap<String, u32>,
    /// 새 객체의 필드 초기값. 상위 클래스의 필드까지 포함한다.
    pub(crate) field_defaults: Vec<Value>,
    /// 이 클래스에 선언된 static 필드. 키는 `name:type`, 값은 `statics` 안의 자리.
    pub(crate) static_fields: HashMap<String, usize>,
    pub(crate) statics: Vec<Value>,
    /// 정적 초기화 블록(`<clinit>`).
    pub(crate) clinit: Option<MethodId>,
    pub(crate) init: InitState,
    /// 이 클래스가 온 DEX와 그 안의 번호 (주석을 읽을 때 쓴다). 런타임이 만든 클래스는 없다.
    pub(crate) source: Option<(Rc<LoadedDex>, usize)>,
    /// 배열 클래스라면 원소의 타입.
    pub element: Option<Element>,
    /// 이 클래스를 나타내는 `java.lang.Class` 객체 (처음 쓰일 때 만든다).
    pub(crate) mirror: Option<crate::ObjRef>,
}

/// 클래스의 정적 초기화가 어디까지 되었는가.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitState {
    NotStarted,
    InProgress,
    Done,
    /// 초기화하다 예외가 났다. 이 클래스는 더 쓸 수 없다.
    Failed,
}

/// 배열 원소의 타입.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Boolean,
    Byte,
    Char,
    Short,
    Int,
    Long,
    Float,
    Double,
    Ref(ClassId),
}

pub struct Method {
    pub class: ClassId,
    pub name: String,
    /// 예: `(Landroid/os/Bundle;)V`
    pub descriptor: String,
    pub access_flags: u32,
    /// 매개변수 종류. `this`는 포함하지 않는다.
    pub params: Vec<Kind>,
    /// 반환 종류. void면 `None`.
    pub ret: Option<Kind>,
    pub body: Body,
}

impl Method {
    pub fn is_static(&self) -> bool {
        self.access_flags & access::STATIC != 0
    }
}

pub enum Body {
    Bytecode {
        dex: Rc<LoadedDex>,
        code: Rc<Code>,
    },
    Native(NativeFn),
    /// 본문이 없다 (abstract이거나, .so에 구현된 native 메서드).
    None,
}

/// 런타임에 올린 DEX와, 그 안의 이름표들을 미리 풀어 둔 것.
pub struct LoadedDex {
    pub dex: Dex,
    /// 이 프로그램 안에서 하나뿐인 번호. 해석기가 찾은 것을 기억해 둘 때 DEX를 가린다.
    pub(crate) uid: usize,
    pub(crate) method_refs: Vec<MethodRef>,
    pub(crate) field_refs: Vec<FieldRef>,
}

/// 바이트코드가 메서드를 가리킬 때 쓰는 이름표.
pub(crate) struct MethodRef {
    pub(crate) class: String,
    /// `name(sig)ret`
    pub(crate) key: String,
    pub(crate) params: Vec<Kind>,
}

impl MethodRef {
    /// `Lcls;->name(sig)ret`
    pub(crate) fn display(&self) -> String {
        format!("{}->{}", self.class, self.key)
    }
}

impl FieldRef {
    /// `Lcls;->name:type`
    pub(crate) fn display(&self) -> String {
        format!("{}->{}", self.class, self.key)
    }
}

pub(crate) struct FieldRef {
    pub(crate) class: String,
    /// `name:type`
    pub(crate) key: String,
}

impl LoadedDex {
    pub(crate) fn new(dex: Dex) -> Result<LoadedDex> {
        // Dex가 만들어질 때 번호 검사가 끝났으므로 아래 조회들은 실패하지 않는다.
        let text = |index| dex.string(index).unwrap_or_default();
        let type_of = |index| dex.type_descriptor(index).unwrap_or_default();

        let method_refs = dex
            .methods()
            .iter()
            .map(|m| {
                let descriptor = dex.proto_descriptor(m.proto).unwrap_or_default();
                let (params, _) = parse_method_descriptor(&descriptor)?;
                Ok(MethodRef {
                    class: type_of(m.class).to_string(),
                    key: format!("{}{descriptor}", text(m.name)),
                    params,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let field_refs = dex
            .fields()
            .iter()
            .map(|f| FieldRef {
                class: type_of(f.class).to_string(),
                key: format!("{}:{}", text(f.name), type_of(f.type_)),
            })
            .collect();
        static NEXT_UID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        Ok(LoadedDex {
            dex,
            uid: NEXT_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            method_refs,
            field_refs,
        })
    }
}

/// 런타임이 직접 구현하는 클래스의 정의. [`Runtime::define_class`]에 넘긴다.
pub struct NativeClass {
    pub(crate) descriptor: String,
    pub(crate) superclass: Option<String>,
    pub(crate) interfaces: Vec<String>,
    pub(crate) access_flags: u32,
    pub(crate) methods: Vec<NativeMethod>,
}

pub(crate) struct NativeMethod {
    pub(crate) name: String,
    pub(crate) descriptor: String,
    pub(crate) access_flags: u32,
    pub(crate) body: Option<NativeFn>,
}

impl NativeClass {
    /// 클래스 정의를 시작한다. `superclass`는 `java.lang.Object`에서만 `None`이다.
    pub fn new(descriptor: &str, superclass: Option<&str>) -> Self {
        NativeClass {
            descriptor: descriptor.to_string(),
            superclass: superclass.map(str::to_string),
            interfaces: Vec::new(),
            access_flags: access::PUBLIC,
            methods: Vec::new(),
        }
    }

    /// 인터페이스를 정의한다.
    pub fn interface(descriptor: &str) -> Self {
        let mut class = Self::new(descriptor, Some("Ljava/lang/Object;"));
        class.access_flags |= access::INTERFACE | access::ABSTRACT;
        class
    }

    /// 메서드 묶음을 더하는 함수를 적용한다 (정의를 여러 파일에 나눠 쓸 때).
    pub fn with(self, add: fn(NativeClass) -> NativeClass) -> Self {
        add(self)
    }

    pub fn implements(mut self, interface: &str) -> Self {
        self.interfaces.push(interface.to_string());
        self
    }

    /// 인스턴스 메서드를 더한다. `args[0]`이 `this`다.
    pub fn method(
        self,
        name: &str,
        descriptor: &str,
        body: impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> + 'static,
    ) -> Self {
        self.add(name, descriptor, access::PUBLIC, Some(Rc::new(body)))
    }

    pub fn static_method(
        self,
        name: &str,
        descriptor: &str,
        body: impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> + 'static,
    ) -> Self {
        let flags = access::PUBLIC | access::STATIC;
        self.add(name, descriptor, flags, Some(Rc::new(body)))
    }

    /// 본문 없는 메서드를 더한다 (인터페이스의 메서드 선언).
    pub fn abstract_method(self, name: &str, descriptor: &str) -> Self {
        self.add(name, descriptor, access::PUBLIC | access::ABSTRACT, None)
    }

    fn add(
        mut self,
        name: &str,
        descriptor: &str,
        access_flags: u32,
        body: Option<NativeFn>,
    ) -> Self {
        self.methods.push(NativeMethod {
            name: name.to_string(),
            descriptor: descriptor.to_string(),
            access_flags,
            body,
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_descriptors_are_parsed() {
        use Kind::*;
        assert_eq!(parse_method_descriptor("()V").unwrap(), (vec![], None));
        assert_eq!(
            parse_method_descriptor("(ILjava/lang/String;[[J[Ljava/lang/Object;FDZ)I").unwrap(),
            (vec![Int, Ref, Ref, Ref, Float, Double, Int], Some(Int))
        );
        assert_eq!(
            parse_method_descriptor("(J)[I").unwrap(),
            (vec![Long], Some(Ref))
        );
    }

    #[test]
    fn bad_method_descriptors_are_rejected() {
        for bad in [
            "",
            "V",
            "(",
            "(I",
            "(Ljava/lang/String)V",
            "(Q)V",
            "([)V",
            "()",
        ] {
            assert!(parse_method_descriptor(bad).is_err(), "{bad}");
        }
    }
}
