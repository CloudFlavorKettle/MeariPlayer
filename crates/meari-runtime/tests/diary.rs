//! 날짜(`Date`·`Calendar`·`SimpleDateFormat`), 숫자 서식(`DecimalFormat`), JSON(`org.json`),
//! 격자 목록(`GridView`·`SimpleAdapter`)을 검증한다 (`tests/fixtures/diary.apk`, 소스는
//! `testapps/diary`). 손으로 돌리는 시계에서는 오늘이 2020년 1월 1일이고 시간대가 UTC다.

use std::path::{Path, PathBuf};

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const DIARY_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/diary.apk"
);

/// 테스트마다 따로 쓰는 저장 폴더. 끝나면 지운다.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("meari-diary-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        TempDir(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("dev.meari.diary/files/diary.json")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn open(storage: &Path) -> App {
    App::open_with_manual_clock(DIARY_APK, Some(storage)).unwrap()
}

/// 화면의 글자들과 그 자리. 맡겨 둔 일(격자 다시 만들기)이 돌도록 먼저 차례를 준다.
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    app.tick().unwrap();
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

/// 단추들 위의 상태 글 (둘째 글자 뷰). 너비를 넘어 접힌 줄은 빈칸으로 잇는다.
fn status(app: &mut App) -> String {
    let buttons = button(app, "더하기").1;
    texts(app)
        .into_iter()
        .filter(|(_, _, y)| *y > 30 && *y < buttons - 10)
        .map(|(text, _, _)| text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn button(app: &mut App, label: &str) -> (i32, i32) {
    let (_, x, y) = texts(app)
        .into_iter()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("화면에 {label:?}가 없다"));
    (x, y)
}

fn press(app: &mut App, label: &str) -> String {
    let (x, y) = button(app, label);
    assert!(app.click(x + 2, y + 2).unwrap(), "{label}");
    status(app)
}

/// 격자의 칸들: 칸마다 (왼쪽 위 자리, 그 칸의 글들). 왼쪽 위에서부터 줄마다 차례로다.
/// 칸은 옅은 파란 바탕의 네모이고, 그 안에 그려진 글이 그 칸의 글이다.
fn cells(app: &mut App) -> Vec<(i32, i32, Vec<String>)> {
    app.tick().unwrap();
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    let mut cells: Vec<(i32, i32, i32, i32, Vec<String>)> = Vec::new();
    for command in &canvas.commands {
        match command {
            DrawCommand::FillRect { rect, color } if color.0 & 0x00FF_FFFF == 0x00E8_EEF4 => {
                cells.push((rect.x, rect.y, rect.width, rect.height, Vec::new()));
            }
            DrawCommand::Text { text, x, y, .. } => {
                let inside = cells
                    .iter_mut()
                    .find(|(cx, cy, w, h, _)| x >= cx && *x < cx + w && y >= cy && *y < cy + h);
                if let Some(cell) = inside {
                    cell.4.push(text.clone());
                }
            }
            _ => {}
        }
    }
    cells
        .into_iter()
        .map(|(x, y, _, _, lines)| (x, y, lines))
        .collect()
}

#[test]
fn the_grid_shows_json_entries_with_formatted_dates_and_money() {
    let dir = TempDir::new("grid");
    let mut app = open(&dir.0);
    let all = texts(&mut app);
    assert_eq!(all[0].0, "2020년 1월 1일 수요일 오전 12:00");
    assert_eq!(status(&mut app), "새 일지 5개, 판 1, 3칸");

    let cells = cells(&mut app);
    let joined: Vec<String> = cells.iter().map(|(_, _, lines)| lines.concat()).collect();
    assert_eq!(
        joined,
        [
            "산책1/2 (목)0.00원끝남",
            "장보기1/3 (금)23,450.50원",
            "책 \"메아리\"1/31 (금)12,000.00원",
            "윤날2/29 (토)1,234,567.89원끝남",
            "모임12/31 (목)0.50원",
        ]
    );
    // 한 줄에 세 칸: 너비가 같고 사이가 4픽셀 떨어져 있으며, 넷째 칸은 다음 줄의 첫 칸이다.
    let xs: Vec<i32> = cells.iter().map(|(x, _, _)| *x).collect();
    assert_eq!(xs[1] - xs[0], xs[2] - xs[1]);
    assert_eq!(xs[1] - xs[0], 116, "칸 112 + 사이 4");
    assert_eq!((xs[3], xs[4]), (xs[0], xs[1]));
    assert_eq!(cells[0].1, cells[2].1);
    assert!(cells[3].1 > cells[0].1 + 100);
    assert!(
        !dir.file().exists(),
        "아무것도 하지 않았으면 저장하지 않는다"
    );
}

#[test]
fn pressing_a_cell_toggles_it_and_does_calendar_arithmetic() {
    let dir = TempDir::new("toggle");
    let mut app = open(&dir.0);
    let (x, y, _) = cells(&mut app)[3].clone();
    assert!(app.click(x + 5, y + 5).unwrap());
    assert_eq!(
        status(&mut app),
        "윤날: 아직 2020-02-29 00:00:00 +0000 이레 뒤 3월 7일, 59일 남음, 67번째 날"
    );
    let joined = cells(&mut app)[3].2.concat();
    assert_eq!(joined, "윤날2/29 (토)1,234,567.89원");

    // 하루가 지나면 남은 날이 줄어든다.
    app.advance(86_400_000).unwrap();
    let (x, y, _) = cells(&mut app)[3].clone();
    assert!(app.click(x + 5, y + 5).unwrap());
    assert!(status(&mut app).contains("윤날: 끝남"));
    assert!(status(&mut app).contains("58일 남음"));
}

#[test]
fn sums_percent_and_parsed_dates() {
    let dir = TempDir::new("sum");
    let mut app = open(&dir.0);
    assert_eq!(
        press(&mut app, "셈"),
        "모두 1,270,018.89원, 끝난 것 2/5 읽은 날짜 1583055000000 1요일째 40.0%"
    );
}

#[test]
fn added_entries_are_saved_as_json_and_read_back() {
    let dir = TempDir::new("save");
    {
        let mut app = open(&dir.0);
        assert_eq!(press(&mut app, "더하기"), "더했습니다: 6개");
        let cells = cells(&mut app);
        assert_eq!(cells.len(), 6);
        assert_eq!(cells[5].2.concat(), "기록 61/1 (수)5,000.00원");
        let (x, y, _) = cells[1].clone();
        assert!(app.click(x + 5, y + 5).unwrap());
    }
    // 저장된 파일은 보통의 JSON이다.
    let saved = std::fs::read_to_string(dir.file()).unwrap();
    assert!(
        saved.starts_with("{\n  \"판\": 3,\n  \"항목\": ["),
        "{saved}"
    );
    assert!(
        saved.contains("\"title\": \"책 \\\"메아리\\\"\""),
        "{saved}"
    );
    assert!(
        saved.contains("\"title\": \"기록 6\",\n      \"when\": 1577836800000,"),
        "{saved}"
    );

    let mut app = open(&dir.0);
    assert_eq!(status(&mut app), "저장된 일지 6개, 판 3, 3칸");
    assert_eq!(
        cells(&mut app)[1].2.concat(),
        "장보기1/3 (금)23,450.50원끝남"
    );
}

#[test]
fn a_damaged_file_falls_back_to_the_first_diary() {
    let dir = TempDir::new("damaged");
    std::fs::create_dir_all(dir.file().parent().unwrap()).unwrap();
    for junk in [
        "",
        "{",
        "{\"항목\": 3}",
        "[1, 2",
        "\u{0}\u{1}뭐",
        "{\"항목\": [{\"title\": 1}]",
    ] {
        std::fs::write(dir.file(), junk).unwrap();
        let mut app = open(&dir.0);
        assert_eq!(status(&mut app), "새 일지 5개, 판 1, 3칸", "{junk:?}");
    }
}

#[test]
fn small_parts_and_garbage_collection() {
    let dir = TempDir::new("misc");
    let mut app = open(&dir.0);
    assert_eq!(
        press(&mut app, "그 밖"),
        "2[GOOD, BAD]맑음 1 없는값 Mood 없는클래스 굵은 글 & 둘째 문단 &lt;a &amp; &quot;b&quot;&gt; 3일지 .MainActivity android.intent.action.MAIN"
    );
    for round in 0..3 {
        app.collect_garbage();
        assert_eq!(
            press(&mut app, "더하기"),
            format!("더했습니다: {}개", 6 + round)
        );
    }
    app.collect_garbage();
    assert_eq!(cells(&mut app).len(), 8);
    assert!(press(&mut app, "셈").contains("끝난 것 2/8"));
}
