//! 대화 상자, 잠깐 뜨는 알림, 설정 화면, 서로 맞춰 놓는 배치, 밀어 보는 뷰를 검증한다
//! (`tests/fixtures/settings.apk`, 소스는 `testapps/settings`).

use std::path::{Path, PathBuf};

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::{keys, App, Touch};

const SETTINGS_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/settings.apk"
);
const WIDTH: i32 = 480;
const HEIGHT: i32 = 360;

/// 테스트마다 따로 쓰는 빈 저장 폴더.
fn data_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("meari-settings-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn open(data: &Path) -> App {
    let mut app = App::open_with_manual_clock(SETTINGS_APK, Some(data)).unwrap();
    render(&mut app);
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면에 보이는 글자들과 그 자리 (왼쪽, 위). 그리는 곳이 좁혀져 있는 동안(밀어 보는 뷰의
/// 안쪽) 그 밖에 놓인 글자는 보이지 않으므로 뺀다.
fn visible(app: &mut App) -> Vec<(String, i32, i32)> {
    let mut clip: Option<Rect> = None;
    let mut found = Vec::new();
    for command in &render(app).commands {
        match command {
            DrawCommand::Clip { rect } => clip = *rect,
            DrawCommand::Text { text, x, y, .. }
                if clip.is_none_or(|clip| clip.contains(*x, *y)) =>
            {
                found.push((text.clone(), *x, *y));
            }
            _ => {}
        }
    }
    found
}

fn texts(app: &mut App) -> Vec<String> {
    visible(app).into_iter().map(|(text, _, _)| text).collect()
}

fn shows(app: &mut App, wanted: &str) -> bool {
    texts(app).iter().any(|text| text == wanted)
}

/// 글자가 그려진 자리 (왼쪽, 위). 같은 글자가 여럿이면 마지막(맨 위에 그려진) 것.
fn position(app: &mut App, wanted: &str) -> (i32, i32) {
    let found = visible(app)
        .into_iter()
        .rev()
        .find(|(text, _, _)| text == wanted);
    match found {
        Some((_, x, y)) => (x, y),
        None => panic!("화면에 {wanted:?}가 없다: {:?}", texts(app)),
    }
}

/// 그 글자를 누른다. 앱이 처리했으면 `true`.
fn press(app: &mut App, wanted: &str) -> bool {
    let (x, y) = position(app, wanted);
    let handled = app.click(x + 2, y + 2).unwrap();
    render(app);
    handled
}

fn back(app: &mut App) {
    app.key(true, keys::BACK, 0).unwrap();
    app.key(false, keys::BACK, 0).unwrap();
    render(app);
}

/// 화면을 어둡게 덮은 것(대화 상자가 떠 있다는 표시)이 있는가.
fn dimmed(app: &mut App) -> bool {
    render(app).commands.iter().any(|command| {
        matches!(command, DrawCommand::BlendRect { rect, .. } if *rect == Rect::new(0, 0, WIDTH, HEIGHT))
    })
}

/// 첫 화면의 상태 글자 (가운데의 큰 글자).
fn status(app: &mut App) -> String {
    let found = render(app)
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::Text {
                text, font_px: 24, ..
            } => Some(text.clone()),
            _ => None,
        });
    found.expect("상태 글자")
}

/// RelativeLayout: 부모의 모서리, 가운데, 형제의 옆·위·아래에 맞춰 놓인다.
#[test]
fn views_are_placed_relative_to_the_parent_and_each_other() {
    let mut app = open(&data_dir("layout"));
    let canvas = render(&mut app);
    let text = |wanted: &str| {
        canvas
            .commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::Text { text, x, y, .. } if text == wanted => Some((*x, *y)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{wanted}"))
    };
    // 글자 너비는 한글 한 자가 글자 높이만큼이다 (HeadlessCanvas의 규칙).
    // 왼쪽 위의 단추, 그 오른쪽에 붙은 단추, 오른쪽 위의 단추.
    let ask = text("묻기");
    let pick = text("고르기");
    let toast = text("알림");
    assert_eq!(ask, (16, 15));
    assert_eq!(
        pick,
        (ask.0 + 36 + 32, ask.1),
        "묻기의 오른쪽에 붙고 위가 맞는다"
    );
    assert_eq!(toast, (WIDTH - 16 - 36, 15), "오른쪽 끝");
    // 가운데의 글자와 그 아래에 같은 너비로 놓인 줄.
    let status = text("대기");
    assert_eq!(status.0, (WIDTH - 48) / 2);
    let line = canvas.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect { rect, color } if color.0 == 0x00796B => Some(*rect),
        _ => None,
    });
    let line = line.expect("가운데 글자 아래의 줄");
    assert_eq!((line.x, line.width, line.height), (status.0 - 4, 48 + 8, 3));
    assert!(line.y > status.1 + 24, "글자 아래에 있다");
    // 아래 가운데의 단추와 그 위의 글자.
    let settings = text("설정");
    assert_eq!(settings, ((WIDTH - 36) / 2, HEIGHT - 48 + 15));
    let values = text("소리 끔, 난이도 ?, 판 ?");
    assert!(values.1 + 18 + 4 <= HEIGHT - 48, "설정 단추 위에 있다");
}

/// 번호로 부르는 대화 상자: 단추, 바깥 누르기, 뒤로 가기. 떠 있는 동안에는 뒤의 화면이
/// 입력을 받지 않는다.
#[test]
fn alert_dialog_asks_and_reports_the_answer() {
    let mut app = open(&data_dir("ask"));
    assert!(!dimmed(&mut app));
    assert!(press(&mut app, "묻기"));
    assert!(dimmed(&mut app));
    for wanted in ["묻기 1번째", "다시 시작할까요?", "예", "아니오"] {
        assert!(shows(&mut app, wanted), "{wanted}: {:?}", texts(&mut app));
    }
    // 뒤에 깔린 화면의 단추는 눌리지 않는다. 대화 상자 바깥을 누른 것이 되어 취소된다.
    let (x, y) = position(&mut app, "알림");
    app.click(x, y).unwrap();
    assert!(!dimmed(&mut app));
    assert!(!shows(&mut app, "안녕하세요"), "뒤의 단추가 눌렸다");
    assert_eq!(status(&mut app), "대답 안 함");

    // 같은 대화 상자가 다시 쓰인다 (onPrepareDialog가 제목을 바꾼다).
    press(&mut app, "묻기");
    assert!(shows(&mut app, "묻기 2번째"));
    assert!(press(&mut app, "예"));
    assert!(!dimmed(&mut app));
    assert_eq!(status(&mut app), "다시 시작함 (-1)");

    press(&mut app, "묻기");
    press(&mut app, "아니오");
    assert_eq!(status(&mut app), "그대로 둠 (-2)");

    // 뒤로 가기는 대화 상자만 닫는다. 화면은 남는다.
    press(&mut app, "묻기");
    back(&mut app);
    assert!(!dimmed(&mut app));
    assert_eq!(status(&mut app), "대답 안 함");
    assert!(!app.wants_to_close());
}

/// 목록에서 하나를 고르는 대화 상자.
#[test]
fn list_dialog_picks_an_item() {
    let mut app = open(&data_dir("pick"));
    press(&mut app, "고르기");
    for wanted in ["색 고르기", "빨강", "파랑", "초록"] {
        assert!(shows(&mut app, wanted), "{wanted}");
    }
    assert!(press(&mut app, "파랑"));
    assert!(!dimmed(&mut app));
    assert_eq!(status(&mut app), "파랑");
}

/// 잠깐 뜨는 알림은 2초 뒤에 사라진다.
#[test]
fn toast_appears_and_goes_away() {
    let mut app = open(&data_dir("toast"));
    press(&mut app, "알림");
    assert!(shows(&mut app, "안녕하세요"));
    assert!(!dimmed(&mut app), "알림은 화면을 가리지 않는다");
    app.advance(1900).unwrap();
    assert!(shows(&mut app, "안녕하세요"));
    app.advance(200).unwrap();
    assert!(app.needs_redraw());
    assert!(!shows(&mut app, "안녕하세요"));
    // 떠 있는 동안에도 뒤의 화면은 그대로 눌린다.
    press(&mut app, "알림");
    assert!(press(&mut app, "고르기"));
    assert!(shows(&mut app, "색 고르기"));
}

/// 설정 화면: 항목을 눌러 값을 바꾸면 설정 저장소에 적히고, 앱이 그 값을 읽는다.
#[test]
fn preference_screen_changes_and_saves_values() {
    let data = data_dir("prefs");
    let mut app = open(&data);
    assert!(
        shows(&mut app, "소리 끔, 난이도 ?, 판 ?"),
        "아직 저장된 값이 없다"
    );
    press(&mut app, "설정");
    for wanted in [
        "놀이",
        "소리",
        "효과음을 낸다",
        "난이도",
        "판 수",
        "시간 제한",
    ] {
        assert!(shows(&mut app, wanted), "{wanted}: {:?}", texts(&mut app));
    }
    // 처음 값은 XML의 기본값이다.
    let row = |app: &mut App, title: &str| {
        let (_, y) = position(app, title);
        let canvas = render(app);
        let state = canvas.commands.iter().find_map(|command| match command {
            DrawCommand::Text { text, x, y: at, .. } if *x > WIDTH / 2 && (*at - y).abs() < 20 => {
                Some(text.clone())
            }
            _ => None,
        });
        state.unwrap_or_default()
    };
    assert_eq!(row(&mut app, "소리"), "켜짐");
    assert_eq!(row(&mut app, "난이도"), "보통");
    assert_eq!(row(&mut app, "판 수"), "3");
    assert_eq!(row(&mut app, "시간 제한"), "꺼짐");

    // 켜고 끄기.
    assert!(press(&mut app, "소리"));
    assert_eq!(row(&mut app, "소리"), "꺼짐");

    // 하나 고르기: 지금 값에 표시가 있고, 고르면 닫힌다.
    press(&mut app, "난이도");
    assert!(dimmed(&mut app));
    assert!(shows(&mut app, "난이도 고르기"));
    assert!(shows(&mut app, "(●) 보통"));
    press(&mut app, "(  ) 어려움");
    assert!(!dimmed(&mut app));
    assert_eq!(row(&mut app, "난이도"), "어려움");

    // 글자 적기: 키보드로 지우고 적는다. 숫자만 받는다.
    press(&mut app, "판 수");
    assert!(shows(&mut app, "3_"));
    for (code, expected) in [
        (keys::DEL, "_"),
        (keys::A, "_"),
        (keys::DIGIT_0 + 7, "7_"),
        (keys::DIGIT_0 + 2, "72_"),
        (keys::DEL, "7_"),
    ] {
        app.key(true, code, 0).unwrap();
        app.key(false, code, 0).unwrap();
        assert!(
            shows(&mut app, expected),
            "{expected}: {:?}",
            texts(&mut app)
        );
    }
    press(&mut app, "확인");
    assert!(!dimmed(&mut app));
    assert_eq!(row(&mut app, "판 수"), "7");
    // 취소하면 바뀌지 않는다.
    press(&mut app, "판 수");
    app.key(true, keys::DIGIT_0 + 9, 0).unwrap();
    press(&mut app, "취소");
    assert_eq!(row(&mut app, "판 수"), "7");

    // 다른 항목에 기대는 항목: 그 항목이 꺼져 있으면 눌리지 않는다.
    assert!(!press(&mut app, "제한 시간(초)"));
    assert!(!dimmed(&mut app));
    press(&mut app, "시간 제한");
    assert!(press(&mut app, "제한 시간(초)"));
    assert!(dimmed(&mut app));
    press(&mut app, "취소");

    // 뒤로 가면 첫 화면이 저장된 값을 다시 읽는다.
    back(&mut app);
    assert!(
        shows(&mut app, "소리 끔, 난이도 hard, 판 7, 60초"),
        "{:?}",
        texts(&mut app)
    );
    app.close().unwrap();

    // 폰과 같은 자리에 같은 모양으로 적힌다.
    let file = data.join("dev.meari.settings/shared_prefs/dev.meari.settings_preferences.xml");
    let saved = std::fs::read_to_string(&file).unwrap();
    for line in [
        "<boolean name=\"sound\" value=\"false\" />",
        "<string name=\"level\">hard</string>",
        "<string name=\"rounds\">7</string>",
        "<boolean name=\"timed\" value=\"true\" />",
        "<string name=\"seconds\">60</string>",
    ] {
        assert!(saved.contains(line), "{line}: {saved}");
    }

    // 다시 켜도 그대로다.
    let mut app = open(&data);
    assert!(shows(&mut app, "소리 끔, 난이도 hard, 판 7, 60초"));
    press(&mut app, "설정");
    assert_eq!(row(&mut app, "난이도"), "어려움");
    let _ = std::fs::remove_dir_all(&data);
}

/// ScrollView: 넘치는 내용은 휠이나 끌기로 밀어서 본다. 보이지 않는 곳은 그려지지도,
/// 눌리지도 않는다.
#[test]
fn long_content_scrolls_by_wheel_and_by_dragging() {
    let data = data_dir("scroll");
    let mut app = open(&data);
    press(&mut app, "설정");
    assert!(shows(&mut app, "놀이"));
    assert!(
        !shows(&mut app, "이 앱은"),
        "맨 아래 항목은 아직 화면 밖이다"
    );
    // 그리는 곳이 화면(ScrollView의 자리)으로 좁혀져 있다.
    let clipped = render(&mut app).commands.iter().any(|command| {
        matches!(command, DrawCommand::Clip { rect: Some(rect) } if *rect == Rect::new(0, 0, WIDTH, HEIGHT))
    });
    assert!(clipped);

    // 휠: 아래로 굴리면 내용이 올라온다. 끝에서 멈춘다.
    let before = position(&mut app, "판 수");
    assert!(app.wheel(100, 100, 48).unwrap());
    let after = position(&mut app, "판 수");
    assert_eq!((after.0, after.1), (before.0, before.1 - 48));
    assert!(app.wheel(100, 100, 10_000).unwrap());
    assert!(shows(&mut app, "이 앱은"));
    assert!(!shows(&mut app, "놀이"), "맨 위는 화면 밖으로 나갔다");
    let bottom = position(&mut app, "이 앱은");
    app.wheel(100, 100, 500).unwrap();
    assert_eq!(
        position(&mut app, "이 앱은"),
        bottom,
        "끝을 넘어가지 않는다"
    );

    // 끌기: 손가락을 따라 움직이고, 끌다 떼는 것은 클릭이 아니다.
    let (x, y) = position(&mut app, "첫째");
    app.touch(Touch::Down, x, y).unwrap();
    app.touch(Touch::Move, x, y + 30).unwrap();
    app.touch(Touch::Move, x, y + 70).unwrap();
    assert_eq!(position(&mut app, "첫째"), (x, y + 70));
    app.touch(Touch::Up, x, y + 70).unwrap();
    assert!(!dimmed(&mut app));
    // 조금 움직인 것은 클릭이다.
    app.wheel(100, 100, 10_000).unwrap();
    let (x, y) = position(&mut app, "이 앱은");
    app.touch(Touch::Down, x, y).unwrap();
    app.touch(Touch::Move, x + 3, y + 3).unwrap();
    app.touch(Touch::Up, x + 3, y + 3).unwrap();

    // 화면 XML로 채운 대화 상자. 글이 길어 대화 상자 안에서 밀어 본다.
    assert!(dimmed(&mut app));
    assert!(shows(&mut app, "메아리 설정 1.0"));
    assert!(shows(&mut app, "1번째 줄"));
    assert!(!shows(&mut app, "30번째 줄"));
    let (x, y) = position(&mut app, "1번째 줄");
    // 대화 상자 밖에서 굴리면 (뒤의 목록은) 밀리지 않는다.
    assert!(!app.wheel(5, 5, 100).unwrap());
    assert!(app.wheel(x, y + 40, 10_000).unwrap());
    assert!(shows(&mut app, "30번째 줄"));
    assert!(!shows(&mut app, "1번째 줄"));
    // 쓰레기 수집을 해도 떠 있는 대화 상자는 남는다.
    app.collect_garbage();
    assert!(shows(&mut app, "30번째 줄"));
    back(&mut app);
    assert!(!dimmed(&mut app));
    assert!(shows(&mut app, "이 앱은"), "설정 화면은 남아 있다");
    back(&mut app);
    assert!(shows(&mut app, "설정"));
    let _ = std::fs::remove_dir_all(&data);
}

/// 대화 상자를 띄운 화면이 닫히면 대화 상자도 사라지고, 객체들은 쓰레기 수집으로 지워진다.
#[test]
fn dialogs_go_away_with_their_screen() {
    let data = data_dir("close");
    let mut app = open(&data);
    press(&mut app, "설정");
    app.wheel(100, 100, 10_000).unwrap();
    press(&mut app, "이 앱은");
    assert!(dimmed(&mut app));
    app.collect_garbage();
    let with_dialog = app.memory().objects;
    // 대화 상자가 뒤로 가기를 먼저 받아 닫히고, 다음 뒤로 가기가 화면을 닫는다.
    back(&mut app);
    back(&mut app);
    assert!(!dimmed(&mut app));
    assert!(shows(&mut app, "대기"));
    app.collect_garbage();
    assert!(
        app.memory().objects + 50 < with_dialog,
        "닫은 화면과 대화 상자의 뷰들이 지워져야 한다: {} → {}",
        with_dialog,
        app.memory().objects
    );
    let _ = std::fs::remove_dir_all(&data);
}
