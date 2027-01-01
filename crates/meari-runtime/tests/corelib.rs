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

/// 검사 하나를 새 런타임에서 돌려 결과 문자열을 얻는다.
fn run_case(name: &str) -> Result<String, String> {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&fixture("corelib.dex")).unwrap())
        .unwrap();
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

/// 정규식이 필요한 구분자는 아직 안 되고, 무엇이 없는지 알려 준다.
#[test]
fn regex_split_is_reported() {
    let mut runtime = Runtime::new().unwrap();
    let text = runtime.new_string("a1b22c").unwrap();
    let pattern = runtime.new_string("[0-9]+").unwrap();
    let error = runtime
        .call_virtual(
            text,
            "split(Ljava/lang/String;)[Ljava/lang/String;",
            &[pattern.into()],
        )
        .unwrap_err();
    assert!(error.to_string().contains("정규식"), "{error}");
}
