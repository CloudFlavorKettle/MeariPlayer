//! 자바 기본 부품 검사: AOSP에서 가져온 숫자·컬렉션 클래스와 런타임이 직접 구현한
//! 문자열을 쓰는 자바 프로그램(testapps/corelib)을 메아리에서 돌린 결과가 진짜
//! 자바(JVM)에서 돌린 결과와 같은지 비교한다.

use meari_dex::Dex;
use meari_runtime::{Runtime, Value};

const CASES: &str = "Ldev/meari/corelib/Cases;";

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// 테스트가 끝나면 지워지는 임시 폴더.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("meari-test-{}-{name}", std::process::id()));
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

/// 검사용 런타임. 앱이 보는 `/data/data/test`를 임시 폴더에 잇는다.
fn runtime(storage: &TempDir) -> Runtime {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&fixture("corelib.dex")).unwrap())
        .unwrap();
    runtime.mount("/data/data/test", &storage.0);
    runtime.set_property("java.io.tmpdir", "/data/data/test/cache");
    runtime
}

/// 검사 하나를 새 런타임에서 돌려 결과 문자열을 얻는다.
fn run_case(name: &str) -> Result<String, String> {
    let storage = TempDir::new(name);
    let mut runtime = runtime(&storage);
    let key = format!("{name}()Ljava/lang/String;");
    match runtime.call(CASES, &key, &[]) {
        Ok(Some(Value::Ref(Some(text)))) => runtime
            .string_value(text)
            .ok_or_else(|| "문자열이 아닌 값을 돌려주었습니다".to_string()),
        Ok(other) => Err(format!("문자열이 아닌 값을 돌려주었습니다: {other:?}")),
        Err(error) => Err(error.to_string()),
    }
}

#[test]
fn results_match_the_real_jvm() {
    let expected = String::from_utf8(fixture("corelib.expected.txt")).unwrap();
    let mut failures = Vec::new();
    let mut count = 0;
    for line in expected.lines() {
        let (name, want) = line.split_once('\t').expect("이름<탭>결과");
        count += 1;
        match run_case(name) {
            Ok(got) if got == want => {}
            Ok(got) => failures.push(format!("{name}\n  자바:   {want}\n  메아리: {got}")),
            Err(error) => failures.push(format!("{name}\n  자바:   {want}\n  오류:   {error}")),
        }
    }
    assert!(count >= 25, "검사가 {count}개뿐입니다");
    assert!(
        failures.is_empty(),
        "{count}개 중 {}개가 다릅니다:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// 가져오지 않은 클래스를 쓰면 조용히 넘어가지 않고 이름을 담은 오류로 멈춘다.
#[test]
fn missing_core_class_is_named() {
    let mut runtime = Runtime::new().unwrap();
    let error = runtime
        .call("Ljava/util/concurrent/ConcurrentHashMap;", "size()I", &[])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Ljava/util/concurrent/ConcurrentHashMap;"),
        "{error}"
    );
}

/// `System.out`·`System.err`에 쓴 글이 런타임의 콘솔로 나온다.
#[test]
fn system_out_reaches_the_console() {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&fixture("corelib.dex")).unwrap())
        .unwrap();
    runtime.capture_console();
    runtime.call(CASES, "sayHello()V", &[]).unwrap();
    let output = String::from_utf8(runtime.take_console_output()).unwrap();
    assert_eq!(output, "안녕, 메아리\n2번째\n오류 쪽\n줄바꿈 없음");
}

/// 정규식의 문법이 틀렸거나 끝없이 되돌아가는 정규식은 멈춤이나 런타임 오류가 아니라
/// 앱이 받을 수 있는 자바 예외다.
#[test]
fn bad_regexes_are_java_exceptions() {
    let mut runtime = Runtime::new().unwrap();
    let mut split = |text: &str, pattern: &str| {
        let text = runtime.new_string(text).unwrap();
        let pattern = runtime.new_string(pattern).unwrap();
        runtime
            .call_virtual(text, "matches(Ljava/lang/String;)Z", &[pattern.into()])
            .map_err(|error| error.to_string())
    };
    assert_eq!(split("a1b22c", "[a-c0-9]+"), Ok(Some(Value::Int(1))));
    for broken in ["[a-", "(", "*a", "\\", "(?<name", "\\p{Nope}"] {
        let error = split("abc", broken).expect_err(broken);
        assert!(
            error.contains("PatternSyntaxException"),
            "{broken}: {error}"
        );
    }
    let slow = split(&"a".repeat(40), "(a+)+b\\1").unwrap_err();
    assert!(slow.contains("IllegalStateException"), "{slow}");
}

/// 앱이 쓴 파일은 이어 둔 폴더에 실제로 생기고, 그 밖으로는 나가지 못한다.
#[test]
fn files_stay_inside_the_mounted_folder() {
    let storage = TempDir::new("sandbox");
    let mut runtime = runtime(&storage);
    let mut write = |path: &str| {
        let class = runtime.find_class("Ljava/io/FileOutputStream;").unwrap();
        let stream = runtime.new_object(class).unwrap();
        let path = runtime.new_string(path).unwrap();
        let opened = runtime.call(
            "Ljava/io/FileOutputStream;",
            "<init>(Ljava/lang/String;)V",
            &[stream.into(), path.into()],
        );
        opened.map(|_| {
            runtime
                .call_virtual(stream, "write(I)V", &[Value::Int(65)])
                .unwrap();
            runtime.call_virtual(stream, "close()V", &[]).unwrap();
        })
    };

    write("/data/data/test/note.txt").unwrap();
    assert_eq!(std::fs::read(storage.0.join("note.txt")).unwrap(), b"A");
    // 한글 이름도 그대로 쓴다.
    write("/data/data/test/메모/../메모.txt").unwrap();
    assert!(storage.0.join("메모.txt").is_file());

    // `..`으로 빠져나가려는 경로, 이어지지 않은 곳, 이 컴퓨터의 진짜 경로.
    let outside = storage.0.with_extension("outside");
    for path in [
        "/data/data/test/../escaped.txt".to_string(),
        "/data/data/other/x.txt".to_string(),
        "/sdcard/x.txt".to_string(),
        outside.to_string_lossy().into_owned(),
    ] {
        let error = write(&path).unwrap_err();
        assert!(
            error.is_exception("Ljava/io/FileNotFoundException;"),
            "{path}: {error}"
        );
    }
    assert!(!outside.exists());
    assert!(!storage.0.parent().unwrap().join("escaped.txt").exists());
}

/// 검사 하나(void 메서드)를 부른 결과.
fn run_void(name: &str) -> (Runtime, meari_runtime::Result<Option<Value>>) {
    let storage = TempDir::new(name);
    let mut runtime = runtime(&storage);
    let result = runtime.call(CASES, &format!("{name}()V"), &[]);
    (runtime, result)
}

#[test]
fn an_uncaught_exception_in_a_thread_stops_the_program() {
    // 스레드를 시작하는 것까지는 된다. 스레드가 차례를 받아 돌다가 예외가 난다.
    let (mut runtime, started) = run_void("threadCrash");
    started.unwrap();
    let error = runtime.run_pending().unwrap_err().to_string();
    assert!(error.contains("IllegalStateException"), "{error}");
    assert!(error.contains("스레드에서 난 오류"), "{error}");
    // 죽은 스레드는 다시 돌지 않는다.
    assert!(!runtime.run_pending().unwrap());
    assert_eq!(runtime.next_event(), None);
}

#[test]
fn waiting_that_can_never_end_is_an_error_not_a_hang() {
    for case in ["waitForever", "deadlock"] {
        let (_runtime, result) = run_void(case);
        let error = result.unwrap_err().to_string();
        assert!(error.contains("서로를 기다리며"), "{case}: {error}");
    }
}

#[test]
fn time_is_the_runtimes_own_clock() {
    let storage = TempDir::new("clock");
    let mut runtime = runtime(&storage);
    runtime.use_manual_clock();
    let before = runtime.now_nanos();
    let wall = runtime.wall_millis();
    // 손으로 돌리는 시계에서는 잠드는 만큼만 시간이 흐른다 (진짜로 기다리지 않는다).
    let started = std::time::Instant::now();
    runtime
        .call("Ljava/lang/Thread;", "sleep(J)V", &[Value::Long(60_000)])
        .unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    assert_eq!(runtime.now_nanos() - before, 60_000_000_000);
    assert_eq!(runtime.wall_millis() - wall, 60_000);
    runtime.advance(250).unwrap();
    assert_eq!(runtime.now_nanos() - before, 60_250_000_000);
}
