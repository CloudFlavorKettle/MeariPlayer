//! 웹 화면(`WebView`)을 검증한다: 앱 안의 문서를 문단들로 풀어 보여 주고, 링크를 따라가고
//! 돌아온다 (`tests/fixtures/web.apk`, 소스는 `testapps/web`).

use meari_runtime::canvas::{Color, DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const WEB_APK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/web.apk");

fn open() -> App {
    let mut app = App::open_with_manual_clock(WEB_APK, None).unwrap();
    settle(&mut app);
    app
}

/// 맡겨 둔 일(문서가 열렸다는 알림은 나중에 온다)을 돌린다.
fn settle(app: &mut App) {
    app.advance(1).unwrap();
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    canvas
}

/// 화면의 글자들과 그 자리.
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

fn find(app: &mut App, wanted: &str) -> Option<(i32, i32)> {
    texts(app)
        .into_iter()
        .find(|(text, _, _)| text == wanted)
        .map(|(_, x, y)| (x, y))
}

fn shows(app: &mut App, wanted: &str) -> bool {
    find(app, wanted).is_some()
}

/// 화면의 글을 모두 이은 것에 그 글이 있는가 (긴 글은 여러 줄로 접혀 그려진다).
fn says(app: &mut App, wanted: &str) -> bool {
    let all: Vec<String> = texts(app).into_iter().map(|(text, _, _)| text).collect();
    all.join(" ").contains(wanted)
}

fn press(app: &mut App, label: &str) {
    let (x, y) = find(app, label).unwrap_or_else(|| panic!("화면에 {label:?}가 없다"));
    assert!(app.click(x + 2, y + 2).unwrap(), "{label}");
    settle(app);
}

#[test]
fn a_document_in_the_app_is_shown_as_paragraphs() {
    let mut app = open();
    // 제목과, 문서가 열리는 동안 앱이 들은 것.
    assert!(shows(&mut app, "제목: 메아리 도움말"));
    assert!(shows(&mut app, "일: 시작 끝(index.html)"));

    let all = texts(&mut app);
    let order: Vec<&str> = all.iter().map(|(text, _, _)| text.as_str()).collect();
    let from = order.iter().position(|text| *text == "도움말").unwrap();
    assert_eq!(
        order[from..],
        [
            "도움말",
            "이 문서는 앱 안에 들어 있습니다 & 글만",
            "읽습니다.",
            "• 첫째 항목",
            "• 둘째 문서로",
            "3. 셋",
            "4. 넷",
            "빨간 가운데 글",
            "[없는 그림]",
            "앱에게 말하기",
            "여기에는 문서와 바깥 주소가 있습니다.",
            "그대로",
            "  두는 글",
        ]
    );
    // 스크립트와 스타일시트의 글은 보이지 않는다.
    assert!(!order
        .iter()
        .any(|text| text.contains("스크립트") || text.contains("font-family")));
    // 가운데 맞춘 글은 왼쪽 끝에 있지 않다.
    assert!(find(&mut app, "빨간 가운데 글").unwrap().0 > 100);

    let canvas = render(&mut app);
    // 문서가 정한 바탕색, 글자색, 그리고 앱 안의 그림.
    assert!(canvas.commands.iter().any(|command| matches!(
        command,
        DrawCommand::FillRect { color, .. } if *color == Color(0xFFFDE7)
    )));
    assert!(canvas.commands.iter().any(|command| matches!(
        command,
        DrawCommand::Text { text, color, .. }
            if text == "빨간 가운데 글" && *color == Color(0xC62828)
    )));
    assert!(canvas.commands.iter().any(|command| matches!(
        command,
        DrawCommand::Image { image, .. } if image.width() == 12 && image.height() == 12
    )));
}

#[test]
fn links_lead_to_other_documents_and_back() {
    let mut app = open();
    press(&mut app, "• 둘째 문서로");
    assert!(shows(&mut app, "제목: 둘째"));
    assert!(shows(&mut app, "일: 시작 끝(second.html)"));
    assert!(shows(&mut app, "둘째 문서") && !shows(&mut app, "도움말"));
    // 인용한 글은 들여 쓴다.
    assert!(find(&mut app, "인용한 글").unwrap().0 > find(&mut app, "둘째 문서").unwrap().0);

    // 상대 주소("../index.html")로 처음 문서에 간다.
    press(&mut app, "처음으로");
    assert!(shows(&mut app, "도움말") && shows(&mut app, "제목: 메아리 도움말"));

    // 지나온 문서로 돌아간다: 둘째, 처음, 그리고 더는 없다.
    press(&mut app, "뒤로");
    assert!(shows(&mut app, "둘째 문서"));
    press(&mut app, "뒤로");
    assert!(shows(&mut app, "도움말"));
    press(&mut app, "뒤로");
    assert!(shows(&mut app, "일: 시작 끝(index.html) 처음"));
}

#[test]
fn the_app_can_take_over_a_link() {
    let mut app = open();
    press(&mut app, "앱에게 말하기");
    assert!(says(
        &mut app,
        "일: 시작 끝(index.html) 앱이 받음(app://hello?x=1)"
    ));
    // 문서는 그대로다.
    assert!(shows(&mut app, "도움말"));
}

#[test]
fn what_cannot_be_opened_is_an_error_page() {
    let mut app = open();
    press(&mut app, "• 둘째 문서로");
    press(&mut app, "없는 문서");
    assert!(shows(&mut app, "이 페이지를 열 수 없습니다"));
    assert!(shows(&mut app, "일: 시작 오류-14 끝(nowhere.html)"));
    press(&mut app, "뒤로");
    assert!(shows(&mut app, "둘째 문서"));

    // 링크가 여럿인 문단을 누르면 어느 것인지 묻는다. 인터넷 주소는 열지 못한다고 알린다.
    press(&mut app, "뒤로");
    app.take_notices();
    press(&mut app, "여기에는 문서와 바깥 주소가 있습니다.");
    assert!(shows(&mut app, "문서") && shows(&mut app, "바깥 주소"));
    press(&mut app, "바깥 주소");
    assert!(shows(&mut app, "이 페이지를 열 수 없습니다"));
    assert!(says(
        &mut app,
        "메아리의 웹 화면은 인터넷에 연결하지 않습니다."
    ));
    assert!(shows(&mut app, "일: 시작 오류-2 끝()"));
    let notices = app.take_notices();
    assert!(
        notices.iter().any(|notice| notice.contains("인터넷 주소")),
        "{notices:?}"
    );
}

#[test]
fn the_app_can_give_the_text_itself_and_change_its_size() {
    let mut app = open();
    press(&mut app, "글 넣기");
    assert!(shows(&mut app, "넣은 글") && shows(&mut app, "a < b"));
    let gap = |app: &mut App| find(app, "a < b").unwrap().1 - find(app, "넣은 글").unwrap().1;
    let before = gap(&mut app);
    press(&mut app, "크게");
    assert!(gap(&mut app) > before + 10, "{before} → {}", gap(&mut app));
    // 넣은 글에서도 뒤로 가면 앞 문서다.
    press(&mut app, "뒤로");
    assert!(shows(&mut app, "도움말"));
}

#[test]
fn the_web_view_survives_garbage_collection() {
    let mut app = open();
    app.collect_garbage().unwrap();
    press(&mut app, "• 둘째 문서로");
    app.collect_garbage().unwrap();
    press(&mut app, "뒤로");
    app.collect_garbage().unwrap();
    assert!(shows(&mut app, "도움말"));
    app.close().unwrap();
}
