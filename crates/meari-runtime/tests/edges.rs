//! 창 가장자리 알림(`OnApplyWindowInsetsListener`), 화면이 자리 잡았을 때·그려지기 직전 알림
//! (`ViewTreeObserver`), 글꼴 치수, 진동, 글자 인코딩 객체를 검증한다
//! (`tests/fixtures/edges.apk`, 소스는 `testapps/edges`).

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const EDGES_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/edges.apk"
);

fn open() -> App {
    App::open_with_manual_clock(EDGES_APK, None).unwrap()
}

/// 화면을 한 번 그리고 글자들과 그 자리를 돌려준다.
fn draw(app: &mut App) -> Vec<(String, i32, i32)> {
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

/// 화면의 글자를 모두 이은 것.
fn joined(texts: &[(String, i32, i32)]) -> String {
    texts
        .iter()
        .map(|(text, _, _)| text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// 이 글자로 시작하는 줄.
fn line(texts: &[(String, i32, i32)], start: &str) -> String {
    texts
        .iter()
        .find(|(text, _, _)| text.starts_with(start))
        .unwrap_or_else(|| panic!("{start}(으)로 시작하는 글자가 없습니다: {texts:?}"))
        .0
        .clone()
}

fn click(app: &mut App, label: &str) {
    let texts = draw(app);
    let (_, x, y) = texts
        .iter()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("{label} 단추가 없습니다: {texts:?}"));
    app.click(x + 2, y + 2).unwrap();
}

#[test]
fn insets_are_told_on_the_next_turn_and_are_empty() {
    let mut app = open();
    // 맡긴 자리에서 바로 부르지 않는다 (폰에서도 화면이 붙은 뒤에 온다).
    assert_eq!(line(&draw(&mut app), "가장자리"), "가장자리: 아직");
    app.tick().unwrap();
    let all = joined(&draw(&mut app));
    assert!(all.contains("가장자리 1번: 0,0,0,0 파인곳 null"), "{all}");
    assert!(all.contains("같은뷰 true"), "{all}");
    // 다시 물으면 한 번 더 알린다.
    click(&mut app, "다시 묻기");
    app.tick().unwrap();
    let all = joined(&draw(&mut app));
    assert!(all.contains("가장자리 2번: 0,0,0,0"), "{all}");
}

#[test]
fn global_layout_is_told_when_the_place_changes() {
    let mut app = open();
    // 처음 그릴 때: onCreate에서는 0이던 너비가 알림에서는 정해져 있다.
    assert_eq!(line(&draw(&mut app), "자리"), "자리 1번: 전 0 지금 120");
    // 자리가 그대로이면 다시 알리지 않는다.
    assert_eq!(line(&draw(&mut app), "자리"), "자리 1번: 전 0 지금 120");
    assert_eq!(line(&draw(&mut app), "자리"), "자리 1번: 전 0 지금 120");
    // 단추를 넓히면 알린다.
    click(&mut app, "넓히기");
    assert_eq!(line(&draw(&mut app), "자리"), "자리 2번: 전 0 지금 160");
    assert_eq!(line(&draw(&mut app), "자리"), "자리 2번: 전 0 지금 160");
}

#[test]
fn pre_draw_is_told_every_frame_until_removed() {
    let mut app = open();
    // 알림에서 바꾼 글자가 바로 그 그리기에 나온다.
    assert_eq!(line(&draw(&mut app), "그리기"), "그리기 직전 1번");
    assert_eq!(line(&draw(&mut app), "그리기"), "그리기 직전 2번");
    assert_eq!(line(&draw(&mut app), "그리기"), "그리기 직전 3번");
    // 세 번째에 스스로 빠졌다.
    assert_eq!(line(&draw(&mut app), "그리기"), "그리기 직전 3번");
    app.collect_garbage();
    assert_eq!(line(&draw(&mut app), "그리기"), "그리기 직전 3번");
}

#[test]
fn font_metrics_charsets_and_small_things() {
    let mut app = open();
    let all = joined(&draw(&mut app));
    // 글꼴 치수: 위는 음수, 아래는 양수, 줄 간격 = 아래 - 위, 크기 20이면 정수로 20.
    assert!(all.contains("truetruetruetrue true 20 2 "), "{all}");
    // "메아리 é"는 UTF-8로 12바이트이고 되돌리면 그대로다. é는 ISO-8859-1로 1바이트.
    assert!(all.contains("12메아리 é1UTF-8false"), "{all}");
    // 테마에는 값이 없고, 다른 앱의 자료도 없다. 예외의 자리 목록은 비어 있다.
    assert!(all.contains(" false 없는자료 00 "), "{all}");
    // 자기 앱을 여는 Intent는 있고 다른 앱의 것은 없다. 창의 속성은 적은 대로 남는다.
    assert!(all.contains("truetrue 1"), "{all}");
}

#[test]
fn vibration_is_accepted_and_noticed() {
    let mut app = open();
    draw(&mut app);
    click(&mut app, "진동");
    let all = joined(&draw(&mut app));
    // 진동 장치는 없다고 답하고, 길이가 0인 진동은 폰에서처럼 받지 않는다.
    assert!(all.contains("진동 있음 false, 0은 안 됨"), "{all}");
    let notices = app.take_notices();
    assert!(
        notices
            .iter()
            .any(|notice| notice.contains("Vibrator.vibrate")),
        "{notices:?}"
    );
}

#[test]
fn observers_survive_collection() {
    let mut app = open();
    draw(&mut app);
    app.tick().unwrap();
    app.collect_garbage();
    click(&mut app, "넓히기");
    app.collect_garbage();
    let texts = draw(&mut app);
    assert_eq!(
        line(&texts, "자리").split(':').nth(1),
        Some(" 전 0 지금 160")
    );
    click(&mut app, "다시 묻기");
    app.collect_garbage();
    app.tick().unwrap();
    let all = joined(&draw(&mut app));
    assert!(all.contains("가장자리 2번"), "{all}");
}
