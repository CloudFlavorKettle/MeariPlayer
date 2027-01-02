//! 메아리 런타임: 폰에서 안드로이드가 맡는 자리.
//!
//! - [`Runtime`]: 클래스, 객체, 메서드 호출을 관리한다.
//! - [`exec::Executor`]: 바이트코드를 실제로 실행하는 부품. 지금은 해석기
//!   ([`exec::Interpreter`]) 하나뿐이고, 나중에 JIT/AOT로 바꿔 끼울 수 있다.
//! - [`java`]: 자바 기본 클래스의 네이티브 구현.
//! - [`android`]: 안드로이드 API(Activity, View …)의 네이티브 구현.
//! - [`pixmap`]: 앱이 직접 그리는 그림. 점 단위로 그린다.
//! - [`canvas`]: 화면 그리기 인터페이스. 창이 있는 쪽(플레이어)이 구현한다.
//! - [`App`]: APK 하나를 열어 실행하는 가장 바깥의 창구.

pub mod android;
mod annot;
mod app;
pub mod audio;
mod bigint;
pub mod canvas;
mod class;
mod error;
pub mod exec;
mod files;
mod format;
mod gc;
mod heap;
pub mod icon;
mod intrinsics;
pub mod java;
mod lowlevel;
mod native;
pub mod pixmap;
mod reflect;
mod regex;
mod runtime;
mod serial;
mod strings;
mod survey;
mod threads;
mod value;

pub use android::parts::{Clipboard, MemoryClipboard};
pub use android::screens::Touch;
pub use app::{default_data_root, keys, set_first_window_size, window_size_for, App};
pub use class::{Body, Class, ClassId, Element, Kind, Method, MethodId, NativeClass, NativeFn};
pub use error::{Error, ErrorKind, Result};
pub use heap::{ArrayData, Memory, Native, Object};
pub use runtime::{AppFiles, AppNotification, NotificationEvent, Runtime};
pub use survey::Survey;
pub use value::{ObjRef, Value};
