//! 네이티브 메서드를 쓸 때의 도우미.
//!
//! [`crate::Runtime::invoke`]가 인자의 개수와 종류를 이미 검사했다는 데 기댄다.

use crate::{ObjRef, Value};

/// 인스턴스 메서드의 `this`. invoke가 null이 아님을 보장한다.
pub(crate) fn this(args: &[Value]) -> ObjRef {
    match args[0] {
        Value::Ref(Some(object)) => object,
        _ => unreachable!("invoke가 this를 검사한다"),
    }
}

/// `index`번째 인자를 참조로 읽는다. null이면 `None`.
pub(crate) fn reference(args: &[Value], index: usize) -> Option<ObjRef> {
    match args[index] {
        Value::Ref(object) => object,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}

pub(crate) fn int(args: &[Value], index: usize) -> i32 {
    match args[index] {
        Value::Int(value) => value,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}

pub(crate) fn long(args: &[Value], index: usize) -> i64 {
    match args[index] {
        Value::Long(value) => value,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}

pub(crate) fn float(args: &[Value], index: usize) -> f32 {
    match args[index] {
        Value::Float(value) => value,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}

pub(crate) fn double(args: &[Value], index: usize) -> f64 {
    match args[index] {
        Value::Double(value) => value,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}
