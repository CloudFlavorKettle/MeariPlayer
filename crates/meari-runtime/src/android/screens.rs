//! 화면(Activity)들의 쌓임과 입력 전달.
//!
//! 앱이 `startActivity`로 다른 화면을 열면 그 화면이 위에 쌓이고, `finish`(또는 뒤로
//! 가기)로 닫으면 아래 화면이 다시 보인다. 맨 위 화면만 그려지고 입력을 받는다.
//! 화면이 바뀔 때는 폰에서처럼 `onPause`·`onResume` 등을 차례로 부른다.

use super::{activity, ui, ACTIVITY};
use crate::native::{int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const MOTION_EVENT: &str = "Landroid/view/MotionEvent;";
const KEY_EVENT: &str = "Landroid/view/KeyEvent;";

/// `KeyEvent.KEYCODE_BACK`.
pub const KEYCODE_BACK: i32 = 4;

/// 터치의 종류. 값은 `MotionEvent.ACTION_*`와 같다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    Down = 0,
    Up = 1,
    Move = 2,
}

fn activity_mut(runtime: &mut Runtime, object: ObjRef) -> Option<&mut super::ActivityData> {
    match &mut runtime.object_mut(object).native {
        Native::Activity(data) => Some(data),
        _ => None,
    }
}

fn now_millis(runtime: &Runtime) -> i64 {
    (runtime.now_nanos() / 1_000_000) as i64
}

/// 첫 화면을 만들어 켠다: 생성자 → `onCreate` → `onStart` → `onResume`.
pub(crate) fn launch(runtime: &mut Runtime, class: &str) -> Result<ObjRef> {
    open(runtime, class, None, -1)
}

fn open(
    runtime: &mut Runtime,
    class: &str,
    intent: Option<ObjRef>,
    request: i32,
) -> Result<ObjRef> {
    let id = runtime.find_class(class)?;
    let object = runtime.new_object(id)?;
    runtime.call(class, "<init>()V", &[object.into()])?;
    if let Some(data) = activity_mut(runtime, object) {
        data.intent = intent;
        data.request = request;
    }
    runtime.activities.push(object);
    runtime.call_virtual(object, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL])?;
    runtime.call_virtual(object, "onStart()V", &[])?;
    runtime.call_virtual(object, "onResume()V", &[])?;
    runtime.request_redraw();
    Ok(object)
}

/// 지금 보이는 (맨 위) 화면.
pub(crate) fn top(runtime: &Runtime) -> Option<ObjRef> {
    runtime.activities.last().copied()
}

/// 앱이 부탁해 둔 화면 바꾸기(열기, 닫기)를 모두 한다. 앱의 코드가 한 덩어리 돌고 난
/// 뒤마다 부른다.
pub(crate) fn settle(runtime: &mut Runtime) -> Result<()> {
    // 화면을 여닫는 코드가 다시 여닫기를 부탁할 수 있으므로 끝날 때까지 돈다.
    for _ in 0..64 {
        let Some(current) = top(runtime) else {
            runtime.activity_requests.clear();
            return Ok(());
        };
        if activity(runtime, current)?.finishing {
            close_top(runtime, current)?;
            continue;
        }
        if runtime.activity_requests.is_empty() {
            return Ok(());
        }
        let (intent, request) = runtime.activity_requests.remove(0);
        start(runtime, current, intent, request)?;
    }
    Err(ErrorKind::Unsupported("화면이 끝없이 열리고 닫힙니다".into()).into())
}

/// 맨 위 화면을 닫고 아래 화면을 다시 보인다.
fn close_top(runtime: &mut Runtime, closing: ObjRef) -> Result<()> {
    runtime.call_virtual(closing, "onPause()V", &[])?;
    runtime.activities.pop();
    runtime.set_focused_view(None);
    let (request, code, data) = {
        let data = activity(runtime, closing)?;
        (data.request, data.result_code, data.result_data)
    };
    if let Some(below) = top(runtime) {
        if request >= 0 {
            runtime.call_virtual(
                below,
                "onActivityResult(IILandroid/content/Intent;)V",
                &[Value::Int(request), Value::Int(code), Value::Ref(data)],
            )?;
        }
        runtime.call_virtual(below, "onRestart()V", &[])?;
        runtime.call_virtual(below, "onStart()V", &[])?;
        runtime.call_virtual(below, "onResume()V", &[])?;
        let focus = activity(runtime, below)?.saved_focus;
        runtime.set_focused_view(focus);
    }
    runtime.call_virtual(closing, "onStop()V", &[])?;
    runtime.call_virtual(closing, "onDestroy()V", &[])?;
    runtime.request_redraw();
    Ok(())
}

/// `intent`가 가리키는 화면을 `current` 위에 연다.
fn start(runtime: &mut Runtime, current: ObjRef, intent: ObjRef, request: i32) -> Result<()> {
    let target = runtime.call_virtual(intent, "targetClass()Ljava/lang/Class;", &[])?;
    let class = match target {
        Some(Value::Ref(Some(mirror))) => match runtime.object(mirror).native {
            Native::Class(class) => Some(class),
            _ => None,
        },
        _ => None,
    };
    let Some(class) = class else {
        // 클래스로 가리키지 않은 부탁은 다른 앱(브라우저, 사진첩 등)을 찾는 것이다.
        let action = match runtime.call_virtual(intent, "getAction()Ljava/lang/String;", &[])? {
            Some(Value::Ref(Some(action))) => runtime.string_value(action).unwrap_or_default(),
            _ => String::new(),
        };
        runtime.notice(format!(
            "Context.startActivity (다른 앱을 여는 것은 아직 없음: {action})"
        ));
        return Ok(());
    };
    let activity_class = runtime.find_class(ACTIVITY)?;
    let descriptor = runtime.class(class).descriptor.clone();
    if !runtime.is_subclass(class, activity_class) {
        return Err(ErrorKind::Unsupported(format!(
            "{}는 android.app.Activity가 아니라서 화면으로 열 수 없습니다",
            crate::runtime::binary_name(&descriptor)
        ))
        .into());
    }
    let focus = runtime.focused_view();
    if let Some(data) = activity_mut(runtime, current) {
        data.saved_focus = focus;
    }
    runtime.set_focused_view(None);
    runtime.call_virtual(current, "onPause()V", &[])?;
    open(runtime, &descriptor, Some(intent), request)?;
    runtime.call_virtual(current, "onStop()V", &[])?;
    Ok(())
}

/// 앱을 닫는다: 쌓인 화면을 위에서부터 `onPause` → `onStop` → `onDestroy`.
pub(crate) fn shut_down(runtime: &mut Runtime) -> Result<()> {
    let mut first = true;
    while let Some(object) = runtime.activities.pop() {
        // 아래에 깔려 있던 화면은 이미 멈춘 상태다.
        if std::mem::take(&mut first) {
            runtime.call_virtual(object, "onPause()V", &[])?;
            runtime.call_virtual(object, "onStop()V", &[])?;
        }
        runtime.call_virtual(object, "onDestroy()V", &[])?;
    }
    Ok(())
}

// ---- 입력 ----

fn motion_event(
    runtime: &mut Runtime,
    action: Touch,
    local: (i32, i32),
    window: (i32, i32),
    down_time: i64,
) -> Result<Value> {
    let event = runtime.call(
        MOTION_EVENT,
        "make(JJIFFFF)Landroid/view/MotionEvent;",
        &[
            Value::Long(down_time),
            Value::Long(now_millis(runtime)),
            Value::Int(action as i32),
            Value::Float(local.0 as f32),
            Value::Float(local.1 as f32),
            Value::Float(window.0 as f32),
            Value::Float(window.1 as f32),
        ],
    )?;
    Ok(event.unwrap_or(Value::NULL))
}

fn truthy(value: Option<Value>) -> bool {
    matches!(value, Some(Value::Int(flag)) if flag != 0)
}

/// 터치 하나를 뷰에게 건넨다: 터치 리스너가 있으면 먼저, 아니면 `onTouchEvent`.
/// 뷰가 처리했다고 하면 `true`.
fn deliver(
    runtime: &mut Runtime,
    target: ObjRef,
    action: Touch,
    x: i32,
    y: i32,
    down_time: i64,
) -> Result<bool> {
    let data = super::view(runtime, target)?;
    let (frame, listener) = (data.frame, data.on_touch);
    let event = motion_event(
        runtime,
        action,
        (x - frame.x, y - frame.y),
        (x, y),
        down_time,
    )?;
    if let Some(listener) = listener {
        let key = "onTouch(Landroid/view/View;Landroid/view/MotionEvent;)Z";
        if truthy(runtime.call_virtual(listener, key, &[target.into(), event])?) {
            return Ok(true);
        }
    }
    Ok(truthy(runtime.call_virtual(
        target,
        super::views::ON_TOUCH_EVENT,
        &[event],
    )?))
}

/// 누르기 시작한 터치를 받을 뷰를 찾는다. `(x, y)`의 가장 안쪽 뷰부터 부모 쪽으로
/// 올라가며, 터치를 직접 다루는 뷰가 처리했다고 하면 그 뷰다. 클릭 처리기가 있는 뷰를
/// 먼저 만나면 터치를 받는 뷰는 없다 (뗄 때 클릭이 된다).
fn find_touch_target(
    runtime: &mut Runtime,
    root: ObjRef,
    x: i32,
    y: i32,
    down_time: i64,
) -> Result<Option<ObjRef>> {
    let mut current = ui::view_at(runtime, root, x, y, 0)?;
    while let Some(object) = current {
        let data = super::view(runtime, object)?;
        if !data.enabled {
            return Ok(None);
        }
        let (handles, clickable, parent) = (
            data.on_touch.is_some() || data.touch_hook,
            data.on_click.is_some(),
            data.parent,
        );
        if handles && deliver(runtime, object, Touch::Down, x, y, down_time)? {
            return Ok(Some(object));
        }
        if clickable {
            return Ok(None);
        }
        current = match parent {
            super::Parent::View(parent) => Some(parent),
            _ => None,
        };
    }
    Ok(None)
}

/// 마우스(터치)를 맨 위 화면에 전한다. 앱이 처리했으면 `true`.
///
/// 누를 때 터치를 직접 다루는 뷰가 받으면 뗄 때까지 그 뷰가 계속 받는다. 그런 뷰가
/// 없으면 뗄 때 그 자리의 클릭 처리기(`onClick`)를 부른다.
pub(crate) fn touch(runtime: &mut Runtime, action: Touch, x: i32, y: i32) -> Result<bool> {
    let Some(current) = top(runtime) else {
        return Ok(false);
    };
    let Some(root) = activity(runtime, current)?.content else {
        return Ok(false);
    };
    let handled = match action {
        Touch::Down => {
            let down_time = now_millis(runtime);
            let target = find_touch_target(runtime, root, x, y, down_time)?;
            runtime.touch = Some((target, down_time));
            target.is_some()
        }
        Touch::Move | Touch::Up => {
            let Some((target, down_time)) = runtime.touch else {
                return Ok(false);
            };
            if action == Touch::Up {
                runtime.touch = None;
            }
            match target {
                // 받던 뷰가 그사이 화면에서 떨어졌으면 보내지 않는다.
                Some(target) if ui::is_under(runtime, target, root)? => {
                    deliver(runtime, target, action, x, y, down_time)?;
                    true
                }
                Some(_) => false,
                None if action == Touch::Up => ui::click(runtime, root, x, y)?,
                None => false,
            }
        }
    };
    settle(runtime)?;
    Ok(handled)
}

/// 키 하나를 누르거나(`down`) 뗀 것을 전한다. `code`는 안드로이드의 키 번호
/// (`KeyEvent.KEYCODE_*`), `repeat`는 누르고 있어서 되풀이된 횟수. 앱이 처리했으면 `true`.
///
/// 키보드 초점을 가진 뷰([`ui::key_target`])가 먼저 받고, 처리하지 않으면 화면(Activity)이
/// 받는다.
pub(crate) fn key(runtime: &mut Runtime, down: bool, code: i32, repeat: i32) -> Result<bool> {
    let Some(current) = top(runtime) else {
        return Ok(false);
    };
    let now = now_millis(runtime);
    if down && repeat == 0 {
        runtime.key_down_time = now;
    }
    let class = runtime.find_class(KEY_EVENT)?;
    let event = runtime.new_object(class)?;
    runtime.call(
        KEY_EVENT,
        "<init>(JJIII)V",
        &[
            event.into(),
            Value::Long(runtime.key_down_time),
            Value::Long(now),
            Value::Int(!down as i32),
            Value::Int(code),
            Value::Int(repeat),
        ],
    )?;
    let method = if down {
        "onKeyDown(ILandroid/view/KeyEvent;)Z"
    } else {
        "onKeyUp(ILandroid/view/KeyEvent;)Z"
    };
    let args = [Value::Int(code), event.into()];
    let mut handled = false;
    if let Some(root) = activity(runtime, current)?.content {
        if let Some(target) = ui::key_target(runtime, root, runtime.focused_view())? {
            handled = truthy(runtime.call_virtual(target, method, &args)?);
        }
    }
    if !handled {
        handled = truthy(runtime.call_virtual(current, method, &args)?);
    }
    settle(runtime)?;
    Ok(handled)
}

fn request_start(runtime: &mut Runtime, intent: Option<ObjRef>, request: i32) -> Result<()> {
    let Some(intent) = intent else {
        return Err(runtime.throw(crate::java::NULL_POINTER_EXCEPTION, "intent == null"));
    };
    runtime.activity_requests.push((intent, request));
    Ok(())
}

/// `Context`에 다는 메서드: 화면 열기.
pub(crate) fn context_methods(class: NativeClass) -> NativeClass {
    class
        .method(
            "startActivity",
            "(Landroid/content/Intent;)V",
            |runtime, args| {
                request_start(runtime, reference(args, 1), -1)?;
                Ok(None)
            },
        )
        .method(
            "getApplicationContext",
            "()Landroid/content/Context;",
            |_, args| Ok(Some(args[0])),
        )
}

/// `Activity`에 다는 메서드: 다른 화면과 주고받기, 키 입력의 기본 동작.
pub(crate) fn activity_methods(class: NativeClass) -> NativeClass {
    class
        .method(
            "getBaseContext",
            "()Landroid/content/Context;",
            |_, args| Ok(Some(args[0])),
        )
        .method(
            "startActivityForResult",
            "(Landroid/content/Intent;I)V",
            |runtime, args| {
                request_start(runtime, reference(args, 1), int(args, 2))?;
                Ok(None)
            },
        )
        .method(
            "getIntent",
            "()Landroid/content/Intent;",
            |runtime, args| Ok(Some(Value::Ref(activity(runtime, this(args))?.intent))),
        )
        .method("setResult", "(I)V", |runtime, args| {
            if let Some(data) = activity_mut(runtime, this(args)) {
                data.result_code = int(args, 1);
                data.result_data = None;
            }
            Ok(None)
        })
        .method(
            "setResult",
            "(ILandroid/content/Intent;)V",
            |runtime, args| {
                if let Some(data) = activity_mut(runtime, this(args)) {
                    data.result_code = int(args, 1);
                    data.result_data = reference(args, 2);
                }
                Ok(None)
            },
        )
        .method(
            "onActivityResult",
            "(IILandroid/content/Intent;)V",
            |_, _| Ok(None),
        )
        .method("onTouchEvent", "(Landroid/view/MotionEvent;)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        // 뒤로 가기: 누를 때 기억해 두었다가 뗄 때 onBackPressed를 부른다. 앱이 누를 때
        // 직접 처리했으면(이 메서드까지 오지 않으면) 뗄 때도 아무 일이 없다.
        .method(
            "onKeyDown",
            "(ILandroid/view/KeyEvent;)Z",
            |runtime, args| {
                let back = int(args, 1) == KEYCODE_BACK;
                if let Some(data) = activity_mut(runtime, this(args)) {
                    data.back_pressed = back;
                }
                Ok(Some(Value::Int(back as i32)))
            },
        )
        .method("onKeyUp", "(ILandroid/view/KeyEvent;)Z", |runtime, args| {
            let tracked = activity_mut(runtime, this(args))
                .is_some_and(|data| std::mem::take(&mut data.back_pressed));
            if int(args, 1) == KEYCODE_BACK && tracked {
                runtime.call_virtual(this(args), "onBackPressed()V", &[])?;
                return Ok(Some(Value::Int(1)));
            }
            Ok(Some(Value::Int(0)))
        })
        .method("onBackPressed", "()V", |runtime, args| {
            runtime.call_virtual(this(args), "finish()V", &[])
        })
}
