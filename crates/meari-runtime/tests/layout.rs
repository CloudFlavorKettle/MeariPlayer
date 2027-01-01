//! 화면 XML로 만든 화면을 검증한다 (`tests/fixtures/menu.apk`, 소스는 `testapps/menu`).
//!
//! 화면 파일 읽기, 번호로 뷰 찾기, 겹쳐 놓기·남는 자리 나누기·가운데 정렬, 숨기기,
//! 꺼진 버튼, 어두운 테마, 앱이 만든 뷰, 설정 저장소를 한 앱으로 본다.

use std::path::PathBuf;

use meari_runtime::canvas::{Color, DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::App;

const MENU_APK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/menu.apk");
const WIDTH: i32 = 480;
const HEIGHT: i32 = 360;

/// 테스트마다 따로 쓰는 임시 저장 폴더. 끝나면 지운다.
struct DataDir(PathBuf);

impl DataDir {
    fn new(name: &str) -> DataDir {
        let dir =
            std::env::temp_dir().join(format!("meari-layout-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        DataDir(dir)
    }

    fn open(&self) -> App {
        App::open_in(MENU_APK, Some(&self.0)).unwrap()
    }
}

impl Drop for DataDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 그려진 글자의 왼쪽 위 자리.
fn text_at(canvas: &HeadlessCanvas, wanted: &str) -> (i32, i32) {
    canvas
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } if text == wanted => Some((*x, *y)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{wanted:?}가 그려지지 않았다: {:?}", canvas.texts()))
}

/// 이 글자가 든 버튼의 바탕 사각형.
fn button_of(canvas: &HeadlessCanvas, label: &str) -> Rect {
    let (x, y) = text_at(canvas, label);
    canvas
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect { rect, color }
                if *color == Color(0x5A595B) && rect.contains(x, y) =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label:?}의 버튼 바탕이 없다"))
}

fn click_button(app: &mut App, label: &str) -> bool {
    let (x, y) = button_of(&render(app), label).center();
    app.click(x, y).unwrap()
}

#[test]
fn the_screen_is_built_from_the_layout_file() {
    let data = DataDir::new("built");
    let mut app = data.open();
    assert_eq!(app.title(), "메아리 메뉴");
    let canvas = render(&mut app);
    // 숨겨 둔 "쉬는 중" 화면은 그려지지 않는다.
    assert_eq!(
        canvas.texts(),
        [
            "왼쪽",
            "오른쪽",
            "어서 오세요",
            "시작",
            "센 적 없음",
            "꺼진 버튼",
            "판:",
            // 앱이 만든 뷰(Board)의 생성자가 XML의 속성을 이미 보았다.
            "준비됨"
        ]
    );
}

#[test]
fn a_dark_theme_gives_a_dark_window_and_light_text() {
    let data = DataDir::new("dark");
    let mut app = data.open();
    let canvas = render(&mut app);
    assert_eq!(
        canvas.commands[0],
        DrawCommand::FillRect {
            rect: Rect::new(0, 0, WIDTH, HEIGHT),
            color: Color(0x303030)
        }
    );
    let color_of = |wanted: &str| {
        canvas.commands.iter().find_map(|command| match command {
            DrawCommand::Text { text, color, .. } if text == wanted => Some(*color),
            _ => None,
        })
    };
    assert_eq!(color_of("시작"), Some(Color(0xFFFFFF)));
    // 꺼진 버튼의 글자는 흐리다.
    assert_eq!(color_of("꺼진 버튼"), Some(Color(0x8A8A8A)));
}

#[test]
fn leftover_space_is_shared_by_weight() {
    let data = DataDir::new("weight");
    let mut app = data.open();
    let canvas = render(&mut app);
    // 윗줄의 두 글자는 남는 너비를 1:3으로 나눠 갖고, 글자는 자기 칸의 가운데에 놓인다.
    // 글자 너비: "왼쪽" 36, "오른쪽" 54 (한 글자 18), 둘레 여백 4씩.
    // 남는 너비 480 - 44 - 62 = 374 → 93과 281. 칸은 [0, 137)과 [137, 480).
    assert_eq!(text_at(&canvas, "왼쪽"), ((137 - 36) / 2, 4));
    assert_eq!(text_at(&canvas, "오른쪽"), (137 + (343 - 54) / 2, 4));
    // 그 아래의 판(높이 0, weight 1)이 남은 높이를 모두 갖는다.
    assert!(canvas.commands.contains(&DrawCommand::FillRect {
        rect: Rect::new(0, 26, WIDTH, HEIGHT - 26),
        color: Color(0x223344)
    }));
}

#[test]
fn the_menu_panel_is_centered_over_the_board() {
    let data = DataDir::new("center");
    let mut app = data.open();
    let canvas = render(&mut app);
    let panel = canvas
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::BlendRect { rect, color, alpha } => {
                // 바탕색 #88444488: 비치는 정도가 0x88이다.
                assert_eq!((*color, *alpha), (Color(0x444488), 0x88));
                Some(*rect)
            }
            _ => None,
        })
        .expect("메뉴의 비치는 바탕이 그려져야 한다");
    assert_eq!(panel.x, (WIDTH - panel.width) / 2);
    assert_eq!(panel.y, (HEIGHT - panel.height) / 2);
    // 부모만큼 넓어지려는 버튼들은 가장 넓은 것에 맞춰 같은 너비가 된다.
    let (start, count) = (button_of(&canvas, "시작"), button_of(&canvas, "센 적 없음"));
    assert_eq!(start.width, count.width);
    assert_eq!(start.x, count.x);
    // 바깥 여백 3 + 버튼 바탕의 안쪽 들임 2, 그리고 묶음의 안쪽 여백 10.
    assert_eq!(start.x, panel.x + 10 + 3 + 2);
    assert!(start.height >= 44, "버튼은 최소 높이를 갖는다");
}

#[test]
fn views_can_be_hidden_and_shown() {
    let data = DataDir::new("hide");
    let mut app = data.open();
    assert!(click_button(&mut app, "시작"));
    assert_eq!(
        render(&mut app).texts(),
        ["왼쪽", "오른쪽", "쉬는 중", "돌아가기"]
    );
    assert!(click_button(&mut app, "돌아가기"));
    assert!(render(&mut app).texts().contains(&"어서 오세요"));
}

#[test]
fn hidden_and_disabled_views_do_not_take_clicks() {
    let data = DataDir::new("clicks");
    let mut app = data.open();
    // 꺼진 버튼은 눌리지 않는다.
    assert!(!click_button(&mut app, "꺼진 버튼"));
    assert!(render(&mut app).texts().contains(&"어서 오세요"));
    // 메뉴를 숨긴 뒤, 메뉴의 버튼이 있던 자리를 눌러도 아무 일이 없다.
    let (x, y) = button_of(&render(&mut app), "센 적 없음").center();
    assert!(click_button(&mut app, "시작"));
    assert!(!app.click(x, y).unwrap());
    assert!(click_button(&mut app, "돌아가기"));
    assert!(render(&mut app).texts().contains(&"센 적 없음"));
}

#[test]
fn preferences_survive_a_restart() {
    let data = DataDir::new("prefs");
    {
        let mut app = data.open();
        assert!(click_button(&mut app, "센 적 없음"));
        assert!(click_button(&mut app, "1번 셌음"));
        assert!(render(&mut app).texts().contains(&"2번 셌음"));
    }
    // 폰과 같은 자리, 같은 모양의 파일에 적힌다.
    let file = data
        .0
        .join("dev.meari.menu")
        .join("shared_prefs")
        .join("MenuActivity.xml");
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(
        saved.contains(r#"<int name="count" value="2" />"#),
        "{saved}"
    );
    let mut app = data.open();
    assert!(render(&mut app).texts().contains(&"2번 셌음"));
}

#[test]
fn unused_features_are_noted_not_silently_dropped() {
    let data = DataDir::new("notes");
    let mut app = data.open();
    // 이 앱의 화면에는 모르는 속성이 없고, requestWindowFeature는 창이 맡는다.
    assert_eq!(app.take_notices(), Vec::<String>::new());
}
