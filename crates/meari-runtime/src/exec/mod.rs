//! 바이트코드 실행기.
//!
//! 런타임은 [`Executor`]를 통해서만 바이트코드를 실행한다. 지금 구현은 명령어를
//! 하나씩 읽어 실행하는 [`Interpreter`]뿐이지만, 같은 트레이트를 구현하면 JIT나
//! AOT 실행기로 바꿔 끼울 수 있다.

mod interp;

pub use interp::Interpreter;

use crate::{MethodId, Result, Runtime, Value};

pub trait Executor {
    /// 바이트코드 메서드 하나를 끝까지 실행하고 반환값을 돌려준다 (void면 `None`).
    ///
    /// `method`는 본문이 바이트코드인 메서드이고, `args`는 개수와 종류가 검사된
    /// 상태로 온다 (인스턴스 메서드면 `args[0]`이 `this`). 실행 중 다른 메서드를
    /// 부를 때는 [`Runtime::invoke`]를 쓴다.
    fn execute(
        &self,
        runtime: &mut Runtime,
        method: MethodId,
        args: &[Value],
    ) -> Result<Option<Value>>;
}
