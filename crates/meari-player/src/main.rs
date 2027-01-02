//! `meari` 명령줄 진입점.

use std::process::ExitCode;

use meari_apk::axml::Value as XmlValue;
use meari_apk::Apk;
use meari_dex::access::{self, Kind};
use meari_dex::{insn, Dex, EncodedMethod};
use meari_player::WINDOW_SIZE;
use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::{App, Touch};

const USAGE: &str = "\
메아리 플레이어 — 윈도우에서 안드로이드 앱 실행

사용법:
  meari manifest <apk>   패키지와 시작 Activity 출력
  meari resources <apk>  리소스(글자·색·파일 등) 목록 출력
  meari resources <apk> <0x번호>  리소스 하나의 조건별 값 출력
  meari xml <apk> <파일> APK 안의 바이너리 XML(화면 등)을 글로 출력
  meari dex <apk>        클래스·메서드 목록 출력
  meari dex <apk> --code 명령어까지 출력
  meari icon <apk> <파일.png>  앱 아이콘을 PNG 파일로 꺼냄
  meari check <apk>      앱을 실행하지 않고, 앱이 쓰는 기능 가운데 메아리에 없는 것을 알려 줌
  meari check <apk> --all  없는 클래스에서 쓰는 메서드까지 모두 출력
  meari run <apk>        앱을 창에 띄워 실행 (윈도우)
  meari run <apk> --click X,Y [--click X,Y]...
                         그 자리들을 차례로 클릭하고, 화면 내용을 글로 출력한 뒤 끝냄
  meari run <apk> --wait 밀리초
                         앱의 시간을 그만큼 흘려보낸 뒤 화면 내용을 출력 (--click과 섞어 쓸 수 있음)
  meari run <apk> --keydown 키 / --keyup 키
                         키를 누르거나 뗌 (left, right, up, down, back, enter, space, menu, a~z, 0~9,
                         backspace, delete, home, end)
  meari run <apk> --notification
                         앱이 띄운 알림 가운데 가장 나중 것을 누름
  meari run <apk> --type 글자
                         키보드로 글자를 침 (입력창에 들어감)
  meari run <apk> --drag X1,Y1,X2,Y2 / --wheel X,Y,칸
                         누른 채 끌고 가서 뗌 / 그 자리에서 마우스 휠을 굴림 (양수면 아래로)
  meari run <apk> --headless [--click X,Y | --wait 밀리초]...
                         창 없이 실행하고 화면 내용을 글로 출력
  meari run <apk> ... --size 너비x높이
                         앱 화면의 크기 (기본 480x360. 폰 모양은 360x640)
  meari run <apk> ... --memory
                         끝낼 때 앱의 객체 수와 쓰레기 수집 횟수를 출력
  meari manager          메아리 관리 창을 띄움 (윈도우. meariw를 그냥 실행한 것과 같음)
  meari pin <apk>        앱을 윈도우의 시작 메뉴에 넣음 (meari unpin <apk>: 뺌)
  meari register         .apk 파일을 더블클릭하면 메아리로 열리게 등록 (윈도우)
  meari unregister       등록 해제 (윈도우)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["manifest", apk] => cmd_manifest(apk),
        ["resources", apk] => cmd_resources(apk),
        ["resources", apk, id] => cmd_resource(apk, id),
        ["xml", apk, file] => cmd_xml(apk, file),
        ["icon", apk, out] => cmd_icon(apk, out),
        ["check", apk] => cmd_check(apk, false),
        ["check", apk, "--all"] | ["check", "--all", apk] => cmd_check(apk, true),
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
        ["pin", apk] => cmd_pin(apk, true),
        ["unpin", apk] => cmd_pin(apk, false),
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

/// 리소스 하나를 자세히 보여 준다: 조건별 값마다 조건과 값, 묶음(스타일 등)이면 물려받는 것과
/// 항목들. 번호는 16진수(`0x7f120001`)로 적는다.
fn cmd_resource(path: &str, id: &str) -> Result<(), Box<dyn std::error::Error>> {
    use meari_apk::ResValue;
    let resources = Apk::open(path)?.resources()?;
    let id = u32::from_str_radix(id.trim_start_matches("0x"), 16)
        .map_err(|_| format!("리소스 번호를 읽을 수 없습니다: {id}"))?;
    println!("{}", resources.describe(id));
    for (config, value) in resources.variants(id) {
        println!("조건: {config:?}");
        match value {
            ResValue::Bag { parent, items } => {
                if *parent != 0 {
                    println!("  물려받음: {}", resources.describe(*parent));
                }
                for (name, value) in items {
                    let value = match value {
                        ResValue::Reference(to) => format!("→ {}", resources.describe(*to)),
                        other => format!("{other:?}"),
                    };
                    println!("  {} = {value}", resources.describe(*name));
                }
            }
            ResValue::Reference(to) => println!("  → {}", resources.describe(*to)),
            other => println!("  {other:?}"),
        }
    }
    Ok(())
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

/// 앱이 쓰는 기능 가운데 메아리에 없는 것을 출력한다. `all`이면 없는 클래스마다 앱이
/// 거기서 쓰는 메서드·필드도 모두 적는다.
fn cmd_check(path: &str, all: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = Apk::open(path)?;
    let manifest = apk.manifest()?;
    let label = manifest.label(&apk.resources()?);
    drop(apk);
    let survey = App::survey(path)?;

    println!(
        "앱: {} ({})",
        label.unwrap_or_else(|| manifest.package.clone()),
        manifest.package
    );
    println!("앱의 클래스: {}개", survey.app_classes);
    println!(
        "앱이 쓰는 바깥 클래스: {}개 가운데 {}개가 메아리에 없음",
        survey.outside_classes,
        survey.missing_classes.len()
    );
    println!(
        "앱이 쓰는 바깥 메서드·필드: {}개 가운데 {}개가 메아리에 없음 (없는 클래스의 것 {}개 포함)",
        survey.outside_members,
        survey.missing_member_count()
            + survey
                .missing_classes
                .values()
                .map(|uses| uses.iter().filter(|name| !name.starts_with('(')).count())
                .sum::<usize>(),
        survey
            .missing_classes
            .values()
            .map(|uses| uses.iter().filter(|name| !name.starts_with('(')).count())
            .sum::<usize>(),
    );
    if !survey.native_libraries.is_empty() {
        println!();
        println!(
            "기계어 부품 {}개 (메아리는 아직 실행하지 못함):",
            survey.native_libraries.len()
        );
        for name in &survey.native_libraries {
            println!("  {name}");
        }
    }
    if !survey.missing_classes.is_empty() {
        println!();
        println!("없는 클래스:");
        for (class, uses) in &survey.missing_classes {
            if all {
                println!("  {class}");
                for name in uses {
                    println!("    {name}");
                }
            } else {
                println!("  {class}  (쓰는 메서드·필드 {}개)", uses.len());
            }
        }
    }
    if !survey.missing_views.is_empty() {
        println!();
        println!("화면 XML에 있지만 만들 수 없는 요소:");
        for (tag, files) in &survey.missing_views {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            println!("  <{tag}>  ({})", files.join(", "));
        }
    }
    if !survey.missing_members.is_empty() {
        println!();
        println!("클래스는 있지만 없는 메서드·필드:");
        for (class, names) in &survey.missing_members {
            println!("  {class}");
            for name in names {
                println!("    {name}");
            }
        }
    }
    if survey.is_complete() {
        println!();
        println!("빠진 것이 없습니다. (있는 기능이 모두 제대로 동작한다는 뜻은 아닙니다.)");
    }
    Ok(())
}

/// 앱 아이콘을 꺼내 PNG 파일로 적는다.
fn cmd_icon(path: &str, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let icon = meari_runtime::icon::load(path.as_ref(), 256)
        .and_then(|icon| meari_runtime::icon::png_bytes(&icon));
    match icon {
        Some(bytes) => {
            std::fs::write(out, bytes)?;
            println!("아이콘을 적었습니다: {out} (256×256)");
            Ok(())
        }
        None => Err("이 앱에는 메아리가 읽을 수 있는 아이콘이 없습니다 \
                     (아이콘이 없거나, 선으로 적힌 그림으로 되어 있습니다)"
            .into()),
    }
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
    /// 차례로 할 일들. 있으면 다 한 뒤 바로 끝낸다.
    steps: Vec<Step>,
    /// 끝낼 때 앱의 객체 수와 쓰레기 수집 횟수를 알려 준다.
    memory: bool,
    /// 앱 화면의 크기 (너비, 높이).
    size: (i32, i32),
}

/// `meari run`이 창을 띄운 뒤 차례로 하는 일.
#[derive(Clone)]
enum Step {
    /// 이 좌표를 클릭한다.
    Click(i32, i32),
    /// 첫 자리를 누른 채 둘째 자리까지 끌고 가서 뗀다.
    Drag((i32, i32), (i32, i32)),
    /// 키보드로 글자를 친다.
    Type(String),
    /// 가장 나중에 뜬 알림을 누른다.
    Notification,
    /// `(x, y)`에서 마우스 휠을 굴린다. 셋째 값은 칸 수 (양수면 아래로).
    Wheel(i32, i32, i32),
    /// 앱의 시간을 이만큼(밀리초) 흘려보낸다. 진짜로 기다리지 않고 앱의 시계를 돌린다.
    Wait(u64),
    /// 키를 누른다 (윈도우의 가상 키 번호).
    KeyDown(u32),
    /// 키를 뗀다.
    KeyUp(u32),
}

/// `--headless`, `--click X,Y`, `--wait 밀리초` 인자들을 읽는다.
fn parse_run_options(args: &[&str]) -> Option<RunOptions> {
    let mut options = RunOptions {
        headless: false,
        steps: Vec::new(),
        memory: false,
        size: WINDOW_SIZE,
    };
    let mut args = args.iter();
    while let Some(&arg) = args.next() {
        match arg {
            "--headless" => options.headless = true,
            "--memory" => options.memory = true,
            "--size" => {
                let (w, h) = args.next()?.split_once('x')?;
                let (w, h) = (w.parse::<i32>().ok()?, h.parse::<i32>().ok()?);
                if !(100..=4000).contains(&w) || !(100..=4000).contains(&h) {
                    return None;
                }
                options.size = (w, h);
            }
            "--click" => {
                let (x, y) = args.next()?.split_once(',')?;
                options
                    .steps
                    .push(Step::Click(x.trim().parse().ok()?, y.trim().parse().ok()?));
            }
            "--drag" => {
                let numbers: Vec<i32> = args
                    .next()?
                    .split(',')
                    .map(|number| number.trim().parse().ok())
                    .collect::<Option<_>>()?;
                let [x1, y1, x2, y2] = numbers[..] else {
                    return None;
                };
                options.steps.push(Step::Drag((x1, y1), (x2, y2)));
            }
            "--wheel" => {
                let numbers: Vec<i32> = args
                    .next()?
                    .split(',')
                    .map(|number| number.trim().parse().ok())
                    .collect::<Option<_>>()?;
                let [x, y, notches] = numbers[..] else {
                    return None;
                };
                options.steps.push(Step::Wheel(x, y, notches));
            }
            "--type" => options.steps.push(Step::Type(args.next()?.to_string())),
            "--notification" => options.steps.push(Step::Notification),
            "--keydown" => {
                options
                    .steps
                    .push(Step::KeyDown(meari_player::input::virtual_key_named(
                        args.next()?,
                    )?))
            }
            "--keyup" => options
                .steps
                .push(Step::KeyUp(meari_player::input::virtual_key_named(
                    args.next()?,
                )?)),
            "--wait" => options
                .steps
                .push(Step::Wait(args.next()?.trim().parse().ok()?)),
            _ => return None,
        }
    }
    Some(options)
}

/// 앱의 화면. 실제 창이거나, 창 없이 그리기 명령만 받는 것.
enum Screen {
    Headless(Box<App>, (i32, i32)),
    #[cfg(windows)]
    Window(meari_player::win32::Window),
}

impl Screen {
    /// 화면을 그리고, 앱이 내린 그리기 명령을 돌려준다.
    fn draw(&mut self) -> Result<Vec<DrawCommand>, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, size) => {
                let mut canvas = HeadlessCanvas::new();
                app.render(&mut canvas, size.0, size.1)?;
                Ok(canvas.commands)
            }
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.commands()),
        }
    }

    fn click(&mut self, x: i32, y: i32) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => Ok(app.click(x, y)?),
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.click(x, y)?),
        }
    }

    /// 누른 채 끌고 가서 뗀다. 앱이 처리했으면 `true`.
    fn drag(
        &mut self,
        from: (i32, i32),
        to: (i32, i32),
    ) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => {
                let middle = ((from.0 + to.0) / 2, (from.1 + to.1) / 2);
                let mut handled = app.touch(Touch::Down, from.0, from.1)?;
                handled |= app.touch(Touch::Move, middle.0, middle.1)?;
                handled |= app.touch(Touch::Move, to.0, to.1)?;
                handled |= app.touch(Touch::Up, to.0, to.1)?;
                Ok(handled)
            }
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.drag(from, to)?),
        }
    }

    /// 마우스 휠을 굴린다. 밀린 것이 있으면 `true`.
    fn wheel(&mut self, x: i32, y: i32, notches: i32) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => {
                Ok(app.wheel(x, y, notches * meari_player::input::WHEEL_STEP)?)
            }
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.wheel(x, y, notches)?),
        }
    }

    /// 앱이 지금 띄워 둔 알림들.
    fn notifications(&self) -> Vec<meari_runtime::AppNotification> {
        match self {
            Screen::Headless(app, _) => app.notifications().to_vec(),
            #[cfg(windows)]
            Screen::Window(window) => window.notifications(),
        }
    }

    /// 가장 나중에 뜬 알림을 누른다. 떠 있는 알림이 없으면 `false`.
    fn click_notification(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(last) = self.notifications().pop() else {
            return Ok(false);
        };
        match self {
            Screen::Headless(app, _) => app.notification_clicked(&last.key)?,
            #[cfg(windows)]
            Screen::Window(window) => window.click_notification()?,
        }
        Ok(true)
    }

    /// 키보드로 글자를 친다. 입력창이 받았으면 `true`.
    fn type_text(&mut self, typed: &str) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => Ok(app.text(typed)?),
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.type_text(typed)?),
        }
    }

    /// 키를 누르거나 뗀다. 앱이 처리했으면 `true`.
    fn key(&mut self, down: bool, virtual_key: u32) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => match meari_player::input::android_key(virtual_key) {
                Some(code) => Ok(app.key(down, code, 0)?),
                None => Ok(false),
            },
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.key(down, virtual_key)?),
        }
    }

    /// 앱의 시계를 `millis`만큼 돌리며 그동안 앱이 할 일을 하게 한다.
    fn wait(&mut self, millis: u64) -> Result<(), Box<dyn std::error::Error>> {
        match self {
            Screen::Headless(app, _) => Ok(app.advance(millis)?),
            #[cfg(windows)]
            Screen::Window(window) => Ok(window.advance(millis)?),
        }
    }
}

/// 앱을 실행한다.
///
/// - 보통: 창을 띄우고 사용자가 닫을 때까지 돈다 (윈도우에서만).
/// - `--click`·`--wait`가 있으면: 차례로 클릭하거나 시간을 흘려보내며 화면 내용을 글로
///   출력하고 끝낸다.
/// - `--headless`이거나 윈도우가 아니면: 창 없이 화면 내용을 글로 출력한다.
fn cmd_run(path: &str, options: RunOptions) -> Result<(), Box<dyn std::error::Error>> {
    // 시간을 흘려보내는 단계가 있으면 처음부터 손으로 돌리는 시계를 쓴다 (진짜로 기다리지
    // 않고, 언제 돌려도 같은 결과가 나온다).
    let timed = options
        .steps
        .iter()
        .any(|step| matches!(step, Step::Wait(_)));
    // 가로로만 보이려는 앱에 세로로 긴 창을 주면(또는 그 반대면) 창을 돌려 준다.
    let mut options = options;
    options.size = meari_runtime::window_size_for(path, options.size);
    meari_runtime::set_first_window_size(options.size.0, options.size.1);
    let app = if timed {
        App::open_with_manual_clock(path, meari_runtime::default_data_root().as_deref())?
    } else {
        App::open(path)?
    };
    println!("앱: {} ({})", app.title(), app.package());

    #[cfg(windows)]
    let mut screen = if options.headless {
        Screen::Headless(Box::new(app), options.size)
    } else {
        Screen::Window(meari_player::win32::Window::open(app, options.size)?)
    };
    #[cfg(not(windows))]
    let mut screen = {
        if !options.headless {
            println!("창은 윈도우에서만 뜹니다. 그려질 내용을 글로 보여 줍니다.");
        }
        Screen::Headless(Box::new(app), options.size)
    };

    #[cfg(windows)]
    if let (Screen::Window(_), true) = (&screen, options.steps.is_empty()) {
        let Screen::Window(window) = screen else {
            unreachable!("바로 위에서 창임을 확인했다");
        };
        return Ok(window.run()?);
    }

    print_screen(&mut screen)?;
    for step in options.steps.iter().cloned() {
        println!();
        match step {
            Step::Click(x, y) => {
                if screen.click(x, y)? {
                    println!("({x}, {y}) 클릭 → 앱이 처리했습니다.");
                } else {
                    println!("({x}, {y}) 클릭 → 그 자리에 누를 수 있는 것이 없습니다.");
                }
            }
            Step::Drag(from, to) => {
                let (x1, y1, x2, y2) = (from.0, from.1, to.0, to.1);
                if screen.drag(from, to)? {
                    println!("({x1}, {y1})에서 ({x2}, {y2})까지 끌기 → 앱이 처리했습니다.");
                } else {
                    println!("({x1}, {y1})에서 ({x2}, {y2})까지 끌기 → 받는 것이 없습니다.");
                }
            }
            Step::Wheel(x, y, notches) => {
                if screen.wheel(x, y, notches)? {
                    println!("({x}, {y})에서 휠 {notches}칸 → 화면이 밀렸습니다.");
                } else {
                    println!("({x}, {y})에서 휠 {notches}칸 → 밀 것이 없습니다.");
                }
            }
            Step::Notification => {
                if screen.click_notification()? {
                    println!("알림 누름 → 앱에 알렸습니다.");
                } else {
                    println!("알림 누름 → 떠 있는 알림이 없습니다.");
                }
            }
            Step::Type(ref typed) => {
                if screen.type_text(typed)? {
                    println!("{typed:?} 침 → 입력창이 받았습니다.");
                } else {
                    println!("{typed:?} 침 → 받는 입력창이 없습니다.");
                }
            }
            Step::KeyDown(key) | Step::KeyUp(key) => {
                let down = matches!(step, Step::KeyDown(_));
                let what = if down { "누름" } else { "뗌" };
                if screen.key(down, key)? {
                    println!("키 {what} → 앱이 처리했습니다.");
                } else {
                    println!("키 {what} → 앱이 받지 않았습니다.");
                }
            }
            Step::Wait(millis) => {
                screen.wait(millis)?;
                println!("{millis}밀리초 지남.");
            }
        }
        print_screen(&mut screen)?;
    }
    if options.memory {
        let memory = match &screen {
            Screen::Headless(app, _) => app.memory(),
            #[cfg(windows)]
            Screen::Window(window) => window.memory(),
        };
        println!();
        println!(
            "메모리: 객체 {}개 (약 {}KB). 쓰레기 수집 {}번, 지운 객체 {}개.",
            memory.objects,
            memory.bytes / 1024,
            memory.collections,
            memory.freed
        );
    }
    // 창 없이 돌린 앱도 폰에서처럼 차례로 닫는다 (앱이 이때 하던 일을 저장한다).
    match &mut screen {
        Screen::Headless(app, _) => app.close()?,
        #[cfg(windows)]
        Screen::Window(_) => {}
    }
    Ok(())
}

fn print_screen(screen: &mut Screen) -> Result<(), Box<dyn std::error::Error>> {
    // 받아 주기만 하고 하는 일이 없는 기능이 있었으면 알린다.
    let notices = match screen {
        Screen::Headless(app, _) => app.take_notices(),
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
            DrawCommand::Clip { rect: Some(rect) } => println!(
                "  여기 안에만 그림 ({}, {}) {}x{}",
                rect.x, rect.y, rect.width, rect.height
            ),
            DrawCommand::Clip { rect: None } => println!("  다시 어디에나 그림"),
            DrawCommand::Text { text, x, y, .. } => println!("  글자 ({x}, {y}) {text:?}"),
        }
    }
    // 앱이 띄워 둔 알림 (창에서는 윈도우의 알림으로 보인다).
    for notification in screen.notifications() {
        println!(
            "  앱 알림 {:?} — {:?}{}",
            notification.title,
            notification.text,
            if notification.ongoing {
                " (계속 떠 있음)"
            } else {
                ""
            }
        );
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

/// 앱을 윈도우의 시작 메뉴에 넣거나 뺀다.
#[cfg(windows)]
fn cmd_pin(path: &str, pin: bool) -> Result<(), Box<dyn std::error::Error>> {
    use meari_player::shortcut;

    let mut apk = meari_apk::Apk::open(path)?;
    let manifest = apk.manifest()?;
    let name = apk
        .resources()
        .ok()
        .and_then(|resources| manifest.label(&resources))
        .unwrap_or_else(|| manifest.package.clone());
    if !pin {
        shortcut::unpin(&name, &manifest.package)?;
        println!("시작 메뉴에서 뺐습니다: {name}");
        return Ok(());
    }
    let opener = std::env::current_exe()?.with_file_name("meariw.exe");
    if !opener.is_file() {
        return Err(format!(
            "{}가 없습니다. meari.exe와 같은 폴더에 meariw.exe가 있어야 합니다",
            opener.display()
        )
        .into());
    }
    // 바로 가기에는 어디서 열어도 찾을 수 있게 파일의 온전한 경로를 적는다.
    let apk_path = std::path::absolute(path)?;
    let root = meari_runtime::default_data_root();
    let link = shortcut::pin(&shortcut::Pin {
        apk: &apk_path,
        name: &name,
        package: &manifest.package,
        opener: &opener,
        root: root.as_deref(),
    })?;
    println!("시작 메뉴에 넣었습니다: {}", link.display());
    Ok(())
}

#[cfg(not(windows))]
fn cmd_pin(_path: &str, _pin: bool) -> Result<(), Box<dyn std::error::Error>> {
    Err("시작 메뉴에 넣기는 윈도우에서만 됩니다".into())
}
