//! 메아리 플레이어: 사용자가 쓰는 부분.
//!
//! 실행 파일은 둘이다.
//! - `meari`: 명령줄 도구.
//! - `meariw`: `.apk`를 더블클릭했을 때 열리는 프로그램. 콘솔 창 없이 앱 창만 띄운다.
//!   파일 없이 실행하면 관리 창([`manager`])이 뜬다.

#[cfg(windows)]
pub mod assoc;
#[cfg(windows)]
pub mod clipboard;
pub mod input;
pub mod journal;
pub mod manager;
pub mod shortcut;
#[cfg(windows)]
pub mod speaker;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod win32;

/// 창 안쪽(그리는 영역)의 처음 크기. 창 없이 실행할 때의 화면 크기이기도 하다.
pub const WINDOW_SIZE: (i32, i32) = (480, 360);
