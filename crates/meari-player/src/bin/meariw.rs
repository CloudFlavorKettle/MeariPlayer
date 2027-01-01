//! `meariw <apk>`: APK를 창에 띄운다. `.apk` 파일 연결이 이 프로그램을 부른다.
//! 파일 없이 `meariw`만 실행하면 메아리 관리 창이 뜬다.
//!
//! 콘솔 창이 뜨지 않도록 윈도우 GUI 프로그램으로 만든다. 콘솔이 없으므로 오류는
//! 알림 상자로 보여 준다.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use meari_player::{manager, win32, WINDOW_SIZE};

    // meariw                              관리 창
    // meariw [--managed] [--size WxH] 파일.apk   앱 창
    let mut managed = false;
    let mut size = WINDOW_SIZE;
    let mut path = None;
    let mut args = std::env::args_os().skip(1);
    let mut usage_error = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            // 관리 창이 띄운 것: 오류를 알림 상자로 띄우지 않는다 (관리 창이 보여 준다).
            Some("--managed") => managed = true,
            Some("--size") => {
                let parsed = args.next().and_then(|value| {
                    let (w, h) = value.to_str()?.split_once('x')?;
                    let (w, h) = (w.parse::<i32>().ok()?, h.parse::<i32>().ok()?);
                    ((100..=4000).contains(&w) && (100..=4000).contains(&h)).then_some((w, h))
                });
                match parsed {
                    Some(parsed) => size = parsed,
                    None => usage_error = true,
                }
            }
            _ if path.is_none() => path = Some(arg),
            _ => usage_error = true,
        }
    }
    if usage_error {
        win32::show_error(
            "사용법: meariw [--size 너비x높이] 파일.apk\n\n파일 없이 실행하면 메아리 관리 창이 뜹니다.",
        );
        return ExitCode::from(2);
    }
    let Some(path) = path else {
        return match manager::window::open_manager() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                win32::show_error(&error);
                ExitCode::FAILURE
            }
        };
    };
    match win32::open_app_window(path.as_ref(), size) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if !managed {
                let name = std::path::Path::new(&path)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                win32::show_error(&format!("{name}을(를) 실행하지 못했습니다.\n\n{error}"));
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("meariw는 윈도우 전용입니다. 여기서는 `meari run <apk> --headless`를 쓰세요.");
    ExitCode::FAILURE
}
