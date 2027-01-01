//! 격자 배치, 앱이 정하는 크기(onMeasure), 가로로 밀어 보기, 창 초점 알림, 큰 수 계산,
//! 정규식, 객체 저장을 검증한다 (`tests/fixtures/stack.apk`, 소스는 `testapps/stack`).

use std::path::{Path, PathBuf};

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::{App, Touch};

const STACK_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/stack.apk"
);
const WIDTH: i32 = 360;
const HEIGHT: i32 = 640;

/// 테스트마다 따로 쓰는 저장 폴더. 끝나면 지운다.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("meari-stack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn open(storage: &Path) -> App {
    let mut app = App::open_with_manual_clock(STACK_APK, Some(storage)).unwrap();
    render(&mut app);
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 화면의 글자들과 그 자리 (잘려서 안 보이는 것도 포함).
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

/// 그 글자가 적힌 단추의 네모.
fn key(app: &mut App, label: &str) -> Rect {
    let (_, x, y) = texts(app)
        .into_iter()
        .rev()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("화면에 {label:?}가 없다"));
    render(app)
        .commands
        .iter()
        .rev()
        .find_map(|command| match command {
            DrawCommand::FillRect { rect, .. } if rect.contains(x, y) && rect.width < WIDTH => {
                Some(*rect)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label:?}의 단추가 없다"))
}

fn press(app: &mut App, labels: &[&str]) {
    for label in labels {
        let rect = key(app, label);
        let (x, y) = (rect.x + rect.width / 2, rect.y + rect.height / 2);
        assert!(app.click(x, y).unwrap(), "{label}를 받지 않았다");
        render(app);
    }
}

/// 표시창의 줄들 (빈 줄은 뺀다).
fn display(app: &mut App) -> Vec<String> {
    let keys_top = key(app, "7").y;
    texts(app)
        .into_iter()
        .filter(|(text, _, y)| *y < keys_top && !text.is_empty())
        .map(|(text, _, _)| text)
        .collect()
}

/// 단추판은 네 칸짜리 격자이고, 단추의 크기는 앱의 onMeasure가 너비에 맞춰 정한다.
/// "넣기"는 두 줄을, "0"은 두 칸을 차지한다.
#[test]
fn keys_sit_in_a_grid_sized_by_the_app() {
    let storage = TempDir::new("grid");
    let mut app = open(&storage.0);
    let cell = WIDTH / 4;
    let (seven, eight, four) = (key(&mut app, "7"), key(&mut app, "8"), key(&mut app, "4"));
    // 같은 줄의 단추는 한 칸씩 옆으로, 다음 줄의 단추는 반 칸 높이만큼 아래로.
    assert_eq!((eight.x - seven.x, eight.y), (cell, seven.y));
    assert_eq!((four.x, four.y - seven.y), (seven.x, cell / 2));
    let (push, zero, plus) = (
        key(&mut app, "넣기"),
        key(&mut app, "0"),
        key(&mut app, "+"),
    );
    assert_eq!(push.height - seven.height, cell / 2, "두 줄을 차지한다");
    assert_eq!(zero.width - seven.width, cell, "두 칸을 차지한다");
    // "0" 다음 단추는 두 칸 건너에, "넣기"가 차지한 칸은 비워 두고 놓인다.
    assert_eq!(plus.x - zero.x, 2 * cell);
    assert_eq!(plus.y, zero.y);
    assert_eq!(push.x - plus.x, cell);
    // 단추판은 화면의 바닥에 닿아 있다 (위의 표시창이 남는 자리를 갖는다).
    assert!((HEIGHT - (zero.y + zero.height)).abs() <= 4, "{zero:?}");
}

/// 숫자를 쌓고 셈한다. 값은 세 자리마다 쉼표를 넣어(정규식) 보여 준다.
#[test]
fn numbers_are_pushed_and_combined() {
    let storage = TempDir::new("math");
    let mut app = open(&storage.0);
    assert_eq!(display(&mut app), ["_"]);
    press(&mut app, &["1", "2", "3", "4", "5", "6", "7"]);
    assert_eq!(display(&mut app), ["1234567_"]);
    press(&mut app, &["넣기", "8", "9", "×"]);
    assert_eq!(display(&mut app), ["109,876,463", "_"]);
    press(&mut app, &["7", "÷"]);
    assert_eq!(display(&mut app), ["15,696,637.571429", "_"]);
    // 셈할 값이 모자라면 그대로 둔다.
    press(&mut app, &["+"]);
    assert_eq!(display(&mut app), ["15,696,637.571429", "_"]);
}

/// 화면이 자리를 잡은 뒤 앱이 창 초점 알림을 받아 표시창의 줄 수를 정한다: 표시창이 위쪽
/// 자리를 거의 다 채우고, 값은 그 맨 아래 줄에 나온다.
#[test]
fn the_display_fills_the_space_after_the_window_gets_focus() {
    let storage = TempDir::new("focus");
    let mut app = open(&storage.0);
    let keys_top = key(&mut app, "7").y;
    let (_, _, y) = texts(&mut app)
        .into_iter()
        .find(|(text, _, _)| text == "_")
        .unwrap();
    assert!(y > keys_top / 2 && y < keys_top, "{y} / {keys_top}");
}

/// 표시창은 가로로 밀린다: 값이 창보다 길어지면 끝(오른쪽)이 보이게 밀려 있고, 끌면
/// 앞쪽이 보인다.
#[test]
fn a_long_number_scrolls_sideways() {
    let storage = TempDir::new("scroll");
    let mut app = open(&storage.0);
    let digits: Vec<&str> = "1234567890".chars().map(|_| "9").collect();
    for _ in 0..6 {
        press(&mut app, &digits);
    }
    let typed = "9".repeat(60) + "_";
    let find = |app: &mut App| {
        texts(app)
            .into_iter()
            .find(|(text, _, _)| *text == typed)
            .map(|(_, x, _)| x)
            .unwrap()
    };
    let scrolled = find(&mut app);
    assert!(scrolled < 0, "글의 앞쪽은 창 왼쪽 밖에 있다: {scrolled}");
    // 오른쪽으로 끌면 글이 따라온다.
    app.touch(Touch::Down, 100, 100).unwrap();
    app.touch(Touch::Move, 200, 100).unwrap();
    app.touch(Touch::Up, 200, 100).unwrap();
    assert_eq!(find(&mut app), scrolled + 100);
    // 휠로도 밀린다 (세로로 밀 것이 없으니 가로로).
    assert!(app.wheel(100, 100, -40).unwrap());
    assert_eq!(find(&mut app), scrolled + 140);
}

/// 닫을 때 쌓인 값과 치던 숫자를 통째로 저장하고, 다시 켜면 되살린다.
#[test]
fn the_stack_is_saved_and_restored() {
    let storage = TempDir::new("save");
    let mut app = open(&storage.0);
    press(
        &mut app,
        &["4", "2", "넣기", "1", "0", "0", "0", "넣기", "5"],
    );
    app.close().unwrap();
    drop(app);
    let saved = storage.0.join("dev.meari.stack/files/state");
    assert!(saved.exists());

    let mut app = open(&storage.0);
    assert_eq!(display(&mut app), ["42", "1,000", "5_"]);
    press(&mut app, &["+"]);
    assert_eq!(display(&mut app), ["42", "1,005", "_"]);
    app.close().unwrap();
    drop(app);

    // 저장된 파일이 망가져 있으면 앱은 예외를 받고 빈 상태로 시작한다.
    let mut bytes = std::fs::read(&saved).unwrap();
    let middle = bytes.len() / 2;
    bytes.truncate(middle);
    std::fs::write(&saved, bytes).unwrap();
    let mut app = open(&storage.0);
    assert_eq!(display(&mut app), ["_"]);
}

/// 쓰레기 수집을 해도 화면과 쌓인 값이 그대로다.
#[test]
fn the_app_survives_garbage_collection() {
    let storage = TempDir::new("gc");
    let mut app = open(&storage.0);
    press(&mut app, &["6", "넣기", "7"]);
    app.collect_garbage().unwrap();
    press(&mut app, &["×"]);
    app.collect_garbage().unwrap();
    assert_eq!(display(&mut app), ["42", "_"]);
}
