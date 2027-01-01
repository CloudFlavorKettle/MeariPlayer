//! `meariw <apk>`: APK를 창에 띄운다. `.apk` 파일 연결이 이 프로그램을 부른다.
//!
//! 콘솔 창이 뜨지 않도록 윈도우 GUI 프로그램으로 만든다. 콘솔이 없으므로 오류는
//! 알림 상자로 보여 준다.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use meari_player::win32;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        win32::show_error(
            "열 APK 파일이 필요합니다.\n\n.apk 파일을 더블클릭하거나, 명령줄에서 `meariw 파일.apk`로 실행하세요.",
        );
        return ExitCode::from(2);
    };
    match win32::open_app_window(path.as_ref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let name = std::path::Path::new(&path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            win32::show_error(&format!("{name}을(를) 실행하지 못했습니다.\n\n{error}"));
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("meariw는 윈도우 전용입니다. 여기서는 `meari run <apk> --headless`를 쓰세요.");
    ExitCode::FAILURE
}
