//! `meari` 실행 파일을 실제로 돌려 본다.
//!
//! 윈도우에서는 `run --click`이 진짜 창을 만들어 GDI로 그리고 마우스 메시지를
//! 보내므로, 이 테스트가 창 코드까지 검증한다. 다른 곳에서는 창 없이 돈다.

use std::process::{Command, Output};

const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);

fn meari(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_meari"))
        .args(args)
        .output()
        .unwrap()
}

/// 성공해야 하는 명령의 표준 출력.
fn stdout(args: &[&str]) -> String {
    let output = meari(args);
    let text = String::from_utf8(output.stdout).unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "실패: {args:?}\n{text}\n{errors}");
    text
}

/// 출력에서 "화면:" 덩어리마다 그려진 글자들을 뽑는다.
fn screens(output: &str) -> Vec<Vec<String>> {
    let mut screens: Vec<Vec<String>> = Vec::new();
    for line in output.lines() {
        if line == "화면:" {
            screens.push(Vec::new());
        } else if let Some(rest) = line.trim_start().strip_prefix("글자 ") {
            let text = rest.split_once(") ").unwrap().1.trim_matches('"');
            screens.last_mut().unwrap().push(text.to_string());
        }
    }
    screens
}

fn check_click_scenario(extra: &[&str]) {
    // 버튼은 창 너비를 다 차지하므로 x는 아무 데나, y는 글자 한 줄 아래면 된다.
    let mut args = vec![
        "run", HELLO_APK, "--click", "200,45", "--click", "5,5", "--click", "300,45",
    ];
    args.extend_from_slice(extra);
    let output = stdout(&args);
    assert!(
        output.contains("앱: Hello Meari (dev.meari.hello)"),
        "{output}"
    );
    assert_eq!(
        screens(&output),
        [
            ["안녕", "눌러 보세요"],
            ["메아리! 1번 눌렀어요", "눌러 보세요"],
            ["메아리! 1번 눌렀어요", "눌러 보세요"],
            ["메아리! 2번 눌렀어요", "눌러 보세요"],
        ],
        "{output}"
    );
    assert_eq!(output.matches("앱이 처리했습니다").count(), 2, "{output}");
    assert_eq!(
        output.matches("누를 수 있는 것이 없습니다").count(),
        1,
        "{output}"
    );
}

/// 1단계 완료 기준: 앱이 뜨고 버튼이 동작한다. 윈도우에서는 진짜 창을 거친다.
#[test]
fn run_shows_the_app_and_the_button_works() {
    check_click_scenario(&[]);
}

#[test]
fn run_headless_behaves_the_same() {
    check_click_scenario(&["--headless"]);
}

#[test]
fn manifest_prints_the_launcher_activity() {
    let output = stdout(&["manifest", HELLO_APK]);
    assert!(
        output.contains("시작 Activity: dev.meari.hello.HelloActivity"),
        "{output}"
    );
}

#[test]
fn resources_are_listed_and_name_the_app() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/label.apk"
    );
    let manifest = stdout(&["manifest", apk]);
    assert!(manifest.contains("메아리 이름표"), "{manifest}");
    let resources = stdout(&["resources", apk]);
    assert!(
        resources.contains("string/app_name = \"메아리 이름표\""),
        "{resources}"
    );
    assert!(resources.contains("color/sky = #ff1b2450"), "{resources}");
    assert!(resources.contains("dimen/gap = 16dp"), "{resources}");
    // 리소스가 없는 앱도 오류가 아니다.
    assert!(stdout(&["resources", HELLO_APK]).contains("리소스가 없는 앱"));
}

#[test]
fn xml_shows_a_layout_file() {
    let apk = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/menu.apk");
    let output = stdout(&["xml", apk, "res/layout/main.xml"]);
    assert!(output.starts_with("<FrameLayout>"), "{output}");
    assert!(output.contains("<dev.meari.menu.Board>"), "{output}");
    assert!(output.contains("layout_height = 0dp"), "{output}");
    assert!(output.contains("background = @color/panel"), "{output}");
}

/// 앱이 직접 그린 화면은 그림으로 나오고, 버튼을 누르면 새 장면으로 바뀐다.
/// 윈도우에서는 진짜 창이 그림을 화면에 올리는 길을 거친다.
#[test]
fn drawn_pictures_are_shown_and_replaced() {
    let apk = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/draw.apk");
    let output = stdout(&["run", apk, "--click", "240,340"]);
    assert!(output.contains("그림 (0, 0) 480x120"), "{output}");
    assert!(output.contains("그림 (0, 120) 480x192"), "{output}");
    assert!(output.contains("\"공 0, 생김 1, 바뀜 1\""), "{output}");
    assert!(output.contains("\"공 1, 생김 1, 바뀜 1\""), "{output}");
}

/// 앱의 스레드와 예약된 일이 시간에 맞춰 돌고, 키보드와 다른 화면이 이어진다.
/// 윈도우에서는 진짜 창이 키 메시지를 받아 앱에 전하는 길을 거친다.
#[test]
fn time_keys_and_screens_reach_the_app() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/motion.apk"
    );
    let output = stdout(&[
        "run",
        apk,
        "--wait",
        "5000",
        "--keydown",
        "up",
        "--keyup",
        "up",
        "--click",
        "240,340",
        "--keydown",
        "back",
        "--keyup",
        "back",
    ]);
    // 5초 동안: 1초마다 하는 일이 다섯 번, 공은 벽에서 한 번 튕겼다.
    assert!(output.contains("\"0초 / 만듦 보임\""), "{output}");
    assert!(output.contains("5000밀리초 지남."), "{output}");
    assert!(output.contains("\"5초 / 만듦 보임\""), "{output}");
    assert!(output.contains("\"튕김 1번\""), "{output}");
    // 위쪽 방향키는 공이 받지 않아 화면(Activity)으로 간다.
    assert!(output.contains("키 누름 → 앱이 처리했습니다."), "{output}");
    assert!(output.contains("\"다른 키 1번 (번호 19)\""), "{output}");
    // 버튼으로 두 번째 화면을 열고, 뒤로 가기(Esc)로 닫는다.
    assert!(output.contains("\"닫기\""), "{output}");
    assert!(output.contains("키 뗌 → 앱이 처리했습니다."), "{output}");
    assert!(
        output.contains("\"설명 닫힘: 요청 5, 결과 0, 말 없음\""),
        "{output}"
    );
}

/// 설정 화면을 열어 휠로 밀고, 맨 아래 항목을 눌러 대화 상자를 띄웠다가 닫는다.
/// 윈도우에서는 진짜 창이 휠·끌기 메시지를 받아 앱에 전하는 길을 거친다.
#[test]
fn dialogs_and_scrolling_work_through_the_window() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/settings.apk"
    );
    let data = std::env::temp_dir().join(format!("meari-cli-settings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let output = Command::new(env!("CARGO_BIN_EXE_meari"))
        .args([
            "run",
            apk,
            "--click",
            "240,335",
            "--click",
            "100,40",
            "--wheel",
            "100,100,20",
            "--drag",
            "100,100,100,200",
            "--wheel",
            "100,100,20",
            "--click",
            "100,330",
            "--keydown",
            "back",
            "--keyup",
            "back",
        ])
        .env("MEARI_DATA_DIR", &data)
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}\n{errors}");
    let screens = screens(&text);
    assert_eq!(screens.len(), 9, "{text}");
    let has = |screen: usize, wanted: &str| screens[screen].iter().any(|text| text == wanted);
    // 설정 화면이 열리고, "소리"를 누르면 꺼진다.
    assert!(has(1, "효과음을 낸다"), "{text}");
    assert_eq!(
        screens[1].iter().filter(|text| *text == "켜짐").count(),
        1,
        "{text}"
    );
    assert_eq!(
        screens[2].iter().filter(|text| *text == "켜짐").count(),
        0,
        "{text}"
    );
    assert!(
        text.contains("(100, 100)에서 휠 20칸 → 화면이 밀렸습니다."),
        "{text}"
    );
    assert!(
        text.contains("(100, 100)에서 (100, 200)까지 끌기 → 앱이 처리했습니다."),
        "{text}"
    );
    // 끝까지 민 화면의 맨 아래 항목이 화면 XML로 만든 대화 상자를 띄운다.
    assert!(!has(5, "메아리 설정 1.0"), "{text}");
    assert!(has(6, "메아리 설정 1.0"), "{text}");
    assert!(text.contains("비치는 사각형 (0, 0)"), "{text}");
    // 뒤로 가기는 대화 상자만 닫는다.
    assert!(!has(8, "메아리 설정 1.0"), "{text}");
    assert!(has(8, "이 앱은"), "{text}");
    // 바꾼 값이 저장됐다.
    let saved = data.join("dev.meari.settings/shared_prefs/dev.meari.settings_preferences.xml");
    let saved = std::fs::read_to_string(saved).unwrap();
    assert!(
        saved.contains("<boolean name=\"sound\" value=\"false\" />"),
        "{saved}"
    );
    let _ = std::fs::remove_dir_all(&data);
}

/// 입력창에 글자를 치고, 지우고, Enter로 적는다.
/// 윈도우에서는 진짜 창이 글자 메시지(WM_CHAR)와 키 메시지를 받아 앱에 전하는 길을 거친다.
#[test]
fn typing_reaches_the_input_box() {
    let apk = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/memo.apk");
    let output = stdout(&[
        "run",
        apk,
        "--type",
        "안녕 abc😀",
        "--keydown",
        "backspace",
        "--keydown",
        "home",
        "--keydown",
        "delete",
        "--type",
        "메",
        "--keydown",
        "enter",
        "--click",
        "100,105",
        "--type",
        "x",
    ]);
    let screens = screens(&output);
    assert_eq!(screens.len(), 9, "{output}");
    // 처음에는 안내 글, 치면 그 글자 (이모지처럼 메시지 둘로 오는 글자도 한 글자다).
    assert_eq!(screens[0][..3], ["메모를 써 보세요", "여기에 쓰기", "0자"]);
    assert_eq!(screens[1][1], "안녕 abc😀", "{output}");
    assert!(
        output.contains("\"안녕 abc😀\" 침 → 입력창이 받았습니다."),
        "{output}"
    );
    assert_eq!(screens[2][1], "안녕 abc");
    assert_eq!(screens[4][1], "녕 abc");
    assert_eq!(screens[5][1], "메녕 abc");
    // Enter가 글을 위로 옮겨 적는다.
    assert_eq!(screens[6][..2], ["메녕 abc", "메녕 abc"]);
    // 숫자 입력창을 누르고 글자를 치면 받지 않는다.
    assert!(
        output.contains("\"x\" 침 → 받는 입력창이 없습니다."),
        "{output}"
    );
    assert!(screens[8].iter().any(|text| text == "숫자"), "{output}");
}

/// 소리를 내는 앱: 스레드가 흘려보내는 소리가 제 길이만큼 걸려 끝난다. 윈도우에서는 진짜
/// 창이 소리 장치를 열어 보는 길을 거친다 (장치가 없어도 앱은 그대로 돈다).
#[test]
fn an_app_that_makes_sound_runs() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/sound.apk"
    );
    let output = stdout(&[
        "run", apk, "--click", "240,40", "--wait", "300", "--click", "240,185", "--wait", "1500",
    ]);
    for status in [
        "\"삑\"",
        "\"효과음 준비됨\"",
        "\"흐름 시작\"",
        "\"흐름 끝 16000\"",
    ] {
        assert!(output.contains(status), "{status}가 없다:\n{output}");
    }
}

/// 알림을 띄우는 앱: 띄운 알림이 화면 내용 끝에 나오고, 누르면 알림에 적어 둔 화면이 열린다.
/// 윈도우에서는 진짜 창이 알림 영역에 아이콘을 놓아 보는 길과, 알림을 눌렀다는 메시지를 받는
/// 길을 거친다 (알림 영역이 없어도 앱은 그대로 돈다).
#[test]
fn notifications_are_shown_and_can_be_clicked() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/alarm.apk"
    );
    let output = stdout(&[
        "run",
        apk,
        "--notification",
        "--click",
        "240,120",
        "--notification",
    ]);
    assert!(
        output.contains("알림 누름 → 떠 있는 알림이 없습니다."),
        "{output}"
    );
    assert!(
        output.contains("앱 알림 \"메아리 알람\" — \"눌러서 열기\""),
        "{output}"
    );
    assert!(output.contains("알림 누름 → 앱에 알렸습니다."), "{output}");
    let screens = screens(&output);
    let last = screens.last().unwrap();
    assert_eq!(last, &["자세히: 알림에서 옴"], "{output}");
}

/// `--memory`는 끝낼 때 앱의 객체 수와 쓰레기 수집 횟수를 알려 준다.
#[test]
fn memory_report_is_printed_on_request() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/motion.apk"
    );
    let output = stdout(&["run", apk, "--headless", "--wait", "3000", "--memory"]);
    let line = output.lines().last().unwrap_or_default();
    assert!(line.starts_with("메모리: 객체 "), "{output}");
    assert!(line.contains("쓰레기 수집"), "{output}");
    // 달라고 하지 않으면 나오지 않는다.
    assert!(!stdout(&["run", apk, "--headless"]).contains("메모리:"));
}

/// `check`는 앱을 실행하지 않고, 앱이 쓰는 기능 가운데 메아리에 없는 것을 알려 준다.
#[test]
fn check_lists_what_is_missing() {
    // 돌아가는 앱에는 빠진 것이 없다.
    let output = stdout(&["check", HELLO_APK]);
    assert!(
        output.contains("앱: Hello Meari (dev.meari.hello)"),
        "{output}"
    );
    assert!(output.contains("가운데 0개가 메아리에 없음"), "{output}");
    assert!(output.contains("빠진 것이 없습니다."), "{output}");

    // 카메라 앱은 메아리에 카메라가 없어서 켜지지 않는다.
    let web = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/camera.apk"
    );
    let output = stdout(&["check", web]);
    assert!(
        output.contains("android.hardware.Camera  (쓰는 메서드·필드 2개)"),
        "{output}"
    );
    assert!(!output.contains("빠진 것이 없습니다."), "{output}");
    let output = stdout(&["check", web, "--all"]);
    assert!(output.contains("    startPreview()"), "{output}");
}

#[test]
fn dex_lists_classes_and_code() {
    let output = stdout(&["dex", HELLO_APK, "--code"]);
    assert!(
        output.contains("public class dev.meari.hello.HelloActivity extends android.app.Activity")
    );
    assert!(output.contains("void onClick(android.view.View)"));
    assert!(output.contains("const-string v1, \"안녕\""), "{output}");
}

#[test]
fn bad_input_fails_with_a_message() {
    let missing = meari(&["run", "no-such-file.apk"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("오류:"));

    let usage = meari(&["run", HELLO_APK, "--click", "여기"]);
    assert_eq!(usage.status.code(), Some(2));
    assert_eq!(meari(&["frobnicate"]).status.code(), Some(2));
}

const COUNTER_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/counter.apk"
);

/// 앱이 저장한 파일은 프로그램을 다시 실행해도 남아 있다. 저장 위치는 실제
/// 사용자 폴더 대신 환경 변수로 지정한 임시 폴더다.
#[test]
fn app_files_survive_a_restart() {
    let data = std::env::temp_dir().join(format!("meari-cli-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let run = || {
        let output = Command::new(env!("CARGO_BIN_EXE_meari"))
            .args(["run", COUNTER_APK, "--click", "200,45"])
            .env("MEARI_DATA_DIR", &data)
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{text}\n{errors}");
        screens(&text)
    };

    assert_eq!(
        run(),
        [["처음 오셨네요", "하나 더"], ["지금까지 1번", "하나 더"]]
    );
    let saved = data
        .join("dev.meari.counter")
        .join("files")
        .join("count.txt");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "1\n");
    assert_eq!(
        run(),
        [["지금까지 1번", "하나 더"], ["지금까지 2번", "하나 더"]]
    );
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "2\n");
    let _ = std::fs::remove_dir_all(&data);
}
