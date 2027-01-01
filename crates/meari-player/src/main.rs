//! `meari` 명령줄 진입점.

use std::process::ExitCode;

use meari_apk::axml::Value as XmlValue;
use meari_apk::Apk;
use meari_dex::access::{self, Kind};
use meari_dex::{insn, Dex, EncodedMethod};
use meari_player::WINDOW_SIZE;
use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const USAGE: &str = "\
메아리 플레이어 — 윈도우에서 안드로이드 앱 실행

사용법:
  meari manifest <apk>   패키지와 시작 Activity 출력
  meari resources <apk>  리소스(글자·색·파일 등) 목록 출력
  meari xml <apk> <파일> APK 안의 바이너리 XML(화면 등)을 글로 출력
  meari dex <apk>        클래스·메서드 목록 출력
  meari dex <apk> --code 명령어까지 출력
  meari run <apk>        앱을 창에 띄워 실행 (윈도우)
  meari run <apk> --click X,Y [--click X,Y]...
                         그 자리들을 차례로 클릭하고, 화면 내용을 글로 출력한 뒤 끝냄
  meari run <apk> --headless [--click X,Y]...
                         창 없이 실행하고 화면 내용을 글로 출력
  meari manager          메아리 관리 창을 띄움 (윈도우. meariw를 그냥 실행한 것과 같음)
  meari register         .apk 파일을 더블클릭하면 메아리로 열리게 등록 (윈도우)
  meari unregister       등록 해제 (윈도우)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["manifest", apk] => cmd_manifest(apk),
        ["resources", apk] => cmd_resources(apk),
        ["xml", apk, file] => cmd_xml(apk, file),
        ["dex", apk] => cmd_dex(apk, false),
        ["dex", apk, "--code"] | ["dex", "--code", apk] => cmd_dex(apk, true),
        ["run", apk, rest @ ..] => match parse_run_options(rest) {
            Some(options) => cmd_run(apk, options),
            None => {
                eprint!("{USAGE}");
                return ExitCode::from(2);
            }
        },
        ["manager"] => cmd_manager(),
        ["register"] => cmd_register(true),
        ["unregister"] => cmd_register(false),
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

/// 리소스 표의 내용을 한 줄에 하나씩 보여 준다.
fn cmd_resources(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    use meari_apk::ResValue;
    let resources = Apk::open(path)?.resources()?;
    let ids = resources.ids();
    if ids.is_empty() {
        println!("(리소스가 없는 앱입니다)");
    }
    for id in ids {
        let (kind, name) = resources.name(id).unwrap_or(("?", "?"));
        let value = match resources.get(id) {
            Some(ResValue::String(text)) => format!("{text:?}"),
            Some(ResValue::Color(color)) => format!("#{color:08x}"),
            Some(ResValue::Reference(to)) => format!("→ {}", resources.describe(*to)),
            Some(ResValue::Bag { items, .. }) => format!("(묶음 {}개)", items.len()),
            Some(ResValue::Dimension { value, unit }) => format!("{value}{unit:?}").to_lowercase(),
            Some(ResValue::Int(n)) => n.to_string(),
            Some(ResValue::Bool(b)) => b.to_string(),
            Some(ResValue::Float(f)) => f.to_string(),
            Some(ResValue::Null) => "null".to_string(),
            Some(ResValue::Other { data_type, data }) => {
                format!("(종류 {data_type:#04x}, 값 {data:#010x})")
            }
            None => "(없음)".to_string(),
        };
        let variants = resources.variants(id).len();
        let more = if variants > 1 {
            format!("  [조건별 값 {variants}개]")
        } else {
            String::new()
        };
        println!("{id:#010x}  {kind}/{name} = {value}{more}");
    }
    Ok(())
}

/// APK 안의 바이너리 XML 파일을 들여쓰기한 글로 보여 준다.
fn cmd_xml(path: &str, file: &str) -> Result<(), Box<dyn std::error::Error>> {
    fn show(element: &meari_apk::axml::Element, resources: &meari_apk::Resources, depth: usize) {
        let pad = "  ".repeat(depth);
        println!("{pad}<{}>", element.name);
        for attribute in &element.attributes {
            let value = match &attribute.value {
                XmlValue::String(text) => format!("{text:?}"),
                XmlValue::Int(number) => number.to_string(),
                XmlValue::Bool(flag) => flag.to_string(),
                XmlValue::Reference(id) => resources.describe(*id),
                XmlValue::Other { data_type, data } => {
                    match meari_apk::resources::decode_value(*data_type, *data, &[]) {
                        meari_apk::ResValue::Dimension { value, unit } => {
                            format!("{value}{unit:?}").to_lowercase()
                        }
                        meari_apk::ResValue::Color(color) => format!("#{color:08x}"),
                        meari_apk::ResValue::Float(number) => number.to_string(),
                        _ => format!("(종류 {data_type:#04x}, 값 {data:#010x})"),
                    }
                }
            };
            let name = if attribute.name.is_empty() {
                format!("{:#010x}", attribute.resource_id.unwrap_or(0))
            } else {
                attribute.name.clone()
            };
            println!("{pad}    {name} = {value}");
        }
        for child in &element.children {
            show(child, resources, depth + 1);
        }
    }
    let mut apk = Apk::open(path)?;
    let resources = apk.resources()?;
    let document = meari_apk::axml::parse(&apk.read_file(file)?)?;
    show(&document.root, &resources, 0);
    Ok(())
}

fn cmd_manifest(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = Apk::open(path)?;
    let manifest = apk.manifest()?;
    let resources = apk.resources()?;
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
        match (manifest.label(&resources), &manifest.application_label) {
            (Some(label), _) => label,
            (None, Some(XmlValue::Reference(id))) =>
                format!("(리소스 {}를 찾지 못함)", resources.describe(*id)),
            (None, Some(other)) => format!("(알 수 없는 값 {other:?})"),
            (None, None) => "(없음)".to_string(),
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

/// `meari run`의 선택 사항.
struct RunOptions {
    /// 창을 띄우지 않고 화면 내용을 글로만 출력한다.
    headless: bool,
    /// 차례로 클릭할 좌표들. 있으면 클릭을 마친 뒤 바로 끝낸다.
    clicks: Vec<(i32, i32)>,
}

/// `--headless`와 `--click X,Y` 인자들을 읽는다.
fn parse_run_options(args: &[&str]) -> Option<RunOptions> {
    let mut options = RunOptions {
        headless: false,
        clicks: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(&arg) = args.next() {
        match arg {
            "--headless" => options.headless = true,
            "--click" => {
                let (x, y) = args.next()?.split_once(',')?;
                options
                    .clicks
                    .push((x.trim().parse().ok()?, y.trim().parse().ok()?));
            }
            _ => return None,
        }
    }
    Some(options)
}

/// 앱의 화면. 실제 창이거나, 창 없이 그리기 명령만 받는 것.
enum Screen {
    Headless(Box<App>),
    #[cfg(windows)]
    Window(meari_player::win32::Window),
}

impl Screen {
    /// 화면을 그리고, 앱이 내린 그리기 명령을 돌려준다.
    fn draw(&mut self) -> Result<Vec<DrawCommand>, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app) => {
                let mut canvas = HeadlessCanvas::new();
                app.render(&mut canvas, WINDOW_SIZE.0, WINDOW_SIZE.1)?;
                Ok(canvas.commands)
            }
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.commands()),
        }
    }

    fn click(&mut self, x: i32, y: i32) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app) => Ok(app.click(x, y)?),
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.click(x, y)?),
        }
    }
}

/// 앱을 실행한다.
///
/// - 보통: 창을 띄우고 사용자가 닫을 때까지 돈다 (윈도우에서만).
/// - `--click`이 있으면: 그 좌표들을 차례로 클릭하며 화면 내용을 글로 출력하고 끝낸다.
/// - `--headless`이거나 윈도우가 아니면: 창 없이 화면 내용을 글로 출력한다.
fn cmd_run(path: &str, options: RunOptions) -> Result<(), Box<dyn std::error::Error>> {
    let app = App::open(path)?;
    println!("앱: {} ({})", app.title(), app.package());

    #[cfg(windows)]
    let mut screen = if options.headless {
        Screen::Headless(Box::new(app))
    } else {
        Screen::Window(meari_player::win32::Window::open(app, WINDOW_SIZE)?)
    };
    #[cfg(not(windows))]
    let mut screen = {
        if !options.headless {
            println!("창은 윈도우에서만 뜹니다. 그려질 내용을 글로 보여 줍니다.");
        }
        Screen::Headless(Box::new(app))
    };

    #[cfg(windows)]
    if let (Screen::Window(_), true) = (&screen, options.clicks.is_empty()) {
        let Screen::Window(window) = screen else {
            unreachable!("바로 위에서 창임을 확인했다");
        };
        return Ok(window.run()?);
    }

    print_screen(&mut screen)?;
    for &(x, y) in &options.clicks {
        println!();
        if screen.click(x, y)? {
            println!("({x}, {y}) 클릭 → 앱이 처리했습니다.");
        } else {
            println!("({x}, {y}) 클릭 → 그 자리에 누를 수 있는 것이 없습니다.");
        }
        print_screen(&mut screen)?;
    }
    Ok(())
}

fn print_screen(screen: &mut Screen) -> Result<(), Box<dyn std::error::Error>> {
    // 받아 주기만 하고 하는 일이 없는 기능이 있었으면 알린다.
    let notices = match screen {
        Screen::Headless(app) => app.take_notices(),
        #[cfg(windows)]
        Screen::Window(window) => window.take_notices(),
    };
    for notice in notices {
        eprintln!("알림: 받기만 하고 아직 하는 일이 없는 기능: {notice}");
    }
    println!("화면:");
    // 첫 명령은 창 전체를 지우는 것이라 생략한다.
    for command in screen.draw()?.iter().skip(1) {
        match command {
            DrawCommand::FillRect { rect, color } => println!(
                "  사각형 ({}, {}) {}x{} 색 #{:06X}",
                rect.x, rect.y, rect.width, rect.height, color.0
            ),
            DrawCommand::BlendRect { rect, color, alpha } => println!(
                "  비치는 사각형 ({}, {}) {}x{} 색 #{:06X} 진하기 {}/255",
                rect.x, rect.y, rect.width, rect.height, color.0, alpha
            ),
            DrawCommand::Image { x, y, image } => {
                // 그림은 글로 옮길 수 없으니 크기와, 쓰인 색의 가짓수만 알린다.
                let mut colors: Vec<u32> = image.pixels().to_vec();
                colors.sort_unstable();
                colors.dedup();
                println!(
                    "  그림 ({x}, {y}) {}x{} 색 {}가지",
                    image.width(),
                    image.height(),
                    colors.len()
                );
            }
            DrawCommand::Text { text, x, y, .. } => println!("  글자 ({x}, {y}) {text:?}"),
        }
    }
    Ok(())
}

/// 관리 창을 띄운다.
#[cfg(windows)]
fn cmd_manager() -> Result<(), Box<dyn std::error::Error>> {
    Ok(meari_player::manager::window::open_manager()?)
}

#[cfg(not(windows))]
fn cmd_manager() -> Result<(), Box<dyn std::error::Error>> {
    Err("관리 창은 윈도우에서만 뜹니다".into())
}

/// `.apk` 파일 연결을 등록하거나 해제한다.
#[cfg(windows)]
fn cmd_register(register: bool) -> Result<(), Box<dyn std::error::Error>> {
    use meari_player::assoc;

    if !register {
        assoc::unregister(assoc::USER_CLASSES)?;
        assoc::notify_shell();
        println!("등록을 해제했습니다. 이제 .apk 파일이 메아리로 열리지 않습니다.");
        return Ok(());
    }

    // 더블클릭으로 열 때는 콘솔 창이 없는 meariw.exe를 쓴다. meari.exe와 같은 폴더에 있다.
    let opener = std::env::current_exe()?.with_file_name("meariw.exe");
    if !opener.is_file() {
        return Err(format!(
            "{}가 없습니다. meari.exe와 같은 폴더에 meariw.exe가 있어야 합니다",
            opener.display()
        )
        .into());
    }
    let is_default = assoc::register(assoc::USER_CLASSES, &opener)?;
    assoc::notify_shell();
    println!("등록했습니다: .apk → {}", opener.display());
    if is_default {
        println!("이제 .apk 파일을 더블클릭하면 메아리로 열립니다.");
        println!("윈도우가 어떤 프로그램으로 열지 물으면 \"메아리 플레이어\"를 고르세요.");
    } else {
        println!("다른 프로그램이 이미 .apk의 기본 프로그램으로 정해져 있어 그대로 두었습니다.");
        println!("파일을 오른쪽 클릭 → 연결 프로그램 → \"메아리 플레이어\"로 열 수 있습니다.");
    }
    println!("meariw.exe를 다른 폴더로 옮기면 `meari register`를 다시 실행하세요.");
    Ok(())
}

#[cfg(not(windows))]
fn cmd_register(_register: bool) -> Result<(), Box<dyn std::error::Error>> {
    Err("파일 연결 등록은 윈도우에서만 됩니다".into())
}
