//! 스스로 움직이는 앱을 검증한다 (`tests/fixtures/motion.apk`, 소스는 `testapps/motion`).
//!
//! 앱의 스레드가 20밀리초마다 공을 2픽셀씩 옮겨 그리고, Handler에 맡긴 일이 1초마다
//! 글자를 바꾼다. 테스트는 손으로 돌리는 시계([`App::advance`])를 쓰므로 진짜로 기다리지
//! 않고, 몇 번을 돌려도 같은 결과가 나온다.

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::{keys, App, Touch};

const MOTION_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/motion.apk"
);
const WIDTH: i32 = 480;
const HEIGHT: i32 = 360;
const BALL: u32 = 0xFFFF_CC00;
/// 공의 반지름과, 처음 놓이는 가로 위치.
const RADIUS: i32 = 10;

fn open() -> App {
    let mut app = App::open_with_manual_clock(MOTION_APK, None).unwrap();
    // 첫 화면을 그려야 뷰들의 자리가 정해지고 그릴 곳이 생긴다.
    render(&mut app);
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면에 그려진 글자들.
fn texts(app: &mut App) -> Vec<String> {
    render(app)
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// 공이 굴러가는 뷰의 화면 속 자리 (왼쪽, 위)와 공의 가운데 (그 뷰 안의 좌표).
/// 아직 아무것도 그려지지 않았으면 공은 `None`.
fn ball(app: &mut App) -> ((i32, i32), Option<(i32, i32)>) {
    let canvas = render(app);
    let (left, top, image) = canvas
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::Image { x, y, image } => Some((*x, *y, image)),
            _ => None,
        })
        .expect("공이 굴러가는 뷰의 그림");
    let (mut sum_x, mut sum_y, mut count) = (0i64, 0i64, 0i64);
    for y in 0..image.height() {
        for x in 0..image.width() {
            if image.pixel(x, y) == Some(BALL) {
                sum_x += i64::from(x);
                sum_y += i64::from(y);
                count += 1;
            }
        }
    }
    let center = (count > 0).then(|| ((sum_x / count) as i32, (sum_y / count) as i32));
    ((left, top), center)
}

fn ball_x(app: &mut App) -> i32 {
    ball(app).1.expect("공이 그려져 있어야 한다").0
}

fn near(actual: i32, wanted: i32, slack: i32) -> bool {
    (actual - wanted).abs() <= slack
}

#[test]
fn the_ball_rolls_by_itself() {
    let mut app = open();
    // 시간이 흐르기 전에는 스레드가 아직 한 장면도 그리지 못했다.
    assert_eq!(ball(&mut app).1, None);

    app.advance(100).unwrap();
    let early = ball_x(&mut app);
    app.advance(1000).unwrap();
    let later = ball_x(&mut app);
    // 20밀리초마다 2픽셀: 1초에 100픽셀쯤 간다.
    assert!(near(later - early, 100, 6), "{early} → {later}");
    assert!(near(early, RADIUS + 10, 6), "처음 0.1초 뒤 {early}");
    assert!(app.needs_redraw() || later > early);
}

#[test]
fn nothing_moves_unless_time_passes() {
    let mut app = open();
    app.advance(500).unwrap();
    let before = ball_x(&mut app);
    // 손으로 돌리는 시계에서는 그리기를 되풀이해도 시간이 흐르지 않는다.
    for _ in 0..3 {
        assert!(!app.tick().unwrap());
        assert_eq!(ball_x(&mut app), before);
    }
    assert!(app.next_tick_in().is_some_and(|millis| millis <= 20));
}

#[test]
fn the_same_run_gives_the_same_picture() {
    let run = || {
        let mut app = open();
        app.advance(777).unwrap();
        app.key(true, keys::DPAD_LEFT, 0).unwrap();
        app.advance(333).unwrap();
        (ball(&mut app), texts(&mut app))
    };
    assert_eq!(run(), run());
}

#[test]
fn work_left_with_a_handler_runs_on_time() {
    let mut app = open();
    assert_eq!(texts(&mut app)[0], "0초 / 만듦 보임");
    app.advance(999).unwrap();
    assert_eq!(texts(&mut app)[0], "0초 / 만듦 보임");
    app.advance(1).unwrap();
    assert_eq!(texts(&mut app)[0], "1초 / 만듦 보임");
    // 맡긴 일이 자기를 다시 맡긴다: 1초마다 되풀이된다.
    app.advance(3500).unwrap();
    assert_eq!(texts(&mut app)[0], "4초 / 만듦 보임");
}

#[test]
fn the_thread_sends_a_message_when_the_ball_bounces() {
    let mut app = open();
    app.advance(4000).unwrap();
    assert_eq!(texts(&mut app)[1], "");
    // 오른쪽 벽까지 460픽셀: 4.6초쯤 걸린다.
    app.advance(1000).unwrap();
    assert_eq!(texts(&mut app)[1], "튕김 1번");
    let turned = ball_x(&mut app);
    app.advance(500).unwrap();
    assert!(ball_x(&mut app) < turned, "튕긴 뒤에는 왼쪽으로 간다");
}

#[test]
fn touching_moves_the_ball_there() {
    let mut app = open();
    app.advance(100).unwrap();
    let ((left, top), _) = ball(&mut app);

    // 누른 자리로 공이 간다. 좌표는 뷰의 왼쪽 위에서부터 잰 것으로 앱에 전해진다.
    assert!(app.touch(Touch::Down, left + 300, top + 80).unwrap());
    app.advance(20).unwrap();
    let (_, center) = ball(&mut app);
    let (x, y) = center.unwrap();
    assert!(near(x, 300, 4) && near(y, 80, 1), "({x}, {y})");

    // 누른 채 끌면 뷰 밖으로 나가도 같은 뷰가 계속 받는다 (앱이 뷰 안으로 잘라 넣는다).
    assert!(app.touch(Touch::Move, left + 100, top + 150).unwrap());
    app.advance(20).unwrap();
    let (x, y) = ball(&mut app).1.unwrap();
    assert!(near(x, 100, 4) && near(y, 150, 1), "({x}, {y})");
    assert!(app.touch(Touch::Move, left + 200, top - 500).unwrap());
    assert!(app.touch(Touch::Up, left + 200, top - 500).unwrap());
    app.advance(20).unwrap();
    let (x, y) = ball(&mut app).1.unwrap();
    assert!(near(x, 200, 4) && near(y, RADIUS, 1), "({x}, {y})");

    // 뗀 뒤의 움직임은 아무에게도 가지 않는다.
    assert!(!app.touch(Touch::Move, left + 50, top + 50).unwrap());
}

#[test]
fn arrow_keys_turn_the_ball_and_other_keys_reach_the_activity() {
    let mut app = open();
    app.advance(1000).unwrap();
    let start = ball_x(&mut app);

    // 왼쪽 키는 공이 굴러가는 뷰가 받는다.
    assert!(app.key(true, keys::DPAD_LEFT, 0).unwrap());
    app.key(false, keys::DPAD_LEFT, 0).unwrap();
    app.advance(500).unwrap();
    let left = ball_x(&mut app);
    assert!(near(start - left, 50, 6), "{start} → {left}");

    assert!(app.key(true, keys::DPAD_RIGHT, 0).unwrap());
    app.advance(500).unwrap();
    assert!(near(ball_x(&mut app), start, 6));

    // 뷰가 받지 않은 키는 화면(Activity)으로 간다.
    assert!(app.key(true, keys::DPAD_UP, 0).unwrap());
    assert_eq!(texts(&mut app)[1], "다른 키 1번 (번호 19)");
    assert!(app.key(true, keys::A, 0).unwrap());
    assert_eq!(texts(&mut app)[1], "다른 키 2번 (번호 29)");
}

#[test]
fn another_screen_opens_on_top_and_gives_back_a_result() {
    let mut app = open();
    app.advance(1200).unwrap();
    let before = ball_x(&mut app);

    // "설명 보기" 버튼: 두 번째 화면이 위에 쌓인다.
    assert!(app.click(WIDTH / 2, HEIGHT - 20).unwrap());
    let shown = texts(&mut app);
    assert_eq!(shown[0], "설명");
    assert!(shown[1].starts_with("공은 스스로"), "{shown:?}");
    assert_eq!(shown.last().unwrap(), "닫기");

    // 가려진 화면은 멈춰 있다: 스레드도, 1초마다 하던 일도.
    app.advance(5000).unwrap();
    assert_eq!(texts(&mut app)[0], "설명");

    // "닫기": 아래 화면이 결과를 받고 다시 움직인다.
    let close_y = 18 + 26 * (shown.len() as i32 - 1);
    assert!(app.click(WIDTH / 2, close_y).unwrap(), "{shown:?}");
    let shown = texts(&mut app);
    assert_eq!(shown[0], "1초 / 만듦 보임 가려짐(스레드 끝) 보임");
    assert_eq!(shown[1], "설명 닫힘: 요청 5, 결과 7, 말 잘 봤어요");
    assert_eq!(ball_x(&mut app), before);
    app.advance(1000).unwrap();
    assert_eq!(texts(&mut app)[0], "2초 / 만듦 보임 가려짐(스레드 끝) 보임");
    assert!(ball_x(&mut app) > before + 80);
}

#[test]
fn the_back_key_closes_the_top_screen_and_then_the_app() {
    let mut app = open();
    app.click(WIDTH / 2, HEIGHT - 20).unwrap();
    assert_eq!(texts(&mut app)[0], "설명");

    // 뒤로 가기(Esc)는 뗄 때 맨 위 화면을 닫는다. 결과를 정하지 않았으므로 0이 간다.
    assert!(app.key(true, keys::BACK, 0).unwrap());
    assert_eq!(texts(&mut app)[0], "설명");
    assert!(app.key(false, keys::BACK, 0).unwrap());
    assert_eq!(texts(&mut app)[1], "설명 닫힘: 요청 5, 결과 0, 말 없음");
    assert!(!app.wants_to_close());

    // 마지막 화면에서 뒤로 가면 앱이 끝난다.
    app.key(true, keys::BACK, 0).unwrap();
    app.key(false, keys::BACK, 0).unwrap();
    assert!(app.wants_to_close());
    // 끝난 앱은 입력을 받지 않고 할 일도 없다.
    assert!(!app.click(10, 10).unwrap());
    app.advance(1000).unwrap();
}

#[test]
fn closing_the_app_stops_its_thread() {
    let mut app = open();
    app.advance(300).unwrap();
    assert!(app.next_tick_in().is_some());
    // 창을 닫을 때: onPause가 스레드를 멈추고 끝나기를 기다린다.
    app.close().unwrap();
    assert!(app.wants_to_close());
    assert_eq!(
        app.next_tick_in(),
        None,
        "남은 스레드나 예약된 일이 없어야 한다"
    );
}
