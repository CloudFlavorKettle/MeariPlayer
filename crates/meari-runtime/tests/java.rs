//! 자바 기본 클래스(Object, String, StringBuilder)의 네이티브 구현을 검증한다.

use meari_runtime::java::{CHAR_SEQUENCE, OBJECT, STRING, STRING_BUILDER};
use meari_runtime::{ErrorKind, NativeClass, ObjRef, Runtime, Value};

const TO_STRING: &str = "toString()Ljava/lang/String;";
const EQUALS: &str = "equals(Ljava/lang/Object;)Z";

fn runtime() -> Runtime {
    Runtime::new().unwrap()
}

/// `new StringBuilder()`.
fn new_builder(runtime: &mut Runtime) -> ObjRef {
    let class = runtime.find_class(STRING_BUILDER).unwrap();
    let builder = runtime.new_object(class).unwrap();
    runtime
        .call(STRING_BUILDER, "<init>()V", &[builder.into()])
        .unwrap();
    builder
}

/// 메서드를 부르고 돌아온 문자열의 내용을 꺼낸다.
fn text(runtime: &mut Runtime, object: ObjRef, key: &str, args: &[Value]) -> String {
    match runtime.call_virtual(object, key, args).unwrap() {
        Some(Value::Ref(Some(string))) => runtime.string_value(string).unwrap(),
        other => panic!("문자열이 아닌 것이 돌아왔다: {other:?}"),
    }
}

fn int(runtime: &mut Runtime, object: ObjRef, key: &str, args: &[Value]) -> i32 {
    runtime
        .call_virtual(object, key, args)
        .unwrap()
        .unwrap()
        .as_int()
        .unwrap()
}

#[test]
fn string_length_counts_utf16_units() {
    let mut runtime = runtime();
    for (content, length) in [("", 0), ("abc", 3), ("안녕", 2), ("😀", 2)] {
        let string = runtime.new_string(content).unwrap();
        assert_eq!(
            int(&mut runtime, string, "length()I", &[]),
            length,
            "{content}"
        );
    }
}

#[test]
fn string_equals_compares_content() {
    let mut runtime = runtime();
    let a = runtime.new_string("메아리").unwrap();
    let same = runtime.new_string("메아리").unwrap();
    let different = runtime.new_string("메아리!").unwrap();
    let builder = new_builder(&mut runtime);

    assert_ne!(a, same, "서로 다른 객체여야 비교가 의미 있다");
    assert_eq!(int(&mut runtime, a, EQUALS, &[same.into()]), 1);
    assert_eq!(int(&mut runtime, a, EQUALS, &[different.into()]), 0);
    assert_eq!(int(&mut runtime, a, EQUALS, &[builder.into()]), 0);
    assert_eq!(int(&mut runtime, a, EQUALS, &[Value::NULL]), 0);
}

/// 자바 명세에 정해진 해시 계산과 같아야 한다 (실제 자바에서 얻은 값).
#[test]
fn string_hash_code_matches_java() {
    let mut runtime = runtime();
    for (content, hash) in [("", 0), ("a", 97), ("hello", 99162322), ("안녕", 1611021)] {
        let string = runtime.new_string(content).unwrap();
        assert_eq!(
            int(&mut runtime, string, "hashCode()I", &[]),
            hash,
            "{content}"
        );
    }
    // 길면 int 범위를 넘어 돌아간다.
    let long = runtime
        .new_string("The quick brown fox jumps over the lazy dog")
        .unwrap();
    assert_eq!(int(&mut runtime, long, "hashCode()I", &[]), -609428141);
}

#[test]
fn string_to_string_is_itself() {
    let mut runtime = runtime();
    let string = runtime.new_string("x").unwrap();
    let result = runtime.call_virtual(string, TO_STRING, &[]).unwrap();
    assert_eq!(result, Some(Value::from(string)));
}

#[test]
fn string_is_a_char_sequence() {
    let mut runtime = runtime();
    let string = runtime.find_class(STRING).unwrap();
    let builder = runtime.find_class(STRING_BUILDER).unwrap();
    let char_sequence = runtime.find_class(CHAR_SEQUENCE).unwrap();
    assert!(runtime.is_subclass(string, char_sequence));
    assert!(runtime.is_subclass(builder, char_sequence));
    assert!(!runtime.is_subclass(char_sequence, string));
}

#[test]
fn object_defaults_use_identity() {
    let mut runtime = runtime();
    runtime
        .define_class(NativeClass::new("Lcom/example/Thing;", Some(OBJECT)))
        .unwrap();
    let class = runtime.find_class("Lcom/example/Thing;").unwrap();
    let a = runtime.new_object(class).unwrap();
    let b = runtime.new_object(class).unwrap();

    assert_eq!(int(&mut runtime, a, EQUALS, &[a.into()]), 1);
    assert_eq!(int(&mut runtime, a, EQUALS, &[b.into()]), 0);
    let hash = int(&mut runtime, a, "hashCode()I", &[]);
    assert_eq!(hash, int(&mut runtime, a, "hashCode()I", &[]));
    assert_ne!(hash, int(&mut runtime, b, "hashCode()I", &[]));
    assert_eq!(
        text(&mut runtime, a, TO_STRING, &[]),
        format!("com.example.Thing@{hash:x}")
    );
}

#[test]
fn string_builder_appends_each_type() {
    let mut runtime = runtime();
    let builder = new_builder(&mut runtime);
    let hello = runtime.new_string("안녕 ").unwrap();
    let append = |runtime: &mut Runtime, signature: &str, arg: Value| {
        let key = format!("append({signature})Ljava/lang/StringBuilder;");
        // append는 이어서 쓸 수 있게 자기 자신을 돌려준다.
        assert_eq!(
            runtime.call_virtual(builder, &key, &[arg]).unwrap(),
            Some(Value::from(builder))
        );
    };
    append(&mut runtime, "Ljava/lang/String;", hello.into());
    append(&mut runtime, "I", Value::Int(-42));
    append(&mut runtime, "C", Value::Int('!' as i32));
    append(&mut runtime, "Z", Value::Int(1));
    append(&mut runtime, "Z", Value::Int(0));
    append(&mut runtime, "I", Value::Int(i32::MIN));
    append(&mut runtime, "Ljava/lang/String;", Value::NULL);

    let expected = "안녕 -42!truefalse-2147483648null";
    assert_eq!(text(&mut runtime, builder, TO_STRING, &[]), expected);
    assert_eq!(
        int(&mut runtime, builder, "length()I", &[]),
        expected.encode_utf16().count() as i32
    );
}

#[test]
fn string_builder_appends_objects_through_to_string() {
    let mut runtime = runtime();
    runtime
        .define_class(NativeClass::new("LNamed;", Some(OBJECT)).method(
            "toString",
            "()Ljava/lang/String;",
            |runtime, _| Ok(Some(runtime.new_string("이름")?.into())),
        ))
        .unwrap();
    let class = runtime.find_class("LNamed;").unwrap();
    let named = runtime.new_object(class).unwrap();
    let string = runtime.new_string("+문자열").unwrap();
    let builder = new_builder(&mut runtime);

    let key = "append(Ljava/lang/Object;)Ljava/lang/StringBuilder;";
    for arg in [named.into(), string.into(), Value::NULL] {
        runtime.call_virtual(builder, key, &[arg]).unwrap();
    }
    assert_eq!(
        text(&mut runtime, builder, TO_STRING, &[]),
        "이름+문자열null"
    );
}

#[test]
fn string_builder_can_start_from_a_string() {
    let mut runtime = runtime();
    let class = runtime.find_class(STRING_BUILDER).unwrap();
    let builder = runtime.new_object(class).unwrap();
    let start = runtime.new_string("시작").unwrap();
    let init = "<init>(Ljava/lang/String;)V";
    runtime
        .call(STRING_BUILDER, init, &[builder.into(), start.into()])
        .unwrap();
    assert_eq!(text(&mut runtime, builder, TO_STRING, &[]), "시작");

    let other = runtime.new_object(class).unwrap();
    let error = runtime
        .call(STRING_BUILDER, init, &[other.into(), Value::NULL])
        .unwrap_err();
    assert!(error.is_exception("Ljava/lang/NullPointerException;"));
}

/// toString은 그 순간의 내용을 복사한 새 문자열이다.
#[test]
fn string_builder_to_string_is_a_snapshot() {
    let mut runtime = runtime();
    let builder = new_builder(&mut runtime);
    let key = "append(I)Ljava/lang/StringBuilder;";
    runtime
        .call_virtual(builder, key, &[Value::Int(1)])
        .unwrap();
    let first = runtime
        .call_virtual(builder, TO_STRING, &[])
        .unwrap()
        .unwrap();
    runtime
        .call_virtual(builder, key, &[Value::Int(2)])
        .unwrap();

    let first = first.as_ref().flatten().unwrap();
    assert_eq!(runtime.string_value(first).as_deref(), Some("1"));
    assert_eq!(text(&mut runtime, builder, TO_STRING, &[]), "12");
}

#[test]
fn string_builder_without_constructor_is_an_error() {
    let mut runtime = runtime();
    let class = runtime.find_class(STRING_BUILDER).unwrap();
    let raw = runtime.new_object(class).unwrap();
    let error = runtime.call_virtual(raw, TO_STRING, &[]).unwrap_err();
    assert!(matches!(error.kind, ErrorKind::InvalidCode(_)));
}

/// 아직 구현하지 않은 메서드는 이름을 알려 주며 멈춘다.
#[test]
fn unimplemented_method_is_reported_by_name() {
    let mut runtime = runtime();
    let string = runtime.new_string("abc").unwrap();
    let error = runtime
        .call_virtual(string, "split(Ljava/lang/String;)[Ljava/lang/String;", &[])
        .unwrap_err();
    assert_eq!(
        error.kind,
        ErrorKind::MethodNotFound(
            "Ljava/lang/String;->split(Ljava/lang/String;)[Ljava/lang/String;".into()
        )
    );
}
