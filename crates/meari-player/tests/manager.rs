//! 관리 창을 진짜 창으로 띄워, 앱을 넣고 시작하고 끄는 흐름을 확인한다 (윈도우 전용).
//!
//! 앱 창은 실제 `meariw.exe`가 띄운다. 저장 폴더는 임시 폴더를 쓴다.

#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use meari_player::manager::view::{Action, Panel, Scene};
use meari_player::manager::window::ManagerWindow;
use meari_player::manager::Manager;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(name)
}

/// 그 일을 하는 자리를 마우스로 누른다.
fn press(window: &ManagerWindow, action: Action) {
    let area = window.scene().area_of(action).unwrap_or_else(|| {
        panic!(
            "{action:?}을 누를 자리가 없음: {:?}",
            window.scene().texts()
        )
    });
    let (x, y) = area.center();
    window.click(x, y);
}

/// 화면에 그 글이 나타날 때까지 기다린다.
fn wait_for(window: &ManagerWindow, text: &str) -> Scene {
    let start = Instant::now();
    loop {
        window.refresh();
        let scene = window.scene();
        if scene.texts().iter().any(|shown| shown.contains(text)) {
            return scene;
        }
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "{text:?}가 나타나지 않음: {:?}",
            scene.texts()
        );
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn apps_can_be_added_started_and_stopped() {
    let root = std::env::temp_dir().join(format!("meari-manager-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    // 관리 창이 띄우는 앱 창도 같은 임시 폴더를 쓰게 한다.
    std::env::set_var("MEARI_DATA_DIR", &root);

    let manager = Manager::new(
        Some(root.clone()),
        PathBuf::from(env!("CARGO_BIN_EXE_meariw")),
    );
    let window = ManagerWindow::open(manager).unwrap();
    assert!(window.scene().texts().contains(&"앱을 넣어 보세요"));

    // 앱이 아닌 파일은 거절한다.
    assert!(window.add(Path::new(file!())).is_err());
    window.add(&fixture("hello.apk")).unwrap();
    window.add(&fixture("camera.apk")).unwrap();
    let texts = window.scene().texts().join("\n");
    assert!(
        texts.contains("Hello Meari") && texts.contains("Meari Camera"),
        "{texts}"
    );

    // 시작하면 앱 창이 뜨고 "실행 중"이 된다. 기록에는 창을 띄운 것이 남는다.
    press(&window, Action::Select(0));
    assert!(window
        .scene()
        .texts()
        .contains(&"아직 실행해 보지 않았어요"));
    press(&window, Action::Toggle);
    assert!(wait_for(&window, "실행 중").texts().contains(&"끄기"));
    press(&window, Action::Open(Panel::Log));
    wait_for(&window, "창 띄움 480 × 360");
    press(&window, Action::ClosePanel);

    // 끄면 다시 "꺼져 있음".
    press(&window, Action::Toggle);
    assert!(wait_for(&window, "꺼져 있음").texts().contains(&"시작"));

    // 메아리에 없는 기능을 쓰는 앱은 켜지지 않고, 무엇이 없는지 보여 준다.
    press(&window, Action::Select(1));
    press(&window, Action::Toggle);
    let scene = wait_for(&window, "켜지지 않음");
    assert!(scene.texts().contains(&"다시 시작"));
    assert!(scene.texts().contains(&"아직 대답 못 하는 기능 1개"));
    press(&window, Action::Open(Panel::Missing));
    let texts = window.scene().texts().join("\n");
    assert!(texts.contains("Camera"), "{texts}");
    assert!(texts.contains("android.hardware.Camera"), "{texts}");

    // 작은 창에서는 까닭을 말로 보여 준다. 다시 크게 할 수 있다.
    press(&window, Action::ClosePanel);
    press(&window, Action::Small);
    let texts = window.scene().texts().join(" ");
    assert!(texts.contains("Camera 기능이 없어서"), "{texts}");
    press(&window, Action::Large);
    assert!(window.scene().texts().contains(&"메아리 플레이어"));

    // 창 크기 설정은 저장되고, 목록에서 빼면 사라진다.
    press(&window, Action::Open(Panel::Settings));
    press(&window, Action::CycleSize);
    assert!(window.scene().texts().contains(&"휴대폰 세로 360 × 640"));
    press(&window, Action::Remove);
    let texts = window.scene().texts().join("\n");
    assert!(
        !texts.contains("Meari Camera") && texts.contains("Hello Meari"),
        "{texts}"
    );
    let saved = std::fs::read_to_string(root.join(".meari").join("library.txt")).unwrap();
    assert!(
        saved.contains("size\t1") && !saved.contains("camera.apk"),
        "{saved}"
    );

    drop(window);
    let _ = std::fs::remove_dir_all(&root);
}
