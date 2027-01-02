//! 바이트코드 실행기.
//!
//! 런타임은 [`Executor`]를 통해서만 바이트코드를 실행한다. 지금 구현은 명령어를
//! 하나씩 읽어 실행하는 [`Interpreter`]뿐이지만, 같은 트레이트를 구현하면 JIT나
//! AOT 실행기로 바꿔 끼울 수 있다.

pub(crate) mod cache;
mod interp;

pub use interp::Interpreter;

/// [`Task::resume`]이 돌아온 까닭.
pub enum Progress {
    /// 메서드가 끝났다. 반환값(void면 `None`).
    Done(Option<Value>),
    /// 잠시 멈췄다. 다시 `resume`을 부르면 멈춘 곳에서 이어 간다.
    Paused,
}

/// 멈췄다가 이어 갈 수 있는 실행 하나. 자바 스레드 하나가 이것 하나를 갖는다.
pub trait Task {
    /// 끝나거나, 런타임이 멈추라고 할 때까지([`Runtime`]의 스레드 관리가 정한다:
    /// 잠들기, 기다리기, 차례 넘기기) 실행한다.
    fn resume(&mut self, runtime: &mut Runtime) -> Result<Progress>;

    /// 멈춰 있는 이 실행이 쥐고 있는 객체를 모두 알려 준다 (지역 변수, 받아 둔 반환값
    /// 등). 쓰레기 수집이 부른다. 빠뜨린 객체는 지워질 수 있다.
    fn trace(&self, visit: &mut dyn FnMut(ObjRef));
}

use crate::{MethodId, ObjRef, Result, Runtime, Value};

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

    /// 바이트코드 메서드 하나를 [`Task`]로 만든다. 만들기만 하고 실행은 하지 않는다.
    fn spawn(
        &self,
        runtime: &mut Runtime,
        method: MethodId,
        args: &[Value],
    ) -> Result<Box<dyn Task>>;
}
