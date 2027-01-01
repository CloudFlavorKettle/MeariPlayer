//! 앱이 직접 그리는 화면을 검증한다 (`tests/fixtures/draw.apk`, 소스는 `testapps/draw`).
//!
//! 위쪽은 `onDraw`로 그리는 뷰이고 그 아래는 게임처럼 Canvas를 빌려 그리는 SurfaceView다.
//! 앱이 도형을 정해진 자리에 그려 두었으므로, 그 자리의 점 색을 하나씩 확인한다.

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::pixmap::Pixmap;
use meari_runtime::App;

const DRAW_APK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/draw.apk");
const WIDTH: i32 = 480;
const HEIGHT: i32 = 360;
/// 위쪽 뷰(Picture)의 높이와 바탕색.
const PICTURE_HEIGHT: i32 = 120;
const PICTURE_BACKGROUND: u32 = 0xFF10_2030;
/// 아래 버튼의 높이.
const BUTTON_HEIGHT: i32 = 48;
const STAGE_BACKGROUND: u32 = 0xFF00_3300;
const WHITE: u32 = 0xFFFF_FFFF;

fn open() -> App {
    App::open_in(DRAW_APK, None).unwrap()
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면에 올라간 그림들: (왼쪽, 위, 그림).
fn images(canvas: &HeadlessCanvas) -> Vec<(i32, i32, &Pixmap)> {
    canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Image { x, y, image } => Some((*x, *y, image)),
            _ => None,
        })
        .collect()
}

/// 화면에 그려진 글자와 그 자리.
fn texts(canvas: &HeadlessCanvas) -> Vec<(&str, i32, i32)> {
    canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.as_str(), *x, *y)),
            _ => None,
        })
        .collect()
}

fn color(image: &Pixmap, x: i32, y: i32) -> u32 {
    image
        .pixel(x, y)
        .unwrap_or_else(|| panic!("({x}, {y})는 그림 밖"))
}

/// 위쪽 뷰가 그린 그림.
fn picture(app: &mut App) -> Pixmap {
    let canvas = render(app);
    let (x, y, image) = images(&canvas)[0];
    assert_eq!((x, y), (0, 0));
    assert_eq!((image.width(), image.height()), (WIDTH, PICTURE_HEIGHT));
    image.clone()
}

/// SurfaceView에 보이는 그림.
fn stage(app: &mut App) -> Pixmap {
    let canvas = render(app);
    let (x, y, image) = images(&canvas)[1];
    assert_eq!((x, y), (0, PICTURE_HEIGHT));
    assert_eq!(
        (image.width(), image.height()),
        (WIDTH, HEIGHT - PICTURE_HEIGHT - BUTTON_HEIGHT)
    );
    image.clone()
}

#[test]
fn rectangles_and_translucent_colors() {
    let image = picture(&mut open());
    assert_eq!(color(&image, 0, 0), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 10, 10), 0xFFFF_0000);
    assert_eq!(color(&image, 30, 30), 0xFFFF_0000);
    assert_eq!(color(&image, 9, 30), PICTURE_BACKGROUND);
    // 빨강 위에 절반 비치는 초록.
    assert_eq!(color(&image, 50, 50), 0xFF7F_8000);
    // 바탕 위에 절반 비치는 초록.
    assert_eq!(color(&image, 80, 80), 0xFF08_9018);
    assert_eq!(color(&image, 90, 90), PICTURE_BACKGROUND);
}

#[test]
fn circles_and_rings() {
    let image = picture(&mut open());
    assert_eq!(color(&image, 130, 40), 0xFF00_00FF);
    assert_eq!(color(&image, 130, 12), 0xFF00_00FF);
    assert_eq!(color(&image, 130, 75), PICTURE_BACKGROUND);
    // 원의 모서리 바깥.
    assert_eq!(color(&image, 104, 14), PICTURE_BACKGROUND);
    // 둘레에 걸친 점은 파랑과 바탕 사이의 색이다.
    let edge = color(&image, 151, 61);
    assert_ne!(edge, 0xFF00_00FF);
    assert_ne!(edge, PICTURE_BACKGROUND);
    // 고리: 가운데는 뚫려 있다.
    assert_eq!(color(&image, 210, 40), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 210, 18), 0xFFFF_FF00);
    assert_eq!(color(&image, 232, 40), 0xFFFF_FF00);
    assert_eq!(color(&image, 210, 75), PICTURE_BACKGROUND);
}

#[test]
fn outlines_and_lines() {
    let image = picture(&mut open());
    // 굵기 6의 테두리: 변의 안팎으로 3씩.
    assert_eq!(color(&image, 258, 40), WHITE);
    assert_eq!(color(&image, 262, 40), WHITE);
    assert_eq!(color(&image, 290, 12), WHITE);
    assert_eq!(color(&image, 321, 71), WHITE);
    assert_eq!(color(&image, 256, 40), PICTURE_BACKGROUND);
    assert_eq!(
        color(&image, 290, 40),
        PICTURE_BACKGROUND,
        "안쪽은 비어 있다"
    );
    // 비스듬한 굵은 선.
    assert_eq!(color(&image, 370, 40), 0xFFFF_00FF);
    assert_eq!(color(&image, 390, 20), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 350, 60), PICTURE_BACKGROUND);
}

#[test]
fn moved_scaled_and_clipped_drawing() {
    let image = picture(&mut open());
    // (420, 10)으로 옮기고 두 배로 키운 20×20 사각형.
    assert_eq!(color(&image, 420, 10), 0xFF00_FFFF);
    assert_eq!(color(&image, 459, 49), 0xFF00_FFFF);
    assert_eq!(color(&image, 419, 30), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 460, 30), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 440, 50), PICTURE_BACKGROUND);
    // 범위를 좁힌 채 전체를 칠한 것은 그 범위만 칠해진다.
    assert_eq!(color(&image, 10, 80), WHITE);
    assert_eq!(color(&image, 59, 109), WHITE);
    assert_eq!(color(&image, 60, 95), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 30, 110), PICTURE_BACKGROUND);
    assert_eq!(color(&image, 30, 79), PICTURE_BACKGROUND);
}

#[test]
fn pictures_drawn_onto_pictures() {
    let image = picture(&mut open());
    // 따로 만든 20×20 그림(빨강 바탕에 흰 원)을 그대로.
    assert_eq!(color(&image, 100, 85), 0xFFFF_0000);
    assert_eq!(color(&image, 110, 95), WHITE);
    assert_eq!(color(&image, 119, 104), 0xFFFF_0000);
    assert_eq!(color(&image, 120, 95), PICTURE_BACKGROUND);
    // 두 배로 늘여서.
    assert_eq!(color(&image, 141, 79), 0xFFFF_0000);
    assert_eq!(color(&image, 160, 98), WHITE);
    assert_eq!(color(&image, 179, 117), 0xFFFF_0000);
    assert_eq!(color(&image, 180, 98), PICTURE_BACKGROUND);
}

#[test]
fn text_is_placed_over_the_picture() {
    let mut app = open();
    let canvas = render(&mut app);
    let texts = texts(&canvas);
    // 밑줄 자리 110에서 글자 높이 16의 0.8배만큼 위가 글자의 위쪽 끝이다.
    // 앱이 읽은 점의 색(getPixel)과, 크기 알림을 한 번 받은 것도 글자에 담겨 있다.
    assert_eq!(
        texts[0],
        ("그림 480x120, 크기 알림 1번, 점 ffffffff", 200, 97)
    );
    // 다시 그려도 크기가 그대로면 크기 알림은 다시 가지 않는다.
    app.click(5, 5).unwrap();
    let canvas = render(&mut app);
    assert_eq!(self::texts(&canvas)[0].0, texts[0].0);
}

#[test]
fn a_surface_is_handed_over_once_the_view_has_a_place() {
    let mut app = open();
    let image = stage(&mut app);
    let middle = image.height() / 2;
    assert_eq!(color(&image, 0, 0), STAGE_BACKGROUND);
    assert_eq!(color(&image, 30, middle), WHITE);
    assert_eq!(color(&image, 70, middle), STAGE_BACKGROUND);
    let canvas = render(&mut app);
    let texts = texts(&canvas);
    // 그릴 곳이 생겼다는 알림과 크기 알림이 한 번씩 갔다. 글자는 뷰의 자리만큼 내려온다.
    assert_eq!(
        texts[1],
        ("공 0, 생김 1, 바뀜 1", 10, PICTURE_HEIGHT + 20 - 11)
    );
    // 그릴 곳이 생기기 전과, 이미 빌려 간 동안에는 Canvas를 빌릴 수 없었다.
    assert_eq!(texts[2].0, "먼저 빌리기 거절, 겹쳐 빌리기 거절");
}

#[test]
fn each_finished_frame_replaces_the_last() {
    let mut app = open();
    let middle = stage(&mut app).height() / 2;
    // 처음 그리는 도중에 앱이 첫 장면을 넘겼으므로 한 번 더 그리게 되고, 그 뒤로는
    // 바뀐 것이 없다.
    assert!(app.needs_redraw());
    stage(&mut app);
    assert!(!app.needs_redraw());
    // 버튼을 누르면 앱이 새 장면을 그려 넘긴다.
    assert!(app.click(WIDTH / 2, HEIGHT - BUTTON_HEIGHT / 2).unwrap());
    assert!(app.needs_redraw(), "새 장면이 오면 다시 그려야 한다");
    let image = stage(&mut app);
    assert_eq!(color(&image, 30, middle), STAGE_BACKGROUND);
    assert_eq!(color(&image, 70, middle), WHITE);
    let canvas = render(&mut app);
    assert_eq!(texts(&canvas)[1].0, "공 1, 생김 1, 바뀜 1");
    // 전 장면의 글자는 남지 않는다.
    assert_eq!(texts(&canvas).len(), 4);
}

#[test]
fn resizing_the_window_makes_a_new_surface() {
    let mut app = open();
    stage(&mut app);
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 300, 400).unwrap();
    let (_, y, image) = images(&canvas)[1];
    assert_eq!(y, PICTURE_HEIGHT);
    assert_eq!(
        (image.width(), image.height()),
        (300, 400 - PICTURE_HEIGHT - BUTTON_HEIGHT)
    );
    // 크기가 바뀌었다는 알림을 받고 앱이 새 크기로 다시 그렸다.
    assert_eq!(color(image, 30, image.height() / 2), WHITE);
    assert_eq!(texts(&canvas)[1].0, "공 0, 생김 1, 바뀜 2");
    assert_eq!(
        texts(&canvas)[0].0,
        "그림 300x120, 크기 알림 2번, 점 ffffffff"
    );
}
