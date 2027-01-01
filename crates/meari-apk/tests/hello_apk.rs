//! 커밋된 테스트 앱(`tests/fixtures/hello.apk`)으로 APK 읽기를 검증한다.

use meari_apk::axml::{self, Value};
use meari_apk::{Apk, Error};

const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);

#[test]
fn lists_files_in_apk() {
    let apk = Apk::open(HELLO_APK).unwrap();
    let mut names: Vec<&str> = apk.file_names().collect();
    names.sort();
    assert_eq!(names, ["AndroidManifest.xml", "classes.dex"]);
}

#[test]
fn finds_dex_files() {
    assert_eq!(
        Apk::open(HELLO_APK).unwrap().dex_file_names(),
        ["classes.dex"]
    );
}

#[test]
fn reads_manifest() {
    let manifest = Apk::open(HELLO_APK).unwrap().manifest().unwrap();
    assert_eq!(manifest.package, "dev.meari.hello");
    assert_eq!(manifest.version_code, Some(1));
    assert_eq!(manifest.version_name.as_deref(), Some("1.0"));
    assert_eq!(manifest.min_sdk_version, Some(21));
    assert_eq!(manifest.target_sdk_version, Some(23));
    assert_eq!(
        manifest.application_label,
        Some(Value::String("Hello Meari".into()))
    );
    assert_eq!(manifest.activities.len(), 1);
}

#[test]
fn finds_launcher_activity() {
    let manifest = Apk::open(HELLO_APK).unwrap().manifest().unwrap();
    let launcher = manifest.launcher_activity().unwrap();
    assert_eq!(launcher.class_name, "dev.meari.hello.HelloActivity");
}

#[test]
fn classes_dex_has_dex_magic() {
    let dex = Apk::open(HELLO_APK)
        .unwrap()
        .read_file("classes.dex")
        .unwrap();
    assert_eq!(&dex[..4], b"dex\n");
}

#[test]
fn missing_entry_is_reported_by_name() {
    let result = Apk::open(HELLO_APK).unwrap().read_file("nope.txt");
    assert!(matches!(result, Err(Error::MissingEntry(name)) if name == "nope.txt"));
}

#[test]
fn not_a_zip_is_an_error() {
    assert!(Apk::from_bytes(b"this is not a zip".to_vec()).is_err());
}

/// 잘린 입력이나 뒤틀린 입력에서 패닉하지 않고 오류를 돌려줘야 한다.
#[test]
fn damaged_manifest_never_panics() {
    let bytes = Apk::open(HELLO_APK)
        .unwrap()
        .read_file("AndroidManifest.xml")
        .unwrap();
    assert!(axml::parse(&bytes).is_ok());

    for len in 0..bytes.len() {
        assert!(axml::parse(&bytes[..len]).is_err(), "길이 {len}에서 성공함");
    }
    for i in 0..bytes.len() {
        for flip in [0x01u8, 0x80, 0xFF] {
            let mut damaged = bytes.clone();
            damaged[i] ^= flip;
            let _ = axml::parse(&damaged);
        }
    }
}
