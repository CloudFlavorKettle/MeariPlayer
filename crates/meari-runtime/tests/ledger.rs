//! 데이터베이스(`SQLiteDatabase`, `SQLiteOpenHelper`, `Cursor`, `ContentValues`)를 검증한다
//! (`tests/fixtures/ledger.apk`, 소스는 `testapps/ledger`).

use std::path::{Path, PathBuf};

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const LEDGER_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/ledger.apk"
);

/// 테스트마다 따로 쓰는 저장 폴더. 끝나면 지운다.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("meari-ledger-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        TempDir(path)
    }

    fn database(&self) -> PathBuf {
        self.0.join("dev.meari.ledger/databases/ledger.db")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn open(storage: &Path) -> App {
    App::open_with_manual_clock(LEDGER_APK, Some(storage)).unwrap()
}

/// 화면의 글자들과 그 자리.
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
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

/// 그 글자가 적힌 단추를 누르고, 맨 위의 상태 글을 돌려준다.
fn press(app: &mut App, label: &str) -> String {
    let (_, x, y) = texts(app)
        .into_iter()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("화면에 {label:?}가 없다"));
    assert!(app.click(x + 2, y + 2).unwrap(), "{label}");
    status(app)
}

fn status(app: &mut App) -> String {
    texts(app).remove(0).0
}

/// 목록의 줄들 (새 것부터 다섯).
fn lines(app: &mut App) -> Vec<String> {
    texts(app)
        .into_iter()
        .map(|(text, _, _)| text)
        .filter(|text| text.contains(": 항목"))
        .collect()
}

#[test]
fn rows_are_inserted_updated_and_deleted() {
    let dir = TempDir::new("rows");
    let mut app = open(&dir.0);
    assert_eq!(status(&mut app), "열림 (판 2) · 줄 0개, 합 0");

    assert_eq!(press(&mut app, "넣기"), "1번을 넣음 · 줄 1개, 합 100");
    assert_eq!(press(&mut app, "넣기"), "2번을 넣음 · 줄 2개, 합 300");
    // 정수, 실수, 바이트들이 넣은 그대로 나온다.
    assert_eq!(
        lines(&mut app),
        ["2: 항목 2 = 200 (0.5, -2)", "1: 항목 1 = 100 (0.25, -1)"]
    );

    assert_eq!(press(&mut app, "고치기"), "1줄을 고침 · 줄 2개, 합 107");
    assert_eq!(lines(&mut app)[0], "2: 항목 2 = 7 (0.5, -2)");
    assert_eq!(press(&mut app, "지우기"), "1줄을 지움 · 줄 1개, 합 7");
    assert_eq!(press(&mut app, "비우기"), "비움 · 줄 0개, 합 0");
    assert_eq!(press(&mut app, "지우기"), "0줄을 지움 · 줄 0개, 합 0");
}

#[test]
fn transactions_commit_or_roll_back() {
    let dir = TempDir::new("transactions");
    let mut app = open(&dir.0);
    assert_eq!(
        press(&mut app, "묶어 넣기"),
        "셋을 묶어 넣음 · 줄 3개, 합 600"
    );
    // 성공했다고 표시하지 않은 묶음은 없던 일이 된다.
    assert_eq!(
        press(&mut app, "되돌리기"),
        "넣었다가 되돌림 · 줄 3개, 합 600"
    );
    assert_eq!(lines(&mut app).len(), 3);
    // 되돌린 뒤에도 보통 명령은 그대로 돈다.
    assert_eq!(press(&mut app, "넣기"), "4번을 넣음 · 줄 4개, 합 1000");
}

#[test]
fn database_errors_are_java_exceptions() {
    let dir = TempDir::new("errors");
    let mut app = open(&dir.0);
    press(&mut app, "넣기");
    // 겹치면 안 되는 칸: 앱이 SQLiteConstraintException을 잡는다.
    assert_eq!(press(&mut app, "겹치기"), "겹쳐서 못 넣음 · 줄 1개, 합 100");
    // 틀린 명령: SQLiteException.
    assert_eq!(press(&mut app, "틀린 명령"), "명령이 틀림 · 줄 1개, 합 100");
    assert_eq!(press(&mut app, "넣기"), "2번을 넣음 · 줄 2개, 합 300");
}

#[test]
fn rows_stay_after_the_app_is_reopened() {
    let dir = TempDir::new("reopen");
    {
        let mut app = open(&dir.0);
        press(&mut app, "묶어 넣기");
        app.close().unwrap();
    }
    // 파일은 폰과 같은 자리에 있고, 진짜 SQLite 파일이다.
    let bytes = std::fs::read(dir.database()).unwrap();
    assert!(bytes.starts_with(b"SQLite format 3\0"));

    let mut app = open(&dir.0);
    assert_eq!(status(&mut app), "열림 (판 2) · 줄 3개, 합 600");
    assert_eq!(press(&mut app, "넣기"), "4번을 넣음 · 줄 4개, 합 1000");
}

/// 망가진 데이터베이스 파일은 패닉이 아니라 앱이 받는 오류다.
#[test]
fn a_damaged_file_is_an_error_not_a_panic() {
    let dir = TempDir::new("damaged");
    {
        let mut app = open(&dir.0);
        press(&mut app, "묶어 넣기");
        app.close().unwrap();
    }
    std::fs::write(
        dir.database(),
        b"this is not a database at all, just some text",
    )
    .unwrap();
    let error = match App::open_with_manual_clock(LEDGER_APK, Some(&dir.0)) {
        Ok(_) => panic!("망가진 파일이 열렸다"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("SQLiteException"), "{error}");
}

#[test]
fn the_database_survives_garbage_collection() {
    let dir = TempDir::new("gc");
    let mut app = open(&dir.0);
    for _ in 0..20 {
        press(&mut app, "넣기");
        app.collect_garbage().unwrap();
    }
    assert_eq!(status(&mut app), "20번을 넣음 · 줄 20개, 합 21000");
    assert_eq!(lines(&mut app).len(), 5);
}
