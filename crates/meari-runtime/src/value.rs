use std::num::NonZeroU32;

/// 힙에 있는 객체를 가리키는 핸들. 포인터가 아니라 번호다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjRef(pub(crate) NonZeroU32);

/// 자바 값 하나. 메서드 인자, 반환값, 객체의 필드에 쓴다.
/// boolean, byte, char, short는 자바 가상 머신과 마찬가지로 `Int`로 다룬다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    /// 객체 참조. `None`은 null.
    Ref(Option<ObjRef>),
}

impl Value {
    pub const NULL: Value = Value::Ref(None);

    pub fn as_int(self) -> Option<i32> {
        match self {
            Value::Int(i) => Some(i),
            _ => None,
        }
    }

    /// 참조 값이면 꺼낸다. 바깥 `Option`은 "참조인가", 안쪽은 "null이 아닌가".
    pub fn as_ref(self) -> Option<Option<ObjRef>> {
        match self {
            Value::Ref(r) => Some(r),
            _ => None,
        }
    }
}

impl From<ObjRef> for Value {
    fn from(object: ObjRef) -> Self {
        Value::Ref(Some(object))
    }
}
