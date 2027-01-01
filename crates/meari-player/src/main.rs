//! `meari` 명령줄 진입점.

use std::process::ExitCode;

use meari_apk::axml::Value as XmlValue;
use meari_apk::Apk;
use meari_dex::access::{self, Kind};
use meari_dex::{insn, Dex, EncodedMethod};
use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const USAGE: &str = "\
메아리 플레이어 — 윈도우에서 안드로이드 앱 실행

사용법:
  meari manifest <apk>   패키지와 시작 Activity 출력
  meari dex <apk>        클래스·메서드 목록 출력
  meari dex <apk> --code 명령어까지 출력
  meari run <apk> [--click X,Y]...
                         앱 실행 (만드는 중: 아직 창이 없어 화면 내용을 글로 출력)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["manifest", apk] => cmd_manifest(apk),
        ["dex", apk] => cmd_dex(apk, false),
        ["dex", apk, "--code"] | ["dex", "--code", apk] => cmd_dex(apk, true),
        ["run", apk, rest @ ..] => match parse_clicks(rest) {
            Some(clicks) => cmd_run(apk, &clicks),
            None => {
                eprint!("{USAGE}");
                return ExitCode::from(2);
            }
        },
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
            Some(XmlValue::String(s)) => s.clone(),
            Some(XmlValue::Reference(id)) =>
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

fn cmd_dex(path: &str, show_code: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = Apk::open(path)?;
    let names = apk.dex_file_names();
    if names.is_empty() {
        return Err("APK 안에 classes.dex가 없습니다".into());
    }
    for name in names {
        let dex = Dex::parse(&apk.read_file(&name)?)?;
        println!(
            "{name} — DEX {}, 문자열 {}, 타입 {}, 필드 {}, 메서드 {}, 클래스 {}",
            dex.version,
            dex.strings().len(),
            dex.type_count(),
            dex.fields().len(),
            dex.methods().len(),
            dex.classes().len()
        );
        for class in dex.classes() {
            print_class(&dex, class, show_code);
        }
    }
    Ok(())
}

fn print_class(dex: &Dex, class: &meari_dex::ClassDef, show_code: bool) {
    // Dex가 만들어질 때 번호 검사가 끝났으므로 이 조회들은 실패하지 않는다.
    let type_name = |index| dex.type_name(index).unwrap_or_default();
    let flags = |flags, kind| match access::describe(flags, kind) {
        text if text.is_empty() => String::new(),
        text => format!("{text} "),
    };

    println!();
    print!(
        "{}class {}",
        flags(class.access_flags, Kind::Class),
        type_name(class.class)
    );
    if let Some(superclass) = class.superclass {
        print!(" extends {}", type_name(superclass));
    }
    if !class.interfaces.is_empty() {
        let interfaces: Vec<String> = class.interfaces.iter().map(|&t| type_name(t)).collect();
        print!(" implements {}", interfaces.join(", "));
    }
    println!();

    for field in class.static_fields.iter().chain(&class.instance_fields) {
        println!(
            "  필드    {}{}",
            flags(field.access_flags, Kind::Field),
            dex.field_display(field.field).unwrap_or_default()
        );
    }
    let print_method = |method: &EncodedMethod| {
        let code = match &method.code {
            Some(code) => format!(
                "레지스터 {}, 인자 {}, 명령어 {}단위",
                code.registers_size,
                code.ins_size,
                code.insns.len()
            ),
            None => "코드 없음".to_string(),
        };
        println!(
            "  메서드  {}{}  — {code}",
            flags(method.access_flags, Kind::Method),
            dex.method_display(method.method).unwrap_or_default()
        );
        if let (true, Some(code)) = (show_code, &method.code) {
            match insn::decode_all(&code.insns) {
                Ok(instructions) => {
                    for (pc, instruction) in instructions {
                        println!("    {pc:04x}  {}", dex.disassemble(pc, &instruction));
                    }
                }
                Err(e) => println!("    (명령어를 읽지 못했습니다: {e})"),
            }
        }
    };
    class.direct_methods.iter().for_each(print_method);
    class.virtual_methods.iter().for_each(print_method);
}

/// 창 없이 실행할 때 쓰는 화면 크기.
const HEADLESS_SIZE: (i32, i32) = (400, 300);

/// 앱을 실행한다. 아직 창이 없으므로, 화면에 그려질 내용을 글로 출력한다.
/// `clicks`의 좌표를 차례로 클릭하고 그때마다 화면을 다시 출력한다.
fn cmd_run(path: &str, clicks: &[(i32, i32)]) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::open(path)?;
    println!("앱: {} ({})", app.title(), app.package());
    println!("창 표시는 아직 구현되지 않았습니다. 그려질 내용을 글로 보여 줍니다.");
    print_screen(&mut app)?;
    for &(x, y) in clicks {
        println!();
        if app.click(x, y)? {
            println!("({x}, {y}) 클릭 → 앱이 처리했습니다.");
        } else {
            println!("({x}, {y}) 클릭 → 그 자리에 누를 수 있는 것이 없습니다.");
        }
        print_screen(&mut app)?;
    }
    Ok(())
}

fn print_screen(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let (width, height) = HEADLESS_SIZE;
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, width, height)?;
    println!("화면 {width}x{height}:");
    // 첫 명령은 창 전체를 지우는 것이라 생략한다.
    for command in canvas.commands.iter().skip(1) {
        match command {
            DrawCommand::FillRect { rect, color } => println!(
                "  사각형 ({}, {}) {}x{} 색 #{:06X}",
                rect.x, rect.y, rect.width, rect.height, color.0
            ),
            DrawCommand::Text { text, x, y, .. } => println!("  글자 ({x}, {y}) {text:?}"),
        }
    }
    Ok(())
}

/// `--click X,Y` 인자들을 좌표 목록으로 읽는다.
fn parse_clicks(args: &[&str]) -> Option<Vec<(i32, i32)>> {
    let mut clicks = Vec::new();
    for pair in args.chunks(2) {
        let ["--click", position] = pair else {
            return None;
        };
        let (x, y) = position.split_once(',')?;
        clicks.push((x.trim().parse().ok()?, y.trim().parse().ok()?));
    }
    Some(clicks)
}
