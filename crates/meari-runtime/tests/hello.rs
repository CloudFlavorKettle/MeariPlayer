//! 테스트 앱의 바이트코드를 해석기로 실제로 실행해 본다.
//!
//! 안드로이드 클래스(Activity, TextView …)는 아직 런타임에 없으므로, 여기서는
//! 호출을 기록만 하는 가짜 클래스를 등록해서 쓴다.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use meari_apk::Apk;
use meari_dex::Dex;
use meari_runtime::{ErrorKind, NativeClass, ObjRef, Result, Runtime, Value};

const HELLO_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/hello.apk"
);
const ACTIVITY: &str = "Ldev/meari/hello/HelloActivity;";
const LISTENER: &str = "Ldev/meari/hello/HelloActivity$1;";
const OBJECT: &str = "Ljava/lang/Object;";

fn hello_bytes() -> Vec<u8> {
    Apk::open(HELLO_APK)
        .unwrap()
        .read_file("classes.dex")
        .unwrap()
}

/// hello.apk를 올리고, 앱이 상속하는 최소한의 가짜 클래스만 등록한 런타임.
fn runtime_with(dex: Dex) -> Runtime {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .define_class(
            NativeClass::new("Landroid/app/Activity;", Some(OBJECT)).method(
                "<init>",
                "()V",
                |_, _| Ok(None),
            ),
        )
        .unwrap();
    runtime
        .define_class(
            NativeClass::interface("Landroid/view/View$OnClickListener;")
                .abstract_method("onClick", "(Landroid/view/View;)V"),
        )
        .unwrap();
    runtime.load_dex(dex).unwrap();
    runtime
}

fn runtime() -> Runtime {
    runtime_with(Dex::parse(&hello_bytes()).unwrap())
}

/// `new HelloActivity()`.
fn new_activity(runtime: &mut Runtime) -> ObjRef {
    let class = runtime.find_class(ACTIVITY).unwrap();
    let activity = runtime.new_object(class).unwrap();
    runtime
        .call(ACTIVITY, "<init>()V", &[activity.into()])
        .unwrap();
    activity
}

#[test]
fn constructor_chains_to_the_superclass() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    assert_eq!(
        runtime.get_field(activity, "count:I").unwrap(),
        Value::Int(0)
    );
    assert_eq!(
        runtime
            .get_field(activity, "label:Landroid/widget/TextView;")
            .unwrap(),
        Value::NULL
    );
}

/// `count++`를 하는 합성 메서드: iget, add-int/lit8, iput, return.
#[test]
fn counter_accessor_increments_the_field() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    let increment = format!("access$008({ACTIVITY})I");
    let read = format!("access$000({ACTIVITY})I");

    // 후위 증가라 이전 값을 돌려준다.
    assert_eq!(
        runtime
            .call(ACTIVITY, &increment, &[activity.into()])
            .unwrap(),
        Some(Value::Int(0))
    );
    assert_eq!(
        runtime
            .call(ACTIVITY, &increment, &[activity.into()])
            .unwrap(),
        Some(Value::Int(1))
    );
    assert_eq!(
        runtime.call(ACTIVITY, &read, &[activity.into()]).unwrap(),
        Some(Value::Int(2))
    );
    assert_eq!(
        runtime.get_field(activity, "count:I").unwrap(),
        Value::Int(2)
    );
}

#[test]
fn object_accessor_returns_null_for_unset_field() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    let key = format!("access$100({ACTIVITY})Landroid/widget/TextView;");
    assert_eq!(
        runtime.call(ACTIVITY, &key, &[activity.into()]).unwrap(),
        Some(Value::NULL)
    );
}

/// 익명 클래스의 생성자: 바깥 객체를 필드에 넣고 Object의 생성자를 부른다.
#[test]
fn listener_remembers_its_activity() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    let class = runtime.find_class(LISTENER).unwrap();
    let listener = runtime.new_object(class).unwrap();
    runtime
        .call(
            LISTENER,
            &format!("<init>({ACTIVITY})V"),
            &[listener.into(), activity.into()],
        )
        .unwrap();
    assert_eq!(
        runtime
            .get_field(listener, &format!("this$0:{ACTIVITY}"))
            .unwrap(),
        Value::from(activity)
    );

    let interface = runtime
        .find_class("Landroid/view/View$OnClickListener;")
        .unwrap();
    assert!(runtime.is_subclass(class, interface));
}

#[test]
fn null_receiver_is_reported() {
    let mut runtime = runtime();
    runtime.find_class(ACTIVITY).unwrap();
    let error = runtime
        .call(
            ACTIVITY,
            &format!("access$000({ACTIVITY})I"),
            &[Value::NULL],
        )
        .unwrap_err();
    assert!(error.is_exception("Ljava/lang/NullPointerException;"));
    assert!(error.exception_message().unwrap().contains("count:I"));
}

/// 런타임에 없는 API를 부르면 조용히 넘어가지 않고 이름을 알려 준다.
#[test]
fn missing_api_is_reported_by_name() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    let error = runtime
        .call_virtual(activity, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL])
        .unwrap_err();
    assert_eq!(
        error.kind,
        ErrorKind::MethodNotFound("Landroid/app/Activity;->onCreate(Landroid/os/Bundle;)V".into())
    );
    // 어디서 불렀는지도 남는다.
    assert_eq!(
        error.trace,
        [format!(
            "{ACTIVITY}->onCreate(Landroid/os/Bundle;)V +0x0000"
        )]
    );
}

#[test]
fn missing_class_is_reported_by_name() {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .load_dex(Dex::parse(&hello_bytes()).unwrap())
        .unwrap();
    let error = runtime.find_class(ACTIVITY).unwrap_err();
    assert_eq!(
        error.kind,
        ErrorKind::ClassNotFound("Landroid/app/Activity;".into())
    );
    // 실패한 뒤에도 클래스 자체가 없어진 것으로 보이면 안 된다.
    let again = runtime.find_class(ACTIVITY).unwrap_err();
    assert_eq!(
        again.kind,
        ErrorKind::ClassNotFound("Landroid/app/Activity;".into())
    );
}

/// 지원하지 않는 명령어는 이름을 찍고 멈춘다.
#[test]
fn unsupported_instruction_is_reported_by_name() {
    // access$000의 코드 `iget v0, v0, count; return v0`에서 return을 쓰이지 않는 번호로 바꾼다.
    let mut bytes = hello_bytes();
    let pattern = [0x52, 0x00, 0x01, 0x00, 0x0f, 0x00];
    let positions: Vec<usize> = bytes
        .windows(pattern.len())
        .enumerate()
        .filter(|(_, window)| *window == pattern)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(positions.len(), 1, "바꿀 자리가 정확히 하나여야 한다");
    bytes[positions[0] + 4] = 0x3e;

    let mut runtime = runtime_with(Dex::parse_without_checksum(&bytes).unwrap());
    let activity = new_activity(&mut runtime);
    let error = runtime
        .call(
            ACTIVITY,
            &format!("access$000({ACTIVITY})I"),
            &[activity.into()],
        )
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::UnsupportedInstruction("unused-3e"));
    assert_eq!(
        error.trace,
        [format!("{ACTIVITY}->access$000({ACTIVITY})I +0x0002")]
    );
    assert!(error.to_string().contains("unused-3e"));
}

#[test]
fn endless_recursion_is_stopped() {
    let mut runtime = Runtime::new().unwrap();
    runtime
        .define_class(NativeClass::new("LLoop;", Some(OBJECT)).static_method(
            "again",
            "()V",
            |runtime, _| runtime.call("LLoop;", "again()V", &[]),
        ))
        .unwrap();
    let error = runtime.call("LLoop;", "again()V", &[]).unwrap_err();
    assert!(error.is_exception("Ljava/lang/StackOverflowError;"));
    // 오류 뒤에도 런타임을 계속 쓸 수 있어야 한다.
    let again = runtime.call("LLoop;", "again()V", &[]).unwrap_err();
    assert!(again.is_exception("Ljava/lang/StackOverflowError;"));
}

#[test]
fn wrong_arguments_are_rejected() {
    let mut runtime = runtime();
    let activity = new_activity(&mut runtime);
    let key = format!("access$000({ACTIVITY})I");
    for args in [
        vec![],
        vec![Value::Int(1)],
        vec![activity.into(), Value::Int(1)],
    ] {
        let error = runtime.call(ACTIVITY, &key, &args).unwrap_err();
        assert!(matches!(error.kind, ErrorKind::InvalidCode(_)), "{args:?}");
    }
}

#[test]
fn string_constants_are_interned() {
    let mut runtime = Runtime::new().unwrap();
    let a = runtime.intern_string("안녕").unwrap();
    let b = runtime.intern_string("안녕").unwrap();
    let c = runtime.new_string("안녕").unwrap();
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_eq!(runtime.string_value(c).as_deref(), Some("안녕"));
}

/// 호출을 기록만 하는 가짜 화면 클래스들을 갖춘 런타임.
struct Recording {
    runtime: Runtime,
    /// 불린 메서드와 인자.
    log: Rc<RefCell<Vec<String>>>,
    /// 앱이 버튼에 등록한 클릭 처리기.
    listener: Rc<Cell<Option<ObjRef>>>,
}

fn recording_runtime() -> Recording {
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let listener: Rc<Cell<Option<ObjRef>>> = Rc::default();

    // 호출된 사실과 인자를 기록하는 네이티브 메서드를 만든다.
    let record = |name: &'static str| {
        let log = log.clone();
        move |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
            let shown: Vec<String> = args[1..]
                .iter()
                .map(|arg| match arg {
                    Value::Int(i) => i.to_string(),
                    Value::Ref(None) => "null".into(),
                    Value::Ref(Some(object)) => {
                        runtime.string_value(*object).unwrap_or_else(|| {
                            let class = runtime.class_of(*object);
                            runtime.class(class).descriptor.clone()
                        })
                    }
                    other => format!("{other:?}"),
                })
                .collect();
            log.borrow_mut()
                .push(format!("{name}({})", shown.join(", ")));
            Ok(None)
        }
    };
    let set_listener = {
        let (record, listener) = (record("setOnClickListener"), listener.clone());
        move |runtime: &mut Runtime, args: &[Value]| {
            listener.set(args[1].as_ref().flatten());
            record(runtime, args)
        }
    };

    let mut runtime = Runtime::new().unwrap();
    let context_init = "(Landroid/content/Context;)V";
    for class in [
        NativeClass::new("Landroid/app/Activity;", Some(OBJECT))
            .method("<init>", "()V", |_, _| Ok(None))
            .method(
                "onCreate",
                "(Landroid/os/Bundle;)V",
                record("Activity.onCreate"),
            )
            .method(
                "setContentView",
                "(Landroid/view/View;)V",
                record("setContentView"),
            ),
        NativeClass::interface("Landroid/view/View$OnClickListener;")
            .abstract_method("onClick", "(Landroid/view/View;)V"),
        NativeClass::new("Landroid/view/View;", Some(OBJECT)),
        NativeClass::new("Landroid/widget/LinearLayout;", Some("Landroid/view/View;"))
            .method("<init>", context_init, |_, _| Ok(None))
            .method("setOrientation", "(I)V", record("setOrientation"))
            .method("addView", "(Landroid/view/View;)V", record("addView")),
        NativeClass::new("Landroid/widget/TextView;", Some("Landroid/view/View;"))
            .method("<init>", context_init, |_, _| Ok(None))
            .method("setText", "(Ljava/lang/CharSequence;)V", record("setText")),
        NativeClass::new("Landroid/widget/Button;", Some("Landroid/widget/TextView;"))
            .method("<init>", context_init, |_, _| Ok(None))
            .method(
                "setOnClickListener",
                "(Landroid/view/View$OnClickListener;)V",
                set_listener,
            ),
    ] {
        runtime.define_class(class).unwrap();
    }
    runtime
        .load_dex(Dex::parse(&hello_bytes()).unwrap())
        .unwrap();
    Recording {
        runtime,
        log,
        listener,
    }
}

/// onCreate 전체를 실행한다.
#[test]
fn on_create_runs_to_the_end_with_recording_views() {
    let Recording {
        mut runtime, log, ..
    } = recording_runtime();
    let activity = new_activity(&mut runtime);
    let result = runtime.call_virtual(activity, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL]);
    assert_eq!(result.unwrap(), None);

    assert_eq!(
        *log.borrow(),
        [
            "Activity.onCreate(null)",
            "setOrientation(1)",
            "setText(안녕)",
            "addView(Landroid/widget/TextView;)",
            "setText(눌러 보세요)",
            "setOnClickListener(Ldev/meari/hello/HelloActivity$1;)",
            "addView(Landroid/widget/Button;)",
            "setContentView(Landroid/widget/LinearLayout;)",
        ]
    );
    // onCreate가 label 필드에 TextView를 넣었다.
    let label = runtime
        .get_field(activity, "label:Landroid/widget/TextView;")
        .unwrap();
    assert!(matches!(label, Value::Ref(Some(_))));
}

/// 버튼을 누른 것처럼 onClick을 부르면, 앱이 횟수를 세어 새 글자를 만든다.
/// 글자를 만드는 StringBuilder는 가짜가 아니라 런타임의 진짜 구현이다.
#[test]
fn clicking_builds_the_new_label_text() {
    let Recording {
        mut runtime,
        log,
        listener,
    } = recording_runtime();
    let activity = new_activity(&mut runtime);
    runtime
        .call_virtual(activity, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL])
        .unwrap();
    let listener = listener
        .get()
        .expect("onCreate가 클릭 처리기를 등록했어야 한다");
    log.borrow_mut().clear();

    for _ in 0..3 {
        runtime
            .call_virtual(listener, "onClick(Landroid/view/View;)V", &[Value::NULL])
            .unwrap();
    }
    assert_eq!(
        *log.borrow(),
        [
            "setText(메아리! 1번 눌렀어요)",
            "setText(메아리! 2번 눌렀어요)",
            "setText(메아리! 3번 눌렀어요)",
        ]
    );
    assert_eq!(
        runtime.get_field(activity, "count:I").unwrap(),
        Value::Int(3)
    );
}
