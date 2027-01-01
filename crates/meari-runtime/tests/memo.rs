//! 입력창(EditText)을 검증한다 (`tests/fixtures/memo.apk`, 소스는 `testapps/memo`).

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::{keys, App};

const MEMO_APK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/memo.apk");
const WIDTH: i32 = 480;
const HEIGHT: i32 = 360;
/// 글자 높이. 헤드리스 캔버스에서 한글 한 자의 너비도 이만큼이고, 영문자·숫자는 절반이다.
const FONT: i32 = 18;

fn open() -> App {
    let mut app = App::open_with_manual_clock(MEMO_APK, None).unwrap();
    render(&mut app);
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면의 글자들과 그 자리 (왼쪽, 위).
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    render(app)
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

fn position(app: &mut App, wanted: &str) -> (i32, i32) {
    let found = texts(app).into_iter().find(|(text, _, _)| text == wanted);
    match found {
        Some((_, x, y)) => (x, y),
        None => panic!("화면에 {wanted:?}가 없다: {:?}", texts(app)),
    }
}

/// 커서(너비 2, 글자 높이의 검은 막대)의 자리. 하나만 있어야 한다.
fn caret(app: &mut App) -> (i32, i32) {
    let carets: Vec<(i32, i32)> = render(app)
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect { rect, .. } if rect.width == 2 && rect.height == FONT => {
                Some((rect.x, rect.y))
            }
            _ => None,
        })
        .collect();
    assert_eq!(carets.len(), 1, "커서는 하나: {carets:?}");
    carets[0]
}

fn press_key(app: &mut App, code: i32) -> bool {
    let handled = app.key(true, code, 0).unwrap();
    app.key(false, code, 0).unwrap();
    render(app);
    handled
}

fn click(app: &mut App, wanted: &str) {
    let (x, y) = position(app, wanted);
    assert!(app.click(x + 2, y + 2).unwrap(), "{wanted}");
    render(app);
}

/// 맨 위의 글 (앱이 "적기"로 옮겨 적는 곳).
fn label(app: &mut App) -> String {
    texts(app)[0].0.clone()
}

/// 비어 있는 입력창은 안내 글을 보여 주고, `<requestFocus/>`가 가리킨 입력창에 커서가 있다.
#[test]
fn empty_fields_show_hints_and_the_first_has_the_caret() {
    let mut app = open();
    for hint in ["여기에 쓰기", "숫자", "여러 줄"] {
        assert!(shows(&mut app, hint), "{hint}");
    }
    let (x, y) = position(&mut app, "여기에 쓰기");
    assert_eq!(caret(&mut app), (x, y), "커서는 안내 글의 맨 앞");
    // 입력창은 줄 하나의 높이에 위아래 여백을 더한 크기다.
    let canvas = render(&mut app);
    let underline = canvas.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect { rect, color } if color.0 == 0x00796B => Some(*rect),
        _ => None,
    });
    let underline = underline.expect("초점을 가진 입력창의 밑줄");
    assert_eq!(underline, Rect::new(4, y + FONT + 7, WIDTH - 8, 2));
}

/// 친 글자가 커서 자리에 들어가고, 지우기·방향키·Home·End가 커서를 따라 움직인다.
#[test]
fn typing_inserts_at_the_caret_and_keys_edit() {
    let mut app = open();
    assert!(app.text("안녕 abc").unwrap());
    let (x, y) = position(&mut app, "안녕 abc");
    // 한글 두 자 + 빈칸 + 영문자 셋 = 18×2 + 9×4.
    assert_eq!(caret(&mut app), (x + 72, y));
    assert!(shows(&mut app, "6자 (0에서 -0 +6)"));

    // Backspace는 커서 앞을, Delete는 커서 뒤를 지운다.
    assert!(press_key(&mut app, keys::DEL));
    assert!(shows(&mut app, "안녕 ab"));
    assert!(shows(&mut app, "5자 (5에서 -1 +0)"));
    press_key(&mut app, keys::MOVE_HOME);
    assert_eq!(caret(&mut app), (x, y));
    press_key(&mut app, keys::DEL);
    assert!(shows(&mut app, "안녕 ab"), "맨 앞에서는 지울 것이 없다");
    press_key(&mut app, keys::FORWARD_DEL);
    assert!(shows(&mut app, "녕 ab"));
    assert!(shows(&mut app, "4자 (0에서 -1 +0)"));

    // 방향키로 옮긴 자리에 끼워 넣는다.
    press_key(&mut app, keys::DPAD_RIGHT);
    app.text("하세요").unwrap();
    assert!(shows(&mut app, "녕하세요 ab"));
    assert!(shows(&mut app, "7자 (1에서 -0 +3)"));
    assert_eq!(caret(&mut app), (x + 72, y));
    press_key(&mut app, keys::DPAD_LEFT);
    assert_eq!(caret(&mut app), (x + 54, y));
    press_key(&mut app, keys::MOVE_END);
    assert_eq!(caret(&mut app), (x + 72 + 27, y));
    press_key(&mut app, keys::DPAD_RIGHT);
    assert_eq!(caret(&mut app).0, x + 72 + 27, "끝을 넘어가지 않는다");

    // 제어 문자는 글자가 아니다 (창은 Enter·Backspace를 키로도, 글자로도 보낸다).
    assert!(!app.text("\r").unwrap());
    assert!(!app.text("\u{8}").unwrap());
    assert!(shows(&mut app, "녕하세요 ab"));
}

/// 한 줄 입력창의 Enter는 앱에 알려지고(여기서는 "적기"), 줄을 바꾸지 않는다.
/// 단추로도 같은 글을 읽는다.
#[test]
fn enter_and_the_button_read_the_text() {
    let mut app = open();
    assert_eq!(label(&mut app), "메모를 써 보세요");
    app.text("우유 사기").unwrap();
    assert!(press_key(&mut app, keys::ENTER));
    assert_eq!(label(&mut app), "우유 사기");
    assert!(shows(&mut app, "5자 (0에서 -0 +5)"), "글자는 그대로다");

    app.text("!").unwrap();
    click(&mut app, "적기");
    assert_eq!(label(&mut app), "우유 사기!");
}

/// 누른 입력창이 키 입력을 받고, 커서는 누른 자리에서 가장 가까운 글자 사이로 간다.
#[test]
fn clicking_moves_the_focus_and_the_caret() {
    let mut app = open();
    app.text("가나다라").unwrap();
    let (x, y) = position(&mut app, "가나다라");
    // "나"의 오른쪽 가까이를 누르면 "나"와 "다" 사이.
    assert!(app.click(x + 33, y + 5).unwrap());
    assert_eq!(caret(&mut app), (x + 36, y));
    app.text("-").unwrap();
    assert!(shows(&mut app, "가나-다라"));
    // 글자보다 오른쪽을 누르면 맨 끝.
    app.click(x + 300, y + 5).unwrap();
    assert_eq!(caret(&mut app), (x + 72 + 9, y));

    // 다른 입력창을 누르면 그쪽이 받는다.
    let (number_x, number_y) = position(&mut app, "숫자");
    app.click(number_x + 50, number_y + 5).unwrap();
    assert_eq!(caret(&mut app), (number_x, number_y));
    app.text("7").unwrap();
    assert!(shows(&mut app, "7"));
    assert!(shows(&mut app, "가나-다라"), "먼저 쓰던 입력창은 그대로다");
}

/// 숫자 입력창은 숫자만, 정해 둔 글자 수까지만 받는다. 앱이 `setText`로 바꾸고
/// `setSelection`으로 커서를 끝에 둔다.
#[test]
fn number_field_filters_and_limits() {
    let mut app = open();
    let (x, y) = position(&mut app, "숫자");
    app.click(x + 5, y + 5).unwrap();
    assert!(!app.text("abc 가").unwrap());
    assert!(shows(&mut app, "숫자"), "받지 않은 글자는 들어가지 않는다");
    assert!(app.text("1a2b3c4d5").unwrap());
    assert!(shows(&mut app, "123"), "세 자까지");
    assert!(!shows(&mut app, "1234"));

    click(&mut app, "하나 더");
    assert!(shows(&mut app, "124"));
    assert_eq!(
        caret(&mut app),
        (x + 27, y),
        "setSelection이 커서를 끝에 둔다"
    );
    press_key(&mut app, keys::DEL);
    press_key(&mut app, keys::DEL);
    click(&mut app, "하나 더");
    assert!(shows(&mut app, "2"));
    click(&mut app, "적기");
    assert_eq!(label(&mut app), " / 숫자 2");
}

/// 여러 줄 입력창: Enter가 줄을 바꾸고, 줄이 늘면 입력창이 커져 아래 뷰들이 밀린다.
/// 너비를 넘는 글은 접힌다.
#[test]
fn multi_line_field_grows_and_wraps() {
    let mut app = open();
    let (x, y) = position(&mut app, "여러 줄");
    let button = position(&mut app, "적기");
    app.click(x + 5, y + 5).unwrap();
    app.text("첫 줄").unwrap();
    assert!(press_key(&mut app, keys::ENTER));
    assert_eq!(caret(&mut app), (x, y + FONT), "둘째 줄의 맨 앞");
    app.text("둘째").unwrap();
    assert_eq!(position(&mut app, "둘째"), (x, y + FONT));
    assert_eq!(position(&mut app, "적기"), (button.0, button.1 + FONT));

    // 줄바꿈 앞에서 Backspace를 누르면 두 줄이 붙는다.
    press_key(&mut app, keys::DPAD_LEFT);
    press_key(&mut app, keys::DPAD_LEFT);
    press_key(&mut app, keys::DEL);
    assert!(shows(&mut app, "첫 줄둘째"));
    assert_eq!(position(&mut app, "적기"), button);

    // 너비(480에서 여백을 뺀 468)를 넘으면 빈칸 뒤에서 접힌다.
    press_key(&mut app, keys::MOVE_END);
    app.text(&" 가나다라마바사아자차".repeat(3)).unwrap();
    let lines: Vec<String> = texts(&mut app)
        .into_iter()
        .filter(|(_, at_x, at_y)| *at_x == x && *at_y >= y && *at_y < y + 3 * FONT)
        .map(|(text, _, _)| text)
        .collect();
    assert_eq!(
        lines,
        [
            "첫 줄둘째 가나다라마바사아자차 가나다라마바사아자차 ",
            "가나다라마바사아자차"
        ]
    );
    assert_eq!(caret(&mut app), (x + 180, y + FONT));

    click(&mut app, "적기");
    assert_eq!(label(&mut app), " / 1줄");
}

/// Ctrl+C(제어 문자 3)는 입력창의 글을 클립보드에 담고, Ctrl+V(22)는 커서 자리에 붙인다.
/// 한 줄 입력창에 붙일 때 줄 바꿈은 빈칸이 되고, 숫자 입력창은 숫자만 받는다.
#[test]
fn copy_and_paste_go_through_the_clipboard() {
    let mut app = open();
    assert!(!app.text("\u{16}").unwrap(), "클립보드가 비어 있다");
    assert!(!app.text("\u{3}").unwrap(), "빈 입력창은 담을 것이 없다");
    app.text("가나").unwrap();
    assert!(app.text("\u{3}").unwrap());
    assert!(app.text("\u{16}").unwrap());
    assert!(shows(&mut app, "가나가나"));
    assert!(shows(&mut app, "4자 (2에서 -0 +2)"));

    // 여러 줄 입력창에서 줄을 바꿔 쓴 글을 담아, 한 줄 입력창에 붙인다.
    let (x, y) = position(&mut app, "여러 줄");
    app.click(x + 5, y + 5).unwrap();
    app.text("12").unwrap();
    press_key(&mut app, keys::ENTER);
    app.text("3a").unwrap();
    assert!(app.text("\u{3}").unwrap());
    assert!(app.text("\u{16}").unwrap());
    assert_eq!(
        position(&mut app, "3a12"),
        (x, y + FONT),
        "줄 바꿈이 그대로 붙는다"
    );

    let (x, y) = position(&mut app, "가나가나");
    app.click(x + 200, y + 5).unwrap();
    assert!(app.text("\u{16}").unwrap());
    assert!(shows(&mut app, "가나가나12 3a"));

    // 숫자 입력창(세 자까지)은 숫자만 받는다.
    let (x, y) = position(&mut app, "숫자");
    app.click(x + 5, y + 5).unwrap();
    assert!(app.text("\u{16}").unwrap());
    assert!(shows(&mut app, "123"));
}

/// "지우기"는 `Editable.clear()`와 `setText("")`로 비운다. 지켜보는 쪽에도 알려진다.
#[test]
fn the_app_can_edit_through_editable() {
    let mut app = open();
    app.text("지울 글").unwrap();
    let (x, y) = position(&mut app, "여러 줄");
    app.click(x + 5, y + 5).unwrap();
    app.text("이것도").unwrap();
    click(&mut app, "지우기");
    for hint in ["여기에 쓰기", "여러 줄"] {
        assert!(shows(&mut app, hint), "{hint}: {:?}", texts(&mut app));
    }
    assert!(shows(&mut app, "0자 (0에서 -4 +0)"));
    click(&mut app, "적기");
    assert_eq!(label(&mut app), "빈 메모");
}

/// 쓰레기 수집을 해도 입력창이 쥔 것들(지켜보는 것, Enter를 받는 것)은 남는다.
#[test]
fn listeners_survive_garbage_collection() {
    let mut app = open();
    app.collect_garbage();
    app.text("하나").unwrap();
    assert!(shows(&mut app, "2자 (0에서 -0 +2)"));
    app.collect_garbage();
    press_key(&mut app, keys::ENTER);
    assert_eq!(label(&mut app), "하나");
}
