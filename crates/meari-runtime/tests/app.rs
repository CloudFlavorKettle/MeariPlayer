//! 1단계의 핵심 시나리오를 창 없이 검증한다:
//! 앱을 띄운다 → 화면에 "안녕"과 버튼이 보인다 → 버튼을 누른다 → 글자가 바뀐다.
//!
//! 여기서는 가짜가 없다. 앱의 바이트코드, 자바 기본 클래스, 안드로이드 뷰가 모두
//! 런타임의 진짜 구현이고, 그리기 명령만 기록용 캔버스가 받는다.

use meari_runtime::canvas::{Color, DrawCommand, HeadlessCanvas, Rect};
use meari_runtime::java::OBJECT;
use meari_runtime::{android, App, ErrorKind, NativeClass, ObjRef, Runtime, Value};

const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);
const WIDTH: i32 = 400;
const HEIGHT: i32 = 300;

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

/// 그려진 버튼의 바탕 사각형.
fn button_rect(canvas: &HeadlessCanvas) -> Rect {
    let rects: Vec<Rect> = canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect { rect, color } if *color != Color::WHITE => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(rects.len(), 1, "버튼 바탕은 하나여야 한다");
    rects[0]
}

#[test]
fn app_opens_with_title_and_first_screen() {
    let mut app = App::open(HELLO_APK).unwrap();
    assert_eq!(app.title(), "Hello Meari");
    assert_eq!(app.package(), "dev.meari.hello");
    assert!(app.needs_redraw(), "처음에는 그릴 것이 있다");

    let canvas = render(&mut app);
    assert_eq!(canvas.texts(), ["안녕", "눌러 보세요"]);
    assert!(!app.needs_redraw(), "그린 뒤에는 요청이 없다");
}

#[test]
fn clicking_the_button_changes_the_label() {
    let mut app = App::open(HELLO_APK).unwrap();
    let (x, y) = button_rect(&render(&mut app)).center();

    assert!(app.click(x, y).unwrap());
    assert!(app.needs_redraw(), "글자가 바뀌었으니 다시 그려야 한다");
    assert_eq!(
        render(&mut app).texts(),
        ["메아리! 1번 눌렀어요", "눌러 보세요"]
    );

    assert!(app.click(x, y).unwrap());
    assert!(app.click(x, y).unwrap());
    assert_eq!(
        render(&mut app).texts(),
        ["메아리! 3번 눌렀어요", "눌러 보세요"]
    );
}

#[test]
fn clicking_elsewhere_does_nothing() {
    let mut app = App::open(HELLO_APK).unwrap();
    let canvas = render(&mut app);
    let button = button_rect(&canvas);

    // 글자(안녕) 위, 버튼 아래 빈 곳, 창 밖.
    for (x, y) in [
        (10, 10),
        (WIDTH / 2, button.y + button.height + 50),
        (-5, -5),
        (WIDTH + 10, 10),
    ] {
        assert!(!app.click(x, y).unwrap(), "({x}, {y})");
    }
    assert!(!app.needs_redraw());
    assert_eq!(render(&mut app).texts(), ["안녕", "눌러 보세요"]);
}

#[test]
fn layout_stacks_views_vertically() {
    let mut app = App::open(HELLO_APK).unwrap();
    let canvas = render(&mut app);

    // 맨 먼저 창 전체를 흰색으로 지운다.
    assert_eq!(
        canvas.commands[0],
        DrawCommand::FillRect {
            rect: Rect::new(0, 0, WIDTH, HEIGHT),
            color: Color::WHITE
        }
    );
    let text_positions: Vec<(&str, i32, i32)> = canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.as_str(), *x, *y)),
            _ => None,
        })
        .collect();
    let (label, button_text) = (text_positions[0], text_positions[1]);
    let button = button_rect(&canvas);

    // 글자는 왼쪽 위에, 버튼은 그 아래에 창 너비만큼.
    assert_eq!((label.1, label.2), (4, 4));
    assert!(button.y > label.2, "버튼이 글자 아래에 있어야 한다");
    assert_eq!((button.x, button.width), (2, WIDTH - 4));
    // 버튼 글자는 버튼 안에, 가로로 가운데에 있다.
    assert!(button.contains(button_text.1, button_text.2));
    let text_width = 18 * "눌러 보세요".chars().filter(|c| !c.is_ascii()).count() as i32 + 9;
    assert_eq!(button_text.1, (WIDTH - text_width) / 2);
}

/// 창 크기가 바뀌면 버튼 자리도 따라 바뀌고, 클릭은 새 자리에서 통한다.
#[test]
fn resizing_moves_the_click_target() {
    let mut app = App::open(HELLO_APK).unwrap();
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 800, 600).unwrap();
    let button = button_rect(&canvas);
    assert_eq!(button.width, 800 - 4);
    assert!(app.click(700, button.center().1).unwrap());
}

// ---- 뷰 API를 직접 부르는 테스트 ----

fn android_runtime() -> Runtime {
    let mut runtime = Runtime::new().unwrap();
    android::register(&mut runtime).unwrap();
    runtime
}

/// `new 클래스(context)`.
fn new_view(runtime: &mut Runtime, class: &str) -> ObjRef {
    let id = runtime.find_class(class).unwrap();
    let object = runtime.new_object(id).unwrap();
    runtime
        .call(
            class,
            "<init>(Landroid/content/Context;)V",
            &[object.into(), Value::NULL],
        )
        .unwrap();
    object
}

const ADD_VIEW: &str = "addView(Landroid/view/View;)V";

#[test]
fn a_view_can_only_have_one_parent() {
    let mut runtime = android_runtime();
    let first = new_view(&mut runtime, android::LINEAR_LAYOUT);
    let second = new_view(&mut runtime, android::LINEAR_LAYOUT);
    let child = new_view(&mut runtime, android::TEXT_VIEW);

    runtime
        .call_virtual(first, ADD_VIEW, &[child.into()])
        .unwrap();
    for (parent, child) in [(second, child), (first, child), (first, first)] {
        let error = runtime
            .call_virtual(parent, ADD_VIEW, &[child.into()])
            .unwrap_err();
        assert!(
            error.is_exception("Ljava/lang/IllegalStateException;"),
            "{error}"
        );
    }
    let error = runtime
        .call_virtual(first, ADD_VIEW, &[Value::NULL])
        .unwrap_err();
    assert!(error.is_exception("Ljava/lang/NullPointerException;"));
}

#[test]
fn set_text_accepts_any_char_sequence() {
    let mut runtime = android_runtime();
    let label = new_view(&mut runtime, android::TEXT_VIEW);
    let text_of = |runtime: &Runtime| match &android::view(runtime, label).unwrap().widget {
        android::Widget::Text { text, .. } => text.clone(),
        other => panic!("TextView가 아니다: {other:?}"),
    };
    let set_text = "setText(Ljava/lang/CharSequence;)V";

    // String이 아닌 CharSequence(StringBuilder)도 받는다.
    let builder_class = runtime.find_class("Ljava/lang/StringBuilder;").unwrap();
    let builder = runtime.new_object(builder_class).unwrap();
    let hello = runtime.new_string("빌더").unwrap();
    runtime
        .call(
            "Ljava/lang/StringBuilder;",
            "<init>(Ljava/lang/String;)V",
            &[builder.into(), hello.into()],
        )
        .unwrap();
    runtime
        .call_virtual(label, set_text, &[builder.into()])
        .unwrap();
    assert_eq!(text_of(&runtime), "빌더");

    runtime
        .call_virtual(label, set_text, &[Value::NULL])
        .unwrap();
    assert_eq!(text_of(&runtime), "");
}

/// 클릭 처리기가 없는 뷰를 누르면, 처리기가 있는 부모에게 올라간다.
#[test]
fn clicks_bubble_up_to_a_clickable_parent() {
    use std::cell::Cell;
    use std::rc::Rc;

    let mut runtime = android_runtime();
    let clicked: Rc<Cell<Option<ObjRef>>> = Rc::default();
    let seen = clicked.clone();
    runtime
        .define_class(
            NativeClass::new("LListener;", Some(OBJECT))
                .implements(android::ON_CLICK_LISTENER)
                .method("onClick", "(Landroid/view/View;)V", move |_, args| {
                    seen.set(args[1].as_ref().flatten());
                    Ok(None)
                }),
        )
        .unwrap();
    let listener_class = runtime.find_class("LListener;").unwrap();
    let listener = runtime.new_object(listener_class).unwrap();

    let root = new_view(&mut runtime, android::LINEAR_LAYOUT);
    let label = new_view(&mut runtime, android::TEXT_VIEW);
    let text = runtime.new_string("글자").unwrap();
    runtime
        .call_virtual(label, "setText(Ljava/lang/CharSequence;)V", &[text.into()])
        .unwrap();
    runtime
        .call_virtual(root, ADD_VIEW, &[label.into()])
        .unwrap();
    runtime
        .call_virtual(
            root,
            "setOnClickListener(Landroid/view/View$OnClickListener;)V",
            &[listener.into()],
        )
        .unwrap();

    let mut canvas = HeadlessCanvas::new();
    android::ui::render(&mut runtime, root, &mut canvas, 200, 100).unwrap();
    // 글자 위를 눌렀지만, 처리기는 부모에 있으므로 부모가 눌린 것으로 전달된다.
    assert!(android::ui::click(&mut runtime, root, 10, 10).unwrap());
    assert_eq!(clicked.get(), Some(root));
}

#[test]
fn views_without_constructor_are_rejected() {
    let mut runtime = android_runtime();
    let class = runtime.find_class(android::TEXT_VIEW).unwrap();
    let raw = runtime.new_object(class).unwrap();
    let text = runtime.new_string("x").unwrap();
    let error = runtime
        .call_virtual(raw, "setText(Ljava/lang/CharSequence;)V", &[text.into()])
        .unwrap_err();
    assert!(matches!(error.kind, ErrorKind::InvalidCode(_)));
}

#[test]
fn not_an_apk_is_reported() {
    let error = App::open(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .err()
        .unwrap();
    assert!(matches!(error.kind, ErrorKind::Apk(_)));
}

/// 저장 폴더를 주지 않으면 앱은 파일을 쓸 수 없고, 그 사실을 앱이 알 수 있다.
#[test]
fn without_a_data_folder_saving_fails_visibly() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/counter.apk"
    );
    let mut app = App::open_in(apk, None).unwrap();
    assert_eq!(render(&mut app).texts(), ["처음 오셨네요", "하나 더"]);
    assert!(app.click(200, 45).unwrap());
    assert_eq!(render(&mut app).texts(), ["저장하지 못했어요", "하나 더"]);
}

#[test]
fn text_and_colors_come_from_resources() {
    let apk = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/label.apk"
    );
    let mut app = App::open_in(apk, None).unwrap();
    // 앱 이름도 리소스에서 온다.
    assert_eq!(app.title(), "메아리 이름표");
    let canvas = render(&mut app);
    assert_eq!(
        canvas.texts(),
        [
            "리소스에서 온 글자",
            // 다른 리소스를 가리키는 리소스
            "리소스에서 온 글자",
            "42 true",
            "색 보기"
        ]
    );
    let (x, y) = button_rect(&canvas).center();
    assert!(app.click(x, y).unwrap());
    // 없는 번호는 앱이 잡을 수 있는 예외가 된다. 글자가 아닌 리소스(색)를 글자로 달라고 하면
    // 폰에서처럼 글자로 바꿔 주고 예외는 나지 않는다.
    assert_eq!(render(&mut app).texts()[2], "ff1b2450 80ffd98a 없음");
}

/// 다른 앱들을 조사하며 메운 작은 부품들: 색상·채도·밝기, 언어 이름, 글자 뷰의 링크 방식.
#[test]
fn small_parts_found_by_the_survey() {
    let mut runtime = android_runtime();

    // 색상·채도·밝기 → 색 → 다시 색상·채도·밝기.
    let floats = runtime.find_class("[F").unwrap();
    let color = "Landroid/graphics/Color;";
    for (hsv, expected) in [
        ([0.0f32, 1.0, 1.0], 0xFFFF_0000u32),
        ([120.0, 1.0, 1.0], 0xFF00_FF00),
        ([240.0, 1.0, 0.5], 0xFF00_0080),
        ([60.0, 0.0, 1.0], 0xFFFF_FFFF),
    ] {
        let array = runtime.new_array(floats, 3).unwrap();
        *runtime.array_mut(array).unwrap() = meari_runtime::ArrayData::Float(hsv.to_vec());
        let got = runtime.call(color, "HSVToColor([F)I", &[array.into()]);
        assert_eq!(got.unwrap(), Some(Value::Int(expected as i32)), "{hsv:?}");

        let back = runtime.new_array(floats, 3).unwrap();
        let args = [Value::Int(expected as i32), back.into()];
        runtime.call(color, "colorToHSV(I[F)V", &args).unwrap();
        let Some(meari_runtime::ArrayData::Float(back)) = runtime.array(back) else {
            panic!("실수 배열이 아닙니다");
        };
        // 채도가 0이면 색상은 뜻이 없다.
        let from = if hsv[1] == 0.0 { 1 } else { 0 };
        for i in from..3 {
            assert!((back[i] - hsv[i]).abs() < 0.01, "{hsv:?} → {back:?}");
        }
    }

    // 언어 이름.
    let tag = runtime.new_string("ko-KR").unwrap();
    let locale = runtime
        .call(
            "Ljava/util/Locale;",
            "forLanguageTag(Ljava/lang/String;)Ljava/util/Locale;",
            &[tag.into()],
        )
        .unwrap();
    let Some(Value::Ref(Some(locale))) = locale else {
        panic!("Locale이 아닙니다");
    };
    let name = runtime
        .call_virtual(locale, "toString()Ljava/lang/String;", &[])
        .unwrap();
    let Some(Value::Ref(Some(name))) = name else {
        panic!("문자열이 아닙니다");
    };
    assert_eq!(runtime.string_value(name).unwrap(), "ko_KR");

    // 글자 뷰는 링크 누르는 방식을 받아만 두고, 그 이름을 알림으로 남긴다.
    let label = new_view(&mut runtime, "Landroid/widget/TextView;");
    let method = runtime
        .call(
            "Landroid/text/method/LinkMovementMethod;",
            "getInstance()Landroid/text/method/MovementMethod;",
            &[],
        )
        .unwrap()
        .unwrap();
    runtime
        .call_virtual(
            label,
            "setMovementMethod(Landroid/text/method/MovementMethod;)V",
            &[method],
        )
        .unwrap();
    let notices = runtime.take_notices();
    assert!(
        notices.iter().any(|n| n.contains("setMovementMethod")),
        "{notices:?}"
    );
}
