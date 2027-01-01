//! 목록, 켜고 끄는 단추, 막대, 고르는 상자, 그림, 도형 바탕, 스타일, 옵션 메뉴, 클립보드,
//! 뒤에서 하는 일을 검증한다 (`tests/fixtures/widgets.apk`, 소스는 `testapps/widgets`).

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::{keys, App, Touch};

const WIDGETS_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/widgets.apk"
);
const WIDTH: i32 = 480;
const HEIGHT: i32 = 640;

fn open() -> App {
    let mut app = App::open_with_manual_clock(WIDGETS_APK, None).unwrap();
    // 목록은 항목들을 다음 차례에 채운다.
    app.advance(1).unwrap();
    render(&mut app);
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면에 보이는 글자들과 그 자리. 잘려서 보이지 않는 것은 뺀다.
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

/// 그 글자를 누른다.
fn press(app: &mut App, wanted: &str) {
    let (x, y) = position(app, wanted);
    assert!(app.click(x + 2, y + 2).unwrap(), "{wanted}를 받지 않았다");
    app.advance(1).unwrap();
    render(app);
}

/// 맨 위의 상태 글자.
fn status(app: &mut App) -> String {
    let first = render(app)
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::Text { text, y, .. } if *y < 30 => Some(text.clone()),
            _ => None,
        });
    first.unwrap_or_default()
}

fn menu(app: &mut App) {
    app.key(true, keys::MENU, 0).unwrap();
    app.key(false, keys::MENU, 0).unwrap();
    render(app);
}

/// 매니페스트에 적힌 앱 클래스의 onCreate가 첫 화면보다 먼저 불린다.
#[test]
fn the_application_class_starts_before_the_first_screen() {
    let mut app = open();
    assert_eq!(status(&mut app), "앱 준비됨");
}

/// 켜고 끄는 단추들: 누르면 바뀌고 앱에 알린다. 라디오 단추는 하나만 켜진다.
#[test]
fn compound_buttons_toggle_and_tell_the_app() {
    let mut app = open();
    press(&mut app, "알림 받기");
    assert_eq!(status(&mut app), "알림: 켜짐");
    press(&mut app, "알림 받기");
    assert_eq!(status(&mut app), "알림: 꺼짐");

    // 켜고 끄는 단추는 상태에 따라 글자가 바뀐다.
    press(&mut app, "쉼");
    assert_eq!(status(&mut app), "상태: 일함");
    press(&mut app, "일함");
    assert_eq!(status(&mut app), "상태: 쉼");

    press(&mut app, "크게");
    assert_eq!(status(&mut app), "크기: 크게");
    // 이미 켜진 것을 다시 눌러도 꺼지지 않고, 알림도 없다.
    press(&mut app, "알림 받기");
    press(&mut app, "크게");
    assert_eq!(status(&mut app), "알림: 켜짐");
    press(&mut app, "작게");
    assert_eq!(status(&mut app), "크기: 작게");
}

/// 목록: 항목이 보이고, 누르면 몇 번째인지 알린다. 어댑터가 바뀌면 다시 그린다.
#[test]
fn a_list_shows_its_items_and_reports_clicks() {
    let mut app = open();
    for fruit in ["사과", "배", "감"] {
        assert!(texts(&mut app).iter().any(|text| text == fruit), "{fruit}");
    }
    press(&mut app, "배");
    assert_eq!(status(&mut app), "3개 가운데 배");

    // 화면 XML로 줄을 만들어 넣고(LayoutInflater), 목록에도 항목을 더한다.
    press(&mut app, "줄 더하기");
    assert!(texts(&mut app).iter().any(|text| text == "줄 1"));
    press(&mut app, "귤");
    assert_eq!(status(&mut app), "4개 가운데 귤");
}

/// 길게 누르기: 오래 누르고 있다가 떼거나 (창에서는) 마우스 오른쪽 단추를 누른다.
#[test]
fn a_long_press_is_not_a_click() {
    let mut app = open();
    let (x, y) = position(&mut app, "감");
    assert!(app.long_click(x + 2, y + 2).unwrap());
    assert_eq!(status(&mut app), "길게: 감");

    let (x, y) = position(&mut app, "사과");
    app.touch(Touch::Down, x + 2, y + 2).unwrap();
    app.advance(600).unwrap();
    assert!(app.touch(Touch::Up, x + 2, y + 2).unwrap());
    assert_eq!(status(&mut app), "길게: 사과");
    // 길게 누름을 받는 것이 없는 뷰는 오래 눌러도 클릭이다.
    let (x, y) = position(&mut app, "알림 받기");
    app.touch(Touch::Down, x + 2, y + 2).unwrap();
    app.advance(600).unwrap();
    app.touch(Touch::Up, x + 2, y + 2).unwrap();
    assert_eq!(status(&mut app), "알림: 켜짐");
}

/// 막대를 끌면 값이 바뀌고, 그 값을 진행 막대에도 보여 준다.
#[test]
fn dragging_the_seek_bar_changes_its_value() {
    let mut app = open();
    // 막대는 "작게"·"크게" 줄 바로 아래에 가로로 길게 놓여 있다.
    let (_, radio_y) = position(&mut app, "작게");
    let y = radio_y + 42;
    assert!(app.touch(Touch::Down, 40, y).unwrap());
    app.touch(Touch::Move, WIDTH - 12, y).unwrap();
    app.touch(Touch::Up, WIDTH - 12, y).unwrap();
    assert_eq!(status(&mut app), "값: 10 (손으로)");
    assert!(app.touch(Touch::Down, 10, y).unwrap());
    app.touch(Touch::Up, 10, y).unwrap();
    assert_eq!(status(&mut app), "값: 0 (손으로)");
}

/// 고르는 상자: 누르면 항목들이 대화 상자로 뜨고, 고르면 닫히며 앱에 알린다.
#[test]
fn a_spinner_opens_a_list_to_choose_from() {
    let mut app = open();
    assert!(texts(&mut app).iter().any(|text| text == "빨강"));
    press(&mut app, "빨강");
    assert!(texts(&mut app).iter().any(|text| text.contains("파랑")));
    let (x, y) = visible(&mut app)
        .into_iter()
        .find(|(text, _, _)| text.contains("파랑"))
        .map(|(_, x, y)| (x, y))
        .unwrap();
    app.click(x + 30, y + 2).unwrap();
    assert_eq!(status(&mut app), "색: 파랑");
    assert!(texts(&mut app).iter().any(|text| text == "파랑"));
    assert!(!texts(&mut app).iter().any(|text| text.contains("초록")));
}

/// 그림 파일(PNG)과 리소스의 값들: 그림의 크기와 점의 색, 정수 배열, 크기, 판 이름.
#[test]
fn pictures_and_resource_values_are_read() {
    let mut app = open();
    // 그림은 빨간 동그라미다: 화면에 그 색의 점이 있어야 한다.
    let red = render(&mut app)
        .commands
        .iter()
        .any(|command| match command {
            DrawCommand::Image { image, .. } if image.width() == 32 && image.height() == 32 => {
                image.pixel(16, 4) == Some(0xFFDC_2828) && image.pixel(0, 0) == Some(0)
            }
            _ => false,
        });
    assert!(red, "그림이 그려지지 않았다");
    press(&mut app, "배지");
    assert_eq!(
        status(&mut app),
        "그림 32x32 점 ffdc2828 단계 10 여백 6 판 1.2"
    );
}

/// 스타일과 도형 바탕: 단추가 스타일대로 화면 너비를 채우고, 둥근 도형이 바탕에 그려진다.
#[test]
fn styles_and_shape_backgrounds_are_applied() {
    let mut app = open();
    let canvas = render(&mut app);
    let (_, badge_y) = position(&mut app, "배지");
    let backdrop = canvas.commands.iter().find_map(|command| match command {
        DrawCommand::Image { image, y, .. }
            if image.width() == WIDTH - 16 && (*y..*y + image.height()).contains(&badge_y) =>
        {
            Some(image.clone())
        }
        _ => None,
    });
    let backdrop = backdrop.expect("단추의 바탕 그림");
    // 가운데는 칠한 색, 모서리는 둥글어서 비어 있다.
    assert_eq!(
        backdrop.pixel(backdrop.width() / 2, backdrop.height() / 2),
        Some(0xFF3F_51B5)
    );
    assert_eq!(backdrop.pixel(0, 0), Some(0));
    // 글자는 스타일의 크기(20)와 색(흰색)이다.
    let styled = canvas.commands.iter().any(|command| {
        matches!(command, DrawCommand::Text { text, font_px: 20, color, .. }
            if text == "배지" && color.0 == 0xFFFFFF)
    });
    assert!(styled);
}

/// 선으로 적은 그림(vector): 네모는 그대로, 묶음 안의 둥근 선은 옮겨진 자리에 칠해진다.
#[test]
fn a_vector_picture_is_filled_from_its_paths() {
    let mut app = open();
    let canvas = render(&mut app);
    let found = canvas.commands.iter().any(|command| match command {
        DrawCommand::Image { image, .. } if image.width() == 24 && image.height() == 24 => {
            image.pixel(6, 6) == Some(0xFF20_60C0)
                && image.pixel(18, 12) == Some(0xFFC0_2020)
                && image.pixel(18, 15) == Some(0xFFC0_2020)
                && image.pixel(18, 3) == Some(0)
                && image.pixel(22, 22) == Some(0)
                && image.pixel(14, 4) == Some(0)
        }
        _ => false,
    });
    assert!(found, "벡터 그림이 그려지지 않았다");
}

/// 옵션 메뉴: 메뉴 키로 열고, 항목을 고르면 앱에 알린다. 숨긴 항목은 보이지 않고, 딸린
/// 메뉴는 한 번 더 열린다. 복사한 글자는 붙여 넣을 수 있다.
#[test]
fn the_options_menu_opens_with_the_menu_key() {
    let mut app = open();
    menu(&mut app);
    let shown = texts(&mut app);
    for item in ["복사", "붙여넣기", "더 보기", "지우기"] {
        assert!(shown.iter().any(|text| text == item), "{item}: {shown:?}");
    }
    assert!(!shown.iter().any(|text| text == "숨김"));
    press(&mut app, "복사");
    assert_eq!(status(&mut app), "복사함");

    menu(&mut app);
    press(&mut app, "붙여넣기");
    assert_eq!(status(&mut app), "붙임: 앱 준비됨");

    menu(&mut app);
    press(&mut app, "더 보기");
    press(&mut app, "이 앱은");
    assert_eq!(status(&mut app), "이 앱은 부품 검사용");
}

/// 뒤에서 하는 일(AsyncTask): 다른 스레드가 계산하고 결과는 화면 스레드에서 보여 준다.
#[test]
fn an_async_task_finishes_on_the_main_thread() {
    let mut app = open();
    press(&mut app, "계산");
    app.advance(50).unwrap();
    assert_eq!(status(&mut app), "합: 5050");
}

/// 코드로 바꾼 크기(LayoutParams)가 배치에 반영된다.
#[test]
fn layout_params_changed_in_code_take_effect() {
    let mut app = open();
    let width_of = |app: &mut App| {
        let (x, _) = position(app, "넓히기");
        render(app)
            .commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::FillRect { rect, .. }
                    if rect.contains(x, rect.y + 1) && rect.width < 300 =>
                {
                    Some(rect.width)
                }
                _ => None,
            })
            .expect("단추의 바탕")
    };
    assert!(width_of(&mut app) < 120);
    press(&mut app, "넓히기");
    assert_eq!(status(&mut app), "너비: 200");
    // 단추의 바탕은 뷰보다 양쪽으로 2픽셀씩 안쪽에 그려진다.
    assert_eq!(width_of(&mut app), 196);
}

/// 수집이 돌아도 부품들이 쥔 것(처리기, 어댑터, 메뉴, 그림)이 남아 있다.
#[test]
fn widgets_survive_garbage_collection() {
    let mut app = open();
    menu(&mut app);
    app.key(true, keys::BACK, 0).unwrap();
    app.key(false, keys::BACK, 0).unwrap();
    app.collect_garbage();
    press(&mut app, "알림 받기");
    assert_eq!(status(&mut app), "알림: 켜짐");
    app.collect_garbage();
    press(&mut app, "감");
    assert_eq!(status(&mut app), "3개 가운데 감");
    menu(&mut app);
    app.collect_garbage();
    press(&mut app, "지우기");
    assert_eq!(status(&mut app), "");
}
