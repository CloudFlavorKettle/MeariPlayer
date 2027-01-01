//! `meari` 명령줄 진입점.

use std::process::ExitCode;

use meari_apk::axml::Value;
use meari_apk::Apk;

const USAGE: &str = "\
메아리 플레이어 — 윈도우에서 안드로이드 앱 실행

사용법:
  meari manifest <apk>   패키지와 시작 Activity 출력
  meari dex <apk>        클래스·메서드 목록 출력 (아직 구현되지 않음)
  meari run <apk>        앱 실행 (아직 구현되지 않음)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["manifest", apk] => cmd_manifest(apk),
        [command @ ("dex" | "run"), _apk] => {
            Err(format!("`meari {command}`는 아직 구현되지 않았습니다").into())
        }
        [] | ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("오류: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_manifest(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Apk::open(path)?.manifest()?;
    let or_unknown = |v: Option<String>| v.unwrap_or_else(|| "(없음)".to_string());

    println!("패키지:        {}", manifest.package);
    println!(
        "버전:          {} (코드 {})",
        or_unknown(manifest.version_name.clone()),
        or_unknown(manifest.version_code.map(|v| v.to_string()))
    );
    println!(
        "SDK:           최소 {}, 대상 {}",
        or_unknown(manifest.min_sdk_version.map(|v| v.to_string())),
        or_unknown(manifest.target_sdk_version.map(|v| v.to_string()))
    );
    println!(
        "앱 이름:       {}",
        match &manifest.application_label {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Reference(id)) =>
                format!("(리소스 참조 {id:#010x} — 리소스 해석은 아직 구현되지 않음)"),
            Some(other) => format!("(알 수 없는 값 {other:?})"),
            None => "(없음)".to_string(),
        }
    );
    println!("Activity:");
    for activity in &manifest.activities {
        let mark = if activity.is_launcher {
            "  [런처]"
        } else {
            ""
        };
        println!("  {}{mark}", activity.class_name);
    }
    match manifest.launcher_activity() {
        Some(activity) => println!("시작 Activity: {}", activity.class_name),
        None => return Err("시작 Activity(MAIN + LAUNCHER)를 찾지 못했습니다".into()),
    }
    Ok(())
}
