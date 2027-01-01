//! 앱을 실행하지 않고 빠진 기능을 찾는 조사([`App::survey`])를 검증한다.

use meari_runtime::App;

fn fixture(name: &str) -> String {
    format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// 메아리에서 돌아가는 테스트 앱들에는 빠진 것이 없다고 나와야 한다. 조사가 있는 기능을
/// 없다고 하면(이름표에만 있는 주석 타입 등) 여기서 드러난다.
#[test]
fn apps_that_run_have_nothing_missing() {
    for name in [
        "hello.apk",
        "counter.apk",
        "label.apk",
        "menu.apk",
        "draw.apk",
        "motion.apk",
    ] {
        let survey = App::survey(fixture(name)).unwrap();
        assert!(survey.is_complete(), "{name}: {survey:#?}");
        assert!(survey.app_classes >= 2, "{name}");
        assert!(survey.outside_classes >= 5, "{name}");
        assert!(survey.outside_members >= 10, "{name}");
    }
}

/// 메모 앱은 입력창(EditText)을 쓴다. 메아리에 아직 없으므로 그것만 나와야 한다.
/// (입력창이 생기면 이 테스트는 다른 본보기로 바꾼다.)
#[test]
fn the_missing_class_is_named_with_what_the_app_uses_from_it() {
    let survey = App::survey(fixture("memo.apk")).unwrap();
    assert!(!survey.is_complete());
    let classes: Vec<&str> = survey.missing_classes.keys().map(String::as_str).collect();
    assert_eq!(classes, ["android.widget.EditText"]);
    let uses: Vec<&str> = survey.missing_classes["android.widget.EditText"]
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(uses, ["<init>(Context)", "getText()"]);
    assert!(survey.missing_members.is_empty(), "{survey:#?}");
    assert!(survey.missing_views.is_empty());
    assert!(survey.native_libraries.is_empty());
}

#[test]
fn a_broken_file_is_an_error() {
    assert!(App::survey(fixture("corelib.dex")).is_err());
    assert!(App::survey(fixture("no-such.apk")).is_err());
}
