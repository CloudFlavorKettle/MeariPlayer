//! 자잘한 부품을 검증한다 (`tests/fixtures/extras.apk`, 소스는 `testapps/extras`): 권한 묻기,
//! 종류로 찾는 서비스, 거꾸로 세는 타이머(`CountDownTimer`), 숫자 고르기(`NumberPicker`),
//! 안드로이드 자체의 색, 공유 저장소(없음), Base64, 어댑터를 쓰는 대화 상자, `<view class>`.

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::App;

const EXTRAS_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/extras.apk"
);

fn open() -> App {
    App::open_with_manual_clock(EXTRAS_APK, None).unwrap()
}

fn render(app: &mut App) -> HeadlessCanvas {
    app.tick().unwrap();
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    canvas
}

/// 화면의 글자들과 그 자리.
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    render(app)
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.clone(), *x, *y)),
            _ => None,
        })
        .collect()
}

fn joined(app: &mut App) -> String {
    texts(app)
        .iter()
        .map(|(text, _, _)| text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn click(app: &mut App, label: &str) {
    let texts = texts(app);
    let (_, x, y) = texts
        .iter()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("{label}이(가) 없습니다: {texts:?}"));
    app.click(x + 2, y + 2).unwrap();
}

/// 화면의 글자를 빈칸 없이 이은 것 (긴 글은 너비에 따라 어디서든 접히므로).
fn squeezed(app: &mut App) -> String {
    joined(app).replace(' ', "")
}

#[test]
fn services_colors_and_base64() {
    let mut app = open();
    let all = squeezed(&mut app);
    // 종류로 찾은 서비스 셋은 있고, 서비스가 아닌 것은 null이다. 안드로이드 자체의 색.
    assert!(all.contains("truetruetruetrueffffffffff99cc000"), "{all}");
    // Base64의 표준·웹용 글자, 되돌린 길이와 끝의 줄 바꿈, 새 번호, Intent에 적은 것,
    // 권한 설명은 필요 없다.
    assert!(
        all.contains("+/8AAQI=-_8AAQI5true1true다른.앱2false"),
        "{all}"
    );
    let notices = app.take_notices();
    assert!(
        notices
            .iter()
            .any(|notice| notice.contains("java.util.Timer.class")),
        "{notices:?}"
    );
    assert!(
        !notices.iter().any(|notice| notice.contains("속성 class")),
        "{notices:?}"
    );
}

#[test]
fn without_a_data_folder_there_is_no_shared_storage() {
    let mut app = open();
    let all = squeezed(&mut app);
    // 없다고 답하고, 쓸 수 없고, 앱의 자리도 null이다.
    assert!(all.contains("removed못씀falsefalsenullfalse"), "{all}");
}

#[test]
fn shared_storage_is_a_folder_of_this_app_only() {
    let root = std::env::temp_dir().join(format!("meari-extras-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    {
        let mut app = App::open_with_manual_clock(EXTRAS_APK, Some(&root)).unwrap();
        let all = squeezed(&mut app);
        // 있다고 답하고, 쓴 파일이 폰의 두 경로(/storage/emulated/0, /sdcard) 모두에서 보인다.
        assert!(all.contains("mounted써짐truetrue"), "{all}");
        assert!(
            all.contains("/storage/emulated/0/Android/data/dev.meari.extras/files/Picturestrue"),
            "{all}"
        );
    }
    // 이 컴퓨터에서는 앱 폴더 안의 sdcard 폴더다.
    let shared = root.join("dev.meari.extras/sdcard");
    assert!(shared.join("meari.txt").is_file());
    assert!(shared
        .join("Android/data/dev.meari.extras/files/Pictures")
        .is_dir());
    assert!(shared.join("Android/data/dev.meari.extras/cache").is_dir());
    // 앱 폴더 밖에는 아무것도 생기지 않았다.
    let made: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(made, ["dev.meari.extras"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn view_tag_with_class_attribute_draws_framework_color() {
    let mut app = open();
    let canvas = render(&mut app);
    // `<view class="…$Swatch">`: 500을 바랐지만 부모가 준 40x30에 맞췄고, 짙은 빨강으로 칠했다.
    let image = canvas
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::Image { image, .. } if image.width() == 40 && image.height() == 30 => {
                Some(image.clone())
            }
            _ => None,
        })
        .expect("40x30 그림이 없습니다");
    assert_eq!(
        image.pixel(20, 15).map(|argb| argb & 0x00FF_FFFF),
        Some(0x00CC_0000)
    );
    // 글자 뷰의 바탕은 앱의 색이 가리키는 안드로이드의 연두색이다.
    assert!(canvas.commands.iter().any(|command| matches!(
        command,
        DrawCommand::FillRect { color, .. } if color.0 & 0x00FF_FFFF == 0x0099_CC00
    )));
}

#[test]
fn permissions_are_granted_on_the_next_turn() {
    let mut app = open();
    click(&mut app, "권한 묻기");
    // 물은 자리에서 바로 답하지 않고, 다음 차례에 답한다.
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    let before: Vec<String> = canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(before.iter().any(|text| text == "권한: 물음"), "{before:?}");
    let all = joined(&mut app);
    assert!(
        all.contains("권한 7: CAMERA=0 WRITE_EXTERNAL_STORAGE=0"),
        "{all}"
    );
}

#[test]
fn count_down_timer_ticks_and_finishes() {
    let mut app = open();
    click(&mut app, "세기");
    assert!(joined(&mut app).contains("타이머: 1번째, 남은 3000"));
    app.advance(1000).unwrap();
    assert!(joined(&mut app).contains("타이머: 2번째, 남은 2000"));
    app.advance(1000).unwrap();
    assert!(joined(&mut app).contains("타이머: 3번째, 남은 1000"));
    app.advance(1000).unwrap();
    assert!(joined(&mut app).contains("타이머: 끝 (3번)"));
    app.advance(5000).unwrap();
    assert!(joined(&mut app).contains("타이머: 끝 (3번)"));
    // 다시 세다가 멈추면 더 오지 않는다.
    click(&mut app, "세기");
    app.advance(1000).unwrap();
    assert!(joined(&mut app).contains("타이머: 2번째"));
    click(&mut app, "멈추기");
    app.advance(5000).unwrap();
    app.collect_garbage();
    assert!(joined(&mut app).contains("타이머: 멈춤 (2번)"));
}

#[test]
fn number_picker_steps_and_wraps() {
    let mut app = open();
    click(&mut app, "▲");
    assert!(joined(&mut app).contains("숫자: 2 → 3 (3)"));
    // 값이 셋뿐이면 끝에서 멈춘다 (넷부터 처음으로 돈다).
    click(&mut app, "▲");
    assert!(joined(&mut app).contains("숫자: 2 → 3 (3)"));
    click(&mut app, "▼");
    click(&mut app, "▼");
    assert!(joined(&mut app).contains("숫자: 2 → 1 (1)"));
}

#[test]
fn dialog_lists_adapter_rows() {
    let mut app = open();
    click(&mut app, "고르기");
    let all = joined(&mut app);
    assert!(
        all.contains("과일") && all.contains("사과") && all.contains("감"),
        "{all}"
    );
    click(&mut app, "배");
    let all = joined(&mut app);
    assert!(all.contains("고름: 배"), "{all}");
    assert!(!all.contains("사과"), "{all}");
}
