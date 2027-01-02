//! 화면(Activity)들의 쌓임과 입력 전달.
//!
//! 앱이 `startActivity`로 다른 화면을 열면 그 화면이 위에 쌓이고, `finish`(또는 뒤로
//! 가기)로 닫으면 아래 화면이 다시 보인다. 맨 위 화면만 그려지고 입력을 받는다.
//! 화면이 바뀔 때는 폰에서처럼 `onPause`·`onResume` 등을 차례로 부른다.

use super::{activity, ui, ACTIVITY};
use crate::native::{int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const INTENT: &str = "Landroid/content/Intent;";
const MOTION_EVENT: &str = "Landroid/view/MotionEvent;";
const KEY_EVENT: &str = "Landroid/view/KeyEvent;";

/// 이보다 오래 누르고 있으면 길게 누른 것이다 (밀리초).
const LONG_PRESS_MILLIS: i64 = 500;
/// `KeyEvent.KEYCODE_BACK`.
pub const KEYCODE_BACK: i32 = 4;
const KEYCODE_MENU: i32 = 82;

/// 터치의 종류. 값은 `MotionEvent.ACTION_*`와 같다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    Down = 0,
    Up = 1,
    Move = 2,
}

/// 누르고 있는 터치 (마우스 왼쪽 단추).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    /// 터치를 직접 받는 뷰. 없으면 뗄 때 클릭이 된다.
    pub target: Option<ObjRef>,
    /// 누른 시각 (밀리초).
    pub down_time: i64,
    /// 누른 자리.
    pub start: (i32, i32),
    /// 마지막으로 본 자리.
    pub last: (i32, i32),
    /// 누른 자리를 담고 있는 밀어 보는 뷰. 끌면 이것이 밀린다.
    pub scroller: Option<ObjRef>,
    /// 그 뷰가 가로로 미는 것인가.
    pub sideways: bool,
    /// 끌어서 밀기 시작했다 (떼어도 클릭이 아니다).
    pub scrolling: bool,
    /// 대화 상자의 바깥을 눌렀다.
    pub outside: bool,
}

/// 떠 있는 대화 상자 하나.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogWindow {
    /// `android.app.Dialog` 객체.
    pub dialog: ObjRef,
    /// 대화 상자의 내용 (뿌리 뷰).
    pub view: ObjRef,
    /// 띄울 때 맨 위에 있던 화면. 그 화면이 보일 때만 대화 상자도 보인다.
    pub owner: Option<ObjRef>,
}

/// 이만큼 끌어야 밀기로 본다 (그보다 적게 움직이면 클릭이다).
const SCROLL_SLOP: i32 = 8;

/// 맨 위 화면이 띄운 대화 상자들의 뿌리 뷰. 나중에 띄운 것이 뒤에 온다.
pub(crate) fn shown_dialogs(runtime: &Runtime) -> Vec<ObjRef> {
    let owner = top(runtime);
    runtime
        .dialogs
        .iter()
        .filter(|window| window.owner == owner)
        .map(|window| window.view)
        .collect()
}

/// 입력을 받는 맨 위 대화 상자.
fn top_dialog(runtime: &Runtime) -> Option<DialogWindow> {
    let owner = top(runtime);
    runtime
        .dialogs
        .iter()
        .rev()
        .find(|window| window.owner == owner)
        .copied()
}

/// 대화 상자를 띄운다 (`Dialog.show`).
fn show_dialog(runtime: &mut Runtime, dialog: ObjRef, view: ObjRef) -> Result<()> {
    if runtime.dialogs.iter().any(|window| window.dialog == dialog) {
        return Ok(());
    }
    super::attach(runtime, view, super::Parent::Window)?;
    let owner = top(runtime);
    runtime.dialogs.push(DialogWindow {
        dialog,
        view,
        owner,
    });
    runtime.touch = None;
    runtime.request_redraw();
    Ok(())
}

/// 대화 상자를 내린다 (`Dialog.dismiss`). 떠 있지 않았으면 아무 일도 없다.
fn hide_dialog(runtime: &mut Runtime, dialog: ObjRef) -> Result<()> {
    let Some(index) = runtime.dialogs.iter().position(|w| w.dialog == dialog) else {
        return Ok(());
    };
    let window = runtime.dialogs.remove(index);
    super::view_mut(runtime, window.view)?.parent = super::Parent::None;
    runtime.touch = None;
    runtime.request_redraw();
    Ok(())
}

/// `(x, y)`의 뷰에서 위로 올라가며 만나는 첫 밀어 보는 뷰와, 그것이 가로로 미는 것인지.
/// `only`를 주면 그 방향(참이면 가로)으로 미는 것만 찾는다.
fn scroller_at(
    runtime: &Runtime,
    root: ObjRef,
    x: i32,
    y: i32,
    only: Option<bool>,
) -> Result<Option<(ObjRef, bool)>> {
    let mut current = ui::view_at(runtime, root, x, y, 0)?;
    while let Some(object) = current {
        let data = super::view(runtime, object)?;
        if let super::Widget::Group {
            kind: super::GroupKind::Scroll { horizontal, .. },
            ..
        } = data.widget
        {
            if only.is_none_or(|only| only == horizontal) {
                return Ok(Some((object, horizontal)));
            }
        }
        current = match data.parent {
            super::Parent::View(parent) => Some(parent),
            _ => None,
        };
    }
    Ok(None)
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
    lifecycle(runtime, object, "onCreate(Landroid/os/Bundle;)V")?;
    // `onCreate`에서 스스로 닫은 화면(다른 화면으로 넘기기만 하는 화면 등)은 폰에서처럼
    // 시작되지 않고 바로 없어진다.
    if activity(runtime, object)?.finishing {
        if let Some(data) = activity_mut(runtime, object) {
            data.unstarted = true;
        }
        return Ok(object);
    }
    first_start(runtime, object)?;
    lifecycle(runtime, object, "onResume()V")?;
    runtime.request_redraw();
    Ok(object)
}

/// 화면을 다른 화면 안에 품는다 (탭 안의 화면): 만들어서 `onCreate`~`onResume`을 부르고 그
/// 내용 뷰를 부모 없이 돌려준다. 화면 더미에는 쌓지 않는다: 그 화면은 내용 뷰가 쥐고 있는
/// 동안 살아 있고(뷰의 Context다), 닫힐 때의 알림(`onPause` 등)은 받지 못한다.
fn embed(runtime: &mut Runtime, intent: ObjRef) -> Result<Option<ObjRef>> {
    let target = runtime.call_virtual(intent, "targetClass()Ljava/lang/Class;", &[])?;
    let class = match target {
        Some(Value::Ref(Some(mirror))) => match runtime.object(mirror).native {
            Native::Class(class) => class,
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    let activity_class = runtime.find_class(ACTIVITY)?;
    if !runtime.is_subclass(class, activity_class) {
        return Ok(None);
    }
    let descriptor = runtime.class(class).descriptor.clone();
    let object = runtime.new_object(class)?;
    // 만드는 동안에는 쓰레기 수집이 돌지 않는다 (조용한 때에만 돈다).
    runtime.call(&descriptor, "<init>()V", &[object.into()])?;
    if let Some(data) = activity_mut(runtime, object) {
        data.intent = Some(intent);
    }
    lifecycle(runtime, object, "onCreate(Landroid/os/Bundle;)V")?;
    first_start(runtime, object)?;
    lifecycle(runtime, object, "onResume()V")?;
    let content = activity_mut(runtime, object).and_then(|data| data.content);
    if let Some(content) = content {
        super::view_mut(runtime, content)?.parent = super::Parent::None;
    }
    Ok(content)
}

/// 지금 보이는 (맨 위) 화면.
pub(crate) fn top(runtime: &Runtime) -> Option<ObjRef> {
    runtime.activities.last().copied()
}

/// 화면마다 "입력을 받고 있는가"가 바뀌었으면 앱에 알린다 (`onWindowFocusChanged`). 입력을
/// 받는 화면은 맨 위 화면이고, 그 위에 대화 상자가 떠 있으면 받지 않는다. 알린 것이
/// 있으면 `true`.
pub(crate) fn settle_window_focus(runtime: &mut Runtime) -> Result<bool> {
    let focused = match top_dialog(runtime) {
        Some(_) => None,
        None => top(runtime),
    };
    let mut told = false;
    for object in runtime.activities.clone() {
        let now = focused == Some(object);
        match activity_mut(runtime, object) {
            Some(data) if data.window_focus != now => data.window_focus = now,
            _ => continue,
        }
        let flag = [Value::Int(i32::from(now))];
        runtime.call_virtual(object, "onWindowFocusChanged(Z)V", &flag)?;
        told = true;
    }
    Ok(told)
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
        // 닫히려는 화면이 다른 화면을 열어 달라고 해 두었으면 (시작 화면이 다음 화면을 열고
        // 자기는 닫는 방식) 그 화면부터 연다. 닫히려던 화면은 그 밑에 깔린 뒤에 치운다.
        let finishing = activity(runtime, current)?.finishing;
        if finishing && runtime.activity_requests.is_empty() {
            close_top(runtime, current)?;
            continue;
        }
        if runtime.activity_requests.is_empty() {
            close_buried(runtime)?;
            return Ok(());
        }
        let (intent, request) = runtime.activity_requests.remove(0);
        start(runtime, current, intent, request)?;
    }
    Err(ErrorKind::Unsupported("화면이 끝없이 열리고 닫힙니다".into()).into())
}

/// 다른 화면 밑에 깔린 채 닫히려는 화면들을 치운다 (이미 가려져 멈춰 있으므로 끝내기만 한다).
fn close_buried(runtime: &mut Runtime) -> Result<()> {
    for _ in 0..64 {
        let count = runtime.activities.len();
        let mut buried = None;
        for index in 0..count.saturating_sub(1) {
            let object = runtime.activities[index];
            if activity(runtime, object)?.finishing {
                buried = Some((index, object));
                break;
            }
        }
        let Some((index, object)) = buried else {
            return Ok(());
        };
        runtime.activities.remove(index);
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut runtime.dialogs)
            .into_iter()
            .partition(|window| window.owner == Some(object));
        runtime.dialogs = kept;
        for window in gone {
            super::view_mut(runtime, window.view)?.parent = super::Parent::None;
        }
        lifecycle(runtime, object, "onDestroy()V")?;
    }
    Ok(())
}

/// 맨 위 화면을 닫고 아래 화면을 다시 보인다.
fn close_top(runtime: &mut Runtime, closing: ObjRef) -> Result<()> {
    let unstarted = activity(runtime, closing)?.unstarted;
    if !unstarted {
        lifecycle(runtime, closing, "onPause()V")?;
    }
    runtime.activities.pop();
    // 닫히는 화면이 띄워 둔 대화 상자도 함께 사라진다.
    let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut runtime.dialogs)
        .into_iter()
        .partition(|window| window.owner == Some(closing));
    runtime.dialogs = kept;
    for window in gone {
        super::view_mut(runtime, window.view)?.parent = super::Parent::None;
    }
    runtime.set_focused_view(None);
    let (request, code, data) = {
        let data = activity(runtime, closing)?;
        (data.request, data.result_code, data.result_data)
    };
    if let Some(below) = top(runtime) {
        if request >= 0 {
            // 조각이 연 화면의 결과는 그 조각에게 간다.
            let result = [
                below.into(),
                Value::Int(request),
                Value::Int(code),
                Value::Ref(data),
            ];
            let taken = runtime.call(
                FRAGMENTS,
                "result(Landroid/app/Activity;IILandroid/content/Intent;)Z",
                &result,
            )?;
            if taken != Some(Value::Int(1)) {
                runtime.call_virtual(
                    below,
                    "onActivityResult(IILandroid/content/Intent;)V",
                    &result[1..],
                )?;
            }
        }
        runtime.call_virtual(below, "onRestart()V", &[])?;
        lifecycle(runtime, below, "onStart()V")?;
        lifecycle(runtime, below, "onResume()V")?;
        let focus = activity(runtime, below)?.saved_focus;
        runtime.set_focused_view(focus);
    }
    if !unstarted {
        lifecycle(runtime, closing, "onStop()V")?;
    }
    lifecycle(runtime, closing, "onDestroy()V")?;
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
    let unstarted = activity(runtime, current)?.unstarted;
    if !unstarted {
        lifecycle(runtime, current, "onPause()V")?;
    }
    open(runtime, &descriptor, Some(intent), request)?;
    if !unstarted {
        lifecycle(runtime, current, "onStop()V")?;
    }
    Ok(())
}

/// 앱을 닫는다: 쌓인 화면을 위에서부터 `onPause` → `onStop` → `onDestroy`.
pub(crate) fn shut_down(runtime: &mut Runtime) -> Result<()> {
    let mut first = true;
    while let Some(object) = runtime.activities.pop() {
        // 아래에 깔려 있던 화면은 이미 멈춘 상태다.
        if std::mem::take(&mut first) && !activity(runtime, object)?.unstarted {
            lifecycle(runtime, object, "onPause()V")?;
            lifecycle(runtime, object, "onStop()V")?;
        }
        lifecycle(runtime, object, "onDestroy()V")?;
    }
    Ok(())
}

/// 자바로 쓴 대화 상자·알림·설정 화면이 런타임에 부탁하는 것들 (`Host`의 네이티브).
pub(crate) fn register_host(runtime: &mut Runtime) {
    const HOST: &str = "Ldev/meari/android/Host;";
    runtime.register_intrinsic(
        HOST,
        "embed",
        "(Landroid/content/Intent;)Landroid/view/View;",
        |runtime, args| match reference(args, 0) {
            Some(intent) => Ok(Some(Value::Ref(embed(runtime, intent)?))),
            None => Ok(Some(Value::NULL)),
        },
    );
    runtime.register_intrinsic(
        HOST,
        "showDialog",
        "(Landroid/app/Dialog;Landroid/view/View;)V",
        |runtime, args| {
            if let (Some(dialog), Some(view)) = (reference(args, 0), reference(args, 1)) {
                show_dialog(runtime, dialog, view)?;
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "hideDialog",
        "(Landroid/app/Dialog;)V",
        |runtime, args| {
            if let Some(dialog) = reference(args, 0) {
                hide_dialog(runtime, dialog)?;
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(HOST, "toast", "(Ljava/lang/String;)V", |runtime, args| {
        runtime.toast = reference(args, 0).and_then(|text| runtime.string_value(text));
        runtime.request_redraw();
        Ok(None)
    });
    runtime.register_intrinsic(
        HOST,
        "editText",
        "(Landroid/view/View;)Ljava/lang/String;",
        |runtime, args| {
            let text = match reference(args, 0) {
                Some(object) => match &super::view(runtime, object)?.widget {
                    super::Widget::Text { text, .. } => text.clone(),
                    _ => String::new(),
                },
                None => String::new(),
            };
            Ok(Some(runtime.new_string(&text)?.into()))
        },
    );
    // 입력창 글자의 start..end(자바가 세는 자리)를 바꾼다. Editable의 모든 고치기가 이것이다.
    runtime.register_intrinsic(
        HOST,
        "editReplace",
        "(Landroid/view/View;IILjava/lang/String;)V",
        |runtime, args| {
            let Some(object) = reference(args, 0) else {
                return Ok(None);
            };
            let text = match &super::view(runtime, object)?.widget {
                super::Widget::Text { text, .. } => text.clone(),
                _ => String::new(),
            };
            let new = reference(args, 3)
                .and_then(|new| runtime.string_value(new))
                .unwrap_or_default();
            let range = (
                super::edit::char_index(&text, int(args, 1)),
                super::edit::char_index(&text, int(args, 2)),
            );
            let (Some(start), Some(end)) = range else {
                let message = format!(
                    "replace({}, {}): 글자 수는 {}",
                    int(args, 1),
                    int(args, 2),
                    text.encode_utf16().count()
                );
                return Err(runtime.throw(crate::java::INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
            };
            super::edit::replace(runtime, object, start, end.max(start), &new, false)?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(HOST, "darkTheme", "()Z", |runtime, _| {
        Ok(Some(Value::Int(runtime.dark_theme() as i32)))
    });
    runtime.register_intrinsic(
        HOST,
        "inflate",
        "(Landroid/content/Context;I)Landroid/view/View;",
        |runtime, args| {
            let Some(context) = reference(args, 0) else {
                return Err(runtime.throw(crate::java::NULL_POINTER_EXCEPTION, "context == null"));
            };
            let view = super::inflate::inflate(runtime, context, int(args, 1) as u32, None)?;
            Ok(Some(view.into()))
        },
    );
    // 공장을 끼운 LayoutInflater가 읽는 길.
    runtime.register_intrinsic(
        HOST,
        "inflateWith",
        "(Landroid/content/Context;ILandroid/view/LayoutInflater;)Landroid/view/View;",
        |runtime, args| {
            let Some(context) = reference(args, 0) else {
                return Err(runtime.throw(crate::java::NULL_POINTER_EXCEPTION, "context == null"));
            };
            let layout = int(args, 1) as u32;
            let view = super::inflate::inflate(runtime, context, layout, reference(args, 2))?;
            Ok(Some(view.into()))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "inflatePreferences",
        "(Landroid/content/Context;ILandroid/preference/PreferenceGroup;)V",
        |runtime, args| {
            let (Some(context), Some(root)) = (reference(args, 0), reference(args, 2)) else {
                return Err(runtime.throw(crate::java::NULL_POINTER_EXCEPTION, "context == null"));
            };
            super::inflate::inflate_preferences(runtime, context, int(args, 1) as u32, root)?;
            Ok(None)
        },
    );
    // 뷰가 부모에게 바라는 크기(-1: 부모만큼, -2: 내용만큼)와 남는 자리의 몫, 정렬.
    runtime.register_intrinsic(
        HOST,
        "layout",
        "(Landroid/view/View;IIFI)V",
        |runtime, args| {
            let Some(object) = reference(args, 0) else {
                return Ok(None);
            };
            let dim = |value: i32| match value {
                -1 => super::Dim::Match,
                -2 => super::Dim::Wrap,
                size => super::Dim::Exact(size.max(0)),
            };
            let (width, height) = (dim(int(args, 1)), dim(int(args, 2)));
            let data = super::view_mut(runtime, object)?;
            let mut layout = data
                .layout
                .unwrap_or(super::LayoutParams::new(width, height));
            layout.width = width;
            layout.height = height;
            layout.weight = crate::native::float(args, 3);
            layout.gravity = int(args, 4);
            data.layout = Some(layout);
            runtime.request_redraw();
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "attr",
        "(Landroid/util/AttributeSet;Ljava/lang/String;)Ljava/lang/String;",
        |runtime, args| {
            let (Some(attributes), Some(name)) = (reference(args, 0), reference(args, 1)) else {
                return Ok(Some(Value::NULL));
            };
            let name = runtime.string_value(name).unwrap_or_default();
            match super::inflate::attribute_text(runtime, attributes, &name) {
                Some(text) => Ok(Some(runtime.new_string(&text)?.into())),
                None => Ok(Some(Value::NULL)),
            }
        },
    );
    runtime.register_intrinsic(
        HOST,
        "attrArray",
        "(Landroid/util/AttributeSet;Ljava/lang/String;)[Ljava/lang/String;",
        |runtime, args| {
            let (Some(attributes), Some(name)) = (reference(args, 0), reference(args, 1)) else {
                return Ok(Some(Value::NULL));
            };
            let name = runtime.string_value(name).unwrap_or_default();
            match super::inflate::attribute_texts(runtime, attributes, &name) {
                Some(texts) => Ok(Some(super::string_array(runtime, &texts)?.into())),
                None => Ok(Some(Value::NULL)),
            }
        },
    );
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
    // 옮기거나 늘인 뷰는 보이는 곳이 자리와 다르다: 뷰가 보는 자리로 바꿔서 건넨다.
    let (seen_x, seen_y) = super::ui::point_seen_by(runtime, target, (x, y));
    let event = motion_event(
        runtime,
        action,
        (seen_x - frame.x, seen_y - frame.y),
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

/// 누르기 시작한 터치를 받을 뷰를 찾는다. `(x, y)`의 뷰들을 차례로([`ui::views_at`]) 보며,
/// 터치를 직접 다루는 뷰가 처리했다고 하면 그 뷰다. 클릭 처리기가 있는 뷰를 먼저 만나면
/// 터치를 받는 뷰는 없다 (뗄 때 클릭이 된다).
fn find_touch_target(
    runtime: &mut Runtime,
    root: ObjRef,
    x: i32,
    y: i32,
    down_time: i64,
) -> Result<Option<ObjRef>> {
    for object in ui::views_at(runtime, root, x, y)? {
        let data = super::view(runtime, object)?;
        let (handles, clickable) = (
            data.on_touch.is_some() || data.touch_hook,
            data.takes_click(),
        );
        if !handles && !clickable {
            continue;
        }
        if !data.enabled {
            return Ok(None);
        }
        if handles && deliver(runtime, object, Touch::Down, x, y, down_time)? {
            return Ok(Some(object));
        }
        if clickable {
            return Ok(None);
        }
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
    // 앱의 화면이 `dispatchTouchEvent`를 재정의했으면 폰에서처럼 터치가 먼저 거기로 간다.
    // 앱이 `super.dispatchTouchEvent`를 부르면 그때 뷰들에게 간다.
    if top_dialog(runtime).is_none() {
        let overridden = runtime
            .find_virtual(runtime.class_of(current), DISPATCH_TOUCH_EVENT)
            .is_some_and(|method| {
                !matches!(runtime.method(method).body, crate::class::Body::Native(_))
            });
        if overridden {
            let down_time = match (action, runtime.touch) {
                (Touch::Move | Touch::Up, Some(press)) => press.down_time,
                _ => now_millis(runtime),
            };
            let event = motion_event(runtime, action, (x, y), (x, y), down_time)?;
            let handled = truthy(runtime.call_virtual(current, DISPATCH_TOUCH_EVENT, &[event])?);
            settle(runtime)?;
            return Ok(handled);
        }
    }
    touch_views(runtime, action, x, y)
}

const DISPATCH_TOUCH_EVENT: &str = "dispatchTouchEvent(Landroid/view/MotionEvent;)Z";

/// 터치를 맨 위 화면의 뷰들에게(대화 상자가 떠 있으면 그 대화 상자에) 전한다.
fn touch_views(runtime: &mut Runtime, action: Touch, x: i32, y: i32) -> Result<bool> {
    let Some(current) = top(runtime) else {
        return Ok(false);
    };
    // 대화 상자가 떠 있으면 맨 위 대화 상자만 입력을 받는다.
    let dialog = top_dialog(runtime);
    let root = match dialog {
        Some(window) => window.view,
        None => match activity(runtime, current)?.content {
            Some(root) => root,
            None => return Ok(false),
        },
    };
    let handled = match action {
        Touch::Down => {
            let down_time = now_millis(runtime);
            let outside = dialog.is_some() && !super::view(runtime, root)?.frame.contains(x, y);
            let target = match outside {
                true => None,
                false => find_touch_target(runtime, root, x, y, down_time)?,
            };
            let scroller = match target {
                None => scroller_at(runtime, root, x, y, None)?,
                Some(_) => None,
            };
            let sideways = scroller.is_some_and(|(_, sideways)| sideways);
            let scroller = scroller.map(|(scroller, _)| scroller);
            runtime.touch = Some(Press {
                target,
                down_time,
                start: (x, y),
                last: (x, y),
                scroller,
                sideways,
                scrolling: false,
                outside,
            });
            target.is_some() || outside
        }
        Touch::Move | Touch::Up => {
            let Some(mut press) = runtime.touch else {
                return Ok(false);
            };
            if action == Touch::Up {
                runtime.touch = None;
            }
            match (press.target, press.scroller) {
                // 받던 뷰가 그사이 화면에서 떨어졌으면 보내지 않는다.
                (Some(target), _) if ui::is_under(runtime, target, root)? => {
                    deliver(runtime, target, action, x, y, press.down_time)?;
                    true
                }
                (Some(_), _) => false,
                // 끌면 ScrollView의 내용이 손가락을 따라간다.
                (None, Some(scroller))
                    if press.scrolling
                        || match press.sideways {
                            true => (x - press.start.0).abs() > SCROLL_SLOP,
                            false => (y - press.start.1).abs() > SCROLL_SLOP,
                        } =>
                {
                    let moved = match press.sideways {
                        true => x - press.last.0,
                        false => y - press.last.1,
                    };
                    press.scrolling = true;
                    press.last = (x, y);
                    if action == Touch::Move {
                        runtime.touch = Some(press);
                    }
                    if ui::is_under(runtime, scroller, root)? {
                        let data = super::view_mut(runtime, scroller)?;
                        data.scroll = (data.scroll - moved).max(0);
                        runtime.request_redraw();
                    }
                    true
                }
                (None, _) if action == Touch::Up && press.outside => {
                    // 바깥을 눌렀다 뗐다: 대화 상자가 스스로 닫을지 정한다.
                    match dialog {
                        Some(window) if !super::view(runtime, root)?.frame.contains(x, y) => {
                            runtime.call_virtual(window.dialog, "touchedOutside()V", &[])?;
                            true
                        }
                        _ => false,
                    }
                }
                (None, _) if action == Touch::Up => {
                    // 오래 누르고 있다가 뗐으면 길게 누른 것이다. 받는 뷰가 없으면 클릭이다.
                    let held = now_millis(runtime) - press.down_time >= LONG_PRESS_MILLIS;
                    (held && ui::long_click(runtime, root, x, y)?)
                        || super::edit::tap(runtime, root, x, y)?
                        || ui::click(runtime, root, x, y)?
                }
                (None, _) => false,
            }
        }
    };
    settle(runtime)?;
    Ok(handled)
}

/// `(x, y)`를 길게 눌렀다 (창에서는 마우스 오른쪽 단추). 앱이 처리했으면 `true`.
pub(crate) fn long_click(runtime: &mut Runtime, x: i32, y: i32) -> Result<bool> {
    let Some(current) = top(runtime) else {
        return Ok(false);
    };
    let root = match top_dialog(runtime) {
        Some(window) => Some(window.view),
        None => activity(runtime, current)?.content,
    };
    let handled = match root {
        Some(root) => ui::long_click(runtime, root, x, y)?,
        None => false,
    };
    settle(runtime)?;
    Ok(handled)
}

/// 마우스 휠을 굴렸다: `(x, y)` 아래의 ScrollView를 `amount` 픽셀만큼 민다 (양수면 아래쪽
/// 내용이 올라온다). 밀 것이 있었으면 `true`.
pub(crate) fn wheel(runtime: &mut Runtime, x: i32, y: i32, amount: i32) -> Result<bool> {
    let Some(current) = top(runtime) else {
        return Ok(false);
    };
    let root = match top_dialog(runtime) {
        Some(window) => window.view,
        None => match activity(runtime, current)?.content {
            Some(root) => root,
            None => return Ok(false),
        },
    };
    // 세로로 미는 것이 먼저이고, 없으면 가로로 미는 것을 민다.
    let scroller = match scroller_at(runtime, root, x, y, Some(false))? {
        Some(found) => Some(found),
        None => scroller_at(runtime, root, x, y, Some(true))?,
    };
    let Some((scroller, _)) = scroller else {
        return Ok(false);
    };
    let data = super::view_mut(runtime, scroller)?;
    data.scroll = (data.scroll + amount).max(0);
    runtime.request_redraw();
    Ok(true)
}

/// 지금 키 입력을 받는 화면의 뿌리 뷰: 맨 위 대화 상자, 없으면 맨 위 화면의 내용.
fn input_root(runtime: &Runtime) -> Result<Option<ObjRef>> {
    let Some(current) = top(runtime) else {
        return Ok(None);
    };
    Ok(match top_dialog(runtime) {
        Some(window) => Some(window.view),
        None => activity(runtime, current)?.content,
    })
}

/// 키보드로 친 글자를 전한다 (조합이 끝난 한글 등도 이 길로 온다). 키 입력을 받는 뷰가
/// 입력창이면 커서 자리에 넣고 `true`.
pub(crate) fn text(runtime: &mut Runtime, typed: &str) -> Result<bool> {
    let Some(root) = input_root(runtime)? else {
        return Ok(false);
    };
    let handled = match ui::key_target(runtime, root, runtime.focused_view())? {
        // 윈도우는 Ctrl+C와 Ctrl+V를 제어 문자(3, 22)로 알려 준다.
        Some(target) if typed == "\u{3}" => super::edit::copy(runtime, target)?,
        Some(target) if typed == "\u{16}" => super::edit::paste(runtime, target)?,
        Some(target) => super::edit::type_text(runtime, target, typed)?,
        None => false,
    };
    settle(runtime)?;
    Ok(handled)
}

/// 그리기 전에: 키 입력을 받을 뷰가 입력창이면 그 뷰에 초점을 준다 (폰에서 화면의 첫
/// 입력창에 커서가 가 있는 것과 같다). 커서는 초점을 가진 입력창에 그려진다.
pub(crate) fn settle_focus(runtime: &mut Runtime) -> Result<()> {
    let Some(root) = input_root(runtime)? else {
        return Ok(());
    };
    if let Some(target) = ui::key_target(runtime, root, runtime.focused_view())? {
        if super::edit::is_edit(runtime, target) {
            runtime.set_focused_view(Some(target));
        }
    }
    Ok(())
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
    // 대화 상자가 떠 있으면 키도 대화 상자가 받는다 (안의 뷰가 먼저, 다음이 대화 상자).
    let (root, owner) = match top_dialog(runtime) {
        Some(window) => (Some(window.view), window.dialog),
        None => (activity(runtime, current)?.content, current),
    };
    if let Some(root) = root {
        if let Some(target) = ui::key_target(runtime, root, runtime.focused_view())? {
            // 입력창은 지우기·커서 옮기기·Enter를 스스로 처리한다.
            handled = down && super::edit::key(runtime, target, code, event.into())?;
            // 앱이 뷰에 달아 둔 키 처리기가 뷰보다 먼저 받는다.
            if !handled {
                if let Some(listener) = super::view(runtime, target)?.on_key {
                    let key = "onKey(Landroid/view/View;ILandroid/view/KeyEvent;)Z";
                    let args = [target.into(), Value::Int(code), event.into()];
                    handled = truthy(runtime.call_virtual(listener, key, &args)?);
                }
            }
            if !handled {
                handled = truthy(runtime.call_virtual(target, method, &args)?);
            }
        }
    }
    if !handled {
        handled = truthy(runtime.call_virtual(owner, method, &args)?);
    }
    // 메뉴 키: 앱이 따로 쓰지 않으면 화면의 옵션 메뉴를 연다.
    if !handled && down && repeat == 0 && code == KEYCODE_MENU && owner == current {
        let open = "open(Landroid/app/Activity;)V";
        runtime.call("Ldev/meari/android/MenuImpl;", open, &[current.into()])?;
        handled = true;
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
    class.method(
        "startActivity",
        "(Landroid/content/Intent;)V",
        |runtime, args| {
            request_start(runtime, reference(args, 1), -1)?;
            Ok(None)
        },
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
            |runtime, args| {
                let this = this(args);
                if let Some(intent) = activity(runtime, this)?.intent {
                    return Ok(Some(intent.into()));
                }
                // 처음 화면은 폰에서처럼 "앱을 켰다"는 Intent로 열린 것이다.
                let class = runtime.find_class(INTENT)?;
                let intent = runtime.new_object(class)?;
                let action = runtime.new_string("android.intent.action.MAIN")?;
                runtime.call(
                    INTENT,
                    "<init>(Ljava/lang/String;)V",
                    &[intent.into(), action.into()],
                )?;
                if let Some(data) = activity_mut(runtime, this) {
                    data.intent = Some(intent);
                }
                Ok(Some(intent.into()))
            },
        )
        .method(
            "setIntent",
            "(Landroid/content/Intent;)V",
            |runtime, args| {
                if let Some(data) = activity_mut(runtime, this(args)) {
                    data.intent = reference(args, 1);
                }
                Ok(None)
            },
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
        // 권한 묻기: 사용자에게 묻지 않고 다음 차례에 "허락됨"이라고 답한다 (권한이 지키는
        // 것들이 메아리에는 아예 없다).
        .method(
            "requestPermissions",
            "([Ljava/lang/String;I)V",
            |runtime, args| {
                runtime.notice("Activity.requestPermissions (묻지 않고 허락됨이라고 답함)");
                runtime.call(
                    "Ldev/meari/android/Permissions;",
                    "request(Landroid/app/Activity;[Ljava/lang/String;I)V",
                    &[args[0], args[1], args[2]],
                )
            },
        )
        .method(
            "onRequestPermissionsResult",
            "(I[Ljava/lang/String;[I)V",
            |_, _| Ok(None),
        )
        .method(
            "shouldShowRequestPermissionRationale",
            "(Ljava/lang/String;)Z",
            |_, _| Ok(Some(Value::Int(0))),
        )
        .method("onTouchEvent", "(Landroid/view/MotionEvent;)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        // 앱이 재정의하고 `super`로 부르는 자리: 터치를 뷰들에게 전한다.
        .method(
            "dispatchTouchEvent",
            "(Landroid/view/MotionEvent;)Z",
            |runtime, args| {
                let Some(event) = reference(args, 1) else {
                    return Ok(Some(Value::Int(0)));
                };
                let number = |runtime: &mut Runtime, key: &str| -> Result<i32> {
                    Ok(match runtime.call_virtual(event, key, &[])? {
                        Some(Value::Int(value)) => value,
                        Some(Value::Float(value)) => value as i32,
                        _ => 0,
                    })
                };
                let action = match number(runtime, "getActionMasked()I")? {
                    0 => Touch::Down,
                    1 | 3 => Touch::Up,
                    2 => Touch::Move,
                    _ => return Ok(Some(Value::Int(0))),
                };
                let (x, y) = (number(runtime, "getX()F")?, number(runtime, "getY()F")?);
                let handled = touch_views(runtime, action, x, y)?;
                Ok(Some(Value::Int(handled as i32)))
            },
        )
        // 화면을 이 앱에 묶어 두기(아이 잠금 같은 것): 창은 언제나 닫을 수 있다.
        .method("setFinishOnTouchOutside", "(Z)V", |_, _| Ok(None))
        .method("startLockTask", "()V", |runtime, _| {
            runtime.notice("Activity.startLockTask");
            Ok(None)
        })
        .method("stopLockTask", "()V", |_, _| Ok(None))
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
            // 조각들이 쌓아 둔 것이 있으면 그것부터 되돌린다.
            let popped = runtime.call(
                FRAGMENTS,
                "back(Landroid/app/Activity;)Z",
                &[this(args).into()],
            )?;
            if popped == Some(Value::Int(1)) {
                return Ok(None);
            }
            runtime.call_virtual(this(args), "finish()V", &[])
        })
        // 번호로 부르는 대화 상자: 처음에 onCreateDialog로 만들어 두고 다시 쓴다.
        .method("showDialog", "(I)V", |runtime, args| {
            let (object, id) = (this(args), int(args, 1));
            let known = activity(runtime, object)?
                .dialogs
                .iter()
                .find(|(other, _)| *other == id)
                .map(|(_, dialog)| *dialog);
            let dialog = match known {
                Some(dialog) => dialog,
                None => {
                    let key = "onCreateDialog(I)Landroid/app/Dialog;";
                    let made = runtime.call_virtual(object, key, &[Value::Int(id)])?;
                    let Some(Value::Ref(Some(dialog))) = made else {
                        return Ok(None);
                    };
                    if let Some(data) = activity_mut(runtime, object) {
                        data.dialogs.push((id, dialog));
                    }
                    dialog
                }
            };
            runtime.call_virtual(
                object,
                "onPrepareDialog(ILandroid/app/Dialog;)V",
                &[Value::Int(id), dialog.into()],
            )?;
            runtime.call_virtual(dialog, "show()V", &[])
        })
        .method("onCreateDialog", "(I)Landroid/app/Dialog;", |_, _| {
            Ok(Some(Value::NULL))
        })
        .method("onPrepareDialog", "(ILandroid/app/Dialog;)V", |_, _| {
            Ok(None)
        })
        .method("dismissDialog", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let dialogs = activity(runtime, this(args))?.dialogs.clone();
            match dialogs.iter().find(|(other, _)| *other == id) {
                Some((_, dialog)) => runtime.call_virtual(*dialog, "dismiss()V", &[]),
                None => Ok(None),
            }
        })
        .method("removeDialog", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let dialogs = activity(runtime, this(args))?.dialogs.clone();
            if let Some(data) = activity_mut(runtime, this(args)) {
                data.dialogs.retain(|(other, _)| *other != id);
            }
            match dialogs.iter().find(|(other, _)| *other == id) {
                Some((_, dialog)) => runtime.call_virtual(*dialog, "dismiss()V", &[]),
                None => Ok(None),
            }
        })
}

const FRAGMENTS: &str = "Landroid/app/FragmentManagerImpl;";

/// 화면의 생명주기 메서드를 부르고, 그 화면에 붙은 조각(Fragment)들도 따라 움직이게 한다.
/// 올라가는 쪽(만들기·시작·다시 보임)은 화면이 먼저이고, 내려가는 쪽은 조각들이 먼저다.
fn lifecycle(runtime: &mut Runtime, object: ObjRef, key: &str) -> Result<()> {
    // 조각의 상태 번호 (자바 쪽 Fragment의 것과 같다).
    let (state, down) = match key {
        "onCreate(Landroid/os/Bundle;)V" => (2, false),
        "onStart()V" => (3, false),
        "onResume()V" => (4, false),
        "onPause()V" => (3, true),
        "onStop()V" => (2, true),
        _ => (0, true),
    };
    let dispatch = "dispatch(Landroid/app/Activity;I)V";
    if down {
        runtime.call(FRAGMENTS, dispatch, &[object.into(), Value::Int(state)])?;
    }
    let args: &[Value] = match key.starts_with("onCreate") {
        true => &[Value::NULL],
        false => &[],
    };
    runtime.call_virtual(object, key, args)?;
    if !down {
        runtime.call(FRAGMENTS, dispatch, &[object.into(), Value::Int(state)])?;
    }
    // 다시 보인 뒤의 마무리 (앱의 부품이 여기서 뒷정리를 한다).
    if key == "onResume()V" {
        runtime.call_virtual(object, "onPostResume()V", &[])?;
    }
    Ok(())
}

/// 처음 시작할 때: `onStart` 다음에 `onPostCreate`를 부른다 (폰의 차례와 같다. 앱의 부품
/// (AppCompat 등)이 여기서 화면 틀을 마저 짓는다).
fn first_start(runtime: &mut Runtime, object: ObjRef) -> Result<()> {
    lifecycle(runtime, object, "onStart()V")?;
    runtime.call_virtual(object, "onPostCreate(Landroid/os/Bundle;)V", &[Value::NULL])?;
    Ok(())
}
