//! 커밋된 테스트 앱의 classes.dex로 DEX 파서를 검증한다.

use meari_apk::Apk;
use meari_dex::{access, ClassDef, Dex, Error};

const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);
const ACTIVITY: &str = "Ldev/meari/hello/HelloActivity;";
const LISTENER: &str = "Ldev/meari/hello/HelloActivity$1;";

fn hello_bytes() -> Vec<u8> {
    Apk::open(HELLO_APK)
        .unwrap()
        .read_file("classes.dex")
        .unwrap()
}

fn hello() -> Dex {
    Dex::parse(&hello_bytes()).unwrap()
}

/// 클래스에 정의된 메서드들을 읽기 좋은 꼴로.
fn method_names(dex: &Dex, class: &ClassDef) -> Vec<String> {
    class
        .direct_methods
        .iter()
        .chain(&class.virtual_methods)
        .map(|m| dex.method_display(m.method).unwrap())
        .collect()
}

#[test]
fn lists_both_classes() {
    let dex = hello();
    let mut names: Vec<String> = dex
        .classes()
        .iter()
        .map(|c| dex.type_name(c.class).unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "dev.meari.hello.HelloActivity",
            "dev.meari.hello.HelloActivity$1"
        ]
    );
}

#[test]
fn activity_class_is_described() {
    let dex = hello();
    let class = dex.find_class(ACTIVITY).unwrap();
    assert_eq!(class.access_flags & access::PUBLIC, access::PUBLIC);
    assert_eq!(
        dex.type_name(class.superclass.unwrap()).unwrap(),
        "android.app.Activity"
    );
    assert_eq!(
        dex.string(class.source_file.unwrap()),
        Some("HelloActivity.java")
    );

    let fields: Vec<String> = class
        .instance_fields
        .iter()
        .map(|f| dex.field_display(f.field).unwrap())
        .collect();
    assert!(fields.contains(&"android.widget.TextView label".to_string()));
    assert!(fields.contains(&"int count".to_string()));

    let methods = method_names(&dex, class);
    assert!(methods.contains(&"void <init>()".to_string()));
    assert!(methods.contains(&"void onCreate(android.os.Bundle)".to_string()));
}

#[test]
fn listener_class_implements_on_click_listener() {
    let dex = hello();
    let class = dex.find_class(LISTENER).unwrap();
    let interfaces: Vec<String> = class
        .interfaces
        .iter()
        .map(|&t| dex.type_name(t).unwrap())
        .collect();
    assert_eq!(interfaces, ["android.view.View$OnClickListener"]);
    assert!(method_names(&dex, class).contains(&"void onClick(android.view.View)".to_string()));
}

#[test]
fn on_create_has_code() {
    let dex = hello();
    let class = dex.find_class(ACTIVITY).unwrap();
    let on_create = class
        .virtual_methods
        .iter()
        .find(|m| dex.string(dex.method(m.method).unwrap().name) == Some("onCreate"))
        .unwrap();
    let code = on_create.code.as_ref().unwrap();
    // this + Bundle = 인자 2개.
    assert_eq!(code.ins_size, 2);
    assert!(code.registers_size >= code.ins_size);
    assert!(!code.insns.is_empty());
}

#[test]
fn strings_include_korean_text_from_the_app() {
    let dex = hello();
    assert!(dex.strings().iter().any(|s| s == "안녕"));
    assert!(dex.strings().iter().any(|s| s == "눌러 보세요"));
}

#[test]
fn checksum_mismatch_is_detected() {
    let mut bytes = hello_bytes();
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    assert!(matches!(Dex::parse(&bytes), Err(Error::Invalid(msg)) if msg.contains("체크섬")));
}

#[test]
fn rejects_non_dex_and_unknown_versions() {
    assert!(Dex::parse(b"not a dex").is_err());
    assert!(Dex::parse(&[0u8; 0x70]).is_err());

    let mut bytes = hello_bytes();
    bytes[4..7].copy_from_slice(b"099");
    assert!(matches!(Dex::parse(&bytes), Err(Error::Unsupported(_))));
}

/// 잘린 입력이나 뒤틀린 입력에서 패닉하지 않고 오류를 돌려줘야 한다.
#[test]
fn damaged_dex_never_panics() {
    let bytes = hello_bytes();
    for len in 0..bytes.len() {
        assert!(
            Dex::parse_without_checksum(&bytes[..len]).is_err(),
            "길이 {len}에서 성공함"
        );
    }
    for i in 0..bytes.len() {
        for flip in [0x01u8, 0x80, 0xFF] {
            let mut damaged = bytes.clone();
            damaged[i] ^= flip;
            // 어떤 결과든 괜찮지만, 성공했다면 출력용 함수들도 안전해야 한다.
            if let Ok(dex) = Dex::parse_without_checksum(&damaged) {
                for class in dex.classes() {
                    let _ = dex.type_name(class.class);
                    let _ = method_names(&dex, class);
                }
            }
        }
    }
}
