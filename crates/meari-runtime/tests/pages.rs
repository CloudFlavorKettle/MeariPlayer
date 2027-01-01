//! 화면 조각(`Fragment`, `FragmentManager`, `DialogFragment`)과 화면 XML의 include·merge·
//! fragment를 검증한다 (`tests/fixtures/pages.apk`, 소스는 `testapps/pages`).

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::{keys, App};

const PAGES_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/pages.apk"
);

fn open() -> App {
    let mut app = App::open_with_manual_clock(PAGES_APK, None).unwrap();
    settle(&mut app);
    app
}

/// 맡겨 둔 일(조각 바꾸기는 메인 스레드의 다음 차례에 일어난다)을 돌린다.
fn settle(app: &mut App) {
    app.advance(1).unwrap();
}

/// 화면의 글자들과 그 자리.
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.clone(), *x, *y)),
            _ => None,
        })
        .collect()
}

fn shows(app: &mut App, wanted: &str) -> bool {
    texts(app).iter().any(|(text, _, _)| text == wanted)
}

/// 그 글자를 누른다.
fn press(app: &mut App, label: &str) {
    let (_, x, y) = texts(app)
        .into_iter()
        .rev()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("화면에 {label:?}가 없다"));
    assert!(app.click(x + 2, y + 2).unwrap(), "{label}");
    settle(app);
}

fn back(app: &mut App) {
    app.key(true, keys::BACK, 0).unwrap();
    app.key(false, keys::BACK, 0).unwrap();
    settle(app);
}

/// 맨 위 조각이 적어 둔, 일어난 일들. 길면 여러 줄로 접혀 그려지므로 다시 잇는다.
fn log(app: &mut App) -> String {
    let all: Vec<String> = texts(app).into_iter().map(|(text, _, _)| text).collect();
    let from = all
        .iter()
        .position(|text| text.starts_with("일:"))
        .expect("상태 조각의 글이 없다");
    let to = all.iter().position(|text| text == "다음 쪽").unwrap();
    all[from..to]
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn layout_files_are_included_and_merged() {
    let mut app = open();
    let all = texts(&mut app);
    // merge로 된 머리말의 두 글이 화면의 세로 줄에 바로 들어간다.
    assert_eq!(all[0].0, "머리말 하나");
    assert_eq!(all[1].0, "머리말 둘");
    assert!(all[1].2 > all[0].2);
    // include에 적은 번호가 넣은 뷰의 번호를 덮고, 자리 속성도 적용된다 (맨 아래).
    let footer = all.last().unwrap();
    assert_eq!(footer.0, "꼬리말 (번호 바뀜)");
    assert!(footer.2 > 600, "{footer:?}");
}

#[test]
fn fragments_follow_the_screen_and_the_back_stack() {
    let mut app = open();
    // XML에 적은 조각이 뷰를 내놓고, 코드로 넣은 조각이 화면을 따라 보이는 데까지 간다.
    assert_eq!(log(&mut app), "일: 1붙음 1만듦 1뷰 1보임");
    assert!(shows(&mut app, "1쪽"));

    // 바꿔 넣기: 밀려난 조각은 뷰만 없애고 남는다 (되돌리면 돌아와야 하므로).
    press(&mut app, "다음 쪽");
    assert_eq!(
        log(&mut app),
        "일: 1붙음 1만듦 1뷰 1보임 1가림 1뷰없앰 2붙음 2만듦 2뷰 2보임 쌓임1"
    );
    assert!(shows(&mut app, "2쪽") && !shows(&mut app, "1쪽"));
    press(&mut app, "다음 쪽");
    assert!(shows(&mut app, "3쪽"));

    // 뒤로 가기는 화면을 닫지 않고 조각을 하나씩 되돌린다.
    back(&mut app);
    assert!(shows(&mut app, "2쪽"));
    assert!(log(&mut app).ends_with("3가림 3뷰없앰 3없앰 2뷰 2보임 쌓임1"));
    back(&mut app);
    assert!(shows(&mut app, "1쪽"));
    assert!(!app.wants_to_close());
    // 더 되돌릴 것이 없으면 화면이 닫힌다.
    back(&mut app);
    assert!(app.wants_to_close());
}

#[test]
fn a_fragment_is_hidden_and_shown() {
    let mut app = open();
    press(&mut app, "숨기기");
    assert!(!shows(&mut app, "1쪽"));
    assert!(log(&mut app).ends_with("1숨음"));
    press(&mut app, "숨기기");
    assert!(shows(&mut app, "1쪽"));
    assert!(log(&mut app).ends_with("1나옴"));
}

#[test]
fn a_dialog_fragment_shows_a_dialog() {
    let mut app = open();
    press(&mut app, "묻기");
    assert!(shows(&mut app, "계속할까요?"));
    press(&mut app, "예");
    assert!(!shows(&mut app, "계속할까요?"));
    assert!(log(&mut app).ends_with("예 닫힘"), "{}", log(&mut app));

    // 뒤로 가기로 닫아도 조각이 빠진다: 다시 띄울 수 있다.
    press(&mut app, "묻기");
    back(&mut app);
    assert!(!shows(&mut app, "계속할까요?"));
    assert!(!app.wants_to_close());
    press(&mut app, "묻기");
    assert!(shows(&mut app, "계속할까요?"));
}

#[test]
fn fragments_add_menu_items_and_get_results() {
    let mut app = open();
    press(&mut app, "다음 쪽");
    // 메뉴에는 지금 붙어 있는 조각의 항목만 있다.
    app.key(true, keys::MENU, 0).unwrap();
    app.key(false, keys::MENU, 0).unwrap();
    assert!(shows(&mut app, "2쪽 알리기") && !shows(&mut app, "1쪽 알리기"));
    press(&mut app, "2쪽 알리기");
    assert!(log(&mut app).ends_with("2메뉴"));

    // 조각이 연 화면의 결과는 요청 번호 그대로 그 조각에 돌아온다.
    press(&mut app, "고르기");
    assert!(
        log(&mut app).contains("2고름(7,true,사과)"),
        "{}",
        log(&mut app)
    );
}

#[test]
fn fragments_survive_garbage_collection_and_close() {
    let mut app = open();
    press(&mut app, "다음 쪽");
    app.collect_garbage().unwrap();
    back(&mut app);
    app.collect_garbage().unwrap();
    assert!(shows(&mut app, "1쪽"));
    // 화면을 닫으면 조각들도 차례로 없어진다 (오류 없이).
    app.close().unwrap();
}
