//! 메아리 런타임: 폰에서 안드로이드가 맡는 자리.
//!
//! - [`Runtime`]: 클래스, 객체, 메서드 호출을 관리한다.
//! - [`exec::Executor`]: 바이트코드를 실제로 실행하는 부품. 지금은 해석기
//!   ([`exec::Interpreter`]) 하나뿐이고, 나중에 JIT/AOT로 바꿔 끼울 수 있다.
//! - [`java`]: 자바 기본 클래스의 네이티브 구현.

mod class;
mod error;
pub mod exec;
mod heap;
pub mod java;
mod runtime;
mod value;

pub use class::{Body, Class, ClassId, Kind, Method, MethodId, NativeClass, NativeFn};
pub use error::{Error, ErrorKind, Result};
pub use heap::{Native, Object};
pub use runtime::Runtime;
pub use value::{ObjRef, Value};
