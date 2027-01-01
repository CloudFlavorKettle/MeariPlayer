//! `meari` 명령줄 진입점.

use std::process::ExitCode;

use meari_apk::axml::Value as XmlValue;
use meari_apk::Apk;
use meari_dex::access::{self, Kind};
use meari_dex::{insn, Dex, EncodedMethod};
use meari_runtime::{Runtime, Value};

const USAGE: &str = "\
메아리 플레이어 — 윈도우에서 안드로이드 앱 실행

사용법:
  meari manifest <apk>   패키지와 시작 Activity 출력
  meari dex <apk>        클래스·메서드 목록 출력
  meari dex <apk> --code 명령어까지 출력
  meari run <apk>        앱 실행 (만드는 중: 아직 화면이 없어 도중에 멈춥니다)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["manifest", apk] => cmd_manifest(apk),
        ["dex", apk] => cmd_dex(apk, false),
        ["dex", apk, "--code"] | ["dex", "--code", apk] => cmd_dex(apk, true),
        ["run", apk] => cmd_run(apk),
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

/// APK 안의 DEX 파일 이름들: classes.dex, classes2.dex, classes3.dex …
fn dex_file_names(apk: &Apk<std::fs::File>) -> Vec<String> {
    let number = |name: &str| -> Option<u32> {
        let digits = name.strip_prefix("classes")?.strip_suffix(".dex")?;
        match digits {
            "" => Some(1),
            _ if digits.bytes().all(|b| b.is_ascii_digit()) => digits.parse().ok(),
            _ => None,
        }
    };
    let mut names: Vec<(u32, String)> = apk
        .file_names()
        .filter_map(|name| Some((number(name)?, name.to_string())))
        .collect();
    names.sort();
    names.into_iter().map(|(_, name)| name).collect()
}

fn cmd_dex(path: &str, show_code: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = Apk::open(path)?;
    let names = dex_file_names(&apk);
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

/// 앱을 실행한다. 지금은 시작 Activity를 만들고 onCreate를 부르는 데까지다.
fn cmd_run(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = Apk::open(path)?;
    let manifest = apk.manifest()?;
    let launcher = manifest
        .launcher_activity()
        .ok_or("시작 Activity(MAIN + LAUNCHER)를 찾지 못했습니다")?;
    let descriptor = format!("L{};", launcher.class_name.replace('.', "/"));

    let mut runtime = Runtime::new()?;
    let names = dex_file_names(&apk);
    if names.is_empty() {
        return Err("APK 안에 classes.dex가 없습니다".into());
    }
    for name in names {
        runtime.load_dex(Dex::parse(&apk.read_file(&name)?)?)?;
    }

    println!("시작 Activity: {}", launcher.class_name);
    let class = runtime.find_class(&descriptor)?;
    let activity = runtime.new_object(class)?;
    runtime.call(&descriptor, "<init>()V", &[activity.into()])?;
    runtime.call_virtual(activity, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL])?;
    println!("onCreate까지 실행했습니다. 화면 표시는 아직 구현되지 않았습니다.");
    Ok(())
}
