//! 해석기 검사: 자바 프로그램(testapps/interp)을 메아리 런타임에서 돌린 결과가
//! 진짜 자바(JVM)에서 돌린 결과와 같은지 비교한다.

use meari_dex::Dex;
use meari_runtime::{Runtime, Value};

const CASES: &str = "Ldev/meari/interp/Cases;";

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn runtime(dex: &str) -> Runtime {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&fixture(dex)).unwrap())
        .unwrap();
    runtime
}

/// 검사 하나를 새 런타임에서 돌려 결과 문자열을 얻는다.
fn run_case(dex: &str, name: &str) -> Result<String, String> {
    let mut runtime = runtime(dex);
    let key = format!("{name}()Ljava/lang/String;");
    match runtime.call(CASES, &key, &[]) {
        Ok(Some(Value::Ref(Some(text)))) => runtime
            .string_value(text)
            .ok_or_else(|| "문자열이 아닌 값을 돌려주었습니다".to_string()),
        Ok(other) => Err(format!("문자열이 아닌 값을 돌려주었습니다: {other:?}")),
        Err(error) => Err(error.to_string()),
    }
}

/// 앱을 배포할 때의 방식으로 변환한 DEX.
#[test]
fn results_match_the_real_jvm() {
    compare_with_jvm("interp.dex");
}

/// 디버그 방식으로 변환한 DEX. 같은 프로그램이지만 나오는 명령어가 다르다.
#[test]
fn debug_build_results_match_the_real_jvm() {
    compare_with_jvm("interp-debug.dex");
}

fn compare_with_jvm(dex: &str) {
    let expected = String::from_utf8(fixture("interp.expected.txt")).unwrap();
    let mut failures = Vec::new();
    let mut count = 0;
    for line in expected.lines() {
        let (name, want) = line.split_once('\t').expect("이름<탭>결과");
        count += 1;
        match run_case(dex, name) {
            Ok(got) if got == want => {}
            Ok(got) => failures.push(format!("{name}\n  자바:   {want}\n  메아리: {got}")),
            Err(error) => failures.push(format!("{name}\n  자바:   {want}\n  오류:   {error}")),
        }
    }
    assert!(count >= 30, "검사가 {count}개뿐입니다");
    assert!(
        failures.is_empty(),
        "{dex}: {count}개 중 {}개가 다릅니다:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn call(runtime: &mut Runtime, key: &str, args: &[Value]) -> meari_runtime::Result<Option<Value>> {
    runtime.call(CASES, key, args)
}

/// 아무도 받지 않은 예외는 클래스, 메시지, 지나온 메서드들과 함께 보고된다.
#[test]
fn uncaught_exceptions_are_reported() {
    let mut runtime = runtime("interp.dex");
    let error = call(&mut runtime, "risky(I)I", &[Value::Int(-1)]).unwrap_err();
    assert!(error.is_exception("Ldev/meari/interp/Cases$AppException;"));
    assert_eq!(error.exception_message(), Some("음수: -1"));
    assert_eq!(error.trace.len(), 1);
    assert!(error.trace[0].starts_with("Ldev/meari/interp/Cases;->risky(I)I +0x"));
    assert!(error
        .to_string()
        .starts_with("자바 예외 dev.meari.interp.Cases$AppException: 음수: -1"));

    // 메서드 네 개를 거슬러 올라온다.
    let error = call(&mut runtime, "depth(I)I", &[Value::Int(3)]).unwrap_err();
    assert_eq!(error.exception_message(), Some("바닥"));
    assert_eq!(error.trace.len(), 4);

    let error = call(&mut runtime, "risky(I)I", &[Value::Int(0)]).unwrap_err();
    assert!(error.is_exception("Ljava/lang/IllegalArgumentException;"));
}

/// 끝없는 재귀는 StackOverflowError가 되고, 그 뒤에도 런타임을 계속 쓸 수 있다.
#[test]
fn endless_recursion_becomes_stack_overflow_error() {
    let mut runtime = runtime("interp.dex");
    for _ in 0..3 {
        let error = call(&mut runtime, "forever(I)I", &[Value::Int(0)]).unwrap_err();
        assert!(error.is_exception("Ljava/lang/StackOverflowError;"));
    }
    // 호출 깊이를 세는 값이 제자리로 돌아왔어야 깊은 재귀가 다시 된다.
    assert_eq!(
        call(&mut runtime, "sumTo(I)I", &[Value::Int(3000)]).unwrap(),
        Some(Value::Int(4_501_500))
    );
}

/// long과 double 인자·반환값이 런타임 바깥과도 오간다.
#[test]
fn wide_values_cross_the_runtime_boundary() {
    let mut runtime = runtime("interp.dex");
    let args = [
        Value::Int(1),
        Value::Long(10_000_000_000),
        Value::Int(2),
        Value::Long(-3),
    ];
    assert_eq!(
        call(&mut runtime, "addLongs(IJIJ)J", &args).unwrap(),
        Some(Value::Long(10_000_000_000))
    );
    assert_eq!(
        call(&mut runtime, "factorial(I)J", &[Value::Int(20)]).unwrap(),
        Some(Value::Long(2_432_902_008_176_640_000))
    );
    // 종류가 다른 인자는 거절한다.
    let wrong = [Value::Int(1), Value::Int(2), Value::Int(3), Value::Long(4)];
    assert!(call(&mut runtime, "addLongs(IJIJ)J", &wrong).is_err());
}

/// 손상된 DEX에서 패닉하지 않는다: 바이트를 하나씩 바꿔 가며 검사 몇 개를 돌린다.
#[test]
fn corrupted_bytecode_does_not_panic() {
    let original = fixture("interp.dex");
    // 간단한 난수로 바꿀 자리와 값을 고른다 (실행할 때마다 같은 순서).
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..300 {
        let mut bytes = original.clone();
        for _ in 0..3 {
            let at = (next() % bytes.len() as u64) as usize;
            bytes[at] = next() as u8;
        }
        let Ok(dex) = Dex::parse_without_checksum(&bytes) else {
            continue;
        };
        let Ok(mut runtime) = Runtime::new() else {
            continue;
        };
        if runtime.load_dex(dex).is_err() {
            continue;
        }
        for name in [
            "intOps",
            "arrays2d",
            "exceptions",
            "enums",
            "manyRegisters",
            "switches",
        ] {
            // 결과가 맞든 틀리든 오류든 상관없다. 패닉과 무한 대기만 없으면 된다.
            let _ = runtime.call(CASES, &format!("{name}()Ljava/lang/String;"), &[]);
        }
    }
}

/// 런타임의 부품을 거치는 재귀는 Rust 스택을 쓴다. 윈도우의 기본 스택(1MB)에서도
/// 스택이 넘치기 전에 StackOverflowError로 멈춰야 한다.
#[test]
fn recursion_through_natives_fits_a_small_stack() {
    let result = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| run_case("interp-debug.dex", "recursionThroughRuntime"))
        .unwrap()
        .join()
        .expect("스택이 넘치면 안 된다");
    assert_eq!(result.as_deref(), Ok("java.lang.StackOverflowError"));
}
