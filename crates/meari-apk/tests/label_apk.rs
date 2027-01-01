//! 리소스가 든 테스트 앱(`tests/fixtures/label.apk`)으로 리소스 표 읽기를 검증한다.

use meari_apk::resources::Unit;
use meari_apk::{Apk, Error, ResValue, Resources};

const LABEL_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/label.apk"
);
const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);

fn resources() -> Resources {
    Apk::open(LABEL_APK).unwrap().resources().unwrap()
}

fn id(resources: &Resources, kind: &str, name: &str) -> u32 {
    resources
        .find(kind, name)
        .unwrap_or_else(|| panic!("{kind}/{name}이 없다"))
}

#[test]
fn app_name_comes_from_resources() {
    let mut apk = Apk::open(LABEL_APK).unwrap();
    let manifest = apk.manifest().unwrap();
    let resources = apk.resources().unwrap();
    assert_eq!(manifest.label(&resources).as_deref(), Some("메아리 이름표"));
    // 리소스 표가 없으면 이름을 알 수 없다.
    assert_eq!(manifest.label(&Resources::empty()), None);
}

#[test]
fn an_app_without_resources_has_an_empty_table() {
    let mut apk = Apk::open(HELLO_APK).unwrap();
    let resources = apk.resources().unwrap();
    assert!(resources.ids().is_empty());
    let manifest = apk.manifest().unwrap();
    assert_eq!(manifest.label(&resources).as_deref(), Some("Hello Meari"));
}

#[test]
fn reads_each_kind_of_value() {
    let r = resources();
    assert_eq!(r.string(id(&r, "string", "button")), Some("색 보기"));
    assert_eq!(
        r.get(id(&r, "color", "sky")),
        Some(&ResValue::Color(0xFF1B2450))
    );
    assert_eq!(
        r.get(id(&r, "color", "moon")),
        Some(&ResValue::Color(0x80FFD98A))
    );
    assert_eq!(r.get(id(&r, "integer", "answer")), Some(&ResValue::Int(42)));
    assert_eq!(r.get(id(&r, "bool", "yes")), Some(&ResValue::Bool(true)));
    assert_eq!(
        r.get(id(&r, "dimen", "gap")),
        Some(&ResValue::Dimension {
            value: 16.0,
            unit: Unit::Dp
        })
    );
}

#[test]
fn ids_have_names() {
    let r = resources();
    let greeting = id(&r, "string", "greeting");
    assert_eq!(greeting >> 24, 0x7f, "앱의 리소스는 0x7f로 시작한다");
    assert_eq!(r.name(greeting), Some(("string", "greeting")));
    assert_eq!(
        r.describe(greeting),
        format!("@string/greeting ({greeting:#010x})")
    );
    assert_eq!(r.describe(0x7f99_0000), "0x7f990000");
    assert!(r.contains(greeting));
    assert!(!r.contains(0x7f99_0000));
}

#[test]
fn references_are_followed() {
    let r = resources();
    let alias = id(&r, "string", "alias");
    let greeting = id(&r, "string", "greeting");
    assert_eq!(r.get(alias), Some(&ResValue::Reference(greeting)));
    assert_eq!(r.string(alias), Some("리소스에서 온 글자"));
}

#[test]
fn the_default_value_wins_over_conditional_ones() {
    let r = resources();
    let greeting = id(&r, "string", "greeting");
    let variants = r.variants(greeting);
    assert_eq!(variants.len(), 2);
    assert!(variants
        .iter()
        .any(|(config, value)| config.language == "fr"
            && *value == ResValue::String("Texte venu des ressources".into())));
    assert_eq!(r.string(greeting), Some("리소스에서 온 글자"));
}

#[test]
fn wrong_kind_and_missing_ids_give_none() {
    let r = resources();
    assert_eq!(r.string(id(&r, "color", "sky")), None);
    assert_eq!(r.get(0x7f99_0000), None);
    assert_eq!(r.resolve(0), None);
}

#[test]
fn damaged_tables_are_errors_not_panics() {
    let bytes = Apk::open(LABEL_APK)
        .unwrap()
        .read_file("resources.arsc")
        .unwrap();
    assert!(matches!(
        Resources::parse(b"not a table"),
        Err(Error::Resources(_))
    ));
    assert!(Resources::parse(&[]).is_err());
    // 어디서 잘려도, 어느 바이트가 바뀌어도 패닉하지 않는다.
    for len in 0..bytes.len() {
        let _ = Resources::parse(&bytes[..len]);
    }
    for at in 0..bytes.len() {
        for flip in [0x01u8, 0x80, 0xFF] {
            let mut damaged = bytes.clone();
            damaged[at] ^= flip;
            let _ = Resources::parse(&damaged);
        }
    }
}
