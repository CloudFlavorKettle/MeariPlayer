//! 쓰레기 수집 검사: 쓰이지 않는 객체는 지워지고, 쓰이는 객체는 하나도 다치지 않는다.
//!
//! 자바 쪽은 `testapps/corelib`(자바 기본 부품 검사와 같은 프로그램)를 쓴다.

use meari_dex::Dex;
use meari_runtime::{App, Runtime, Value};

const CASES: &str = "Ldev/meari/corelib/Cases;";

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// 테스트가 끝나면 지워지는 임시 폴더.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("meari-gc-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn runtime(storage: &TempDir) -> Runtime {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&fixture("corelib.dex")).unwrap())
        .unwrap();
    runtime.mount("/data/data/test", &storage.0);
    runtime.set_property("java.io.tmpdir", "/data/data/test/cache");
    runtime.use_manual_clock();
    runtime
}

/// 문자열을 돌려주는 검사를 부른다. null이면 `None`.
fn call_string(runtime: &mut Runtime, key: &str, args: &[Value]) -> Option<String> {
    match runtime.call(CASES, key, args).unwrap() {
        Some(Value::Ref(Some(text))) => Some(runtime.string_value(text).unwrap()),
        Some(Value::Ref(None)) => None,
        other => panic!("문자열이 아닌 값: {other:?}"),
    }
}

/// 자바 기본 부품 검사 전부를 런타임 하나에서 차례로 돌리면서 검사 사이마다 쓰레기
/// 수집을 한다. 지운 자리는 다음 검사가 다시 쓴다. 쓰이는 객체(static 필드, 문자열
/// 상수, 클래스)를 하나라도 잘못 지우면 결과가 진짜 자바와 달라지거나 멈춘다.
#[test]
fn every_check_still_matches_when_garbage_is_collected_in_between() {
    let storage = TempDir::new("all");
    let mut runtime = runtime(&storage);
    let expected = String::from_utf8(fixture("corelib.expected.txt")).unwrap();
    let mut freed = 0;
    let mut most = 0;
    let mut after_round = Vec::new();
    for round in 0..3 {
        for line in expected.lines() {
            let (name, want) = line.split_once('\t').unwrap();
            let got = call_string(&mut runtime, &format!("{name}()Ljava/lang/String;"), &[]);
            assert_eq!(got.as_deref(), Some(want), "{name} ({round}번째 바퀴)");
            most = most.max(runtime.memory().objects);
            freed += runtime
                .collect_garbage()
                .expect("아무것도 실행하고 있지 않으니 수집할 수 있다");
        }
        after_round.push(runtime.memory().objects);
    }
    let memory = runtime.memory();
    eprintln!(
        "검사 전부: 지운 객체 {freed}개, 가장 많았을 때 {most}개, 남은 것 {}개",
        memory.objects
    );
    assert!(freed > 3_000, "지운 객체가 {freed}개뿐입니다");
    assert_eq!(memory.freed, freed as u64);
    assert_eq!(memory.collections, 3 * expected.lines().count() as u64);
    // 첫 바퀴에는 클래스와 문자열 상수가 새로 생겨 남는다. 그 뒤로는 검사들이 만든 것이
    // 모두 버려져서, 몇 바퀴를 돌아도 남는 수가 같다.
    assert!(most > after_round[0], "{most} {after_round:?}");
    assert_eq!(after_round[1], after_round[2], "{after_round:?}");
}

/// 같은 일을 되풀이해도 객체 수가 늘지 않는다.
#[test]
fn repeating_the_same_work_does_not_grow_the_heap() {
    let storage = TempDir::new("steady");
    let mut runtime = runtime(&storage);
    let run = |runtime: &mut Runtime| {
        for name in ["sorting", "stringBuilderMethods", "readersAndWriters"] {
            call_string(runtime, &format!("{name}()Ljava/lang/String;"), &[]).unwrap();
        }
        runtime.collect_garbage().unwrap();
        runtime.memory()
    };
    // 처음 한 번은 클래스를 준비하느라 남는 것이 있다.
    run(&mut runtime);
    let first = run(&mut runtime);
    for _ in 0..20 {
        run(&mut runtime);
    }
    let last = run(&mut runtime);
    assert_eq!(last.objects, first.objects);
    assert_eq!(last.bytes, first.bytes);
}

/// 스레드가 객체를 아주 많이 만들고 버리면, 시키지 않아도 수집이 돈다. 스레드의 지역
/// 변수만 쥐고 있는 객체는 (스레드가 멈춰 있는 동안 수집이 돌아도) 살아남는다.
#[test]
fn a_busy_thread_triggers_collection_and_keeps_its_own_objects() {
    let storage = TempDir::new("churn");
    let mut runtime = runtime(&storage);
    let count = 300_000;
    runtime
        .call(CASES, "churnStart(I)V", &[Value::Int(count)])
        .unwrap();
    let mut most = 0;
    let mut rounds = 0;
    let result = loop {
        runtime.run_pending().unwrap();
        most = most.max(runtime.memory().objects);
        if let Some(result) = call_string(&mut runtime, "churnResult()Ljava/lang/String;", &[]) {
            break result;
        }
        rounds += 1;
        assert!(rounds < 100_000, "스레드가 끝나지 않습니다");
    };

    // 남긴 것은 100개마다 하나: 0, 100, 200, …
    let kept = i64::from(count) / 100;
    let sum: i64 = (0..kept).map(|n| n * 100).sum();
    let thrown: i64 = (0..i64::from(count))
        .map(|n| format!("n{n}").len() as i64 + n % 3)
        .sum();
    assert_eq!(result, format!("{kept} {sum} {thrown}"));

    let memory = runtime.memory();
    assert!(memory.collections >= 3, "수집 {}번", memory.collections);
    // 만든 객체는 80만 개가 넘지만 한꺼번에 살아 있는 것은 그보다 훨씬 적다.
    assert!(memory.freed > 800_000, "지운 객체 {}개", memory.freed);
    assert!(most < 250_000, "가장 많았을 때 {most}개");

    // 스레드가 넘겨준 것은 static 필드가 쥐고 있어 수집 뒤에도 그대로다.
    runtime.collect_garbage().unwrap();
    let before = runtime.memory().objects;
    assert_eq!(
        call_string(&mut runtime, "churnRelease()Ljava/lang/String;", &[]),
        Some(sum.to_string())
    );
    // 놓아준 뒤에는 그만큼 지워진다.
    let freed = runtime.collect_garbage().unwrap();
    assert!(freed >= kept as usize, "지운 객체 {freed}개");
    assert!(runtime.memory().objects <= before - kept as usize);
}

/// 끝난 스레드는 자리를 내준다: 스레드를 (한꺼번에 둘 수 있는 수보다) 훨씬 많이 만들었다
/// 끝내도 된다. 끝난 스레드의 ThreadLocal 값도 함께 치워진다.
#[test]
fn finished_threads_make_room_for_new_ones() {
    let storage = TempDir::new("threads");
    let mut runtime = runtime(&storage);
    let batch = 200;
    let want = (0..batch).sum::<i32>().to_string();
    let mut settled = None;
    for round in 0..15 {
        let got = call_string(
            &mut runtime,
            "spawnBatch(I)Ljava/lang/String;",
            &[Value::Int(batch)],
        );
        assert_eq!(got.as_deref(), Some(want.as_str()), "{round}번째");
        runtime.collect_garbage().unwrap();
        // 몇 번 돌린 뒤에는 객체 수가 그대로다 (스레드도 그 값들도 남지 않는다).
        if round >= 2 {
            let objects = runtime.memory().objects;
            assert_eq!(*settled.get_or_insert(objects), objects, "{round}번째");
        }
    }
}

/// `System.gc()`는 그 자리에서가 아니라 다음 조용한 때에 수집하게 한다.
#[test]
fn weak_references_are_cleared_when_nothing_else_holds_the_object() {
    let storage = TempDir::new("weak");
    let mut runtime = runtime(&storage);
    runtime.call(CASES, "weakSetup()V", &[]).unwrap();
    runtime.collect_garbage().expect("조용한 때다");
    // 놓은 객체의 약한 참조는 비워져 줄에 서고, 쥐고 있는 객체의 것은 그대로다. 무른 참조는
    // 비워지지 않는다. 약한 키의 표(WeakHashMap)에서는 놓은 키의 줄들이 사라진다.
    let report = runtime.call(CASES, "weakReport()I", &[]).unwrap();
    assert_eq!(report, Some(Value::Int(255)));
    // 한 번 더 수집해도 쥐고 있는 것은 남는다.
    runtime.collect_garbage().expect("조용한 때다");
    let kept = runtime.call(CASES, "weakReport()I", &[]).unwrap();
    let Some(Value::Int(bits)) = kept else {
        panic!("{kept:?}")
    };
    // 줄은 이미 비웠으니 "둘이 줄에 섰다"(8)만 빠진다.
    assert_eq!(bits, 255 - 8);
}

#[test]
fn system_gc_asks_for_a_collection_soon() {
    // 수집을 기회마다 돌리는 검사 방식에서는 횟수를 셀 수 없다.
    if std::env::var_os("MEARI_GC_STRESS").is_some() {
        return;
    }
    let storage = TempDir::new("ask");
    let mut runtime = runtime(&storage);
    call_string(&mut runtime, "sorting()Ljava/lang/String;", &[]).unwrap();
    runtime.run_pending().unwrap();
    assert_eq!(runtime.memory().collections, 0, "아직 쌓인 것이 적다");
    runtime.call("Ljava/lang/System;", "gc()V", &[]).unwrap();
    assert_eq!(runtime.memory().collections, 0);
    runtime.run_pending().unwrap();
    let memory = runtime.memory();
    assert_eq!(memory.collections, 1);
    assert!(memory.freed > 0);
    // 부탁은 한 번으로 끝난다.
    runtime.run_pending().unwrap();
    assert_eq!(runtime.memory().collections, 1);
}

/// 저장된 객체가 어떻게 망가져 있어도 읽기는 자바 예외로 끝난다 (런타임 오류나 패닉이
/// 아니다). 바이트마다 잘라 보고, 뒤집어 보고, 0xff로 바꿔 본다.
#[test]
fn damaged_saved_objects_fail_with_java_exceptions() {
    let storage = TempDir::new("damaged");
    let mut runtime = runtime(&storage);
    let got = call_string(
        &mut runtime,
        "damagedSerialization(I)Ljava/lang/String;",
        &[Value::Int(1)],
    )
    .unwrap();
    let (read, failed) = got.split_once(' ').unwrap();
    let (read, failed): (u32, u32) = (read.parse().unwrap(), failed.parse().unwrap());
    assert!(failed > 1000, "대부분은 읽다가 예외가 나야 한다: {got}");
    assert!(read < failed, "{got}");
}

/// 수집 없이 스레드를 계속 만들면 한도에 걸리고, 그것은 앱이 받을 수 있는 자바 오류다.
#[test]
fn too_many_threads_without_collection_is_a_java_error() {
    let storage = TempDir::new("toomany");
    let mut runtime = runtime(&storage);
    let error = runtime
        .call(
            CASES,
            "spawnBatch(I)Ljava/lang/String;",
            &[Value::Int(1100)],
        )
        .unwrap_err()
        .to_string();
    assert!(error.contains("OutOfMemoryError"), "{error}");
}

const MOTION_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/motion.apk"
);

fn texts(app: &mut App) -> Vec<String> {
    use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 480, 360).unwrap();
    canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// 앱을 오래 켜 두어도 객체가 쌓이지 않고, 닫은 화면의 뷰들은 지워진다.
#[test]
fn a_running_app_stays_the_same_size() {
    let mut app = App::open_with_manual_clock(MOTION_APK, None).unwrap();
    texts(&mut app);
    app.advance(10_000).unwrap();
    app.collect_garbage().unwrap();
    let early = app.memory().objects;

    // 10분 동안: 공이 3만 번 움직이고, 1초마다 글자가 바뀌고, 벽에서 130번쯤 튕긴다.
    app.advance(600_000).unwrap();
    assert_eq!(texts(&mut app)[0], "610초 / 만듦 보임");
    app.collect_garbage().unwrap();
    let late = app.memory().objects;
    assert!(late <= early + 5, "10초 뒤 {early}개, 10분 뒤 {late}개");
    eprintln!("움직임 앱: 10초 뒤 {early}개, 10분 뒤 {late}개");

    // 두 번째 화면을 열었다 닫으면 그 화면과 뷰들은 쓰레기가 된다. (처음 열 때는 그
    // 화면의 클래스와 문자열 상수가 새로 생겨 남으므로, 한 번 열었다 닫은 뒤에 센다.)
    assert!(app.click(240, 340).unwrap());
    app.key(true, meari_runtime::keys::BACK, 0).unwrap();
    app.key(false, meari_runtime::keys::BACK, 0).unwrap();
    app.collect_garbage().unwrap();
    let before = app.memory().objects;
    assert!(app.click(240, 340).unwrap());
    let shown = texts(&mut app);
    assert_eq!(shown[0], "설명");
    app.collect_garbage().unwrap();
    let open = app.memory().objects;
    assert!(open > before, "열린 화면의 객체들은 살아 있다");
    assert_eq!(texts(&mut app), shown, "수집 뒤에도 화면은 그대로다");

    app.key(true, meari_runtime::keys::BACK, 0).unwrap();
    app.key(false, meari_runtime::keys::BACK, 0).unwrap();
    app.collect_garbage().unwrap();
    let closed = app.memory().objects;
    assert!(closed < open, "닫기 전 {open}개, 닫은 뒤 {closed}개");
    assert!(
        closed <= before + 2,
        "열기 전 {before}개, 닫은 뒤 {closed}개"
    );

    // 수집 뒤에도 앱은 하던 일을 계속한다.
    app.advance(1000).unwrap();
    let shown = texts(&mut app).join(" / ");
    assert!(shown.starts_with("611초"), "{shown}");
    assert!(
        shown.contains("설명 닫힘: 요청 5, 결과 0, 말 없음"),
        "{shown}"
    );
}
