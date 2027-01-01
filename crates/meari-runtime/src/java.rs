//! 자바 기본 클래스의 네이티브 구현.

use crate::{NativeClass, Result, Runtime};

pub const OBJECT: &str = "Ljava/lang/Object;";
pub const STRING: &str = "Ljava/lang/String;";

/// 기본 클래스들을 런타임에 등록한다. [`Runtime::new`]가 부른다.
pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    runtime
        .define_class(NativeClass::new(OBJECT, None).method("<init>", "()V", |_, _| Ok(None)))?;
    // 문자열의 내용은 객체의 네이티브 데이터에 들어 있다. 메서드는 4단계에서 더한다.
    runtime.define_class(NativeClass::new(STRING, Some(OBJECT)))?;
    Ok(())
}
