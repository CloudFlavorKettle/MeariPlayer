//! 뷰 클래스들: View, ViewGroup, LinearLayout, FrameLayout, RelativeLayout, ScrollView,
//! TableLayout, TableRow, TextView, Button.

use super::edit;
use super::inflate;
use super::{
    attach, view, view_mut, Dim, GroupKind, LayoutParams, Parent, ViewData, Visibility, Widget,
    ATTRIBUTE_SET, BUTTON, EDIT_TEXT, FRAME_LAYOUT, GRID_LAYOUT, HORIZONTAL_SCROLL_VIEW,
    LINEAR_LAYOUT, ON_CLICK_LISTENER, RELATIVE_LAYOUT, SCROLL_VIEW, TABLE_LAYOUT, TABLE_ROW,
    TEXT_VIEW, VIEW, VIEW_GROUP,
};
use crate::java::{NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{float, int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const ON_DRAW: &str = "onDraw(Landroid/graphics/Canvas;)V";

/// `LinearLayout.VERTICAL`.
const VERTICAL: i32 = 1;

pub(crate) const PERFORM_CLICK: &str = "performClick()Z";
pub(crate) const ON_TOUCH_EVENT: &str = "onTouchEvent(Landroid/view/MotionEvent;)Z";
const ON_TOUCH_EVENT_NAME: &str = "onTouchEvent";

/// 뷰 클래스에 생성자 셋을 단다: `(Context)`, `(Context, AttributeSet)`,
/// `(Context, AttributeSet, int)`. 속성이 오면 바로 적용한다.
pub(crate) fn with_constructors(class: NativeClass, widget: fn() -> Widget) -> NativeClass {
    let init = move |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
        let mut data = ViewData::new(widget());
        // 앱의 클래스가 그리기나 크기 알림을 재정의했는지 미리 봐 둔다.
        let class = runtime.class_of(this(args));
        let base = runtime.find_class(VIEW)?;
        let overridden = |runtime: &Runtime, key: &str| {
            runtime.find_virtual(class, key) != runtime.find_method(base, key)
        };
        data.custom_draw = overridden(runtime, ON_DRAW);
        data.size_hook = overridden(runtime, "onSizeChanged(IIII)V");
        data.scroll_hook = overridden(runtime, "computeScroll()V");
        data.touch_hook = overridden(runtime, ON_TOUCH_EVENT);
        data.click_hook = overridden(runtime, PERFORM_CLICK);
        data.context = reference(args, 1);
        // 입력창은 따로 정하지 않아도 키 입력을 받는다.
        data.focusable = matches!(data.widget, Widget::Text { edit: Some(_), .. });
        data.measure_hook = overridden(runtime, "onMeasure(II)V");
        data.layout_hook = overridden(runtime, "onLayout(ZIIII)V");
        // 표와 표의 줄은 칸 너비를 맞추는 상태를 갖는다.
        for (name, row) in [(TABLE_LAYOUT, false), (TABLE_ROW, true)] {
            let table = runtime.find_class(name)?;
            if runtime.is_subclass(class, table) {
                data.table = Some(Box::new(super::Table {
                    row,
                    ..Default::default()
                }));
            }
        }
        runtime.object_mut(this(args)).native = Native::View(data);
        if let Some(Some(attributes)) = args.get(2).map(|_| reference(args, 2)) {
            inflate::apply_attributes(runtime, this(args), attributes)?;
        }
        Ok(None)
    };
    class
        .method("<init>", "(Landroid/content/Context;)V", init)
        .method(
            "<init>",
            "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
            init,
        )
        .method(
            "<init>",
            "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
            init,
        )
        .method(
            "<init>",
            "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
            init,
        )
}

/// `View`의 static 필드 가운데 모양 값을 읽고 쓰는 것들: (필드 이름, 모양 값의 이름).
const VIEW_PROPERTIES: [(&str, &str); 12] = [
    ("ALPHA", "alpha"),
    ("TRANSLATION_X", "translationX"),
    ("TRANSLATION_Y", "translationY"),
    ("TRANSLATION_Z", "translationZ"),
    ("X", "x"),
    ("Y", "y"),
    ("Z", "z"),
    ("ROTATION", "rotation"),
    ("ROTATION_X", "rotationX"),
    ("ROTATION_Y", "rotationY"),
    ("SCALE_X", "scaleX"),
    ("SCALE_Y", "scaleY"),
];

/// `View`의 static 필드 가운데 상태 묶음들.
const VIEW_STATE_SETS: [&str; 18] = [
    "EMPTY_STATE_SET",
    "ENABLED_STATE_SET",
    "FOCUSED_STATE_SET",
    "SELECTED_STATE_SET",
    "PRESSED_STATE_SET",
    "WINDOW_FOCUSED_STATE_SET",
    "ENABLED_FOCUSED_STATE_SET",
    "ENABLED_SELECTED_STATE_SET",
    "ENABLED_WINDOW_FOCUSED_STATE_SET",
    "FOCUSED_SELECTED_STATE_SET",
    "FOCUSED_WINDOW_FOCUSED_STATE_SET",
    "SELECTED_WINDOW_FOCUSED_STATE_SET",
    "ENABLED_FOCUSED_SELECTED_STATE_SET",
    "ENABLED_FOCUSED_WINDOW_FOCUSED_STATE_SET",
    "ENABLED_SELECTED_WINDOW_FOCUSED_STATE_SET",
    "PRESSED_ENABLED_STATE_SET",
    "PRESSED_ENABLED_FOCUSED_STATE_SET",
    "PRESSED_ENABLED_SELECTED_STATE_SET",
];

/// 뷰에 걸린 옛 방식의 움직임을 그만두게 하고 그 모양을 거둔다.
fn stop_animation(runtime: &mut Runtime, target: ObjRef) -> Result<()> {
    let data = view_mut(runtime, target)?;
    let old = data.animation.take();
    if data.motion.take().is_some() {
        runtime.request_redraw();
    }
    if let Some(old) = old {
        runtime.call_virtual(old, "cancel()V", &[])?;
    }
    Ok(())
}

/// 뷰의 모양 값(비침, 옮기기, 늘이기, 돌리기)을 읽고 쓰는 메서드들. 그릴 때와 눌린 자리를
/// 찾을 때 쓰인다 (`ui::shape_of`).
fn shape_methods(mut class: NativeClass) -> NativeClass {
    const NAMES: [(&str, &str, usize); 6] = [
        ("setAlpha", "getAlpha", 0),
        ("setTranslationX", "getTranslationX", 1),
        ("setTranslationY", "getTranslationY", 2),
        ("setScaleX", "getScaleX", 3),
        ("setScaleY", "getScaleY", 4),
        ("setRotation", "getRotation", 5),
    ];
    for (setter, getter, slot) in NAMES {
        class = class
            .method(setter, "(F)V", move |runtime, args| {
                let value = crate::native::float(args, 1);
                let data = view_mut(runtime, this(args))?;
                if data.shape[slot] != value {
                    data.shape[slot] = value;
                    runtime.request_redraw();
                }
                Ok(None)
            })
            .method(getter, "()F", move |runtime, args| {
                Ok(Some(Value::Float(view(runtime, this(args))?.shape[slot])))
            });
    }
    // x·y는 부모 안에서의 자리에 옮긴 만큼을 더한 것이다.
    for (setter, getter, slot) in [("setX", "getX", 1), ("setY", "getY", 2)] {
        class = class
            .method(setter, "(F)V", move |runtime, args| {
                let offset = offset_in_parent(runtime, this(args))?;
                let base = if slot == 1 { offset.0 } else { offset.1 };
                let value = crate::native::float(args, 1) - base as f32;
                view_mut(runtime, this(args))?.shape[slot] = value;
                runtime.request_redraw();
                Ok(None)
            })
            .method(getter, "()F", move |runtime, args| {
                let offset = offset_in_parent(runtime, this(args))?;
                let base = if slot == 1 { offset.0 } else { offset.1 };
                let moved = view(runtime, this(args))?.shape[slot];
                Ok(Some(Value::Float(base as f32 + moved)))
            });
    }
    // 늘이고 돌릴 때의 가운데. 정하지 않았으면 뷰의 한가운데다.
    for (setter, getter, horizontal) in [
        ("setPivotX", "getPivotX", true),
        ("setPivotY", "getPivotY", false),
    ] {
        class = class
            .method(setter, "(F)V", move |runtime, args| {
                let value = crate::native::float(args, 1);
                let data = view_mut(runtime, this(args))?;
                let middle = (
                    data.frame.width as f32 / 2.0,
                    data.frame.height as f32 / 2.0,
                );
                let mut pivot = data.pivot.unwrap_or(middle);
                if horizontal {
                    pivot.0 = value;
                } else {
                    pivot.1 = value;
                }
                data.pivot = Some(pivot);
                runtime.request_redraw();
                Ok(None)
            })
            .method(getter, "()F", move |runtime, args| {
                let data = view(runtime, this(args))?;
                let middle = (
                    data.frame.width as f32 / 2.0,
                    data.frame.height as f32 / 2.0,
                );
                let pivot = data.pivot.unwrap_or(middle);
                Ok(Some(Value::Float(if horizontal {
                    pivot.0
                } else {
                    pivot.1
                })))
            });
    }
    for getter in [
        "getElevation",
        "getTranslationZ",
        "getRotationX",
        "getRotationY",
        "getZ",
    ] {
        class = class.method(getter, "()F", |_, _| Ok(Some(Value::Float(0.0))));
    }
    class
}

const VIEW_GROUP_MORE: &str = "Landroid/view/ViewGroupMore;";

/// 자식 뷰를 부모(자식을 담는 뷰)에 붙인다.
pub(crate) fn add_child(runtime: &mut Runtime, parent: ObjRef, child: ObjRef) -> Result<()> {
    add_child_with(runtime, parent, child, true)
}

/// `announce`가 거짓이면 부모에 알리지 않는다 (잠깐 떼었던 자식을 다시 붙일 때).
fn add_child_with(
    runtime: &mut Runtime,
    parent: ObjRef,
    child: ObjRef,
    announce: bool,
) -> Result<()> {
    if !matches!(view(runtime, parent)?.widget, Widget::Group { .. }) {
        return Err(ErrorKind::Unsupported(format!(
            "{}에 자식 뷰 넣기",
            crate::runtime::binary_name(&runtime.class(runtime.class_of(parent)).descriptor)
        ))
        .into());
    }
    adopt_params(runtime, parent, child)?;
    attach(runtime, child, Parent::View(parent))?;
    if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
        children.push(child);
    }
    runtime.request_redraw();
    // 부모에 알린다 (`onViewAdded`와 맡겨 둔 `OnHierarchyChangeListener`).
    if announce {
        let key = "childAdded(Landroid/view/ViewGroup;Landroid/view/View;)V";
        runtime.call(VIEW_GROUP_MORE, key, &[parent.into(), child.into()])?;
    }
    Ok(())
}

/// 자식을 담는 뷰의 자식들. 자식을 담지 않는 뷰면 비어 있다.
fn children_of(runtime: &Runtime, parent: ObjRef) -> Result<Vec<ObjRef>> {
    Ok(match &view(runtime, parent)?.widget {
        Widget::Group { children, .. } => children.clone(),
        _ => Vec::new(),
    })
}

/// 자식 뷰를 부모에서 뗀다. 그 부모의 자식이 아니면 아무 일도 없다.
fn remove_child(runtime: &mut Runtime, parent: ObjRef, child: ObjRef) -> Result<()> {
    remove_child_with(runtime, parent, child, true)
}

/// `announce`가 거짓이면 잠깐 떼는 것이다: 부모에도 자식에게도 알리지 않는다 (폰에서도
/// `detachViewFromParent`는 조용히 뗀다).
fn remove_child_with(
    runtime: &mut Runtime,
    parent: ObjRef,
    child: ObjRef,
    announce: bool,
) -> Result<()> {
    let mut removed = false;
    if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
        let before = children.len();
        children.retain(|other| *other != child);
        removed = children.len() != before;
    }
    if removed {
        view_mut(runtime, child)?.parent = Parent::None;
        runtime.request_redraw();
        if announce {
            super::announce_detached(runtime, child)?;
            let key = "childRemoved(Landroid/view/ViewGroup;Landroid/view/View;)V";
            runtime.call(VIEW_GROUP_MORE, key, &[parent.into(), child.into()])?;
        }
    }
    Ok(())
}

fn visibility_of(value: i32) -> Visibility {
    match value {
        4 => Visibility::Invisible,
        8 => Visibility::Gone,
        _ => Visibility::Visible,
    }
}

/// 화면이 바뀌는 설정 메서드: 뷰 상태를 고치고 다시 그리게 한다.
fn change(
    update: impl Fn(&mut ViewData, &[Value]) + 'static,
) -> impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> {
    move |runtime, args| {
        update(view_mut(runtime, this(args))?, args);
        runtime.request_redraw();
        Ok(None)
    }
}

/// CharSequence 인자를 글자로 바꾼다. String이 아닐 수도 있으므로 toString()을 거친다.
fn char_sequence(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<String> {
    Ok(match reference(args, index) {
        Some(sequence) => {
            let key = "toString()Ljava/lang/String;";
            match runtime.call_virtual(sequence, key, &[])? {
                Some(Value::Ref(Some(string))) => runtime.string_value(string).unwrap_or_default(),
                _ => String::new(),
            }
        }
        None => String::new(),
    })
}

/// 받아 주기만 하고 하는 일이 없는 메서드들을 단다. 불리면 이름을 적어 두고,
/// 돌려줄 것이 있으면 0(거짓, null)을 돌려준다.
pub(crate) fn ignored(
    mut class: NativeClass,
    owner: &'static str,
    methods: &[(&'static str, &'static str)],
) -> NativeClass {
    for &(name, descriptor) in methods {
        let result = match descriptor.rsplit(')').next().unwrap_or("V") {
            "V" => None,
            "J" => Some(Value::Long(0)),
            "F" => Some(Value::Float(0.0)),
            "D" => Some(Value::Double(0.0)),
            "Z" | "B" | "S" | "C" | "I" => Some(Value::Int(0)),
            _ => Some(Value::NULL),
        };
        class = class.method(name, descriptor, move |runtime, _| {
            runtime.notice(format!("{owner}.{name}"));
            Ok(result)
        });
    }
    class
}

/// 뷰의 바탕을 정한다. 색 하나뿐인 것(`ColorDrawable`)은 색으로, 나머지는 그릴 것으로 둔다.
pub(crate) fn set_backdrop(
    runtime: &mut Runtime,
    object: ObjRef,
    drawable: Option<ObjRef>,
) -> Result<()> {
    let mut color = None;
    let mut backdrop = None;
    let mut minimum = (0, 0);
    if let Some(drawable) = drawable {
        let plain = runtime.find_class("Landroid/graphics/drawable/ColorDrawable;")?;
        if runtime.is_subclass(runtime.class_of(drawable), plain) {
            if let Some(Value::Int(argb)) = runtime.call_virtual(drawable, "getColor()I", &[])? {
                color = Some(argb as u32);
            }
        } else {
            backdrop = Some(drawable);
            for (at, key) in ["getMinimumWidth()I", "getMinimumHeight()I"]
                .into_iter()
                .enumerate()
            {
                if let Some(Value::Int(size)) = runtime.call_virtual(drawable, key, &[])? {
                    if at == 0 {
                        minimum.0 = size.max(0);
                    } else {
                        minimum.1 = size.max(0);
                    }
                }
            }
        }
    }
    let data = view_mut(runtime, object)?;
    data.background = color;
    data.backdrop = backdrop;
    data.backdrop_picture = None;
    data.min_size = (
        data.min_size.0.max(minimum.0),
        data.min_size.1.max(minimum.1),
    );
    runtime.request_redraw();
    Ok(())
}

/// 뷰가 부모에게 바라는 것을 담은 자바 객체(`LayoutParams`). 앱이 준 적이 없으면 지금
/// 값으로 하나 만들어 뷰에 달아 둔다 (앱이 필드를 고치면 배치에 바로 반영된다).
fn layout_object(runtime: &mut Runtime, object: ObjRef) -> Result<ObjRef> {
    let data = view(runtime, object)?;
    if let Some(params) = data.layout_object {
        return Ok(params);
    }
    let kind = match data.parent {
        Parent::View(parent) => match &view(runtime, parent)?.widget {
            Widget::Group { kind, .. } => Some(*kind),
            _ => None,
        },
        _ => None,
    };
    let layout = data
        .layout
        .unwrap_or_else(|| default_layout(kind.unwrap_or(GroupKind::Frame)));
    let code = match kind {
        Some(GroupKind::Linear { .. }) => 1,
        Some(GroupKind::Relative) => 2,
        _ => 0,
    };
    let params = params_object(runtime, &layout, code)?;
    view_mut(runtime, object)?.layout_object = Some(params);
    Ok(params)
}

/// 자리 값을 담은 자바 객체를 만든다. `code`는 종류다: 1 한 줄(LinearLayout), 2 서로 맞추기
/// (RelativeLayout), 그 밖은 겹치기(FrameLayout).
fn params_object(runtime: &mut Runtime, layout: &LayoutParams, code: i32) -> Result<ObjRef> {
    let dim = |dim: Dim| match dim {
        Dim::Match => -1,
        Dim::Wrap => -2,
        Dim::Exact(size) => size,
    };
    let int_array = runtime.find_class("[I")?;
    let numbers = |runtime: &mut Runtime, values: &[i32]| -> Result<ObjRef> {
        let array = runtime.new_array(int_array, values.len() as i32)?;
        if let Some(crate::ArrayData::Int(slots)) = runtime.array_mut(array) {
            slots.copy_from_slice(values);
        }
        Ok(array)
    };
    let margins = numbers(runtime, &layout.margin)?;
    let rules = numbers(runtime, &layout.rules)?;
    let made = runtime.call(
        "Ldev/meari/android/Host;",
        "newLayoutParams(IIIFI[I[I)Landroid/view/ViewGroup$LayoutParams;",
        &[
            Value::Int(code),
            Value::Int(dim(layout.width)),
            Value::Int(dim(layout.height)),
            Value::Float(layout.weight),
            Value::Int(layout.gravity),
            margins.into(),
            rules.into(),
        ],
    )?;
    let Some(Value::Ref(Some(params))) = made else {
        return Err(ErrorKind::InvalidCode("LayoutParams를 만들지 못했습니다".into()).into());
    };
    Ok(params)
}

/// 묶음의 종류를 [`params_object`]의 번호로.
fn params_code(runtime: &Runtime, group: ObjRef) -> Result<(i32, GroupKind)> {
    let kind = match &view(runtime, group)?.widget {
        Widget::Group { kind, .. } => *kind,
        _ => GroupKind::Frame,
    };
    Ok((
        match kind {
            GroupKind::Linear { .. } => 1,
            GroupKind::Relative => 2,
            _ => 0,
        },
        kind,
    ))
}

const CHECK_PARAMS: &str = "checkLayoutParams(Landroid/view/ViewGroup$LayoutParams;)Z";
const DEFAULT_PARAMS: &str = "generateDefaultLayoutParams()Landroid/view/ViewGroup$LayoutParams;";
const CONVERT_PARAMS: &str = concat!(
    "generateLayoutParams(Landroid/view/ViewGroup$LayoutParams;)",
    "Landroid/view/ViewGroup$LayoutParams;"
);

/// 앱의 묶음이 자식의 자리 값을 스스로 정하면(자기 `LayoutParams` 클래스를 쓰면), 폰에서처럼
/// 자식을 넣을 때 그 묶음에 맞는 것으로 바꿔 단다.
fn adopt_params(runtime: &mut Runtime, parent: ObjRef, child: ObjRef) -> Result<()> {
    let class = runtime.class_of(parent);
    let base = runtime.find_class(VIEW_GROUP)?;
    let overridden = |runtime: &Runtime, key: &str| {
        runtime.find_virtual(class, key) != runtime.find_method(base, key)
    };
    if !runtime.is_subclass(class, base)
        || !(overridden(runtime, CHECK_PARAMS) || overridden(runtime, DEFAULT_PARAMS))
    {
        // 메아리가 놓는 묶음: 자식이 다른 종류의 자리 값 객체를 달고 왔으면(부모 없이 있을 때
        // 물어서 겹치기용으로 만들어진 것 등) 값만 남기고 객체는 버린다. 다음에 물을 때 이
        // 묶음의 종류로 다시 만들어진다 (폰은 넣을 때 바꿔 단다).
        let wanted = match &view(runtime, parent)?.widget {
            Widget::Group {
                kind: GroupKind::Linear { .. },
                ..
            } => Some("Landroid/widget/LinearLayout$LayoutParams;"),
            Widget::Group {
                kind: GroupKind::Relative,
                ..
            } => Some("Landroid/widget/RelativeLayout$LayoutParams;"),
            _ => None,
        };
        if let (Some(wanted), Some(params)) = (wanted, view(runtime, child)?.layout_object) {
            let wanted = runtime.find_class(wanted)?;
            if !runtime.is_subclass(runtime.class_of(params), wanted) {
                let layout = super::ui::layout_from_object(runtime, params);
                let data = view_mut(runtime, child)?;
                data.layout = Some(layout);
                data.layout_object = None;
            }
        }
        return Ok(());
    }
    let data = view(runtime, child)?;
    let current = match (data.layout_object, data.layout.is_some()) {
        (Some(params), _) => Some(params),
        (None, true) => Some(layout_object(runtime, child)?),
        (None, false) => None,
    };
    let made = match current {
        None => runtime.call_virtual(parent, DEFAULT_PARAMS, &[])?,
        Some(params) => {
            let fits = runtime.call_virtual(parent, CHECK_PARAMS, &[params.into()])?;
            if matches!(fits, Some(Value::Int(flag)) if flag != 0) {
                Some(params.into())
            } else {
                runtime.call_virtual(parent, CONVERT_PARAMS, &[params.into()])?
            }
        }
    };
    if let Some(Value::Ref(Some(params))) = made {
        view_mut(runtime, child)?.layout_object = Some(params);
    }
    Ok(())
}

/// 뷰의 왼쪽 위가 창 안에서 어디인지를 `int[2]`에 적는다.
fn location(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let frame = view(runtime, this(args))?.frame;
    if let Some(array) = reference(args, 1) {
        if let Some(crate::ArrayData::Int(slots)) = runtime.array_mut(array) {
            if slots.len() >= 2 {
                slots[0] = frame.x;
                slots[1] = frame.y;
            }
        }
    }
    Ok(None)
}

/// 부모 안에서의 자리 (왼쪽, 위).
fn offset_in_parent(runtime: &Runtime, object: ObjRef) -> Result<(i32, i32)> {
    let data = view(runtime, object)?;
    Ok(match data.parent {
        Parent::View(parent) => {
            let parent = view(runtime, parent)?;
            let (outer, pan) = (parent.frame, parent.pan);
            // 부모가 내용을 밀어 둔 만큼은 자리가 아니다 (그려지는 곳만 옮겨진 것이다).
            (
                data.frame.x - outer.x + pan.0,
                data.frame.y - outer.y + pan.1,
            )
        }
        _ => (data.frame.x, data.frame.y),
    })
}

/// `TextView.setTextAppearance`: 스타일에 적힌 글자색과 크기를 입힌다.
fn set_text_appearance(
    runtime: &mut Runtime,
    object: ObjRef,
    context: Option<ObjRef>,
    style: i32,
) -> Result<Option<Value>> {
    let (new_color, new_size) = super::parts::text_appearance(runtime, context, style as u32)?;
    if let Widget::Text { size, color, .. } = &mut view_mut(runtime, object)?.widget {
        if new_color.is_some() {
            *color = new_color;
        }
        if new_size.is_some() {
            *size = new_size;
        }
    }
    runtime.request_redraw();
    Ok(None)
}

/// `View.scrollTo`: 내용을 민 만큼을 적고, 바뀌었으면 뷰에 알린다.
fn pan_to(runtime: &mut Runtime, object: ObjRef, to: (i32, i32)) -> Result<Option<Value>> {
    let old = view(runtime, object)?.pan;
    if old != to {
        view_mut(runtime, object)?.pan = to;
        runtime.request_redraw();
        runtime.call_virtual(
            object,
            "onScrollChanged(IIII)V",
            &[
                Value::Int(to.0),
                Value::Int(to.1),
                Value::Int(old.0),
                Value::Int(old.1),
            ],
        )?;
    }
    Ok(None)
}

/// 자식을 부모의 `index`번째 자리에 붙인다. 음수면 맨 뒤.
fn add_child_at(runtime: &mut Runtime, parent: ObjRef, child: ObjRef, index: i32) -> Result<()> {
    add_child_at_with(runtime, parent, child, index, true)
}

fn add_child_at_with(
    runtime: &mut Runtime,
    parent: ObjRef,
    child: ObjRef,
    index: i32,
    announce: bool,
) -> Result<()> {
    add_child_with(runtime, parent, child, announce)?;
    if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
        if let Ok(index) = usize::try_from(index) {
            if index < children.len() - 1 {
                let last = children.pop();
                children.insert(index, last.unwrap_or(child));
            }
        }
    }
    Ok(())
}

/// 글자 뷰의 지금 글자색 (`0xAARRGGBB`): 앱이 정한 색, 없으면 테마의 글자색.
fn current_text_color(runtime: &Runtime, object: ObjRef) -> Result<u32> {
    let chosen = match &view(runtime, object)?.widget {
        Widget::Text { color, .. } => *color,
        _ => None,
    };
    Ok(chosen.unwrap_or(if runtime.dark_theme() {
        0xFFFF_FFFF
    } else {
        0xFF00_0000
    }))
}

/// 자식 `count`개를 `start`번째부터 뗀다.
fn remove_range(
    runtime: &mut Runtime,
    parent: ObjRef,
    start: i32,
    count: i32,
) -> Result<Option<Value>> {
    let children = children_of(runtime, parent)?;
    let start = usize::try_from(start).unwrap_or(0);
    let count = usize::try_from(count).unwrap_or(0);
    for &child in children.iter().skip(start).take(count) {
        remove_child(runtime, parent, child)?;
    }
    Ok(None)
}

fn child_argument(runtime: &mut Runtime, args: &[Value]) -> Result<ObjRef> {
    match reference(args, 1) {
        Some(child) => Ok(child),
        None => Err(runtime.throw(NULL_POINTER_EXCEPTION, "addView(null)")),
    }
}

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    runtime.define_class(NativeClass::interface(ATTRIBUTE_SET))?;
    runtime.define_class(
        NativeClass::new(inflate::ATTRIBUTES_IMPL, Some(OBJECT))
            .implements(ATTRIBUTE_SET)
            .with(super::xml::attribute_set_methods),
    )?;
    runtime.define_class(
        NativeClass::interface(ON_CLICK_LISTENER)
            .abstract_method("onClick", "(Landroid/view/View;)V"),
    )?;
    runtime.define_class(
        NativeClass::interface("Landroid/view/View$OnTouchListener;").abstract_method(
            "onTouch",
            "(Landroid/view/View;Landroid/view/MotionEvent;)Z",
        ),
    )?;
    let view_class = runtime.define_class(
        ignored(
            with_constructors(NativeClass::new(VIEW, Some(OBJECT)), || Widget::Plain)
                .implements("Landroid/graphics/drawable/Drawable$Callback;"),
            "View",
            &[
                ("setSystemUiVisibility", "(I)V"),
                (
                    "setBackgroundTintList",
                    "(Landroid/content/res/ColorStateList;)V",
                ),
                (
                    "setBackgroundTintMode",
                    "(Landroid/graphics/PorterDuff$Mode;)V",
                ),
                ("setFadingEdgeLength", "(I)V"),
                ("setTooltipText", "(Ljava/lang/CharSequence;)V"),
                (
                    "setAccessibilityDelegate",
                    "(Landroid/view/View$AccessibilityDelegate;)V",
                ),
                ("setElevation", "(F)V"),
                ("setImportantForAccessibility", "(I)V"),
                ("setAccessibilityLiveRegion", "(I)V"),
                ("setKeepScreenOn", "(Z)V"),
                ("getSystemUiVisibility", "()I"),
                ("setWillNotDraw", "(Z)V"),
                ("setContentDescription", "(Ljava/lang/CharSequence;)V"),
                ("getContentDescription", "()Ljava/lang/CharSequence;"),
                // 화면 만드는 도구 안에서 보이는 중인가: 아니다.
                ("isInEditMode", "()Z"),
                (
                    "setOnSystemUiVisibilityChangeListener",
                    "(Landroid/view/View$OnSystemUiVisibilityChangeListener;)V",
                ),
                ("setScrollBarStyle", "(I)V"),
                ("setVerticalScrollBarEnabled", "(Z)V"),
                ("setHorizontalScrollBarEnabled", "(Z)V"),
                ("setScrollbarFadingEnabled", "(Z)V"),
                ("setVerticalFadingEdgeEnabled", "(Z)V"),
                ("setHorizontalFadingEdgeEnabled", "(Z)V"),
                ("setLayerType", "(ILandroid/graphics/Paint;)V"),
                ("getLayerType", "()I"),
                ("setTextAlignment", "(I)V"),
                ("setTextDirection", "(I)V"),
                ("setDrawingCacheEnabled", "(Z)V"),
                ("destroyDrawingCache", "()V"),
                ("buildDrawingCache", "()V"),
                ("buildDrawingCache", "(Z)V"),
                ("setSoundEffectsEnabled", "(Z)V"),
                ("setOverScrollMode", "(I)V"),
                ("setSaveEnabled", "(Z)V"),
                (
                    "setOnFocusChangeListener",
                    "(Landroid/view/View$OnFocusChangeListener;)V",
                ),
                (
                    "setOnCreateContextMenuListener",
                    "(Landroid/view/View$OnCreateContextMenuListener;)V",
                ),
                ("setElevation", "(F)V"),
                ("setForeground", "(Landroid/graphics/drawable/Drawable;)V"),
                (
                    "setOnHoverListener",
                    "(Landroid/view/View$OnHoverListener;)V",
                ),
                ("setClipToOutline", "(Z)V"),
                (
                    "getBackgroundTintList",
                    "()Landroid/content/res/ColorStateList;",
                ),
                (
                    "getBackgroundTintMode",
                    "()Landroid/graphics/PorterDuff$Mode;",
                ),
                (
                    "setStateListAnimator",
                    "(Landroid/animation/StateListAnimator;)V",
                ),
                ("drawableStateChanged", "()V"),
                ("jumpDrawablesToCurrentState", "()V"),
                ("cancelPendingInputEvents", "()V"),
                ("getImportantForAccessibility", "()I"),
                ("getWindowSystemUiVisibility", "()I"),
                ("setLayoutDirection", "(I)V"),
                // 글은 언제나 왼쪽에서 오른쪽으로 쓴다.
                ("getLayoutDirection", "()I"),
                ("getForeground", "()Landroid/graphics/drawable/Drawable;"),
                ("setTranslationZ", "(F)V"),
                ("setRotationX", "(F)V"),
                ("setRotationY", "(F)V"),
                ("setCameraDistance", "(F)V"),
                ("requestFocusFromTouch", "()Z"),
                ("onSaveInstanceState", "()Landroid/os/Parcelable;"),
                ("onRestoreInstanceState", "(Landroid/os/Parcelable;)V"),
                ("setSaveEnabled", "(Z)V"),
                ("setFitsSystemWindows", "(Z)V"),
                // 뷰의 상태를 저장하고 되살리는 일은 없다 (화면과 마찬가지다).
                ("setSaveFromParentEnabled", "(Z)V"),
                // 놓인 자리를 조금 옮기라는 말: 메아리는 그릴 때마다 자리를 다시 잡아서 남지 않는다.
                ("offsetTopAndBottom", "(I)V"),
                ("offsetLeftAndRight", "(I)V"),
                ("findFocus", "()Landroid/view/View;"),
                ("saveHierarchyState", "(Landroid/util/SparseArray;)V"),
                ("restoreHierarchyState", "(Landroid/util/SparseArray;)V"),
                ("setNextFocusDownId", "(I)V"),
                ("setNextFocusUpId", "(I)V"),
                ("setNextFocusLeftId", "(I)V"),
                ("setNextFocusRightId", "(I)V"),
            ],
        )
        .method("setTag", "(Ljava/lang/Object;)V", |runtime, args| {
            view_mut(runtime, this(args))?.tag = reference(args, 1);
            Ok(None)
        })
        .method("getTag", "()Ljava/lang/Object;", |runtime, args| {
            Ok(Some(Value::Ref(view(runtime, this(args))?.tag)))
        })
        .method("setTag", "(ILjava/lang/Object;)V", |runtime, args| {
            let (key, value) = (int(args, 1), reference(args, 2));
            let tags = &mut view_mut(runtime, this(args))?.keyed_tags;
            tags.retain(|(other, _)| *other != key);
            if let Some(value) = value {
                tags.push((key, value));
            }
            Ok(None)
        })
        // 꼬리표가 같은(equals) 뷰를 이 뷰와 그 아래에서 찾는다.
        .method(
            "findViewWithTag",
            "(Ljava/lang/Object;)Landroid/view/View;",
            |runtime, args| {
                let Some(wanted) = reference(args, 1) else {
                    return Ok(Some(Value::NULL));
                };
                let mut pending = vec![this(args)];
                let mut seen = 0;
                while let Some(object) = pending.pop() {
                    seen += 1;
                    if seen > 100_000 {
                        break;
                    }
                    let data = view(runtime, object)?;
                    let tag = data.tag;
                    if let Widget::Group { children, .. } = &data.widget {
                        pending.extend(children.iter().rev().copied());
                    }
                    let Some(tag) = tag else { continue };
                    let same = tag == wanted
                        || matches!(
                            runtime.call_virtual(
                                wanted,
                                "equals(Ljava/lang/Object;)Z",
                                &[tag.into()],
                            )?,
                            Some(Value::Int(1))
                        );
                    if same {
                        return Ok(Some(object.into()));
                    }
                }
                Ok(Some(Value::NULL))
            },
        )
        // 화면에 붙어 있는가: 부모를 거슬러 올라가 화면(또는 대화 상자)에 닿는가.
        .method("isAttachedToWindow", "()Z", |runtime, args| {
            let mut at = this(args);
            for _ in 0..10_000 {
                match view(runtime, at)?.parent {
                    Parent::View(parent) => at = parent,
                    Parent::None => return Ok(Some(Value::Int(0))),
                    _ => return Ok(Some(Value::Int(1))),
                }
            }
            Ok(Some(Value::Int(0)))
        })
        // 앱 창은 언제나 초점을 가진 것으로 친다.
        .method("hasWindowFocus", "()Z", |_, _| Ok(Some(Value::Int(1))))
        .method("getTag", "(I)Ljava/lang/Object;", |runtime, args| {
            let key = int(args, 1);
            let found = view(runtime, this(args))?
                .keyed_tags
                .iter()
                .find(|(other, _)| *other == key)
                .map(|(_, value)| *value);
            Ok(Some(Value::Ref(found)))
        })
        .method("getSuggestedMinimumWidth", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.0)))
        })
        .method("getSuggestedMinimumHeight", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.1)))
        })
        .method("getMinimumWidth", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.0)))
        })
        .method("getMinimumHeight", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.1)))
        })
        // 잰 크기를 부모가 준 조건에 맞추기 (조건: 위 2비트가 방식, 나머지가 크기).
        .static_method("resolveSize", "(II)I", |_, args| {
            Ok(Some(Value::Int(resolve_size(int(args, 0), int(args, 1)))))
        })
        .static_method("resolveSizeAndState", "(III)I", |_, args| {
            Ok(Some(Value::Int(resolve_size(int(args, 0), int(args, 1)))))
        })
        .static_method("getDefaultSize", "(II)I", |_, args| {
            let (size, spec) = (int(args, 0), int(args, 1));
            let given = spec & 0x3FFF_FFFF;
            Ok(Some(Value::Int(if spec as u32 >> 30 == 0 {
                size
            } else {
                given
            })))
        })
        // 코드로 만든 뷰에 붙일 새 번호: 앱의 리소스 번호(0x7f…)와 겹치지 않게 작은 수를 준다.
        // `View.inflate(context, 화면 번호, 부모)`: LayoutInflater를 거치는 지름길.
        .static_method(
            "inflate",
            "(Landroid/content/Context;ILandroid/view/ViewGroup;)Landroid/view/View;",
            |runtime, args| {
                let inflater = runtime.call(
                    "Landroid/view/LayoutInflater;",
                    "from(Landroid/content/Context;)Landroid/view/LayoutInflater;",
                    &[args[0]],
                )?;
                let Some(Value::Ref(Some(inflater))) = inflater else {
                    return Ok(Some(Value::NULL));
                };
                runtime.call_virtual(
                    inflater,
                    "inflate(ILandroid/view/ViewGroup;)Landroid/view/View;",
                    &[args[1], args[2]],
                )
            },
        )
        .static_method("generateViewId", "()I", |runtime, _| {
            runtime.next_view_id = runtime.next_view_id % 0x00FF_FFFF + 1;
            Ok(Some(Value::Int(runtime.next_view_id)))
        })
        .method(
            "setMinimumWidth",
            "(I)V",
            change(|data, args| data.min_size.0 = int(args, 1).max(0)),
        )
        .method(
            "setMinimumHeight",
            "(I)V",
            change(|data, args| data.min_size.1 = int(args, 1).max(0)),
        )
        .method("getMinimumWidth", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.0)))
        })
        .method("getMinimumHeight", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.min_size.1)))
        })
        .method(
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            |runtime, args| {
                set_backdrop(runtime, this(args), reference(args, 1))?;
                Ok(None)
            },
        )
        .method(
            "setBackgroundDrawable",
            "(Landroid/graphics/drawable/Drawable;)V",
            |runtime, args| {
                set_backdrop(runtime, this(args), reference(args, 1))?;
                Ok(None)
            },
        )
        .method(
            "getBackground",
            "()Landroid/graphics/drawable/Drawable;",
            |runtime, args| {
                let data = view(runtime, this(args))?;
                if let Some(backdrop) = data.backdrop {
                    return Ok(Some(backdrop.into()));
                }
                let Some(color) = data.background else {
                    return Ok(Some(Value::NULL));
                };
                runtime.call(
                    "Ldev/meari/android/Host;",
                    "colorDrawable(I)Landroid/graphics/drawable/Drawable;",
                    &[Value::Int(color as i32)],
                )
            },
        )
        .method(
            "setLayoutParams",
            "(Landroid/view/ViewGroup$LayoutParams;)V",
            |runtime, args| {
                let Some(params) = reference(args, 1) else {
                    return Err(runtime.throw(NULL_POINTER_EXCEPTION, "setLayoutParams(null)"));
                };
                view_mut(runtime, this(args))?.layout_object = Some(params);
                runtime.request_redraw();
                Ok(None)
            },
        )
        .method(
            "getLayoutParams",
            "()Landroid/view/ViewGroup$LayoutParams;",
            |runtime, args| {
                // 폰에서처럼, 어디에도 넣지 않았고 자리 값을 정한 적도 없는 뷰에는 없다(null).
                let data = view(runtime, this(args))?;
                if data.layout_object.is_none()
                    && data.layout.is_none()
                    && !matches!(data.parent, Parent::View(_))
                {
                    return Ok(Some(Value::NULL));
                }
                Ok(Some(layout_object(runtime, this(args))?.into()))
            },
        )
        .method(
            "setOnLongClickListener",
            "(Landroid/view/View$OnLongClickListener;)V",
            |runtime, args| {
                view_mut(runtime, this(args))?.on_long_click = reference(args, 1);
                Ok(None)
            },
        )
        .method(
            "setOnKeyListener",
            "(Landroid/view/View$OnKeyListener;)V",
            |runtime, args| {
                view_mut(runtime, this(args))?.on_key = reference(args, 1);
                Ok(None)
            },
        )
        .method("getLeft", "()I", |runtime, args| {
            Ok(Some(Value::Int(offset_in_parent(runtime, this(args))?.0)))
        })
        .method("getTop", "()I", |runtime, args| {
            Ok(Some(Value::Int(offset_in_parent(runtime, this(args))?.1)))
        })
        .method("getRight", "()I", |runtime, args| {
            let left = offset_in_parent(runtime, this(args))?.0;
            Ok(Some(Value::Int(
                left + view(runtime, this(args))?.frame.width,
            )))
        })
        .method("getBottom", "()I", |runtime, args| {
            let top = offset_in_parent(runtime, this(args))?.1;
            Ok(Some(Value::Int(
                top + view(runtime, this(args))?.frame.height,
            )))
        })
        .method("getMeasuredWidth", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.measured.width)))
        })
        .method("getMeasuredHeight", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.measured.height)))
        })
        .method("getLocationInWindow", "([I)V", location)
        .method("getLocationOnScreen", "([I)V", location)
        .method(
            "getParent",
            "()Landroid/view/ViewParent;",
            |runtime, args| {
                Ok(Some(match view(runtime, this(args))?.parent {
                    Parent::View(parent) => parent.into(),
                    _ => Value::NULL,
                }))
            },
        )
        .method("getRootView", "()Landroid/view/View;", |runtime, args| {
            let mut top = this(args);
            for _ in 0..super::ui::MAX_DEPTH {
                match view(runtime, top)?.parent {
                    Parent::View(parent) => top = parent,
                    _ => break,
                }
            }
            Ok(Some(top.into()))
        })
        .method("getPaddingLeft", "()I", |runtime, args| {
            Ok(Some(Value::Int(
                super::ui::padding_of(view(runtime, this(args))?)[0],
            )))
        })
        .method("getPaddingTop", "()I", |runtime, args| {
            Ok(Some(Value::Int(
                super::ui::padding_of(view(runtime, this(args))?)[1],
            )))
        })
        .method("getPaddingRight", "()I", |runtime, args| {
            Ok(Some(Value::Int(
                super::ui::padding_of(view(runtime, this(args))?)[2],
            )))
        })
        .method("getPaddingBottom", "()I", |runtime, args| {
            Ok(Some(Value::Int(
                super::ui::padding_of(view(runtime, this(args))?)[3],
            )))
        })
        .method(
            "getResources",
            "()Landroid/content/res/Resources;",
            |runtime, _| {
                let class = runtime.find_class(super::RESOURCES)?;
                Ok(Some(runtime.new_object(class)?.into()))
            },
        )
        .method("isShown", "()Z", |runtime, args| {
            let mut at = this(args);
            for _ in 0..super::ui::MAX_DEPTH {
                let data = view(runtime, at)?;
                if data.visibility != Visibility::Visible {
                    return Ok(Some(Value::Int(0)));
                }
                match data.parent {
                    Parent::View(parent) => at = parent,
                    Parent::Window => return Ok(Some(Value::Int(1))),
                    Parent::None => return Ok(Some(Value::Int(0))),
                }
            }
            Ok(Some(Value::Int(0)))
        })
        // 눌린 모습·골라진 모습은 따로 그리지 않는다.
        .method("setPressed", "(Z)V", |_, _| Ok(None))
        .method("setSelected", "(Z)V", |_, _| Ok(None))
        .method("isSelected", "()Z", |_, _| Ok(Some(Value::Int(0))))
        .method("isPressed", "()Z", |_, _| Ok(Some(Value::Int(0))))
        .method("invalidate", "(IIII)V", change(|_, _| {}))
        .method(
            "invalidate",
            "(Landroid/graphics/Rect;)V",
            change(|_, _| {}),
        )
        .method("postInvalidateOnAnimation", "()V", change(|_, _| {}))
        .method("refreshDrawableState", "()V", change(|_, _| {}))
        .method("bringToFront", "()V", |runtime, args| {
            let object = this(args);
            if let Parent::View(parent) = view(runtime, object)?.parent {
                if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
                    children.retain(|other| *other != object);
                    children.push(object);
                }
                runtime.request_redraw();
            }
            Ok(None)
        })
        .method(
            "setOnClickListener",
            "(Landroid/view/View$OnClickListener;)V",
            |runtime, args| {
                view_mut(runtime, this(args))?.on_click = reference(args, 1);
                Ok(None)
            },
        )
        .method("findViewById", "(I)Landroid/view/View;", |runtime, args| {
            let found = super::ui::find_by_id(runtime, this(args), int(args, 1))?;
            Ok(Some(Value::Ref(found)))
        })
        .method("getId", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.id)))
        })
        .method("setId", "(I)V", |runtime, args| {
            view_mut(runtime, this(args))?.id = int(args, 1);
            Ok(None)
        })
        .method(
            "setVisibility",
            "(I)V",
            change(|data, args| data.visibility = visibility_of(int(args, 1))),
        )
        .method("getVisibility", "()I", |runtime, args| {
            let value = match view(runtime, this(args))?.visibility {
                Visibility::Visible => 0,
                Visibility::Invisible => 4,
                Visibility::Gone => 8,
            };
            Ok(Some(Value::Int(value)))
        })
        .method(
            "setEnabled",
            "(Z)V",
            change(|data, args| data.enabled = int(args, 1) != 0),
        )
        .method("isEnabled", "()Z", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.enabled as i32)))
        })
        .method(
            "setPadding",
            "(IIII)V",
            change(|data, args| {
                data.padding = Some([int(args, 1), int(args, 2), int(args, 3), int(args, 4)])
            }),
        )
        // "시작·끝" 여백: 메아리는 언제나 왼쪽에서 오른쪽으로 쓴다. 자바 쪽이 재정의한
        // setPadding(켜고 끄는 단추)을 거치게 이름으로 부른다.
        .method("setPaddingRelative", "(IIII)V", |runtime, args| {
            runtime.call_virtual(this(args), "setPadding(IIII)V", &args[1..])?;
            Ok(None)
        })
        .method("getPaddingStart", "()I", |runtime, args| {
            runtime.call_virtual(this(args), "getPaddingLeft()I", &[])
        })
        .method("getPaddingEnd", "()I", |runtime, args| {
            runtime.call_virtual(this(args), "getPaddingRight()I", &[])
        })
        .method(
            "setBackgroundColor",
            "(I)V",
            change(|data, args| {
                data.background = Some(int(args, 1) as u32);
                data.backdrop = None;
                data.backdrop_picture = None;
            }),
        )
        .method("getWidth", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.frame.width)))
        })
        .method("getHeight", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.frame.height)))
        })
        // 화면은 바뀐 것이 있으면 통째로 다시 배치하고 그린다.
        .method("requestLayout", "()V", change(|_, _| {}))
        .method("forceLayout", "()V", change(|_, _| {}))
        .method("invalidate", "()V", change(|_, _| {}))
        .method("postInvalidate", "()V", change(|_, _| {}))
        // 할 일을 main 스레드에 맡긴다.
        .method("post", "(Ljava/lang/Runnable;)Z", |runtime, args| {
            post_to_main(runtime, args[1], 0)
        })
        .method(
            "postDelayed",
            "(Ljava/lang/Runnable;J)Z",
            |runtime, args| post_to_main(runtime, args[1], crate::native::long(args, 2)),
        )
        .method(
            "removeCallbacks",
            "(Ljava/lang/Runnable;)Z",
            |runtime, args| {
                runtime.call(
                    "Ldev/meari/android/Host;",
                    "removeFromMain(Ljava/lang/Runnable;)Z",
                    &[args[1]],
                )
            },
        )
        .method(
            "getContext",
            "()Landroid/content/Context;",
            |runtime, args| Ok(Some(Value::Ref(view(runtime, this(args))?.context))),
        )
        // 키보드 초점: 초점을 받을 수 있는 뷰가 달라고 하면 준다. 키 입력은 초점을
        // 가진 뷰에게 먼저 간다. 방향키로 초점을 옮기는 것은 아직 없고, 버튼은
        // (폰과 달리) 따로 정하지 않으면 초점을 받지 않는다.
        .method("setFocusable", "(Z)V", |runtime, args| {
            view_mut(runtime, this(args))?.focusable = int(args, 1) != 0;
            Ok(None)
        })
        .method("setFocusableInTouchMode", "(Z)V", |runtime, args| {
            view_mut(runtime, this(args))?.focusable = int(args, 1) != 0;
            Ok(None)
        })
        .method("hasFocusable", "()Z", |runtime, args| {
            Ok(Some(Value::Int(
                view(runtime, this(args))?.focusable as i32,
            )))
        })
        .method("isFocusable", "()Z", |runtime, args| {
            Ok(Some(Value::Int(
                view(runtime, this(args))?.focusable as i32,
            )))
        })
        .method("requestFocus", "()Z", |runtime, args| {
            let focusable = view(runtime, this(args))?.focusable;
            if focusable {
                runtime.set_focused_view(Some(this(args)));
            }
            Ok(Some(Value::Int(focusable as i32)))
        })
        .method("hasFocus", "()Z", |runtime, args| {
            Ok(Some(Value::Int(
                (runtime.focused_view() == Some(this(args))) as i32,
            )))
        })
        .method("isFocused", "()Z", |runtime, args| {
            Ok(Some(Value::Int(
                (runtime.focused_view() == Some(this(args))) as i32,
            )))
        })
        .method("clearFocus", "()V", |runtime, args| {
            if runtime.focused_view() == Some(this(args)) {
                runtime.set_focused_view(None);
            }
            Ok(None)
        })
        // 터치와 키 입력. 앱이 재정의해서 쓴다. 뷰 자체는 처리하지 않았다고 대답한다
        // (누르면 onClick을 부르는 일은 런타임이 따로 한다).
        .method(
            ON_TOUCH_EVENT_NAME,
            "(Landroid/view/MotionEvent;)Z",
            |_, _| Ok(Some(Value::Int(0))),
        )
        .method(
            "onTrackballEvent",
            "(Landroid/view/MotionEvent;)Z",
            |_, _| Ok(Some(Value::Int(0))),
        )
        .method("onKeyDown", "(ILandroid/view/KeyEvent;)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method("onKeyUp", "(ILandroid/view/KeyEvent;)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method(
            "setOnTouchListener",
            "(Landroid/view/View$OnTouchListener;)V",
            |runtime, args| {
                view_mut(runtime, this(args))?.on_touch = reference(args, 1);
                Ok(None)
            },
        )
        .method(
            "setClickable",
            "(Z)V",
            change(|data, args| data.clickable = int(args, 1) != 0),
        )
        .method("isClickable", "()Z", |runtime, args| {
            let data = view(runtime, this(args))?;
            Ok(Some(Value::Int(data.takes_click() as i32)))
        })
        // 눌린 것처럼 클릭 처리기를 부른다. 처리기가 있었으면 참.
        .method("performClick", "()Z", |runtime, args| {
            let object = this(args);
            let data = view(runtime, object)?;
            let (listener, name, context) =
                (data.on_click, data.click_method.clone(), data.context);
            if let Some(listener) = listener {
                let key = "onClick(Landroid/view/View;)V";
                runtime.call_virtual(listener, key, &[object.into()])?;
                return Ok(Some(Value::Int(1)));
            }
            if let (Some(name), Some(context)) = (name, context) {
                let key = format!("{name}(Landroid/view/View;)V");
                runtime.call_virtual(context, &key, &[object.into()])?;
                return Ok(Some(Value::Int(1)));
            }
            Ok(Some(Value::Int(0)))
        })
        // 진동으로 알려 주는 것: 이 컴퓨터에는 진동이 없다. 안 했다고 대답한다.
        .method("performHapticFeedback", "(I)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method("performHapticFeedback", "(II)Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method("setHapticFeedbackEnabled", "(Z)V", |_, _| Ok(None))
        // 화면 키보드를 다룰 때 넘기는 표. 메아리에는 화면 키보드가 없어서 비어 있다.
        .method("getWindowToken", "()Landroid/os/IBinder;", |_, _| {
            Ok(Some(Value::NULL))
        })
        // 화면이 꺼지지 않게 해 달라는 부탁: 창은 스스로 꺼지지 않는다.
        .method("setKeepScreenOn", "(Z)V", |_, _| Ok(None))
        .method("setBackgroundResource", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let background = match id {
                0 => None,
                _ => match super::resource(runtime, id)? {
                    meari_apk::ResValue::Color(color) => Some(color),
                    _ => {
                        runtime.notice("View.setBackgroundResource (그림 바탕은 아직 없음)");
                        None
                    }
                },
            };
            view_mut(runtime, this(args))?.background = background;
            runtime.request_redraw();
            Ok(None)
        })
        // 화면 XML을 다 읽은 뒤 불린다. 앱이 재정의해서 쓴다.
        .method("onFinishInflate", "()V", |_, _| Ok(None))
        // 아래 셋도 앱이 재정의해서 쓴다. 뷰 자체는 할 일이 없다.
        .method("onDraw", "(Landroid/graphics/Canvas;)V", |_, _| Ok(None))
        // 자식들을 그리는 차례: 메아리는 자식을 스스로 그리므로 앱이 부른 `super`는 할 일이 없다.
        .method("dispatchDraw", "(Landroid/graphics/Canvas;)V", |_, _| {
            Ok(None)
        })
        // 뷰가 그려진 모습을 그림으로: 스스로 그리는 뷰만 된다 (바탕과 `onDraw`가 그린 것).
        .method(
            "getDrawingCache",
            "()Landroid/graphics/Bitmap;",
            |runtime, args| super::parts::snapshot(runtime, this(args)),
        )
        .method("onSizeChanged", "(IIII)V", |_, _| Ok(None))
        // 앱이 재정의하고 super를 부르는 것들. 뷰 자체는 할 일이 없다.
        .method("onLayout", "(ZIIII)V", |runtime, args| {
            super::ui::place_children(runtime, this(args), 0)?;
            Ok(None)
        })
        // 앱이 자식의 크기와 자리를 직접 정한다 (앱이 직접 놓는 묶음의 onMeasure·onLayout에서).
        .method("measure", "(II)V", |runtime, args| {
            super::ui::measure_now(runtime, this(args), int(args, 1), int(args, 2))?;
            Ok(None)
        })
        .method("layout", "(IIII)V", |runtime, args| {
            let edges = [int(args, 1), int(args, 2), int(args, 3), int(args, 4)];
            super::ui::place_at(runtime, this(args), edges)?;
            Ok(None)
        })
        .with(shape_methods)
        // 옛 방식의 움직임: 뷰는 그대로이고, 시작과 끝의 알림만 제때 간다.
        .method(
            "startAnimation",
            "(Landroid/view/animation/Animation;)V",
            |runtime, args| {
                let target = this(args);
                stop_animation(runtime, target)?;
                if let Some(animation) = reference(args, 1) {
                    view_mut(runtime, target)?.animation = Some(animation);
                    let key = "begin(Landroid/view/View;)V";
                    runtime.call_virtual(animation, key, &[target.into()])?;
                }
                Ok(None)
            },
        )
        // 폰에서는 다음에 그릴 때 시작한다. 메아리는 맡기는 그 자리에서 시작한다.
        .method(
            "setAnimation",
            "(Landroid/view/animation/Animation;)V",
            |runtime, args| {
                let target = this(args);
                stop_animation(runtime, target)?;
                if let Some(animation) = reference(args, 1) {
                    view_mut(runtime, target)?.animation = Some(animation);
                    let key = "begin(Landroid/view/View;)V";
                    runtime.call_virtual(animation, key, &[target.into()])?;
                }
                Ok(None)
            },
        )
        .method(
            "getAnimation",
            "()Landroid/view/animation/Animation;",
            |runtime, args| {
                let animation = view(runtime, this(args))?.animation;
                Ok(Some(Value::Ref(animation)))
            },
        )
        // 창 가장자리 셈: 메아리의 창에는 가장자리가 없어 받은 것을 그대로 돌려주고 네모는 비운다.
        .method(
            "computeSystemWindowInsets",
            "(Landroid/view/WindowInsets;Landroid/graphics/Rect;)Landroid/view/WindowInsets;",
            |runtime, args| {
                if let Some(rect) = reference(args, 2) {
                    runtime.call_virtual(rect, "setEmpty()V", &[])?;
                }
                Ok(Some(args[1]))
            },
        )
        .method("focusSearch", "(I)Landroid/view/View;", |_, _| {
            Ok(Some(Value::NULL))
        })
        // 메아리는 그릴 때마다 전부 다시 재므로, 다시 재 달라는 말은 언제나 걸려 있는 셈이다.
        .method("isLayoutRequested", "()Z", |_, _| Ok(Some(Value::Int(1))))
        .method("isInLayout", "()Z", |_, _| Ok(Some(Value::Int(0))))
        // 내용 밀기: 앱이 직접 놓는 묶음(쪽 넘기는 부품 등)이 자식들을 이만큼 옮겨 보인다.
        // 밀어 볼 수 있는 뷰(ScrollView 등)는 자기 것을 따로 갖는다.
        .method("getScrollX", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.pan.0)))
        })
        .method("getScrollY", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.pan.1)))
        })
        .method("scrollTo", "(II)V", |runtime, args| {
            pan_to(runtime, this(args), (int(args, 1), int(args, 2)))
        })
        .method("scrollBy", "(II)V", |runtime, args| {
            let pan = view(runtime, this(args))?.pan;
            let to = (
                pan.0.saturating_add(int(args, 1)),
                pan.1.saturating_add(int(args, 2)),
            );
            pan_to(runtime, this(args), to)
        })
        .method("setScrollX", "(I)V", |runtime, args| {
            let pan = view(runtime, this(args))?.pan;
            pan_to(runtime, this(args), (int(args, 1), pan.1))
        })
        .method("setScrollY", "(I)V", |runtime, args| {
            let pan = view(runtime, this(args))?.pan;
            pan_to(runtime, this(args), (pan.0, int(args, 1)))
        })
        // 이 뷰가 놓인 화면: 메아리에는 앱 창 하나뿐이다.
        .method("getDisplay", "()Landroid/view/Display;", |runtime, _| {
            let made = super::new_plain(runtime, "Ldev/meari/android/WindowManagerImpl;")?;
            let Some(Value::Ref(Some(manager))) = made else {
                return Ok(Some(Value::NULL));
            };
            runtime.call_virtual(manager, "getDefaultDisplay()Landroid/view/Display;", &[])
        })
        .method("onScrollChanged", "(IIII)V", |_, _| Ok(None))
        .method("computeScroll", "()V", |_, _| Ok(None))
        // 글자 밑줄의 자리: 모른다 (-1은 "없다"는 뜻이다).
        .method("getBaseline", "()I", |_, _| Ok(Some(Value::Int(-1))))
        .method("getOverScrollMode", "()I", |_, _| Ok(Some(Value::Int(2))))
        .method("getWindowVisibility", "()I", |_, _| Ok(Some(Value::Int(0))))
        .method("hasOnClickListeners", "()Z", |runtime, args| {
            let data = view(runtime, this(args))?;
            let has = data.on_click.is_some() || data.click_method.is_some();
            Ok(Some(Value::Int(has as i32)))
        })
        .method("getHandler", "()Landroid/os/Handler;", |runtime, _| {
            runtime.call(
                "Ldev/meari/android/Host;",
                "mainHandler()Landroid/os/Handler;",
                &[],
            )
        })
        .method(
            "setOnDragListener",
            "(Landroid/view/View$OnDragListener;)V",
            |runtime, _| {
                runtime.notice("View.setOnDragListener (끌어다 놓기는 없습니다)");
                Ok(None)
            },
        )
        .method(
            "setOnScrollChangeListener",
            "(Landroid/view/View$OnScrollChangeListener;)V",
            |runtime, _| {
                runtime.notice("View.setOnScrollChangeListener (부르지 않습니다)");
                Ok(None)
            },
        )
        .method("clearAnimation", "()V", |runtime, args| {
            stop_animation(runtime, this(args))?;
            Ok(None)
        })
        .method(
            "animate",
            "()Landroid/view/ViewPropertyAnimator;",
            |runtime, args| {
                if let Some(animator) = view(runtime, this(args))?.animator {
                    return Ok(Some(animator.into()));
                }
                let made = runtime.call(
                    "Landroid/view/ViewPropertyAnimator;",
                    "of(Landroid/view/View;)Landroid/view/ViewPropertyAnimator;",
                    &[args[0]],
                )?;
                if let Some(Value::Ref(animator)) = made {
                    view_mut(runtime, this(args))?.animator = animator;
                }
                Ok(made)
            },
        )
        // 뷰의 상태 묶음: 켜져 있는가만 안다 (눌림 등은 없다).
        .method("getDrawableState", "()[I", |runtime, args| {
            const STATE_ENABLED: i32 = 0x0101_009e;
            let enabled = view(runtime, this(args))?.enabled;
            let ints = runtime.find_class("[I")?;
            let array = runtime.new_array(ints, enabled as i32)?;
            if let Some(crate::ArrayData::Int(slots)) = runtime.array_mut(array) {
                slots.fill(STATE_ENABLED);
            }
            Ok(Some(array.into()))
        })
        // 자리를 잡은 적이 있는가.
        .method("isLaidOut", "()Z", |runtime, args| {
            let frame = view(runtime, this(args))?.frame;
            Ok(Some(Value::Int(
                (frame.width > 0 || frame.height > 0) as i32,
            )))
        })
        .method("getMeasuredState", "()I", |_, _| Ok(Some(Value::Int(0))))
        .method("getMeasuredWidthAndState", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.measured.width)))
        })
        .method("getMeasuredHeightAndState", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.measured.height)))
        })
        .static_method("combineMeasuredStates", "(II)I", |_, args| {
            Ok(Some(Value::Int(int(args, 0) | int(args, 1))))
        })
        // 창 가장자리: 메아리의 앱 창에는 시스템이 차지하는 자리가 없다. 알려 달라고 한 뷰에는
        // 다음 차례에 "가장자리 없음"을 알린다 (앱이 이 알림에서 여백을 정한다).
        .method(
            "setOnApplyWindowInsetsListener",
            "(Landroid/view/View$OnApplyWindowInsetsListener;)V",
            |runtime, args| {
                let this = this(args);
                view_mut(runtime, this)?.on_insets = reference(args, 1);
                send_insets(runtime, this)
            },
        )
        .method("requestApplyInsets", "()V", |runtime, args| {
            send_insets(runtime, this(args))
        })
        .method("requestFitSystemWindows", "()V", |runtime, args| {
            send_insets(runtime, this(args))
        })
        .method(
            "onApplyWindowInsets",
            "(Landroid/view/WindowInsets;)Landroid/view/WindowInsets;",
            |_, args| Ok(Some(args[1])),
        )
        .method(
            "dispatchApplyWindowInsets",
            "(Landroid/view/WindowInsets;)Landroid/view/WindowInsets;",
            |_, args| Ok(Some(args[1])),
        )
        .method(
            "getRootWindowInsets",
            "()Landroid/view/WindowInsets;",
            |runtime, _| super::new_plain(runtime, "Landroid/view/WindowInsets;"),
        )
        .method("setFitsSystemWindows", "(Z)V", |_, _| Ok(None))
        .method("getFitsSystemWindows", "()Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        // 화면이 자리를 잡았을 때·그려지기 직전에 알려 달라고 맡기는 곳. 뷰마다 하나씩 두고,
        // 화면을 그릴 때 부른다 (`ui::notify_observers`).
        .method(
            "getViewTreeObserver",
            "()Landroid/view/ViewTreeObserver;",
            |runtime, args| {
                let this = this(args);
                if let Some(observer) = view(runtime, this)?.observer {
                    return Ok(Some(observer.into()));
                }
                let made = runtime.call(
                    "Landroid/view/ViewTreeObserver;",
                    "make(Landroid/view/View;)Landroid/view/ViewTreeObserver;",
                    &[this.into()],
                )?;
                if let Some(Value::Ref(observer)) = made {
                    view_mut(runtime, this)?.observer = observer;
                }
                Ok(made)
            },
        )
        .method(
            "postOnAnimation",
            "(Ljava/lang/Runnable;)V",
            |runtime, args| {
                post_to_main(runtime, args[1], 0)?;
                Ok(None)
            },
        )
        .method(
            "postOnAnimationDelayed",
            "(Ljava/lang/Runnable;J)V",
            |runtime, args| {
                post_to_main(runtime, args[1], crate::native::long(args, 2))?;
                Ok(None)
            },
        )
        // 앱이 재정의한 onMeasure가 부르는 것들: 조건이나 크기를 적어 두면 배치가 쓴다.
        .method("onMeasure", "(II)V", |runtime, args| {
            super::ui::measure_super(runtime, this(args), int(args, 1), int(args, 2))?;
            Ok(None)
        })
        .method("setMeasuredDimension", "(II)V", |runtime, args| {
            let data = view_mut(runtime, this(args))?;
            // 앞서 `super.onMeasure`를 불렀으면 자식들은 이미 쟀다.
            let children = matches!(
                data.measure_ask,
                Some(super::MeasureAsk::Done | super::MeasureAsk::Set { children: true, .. })
            );
            data.measure_ask = Some(super::MeasureAsk::Set {
                width: int(args, 1),
                height: int(args, 2),
                children,
            });
            // 앱이 재는 때가 아닌 자리에서 불러도 크기는 바로 읽힌다.
            data.measured = crate::canvas::Size {
                width: int(args, 1).clamp(0, super::ui::UNBOUNDED),
                height: int(args, 2).clamp(0, super::ui::UNBOUNDED),
            };
            Ok(None)
        })
        // View의 static 필드들: 모양 값을 읽고 쓰는 것(ALPHA 등)과 상태 묶음들. View가 처음
        // 쓰일 때 자바 쪽에서 만들어 온다.
        .static_method("<clinit>", "()V", |runtime, _| {
            const STATICS: &str = "Ldev/meari/android/ViewStatics;";
            let view_class = runtime.find_class(VIEW)?;
            for (field, name) in VIEW_PROPERTIES {
                let name = runtime.new_string(name)?;
                let made = runtime.call(
                    STATICS,
                    "property(Ljava/lang/String;)Landroid/util/Property;",
                    &[name.into()],
                )?;
                let key = format!("{field}:Landroid/util/Property;");
                if let (Some(value), Some((owner, slot))) =
                    (made, runtime.find_static_field(view_class, &key))
                {
                    runtime.set_static_field(owner, slot, value);
                }
            }
            for field in VIEW_STATE_SETS {
                let name = runtime.new_string(field)?;
                let made = runtime.call(STATICS, "states(Ljava/lang/String;)[I", &[name.into()])?;
                if let (Some(value), Some((owner, slot))) = (
                    made,
                    runtime.find_static_field(view_class, &format!("{field}:[I")),
                ) {
                    runtime.set_static_field(owner, slot, value);
                }
            }
            Ok(None)
        }),
    )?;
    for (field, _) in VIEW_PROPERTIES {
        let key = format!("{field}:Landroid/util/Property;");
        runtime.add_static_field(view_class, &key, Value::NULL);
    }
    for field in VIEW_STATE_SETS {
        runtime.add_static_field(view_class, &format!("{field}:[I"), Value::NULL);
    }

    runtime.define_class(
        ignored(
            // `ViewGroup`을 바로 물려받은 앱의 클래스는 자식을 직접 놓는다.
            with_constructors(NativeClass::new(VIEW_GROUP, Some(VIEW)), || {
                Widget::group(GroupKind::Custom)
            })
            .implements("Landroid/view/ViewParent;")
            .implements("Landroid/view/ViewManager;"),
            "ViewGroup",
            &[
                ("setClipChildren", "(Z)V"),
                ("startViewTransition", "(Landroid/view/View;)V"),
                ("getFocusedChild", "()Landroid/view/View;"),
                ("focusableViewAvailable", "(Landroid/view/View;)V"),
                ("endViewTransition", "(Landroid/view/View;)V"),
                ("setScrollContainer", "(Z)V"),
                ("setClipToPadding", "(Z)V"),
                (
                    "setLayoutTransition",
                    "(Landroid/animation/LayoutTransition;)V",
                ),
                ("requestDisallowInterceptTouchEvent", "(Z)V"),
                ("setMotionEventSplittingEnabled", "(Z)V"),
                ("setAlwaysDrawnWithCacheEnabled", "(Z)V"),
                ("setForegroundGravity", "(I)V"),
                (
                    "setForegroundTintList",
                    "(Landroid/content/res/ColorStateList;)V",
                ),
            ],
        )
        .method(
            "getLayoutTransition",
            "()Landroid/animation/LayoutTransition;",
            |runtime, _| {
                runtime.call(
                    "Landroid/animation/LayoutTransition;",
                    "inert()Landroid/animation/LayoutTransition;",
                    &[],
                )
            },
        )
        // 자식의 자리 값(LayoutParams) 만들기. 앱의 묶음이 재정의해서 자기 것을 만든다.
        .method(
            "generateLayoutParams",
            "(Landroid/util/AttributeSet;)Landroid/view/ViewGroup$LayoutParams;",
            |runtime, args| {
                let (code, _) = params_code(runtime, this(args))?;
                let layout = match reference(args, 1) {
                    Some(attributes) => inflate::layout_from_attributes(runtime, attributes),
                    None => LayoutParams::new(Dim::Wrap, Dim::Wrap),
                };
                Ok(Some(params_object(runtime, &layout, code)?.into()))
            },
        )
        .method("generateLayoutParams", &CONVERT_PARAMS[20..], |_, args| {
            Ok(Some(Value::Ref(reference(args, 1))))
        })
        .method(
            "generateDefaultLayoutParams",
            "()Landroid/view/ViewGroup$LayoutParams;",
            |runtime, args| {
                let (code, kind) = params_code(runtime, this(args))?;
                let layout = default_layout(kind);
                Ok(Some(params_object(runtime, &layout, code)?.into()))
            },
        )
        .method(
            "checkLayoutParams",
            "(Landroid/view/ViewGroup$LayoutParams;)Z",
            |_, args| Ok(Some(Value::Int(reference(args, 1).is_some() as i32))),
        )
        // 앱의 onMeasure가 자식을 잴 때 쓰는 것들.
        .static_method("getChildMeasureSpec", "(III)I", |_, args| {
            Ok(Some(Value::Int(super::ui::child_spec(
                int(args, 0),
                int(args, 1),
                int(args, 2),
            ))))
        })
        .method(
            "measureChild",
            "(Landroid/view/View;II)V",
            |runtime, args| {
                if let Some(child) = reference(args, 1) {
                    let specs = (int(args, 2), int(args, 3));
                    super::ui::measure_child(runtime, this(args), child, specs, (0, 0), false)?;
                }
                Ok(None)
            },
        )
        .method(
            "measureChildWithMargins",
            "(Landroid/view/View;IIII)V",
            |runtime, args| {
                if let Some(child) = reference(args, 1) {
                    let specs = (int(args, 2), int(args, 4));
                    let used = (int(args, 3), int(args, 5));
                    super::ui::measure_child(runtime, this(args), child, specs, used, true)?;
                }
                Ok(None)
            },
        )
        .method("measureChildren", "(II)V", |runtime, args| {
            let specs = (int(args, 1), int(args, 2));
            for child in children_of(runtime, this(args))? {
                if view(runtime, child)?.visibility != Visibility::Gone {
                    super::ui::measure_child(runtime, this(args), child, specs, (0, 0), false)?;
                }
            }
            Ok(None)
        })
        .method("addView", "(Landroid/view/View;I)V", |runtime, args| {
            let child = child_argument(runtime, args)?;
            add_child_at(runtime, this(args), child, int(args, 2))?;
            Ok(None)
        })
        .method(
            "addView",
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            |runtime, args| {
                let child = child_argument(runtime, args)?;
                view_mut(runtime, child)?.layout_object = reference(args, 2);
                add_child(runtime, this(args), child)?;
                Ok(None)
            },
        )
        .method(
            "addView",
            "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)V",
            |runtime, args| {
                let child = child_argument(runtime, args)?;
                view_mut(runtime, child)?.layout_object = reference(args, 3);
                add_child_at(runtime, this(args), child, int(args, 2))?;
                Ok(None)
            },
        )
        .method("addView", "(Landroid/view/View;II)V", |runtime, args| {
            let child = child_argument(runtime, args)?;
            let dim = |value: i32| match value {
                -1 => Dim::Match,
                -2 => Dim::Wrap,
                size => Dim::Exact(size.max(0)),
            };
            let layout = LayoutParams::new(dim(int(args, 2)), dim(int(args, 3)));
            let data = view_mut(runtime, child)?;
            data.layout = Some(layout);
            data.layout_object = None;
            add_child(runtime, this(args), child)?;
            Ok(None)
        })
        .method("removeViewAt", "(I)V", |runtime, args| {
            let children = children_of(runtime, this(args))?;
            if let Some(&child) = usize::try_from(int(args, 1))
                .ok()
                .and_then(|index| children.get(index))
            {
                remove_child(runtime, this(args), child)?;
            }
            Ok(None)
        })
        // 자식을 잠깐 떼었다가 다시 붙이기 (목록 부품이 줄을 다시 쓸 때). 메아리에서는 빼고 넣는
        // 것과 같다.
        .method("detachViewFromParent", "(I)V", |runtime, args| {
            let children = children_of(runtime, this(args))?;
            if let Some(&child) = usize::try_from(int(args, 1))
                .ok()
                .and_then(|index| children.get(index))
            {
                remove_child_with(runtime, this(args), child, false)?;
            }
            Ok(None)
        })
        .method(
            "detachViewFromParent",
            "(Landroid/view/View;)V",
            |runtime, args| {
                if let Some(child) = reference(args, 1) {
                    remove_child_with(runtime, this(args), child, false)?;
                }
                Ok(None)
            },
        )
        .method("detachAllViewsFromParent", "()V", |runtime, args| {
            for child in children_of(runtime, this(args))? {
                remove_child_with(runtime, this(args), child, false)?;
            }
            Ok(None)
        })
        .method("detachViewsFromParent", "(II)V", |runtime, args| {
            let children = children_of(runtime, this(args))?;
            let start = usize::try_from(int(args, 1)).unwrap_or(0);
            let count = usize::try_from(int(args, 2)).unwrap_or(0);
            for &child in children.iter().skip(start).take(count) {
                remove_child_with(runtime, this(args), child, false)?;
            }
            Ok(None)
        })
        .method("removeViews", "(II)V", |runtime, args| {
            remove_range(runtime, this(args), int(args, 1), int(args, 2))
        })
        .method("removeViewsInLayout", "(II)V", |runtime, args| {
            remove_range(runtime, this(args), int(args, 1), int(args, 2))
        })
        .method(
            "attachViewToParent",
            "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)V",
            |runtime, args| {
                let child = child_argument(runtime, args)?;
                if reference(args, 3).is_some() {
                    view_mut(runtime, child)?.layout_object = reference(args, 3);
                }
                add_child_at_with(runtime, this(args), child, int(args, 2), false)?;
                Ok(None)
            },
        )
        .method("removeDetachedView", "(Landroid/view/View;Z)V", |_, _| {
            Ok(None)
        })
        .method(
            "addViewInLayout",
            "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;)Z",
            |runtime, args| {
                let child = child_argument(runtime, args)?;
                view_mut(runtime, child)?.layout_object = reference(args, 3);
                add_child_at(runtime, this(args), child, int(args, 2))?;
                Ok(Some(Value::Int(1)))
            },
        )
        .method(
            "addViewInLayout",
            "(Landroid/view/View;ILandroid/view/ViewGroup$LayoutParams;Z)Z",
            |runtime, args| {
                let child = child_argument(runtime, args)?;
                view_mut(runtime, child)?.layout_object = reference(args, 3);
                add_child_at(runtime, this(args), child, int(args, 2))?;
                Ok(Some(Value::Int(1)))
            },
        )
        .method(
            "removeViewInLayout",
            "(Landroid/view/View;)V",
            |runtime, args| {
                if let Some(child) = reference(args, 1) {
                    remove_child(runtime, this(args), child)?;
                }
                Ok(None)
            },
        )
        .method("removeAllViewsInLayout", "()V", |runtime, args| {
            for child in children_of(runtime, this(args))? {
                remove_child(runtime, this(args), child)?;
            }
            Ok(None)
        })
        // 자식을 맨 앞(맨 나중에 그려지는 자리)으로.
        .method(
            "bringChildToFront",
            "(Landroid/view/View;)V",
            |runtime, args| {
                if let (Some(child), Widget::Group { children, .. }) = (
                    reference(args, 1),
                    &mut view_mut(runtime, this(args))?.widget,
                ) {
                    if let Some(at) = children.iter().position(|other| *other == child) {
                        let moved = children.remove(at);
                        children.push(moved);
                    }
                }
                runtime.request_redraw();
                Ok(None)
            },
        )
        .method("indexOfChild", "(Landroid/view/View;)I", |runtime, args| {
            let children = children_of(runtime, this(args))?;
            let at = children
                .iter()
                .position(|child| Some(*child) == reference(args, 1));
            Ok(Some(Value::Int(at.map_or(-1, |at| at as i32))))
        })
        .method("addView", "(Landroid/view/View;)V", |runtime, args| {
            let Some(child) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "addView(null)"));
            };
            add_child(runtime, this(args), child)?;
            Ok(None)
        })
        .method("removeAllViews", "()V", |runtime, args| {
            for child in children_of(runtime, this(args))? {
                remove_child(runtime, this(args), child)?;
            }
            Ok(None)
        })
        .method("removeView", "(Landroid/view/View;)V", |runtime, args| {
            if let Some(child) = reference(args, 1) {
                remove_child(runtime, this(args), child)?;
            }
            Ok(None)
        })
        .method("getChildCount", "()I", |runtime, args| {
            let count = children_of(runtime, this(args))?.len();
            Ok(Some(Value::Int(count as i32)))
        })
        .method("getChildAt", "(I)Landroid/view/View;", |runtime, args| {
            let children = children_of(runtime, this(args))?;
            let child = usize::try_from(int(args, 1))
                .ok()
                .and_then(|index| children.get(index).copied());
            Ok(Some(Value::Ref(child)))
        }),
    )?;
    let set_group_gravity = change(|data, args| {
        if let Widget::Group { gravity, .. } = &mut data.widget {
            *gravity = int(args, 1);
        }
    });
    runtime.define_class(
        with_constructors(NativeClass::new(LINEAR_LAYOUT, Some(VIEW_GROUP)), || {
            // LinearLayout은 따로 정하지 않으면 가로 방향이다.
            Widget::group(GroupKind::Linear { vertical: false })
        })
        .method("getOrientation", "()I", |runtime, args| {
            let vertical = matches!(
                super::view(runtime, this(args))?.widget,
                Widget::Group {
                    kind: GroupKind::Linear { vertical: true },
                    ..
                }
            );
            Ok(Some(Value::Int(if vertical { VERTICAL } else { 0 })))
        })
        .method(
            "setOrientation",
            "(I)V",
            change(|data, args| {
                if let Widget::Group { kind, .. } = &mut data.widget {
                    *kind = GroupKind::Linear {
                        vertical: int(args, 1) == VERTICAL,
                    };
                }
            }),
        )
        .method("setGravity", "(I)V", set_group_gravity),
    )?;
    runtime.define_class(with_constructors(
        NativeClass::new(FRAME_LAYOUT, Some(VIEW_GROUP)),
        || Widget::group(GroupKind::Frame),
    ))?;
    runtime.define_class(with_constructors(
        NativeClass::new(RELATIVE_LAYOUT, Some(VIEW_GROUP)),
        || Widget::group(GroupKind::Relative),
    ))?;
    // 밀어 보는 뷰 둘: 세로로(ScrollView), 가로로(HorizontalScrollView). 민 만큼은 배치할
    // 때 내용의 길이에 맞춰 잘리므로, 끝까지 밀라는 말에는 아주 큰 값을 적어 둔다.
    for (name, horizontal) in [(SCROLL_VIEW, false), (HORIZONTAL_SCROLL_VIEW, true)] {
        let offset = move |runtime: &mut Runtime, args: &[Value]| {
            Ok(Some(Value::Int(view(runtime, this(args))?.scroll)))
        };
        let zero = |_: &mut Runtime, _: &[Value]| Ok(Some(Value::Int(0)));
        let pick = move |args: &[Value]| int(args, if horizontal { 1 } else { 2 });
        let to = move |data: &mut ViewData, args: &[Value]| data.scroll = pick(args).max(0);
        let by = move |data: &mut ViewData, args: &[Value]| {
            data.scroll = (data.scroll + pick(args)).max(0);
        };
        // 방향: FOCUS_UP(33)·FOCUS_LEFT(17)은 처음으로, 나머지는 끝으로.
        let full = |runtime: &mut Runtime, args: &[Value]| {
            let start = matches!(int(args, 1), 33 | 17);
            view_mut(runtime, this(args))?.scroll = if start { 0 } else { i32::MAX / 2 };
            runtime.request_redraw();
            Ok(Some(Value::Int(1)))
        };
        let widget: fn() -> Widget = match horizontal {
            true => || {
                Widget::group(GroupKind::Scroll {
                    horizontal: true,
                    fill: false,
                })
            },
            false => || {
                Widget::group(GroupKind::Scroll {
                    horizontal: false,
                    fill: false,
                })
            },
        };
        let class = with_constructors(NativeClass::new(name, Some(FRAME_LAYOUT)), widget);
        let class = match horizontal {
            true => class
                .method("getScrollX", "()I", offset)
                .method("getScrollY", "()I", zero),
            false => class
                .method("getScrollY", "()I", offset)
                .method("getScrollX", "()I", zero),
        };
        runtime.define_class(
            class
                .method("scrollTo", "(II)V", change(to))
                .method("smoothScrollTo", "(II)V", change(to))
                .method("scrollBy", "(II)V", change(by))
                .method("smoothScrollBy", "(II)V", change(by))
                .method("fullScroll", "(I)Z", full)
                .method(
                    "setFillViewport",
                    "(Z)V",
                    change(|data, args| {
                        if let Widget::Group {
                            kind: GroupKind::Scroll { fill, .. },
                            ..
                        } = &mut data.widget
                        {
                            *fill = int(args, 1) != 0;
                        }
                    }),
                ),
        )?;
    }
    // 격자: 자식들을 줄과 칸에 놓는다.
    let grid_count = |rows: bool| {
        move |runtime: &mut Runtime, args: &[Value]| {
            let count = match view(runtime, this(args))?.widget {
                Widget::Group {
                    kind:
                        GroupKind::Grid {
                            columns, rows: r, ..
                        },
                    ..
                } => {
                    if rows {
                        r
                    } else {
                        columns
                    }
                }
                _ => 0,
            };
            Ok(Some(Value::Int(count)))
        }
    };
    let set_grid = |which: u8| {
        change(move |data, args| {
            if let Widget::Group {
                kind:
                    GroupKind::Grid {
                        columns,
                        rows,
                        vertical,
                    },
                ..
            } = &mut data.widget
            {
                match which {
                    0 => *columns = int(args, 1).max(0),
                    1 => *rows = int(args, 1).max(0),
                    _ => *vertical = int(args, 1) == 1,
                }
            }
        })
    };
    runtime.define_class(ignored(
        with_constructors(NativeClass::new(GRID_LAYOUT, Some(VIEW_GROUP)), || {
            Widget::group(GroupKind::Grid {
                columns: 0,
                rows: 0,
                vertical: false,
            })
        })
        .method("getColumnCount", "()I", grid_count(false))
        .method("getRowCount", "()I", grid_count(true))
        .method("setColumnCount", "(I)V", set_grid(0))
        .method("setRowCount", "(I)V", set_grid(1))
        .method("setOrientation", "(I)V", set_grid(2)),
        "GridLayout",
        &[
            ("setUseDefaultMargins", "(Z)V"),
            ("setAlignmentMode", "(I)V"),
            ("setRowOrderPreserved", "(Z)V"),
            ("setColumnOrderPreserved", "(Z)V"),
        ],
    ))?;
    // 표는 세로로 쌓인 줄들이고, 줄은 가로로 놓인 칸들이다. 줄끼리 칸의 너비를 맞추는
    // 일은 잴 때 한다 (`ui.rs`의 `table_columns`).
    let columns = |stretch: bool, all: bool| {
        change(move |data, args| {
            if let Some(table) = &mut data.table {
                let columns = if stretch {
                    &mut table.stretch
                } else {
                    &mut table.shrink
                };
                if all {
                    columns.all = int(args, 1) != 0;
                } else if let Ok(column) = usize::try_from(int(args, 1)) {
                    columns.set(column, int(args, 2) != 0);
                }
            }
        })
    };
    runtime.define_class(with_constructors(
        NativeClass::new(TABLE_LAYOUT, Some(LINEAR_LAYOUT))
            .method("setStretchAllColumns", "(Z)V", columns(true, true))
            .method("setShrinkAllColumns", "(Z)V", columns(false, true))
            .method("setColumnStretchable", "(IZ)V", columns(true, false))
            .method("setColumnShrinkable", "(IZ)V", columns(false, false)),
        || Widget::group(GroupKind::Linear { vertical: true }),
    ))?;
    runtime.define_class(with_constructors(
        NativeClass::new(TABLE_ROW, Some(LINEAR_LAYOUT)),
        || Widget::group(GroupKind::Linear { vertical: false }),
    ))?;

    runtime.define_class(
        NativeClass::interface(edit::ON_EDITOR_ACTION_LISTENER).abstract_method(
            "onEditorAction",
            "(Landroid/widget/TextView;ILandroid/view/KeyEvent;)Z",
        ),
    )?;
    runtime.define_class(
        ignored(
            with_constructors(NativeClass::new(TEXT_VIEW, Some(VIEW)), || {
                Widget::text(false)
            }),
            "TextView",
            &[
                ("setEllipsize", "(Landroid/text/TextUtils$TruncateAt;)V"),
                ("setMaxWidth", "(I)V"),
                ("setMaxHeight", "(I)V"),
                ("setHintTextColor", "(I)V"),
                ("setAllCaps", "(Z)V"),
                ("setHorizontallyScrolling", "(Z)V"),
            ],
        )
        // 줄을 어떻게 나눴는지 담은 것. 메아리는 그릴 때에만 줄을 접으므로, 줄 바꿈 글자로만
        // 나눈 어림한 것을 준다 (자바의 Layout).
        .method("getLayout", "()Landroid/text/Layout;", |runtime, args| {
            runtime.call(
                "Landroid/text/Layout;",
                "forView(Landroid/widget/TextView;)Landroid/text/Layout;",
                &[Value::Ref(Some(this(args)))],
            )
        })
        .method(
            "setMinWidth",
            "(I)V",
            change(|data, args| data.min_size.0 = int(args, 1).max(0)),
        )
        .method(
            "setMinHeight",
            "(I)V",
            change(|data, args| data.min_size.1 = int(args, 1).max(0)),
        )
        // 글자를 그리는 Paint: 글자 크기를 담은 새 것을 준다. 앱이 이것을 고쳐도 뷰의 글자는
        // 바뀌지 않는다 (글의 너비를 재는 데 쓰는 앱을 위한 것이다).
        .method("getPaint", "()Landroid/text/TextPaint;", |runtime, args| {
            let size = match &view(runtime, this(args))?.widget {
                Widget::Text { size, .. } => size.unwrap_or(super::ui::FONT_PX),
                _ => super::ui::FONT_PX,
            };
            let class = runtime.find_class("Landroid/text/TextPaint;")?;
            let paint = runtime.new_object(class)?;
            runtime.call("Landroid/text/TextPaint;", "<init>()V", &[paint.into()])?;
            runtime.call_virtual(paint, "setTextSize(F)V", &[Value::Float(size as f32)])?;
            Ok(Some(paint.into()))
        })
        .method("setText", "(Ljava/lang/CharSequence;)V", set_styled_text)
        .method(
            "setText",
            "(Ljava/lang/CharSequence;Landroid/widget/TextView$BufferType;)V",
            set_styled_text,
        )
        .method(
            "setFilters",
            "([Landroid/text/InputFilter;)V",
            |runtime, args| {
                // 글자 수 한도만 입력창의 한도로 옮긴다. 다른 거르개는 부르지 않는다.
                let filters: Vec<ObjRef> = match reference(args, 1).and_then(|a| runtime.array(a)) {
                    Some(crate::ArrayData::Ref(slots)) => slots.iter().flatten().copied().collect(),
                    _ => Vec::new(),
                };
                let length_filter =
                    runtime.find_class("Landroid/text/InputFilter$LengthFilter;")?;
                let mut max = None;
                for filter in filters {
                    if runtime.is_subclass(runtime.class_of(filter), length_filter) {
                        if let Some(Value::Int(limit)) =
                            runtime.call_virtual(filter, "getMax()I", &[])?
                        {
                            max = Some(limit.max(0) as usize);
                        }
                    } else {
                        runtime.notice("TextView.setFilters (글자 수 한도가 아닌 거르개)");
                    }
                }
                if let Widget::Text {
                    edit: Some(edit), ..
                } = &mut view_mut(runtime, this(args))?.widget
                {
                    edit.max_length = max;
                }
                Ok(None)
            },
        )
        .method("setText", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let new_text = match super::resource(runtime, id)? {
                meari_apk::ResValue::String(text) => text,
                _ => return Err(super::wrong_resource(runtime, id, "글자")),
            };
            set_text(runtime, this(args), new_text)?;
            Ok(None)
        })
        .method("append", "(Ljava/lang/CharSequence;)V", |runtime, args| {
            let added = char_sequence(runtime, args, 1)?;
            let object = this(args);
            if edit::is_edit(runtime, object) {
                let end = edit::length(runtime, object)?;
                edit::replace(runtime, object, end, end, &added, false)?;
            } else {
                let sequence = reference(args, 1);
                let before = match &view(runtime, object)?.widget {
                    Widget::Text { text, .. } => text.chars().count(),
                    _ => 0,
                };
                // 덧붙인 글의 꾸밈은 덧붙인 자리만큼 밀어서 더한다.
                let mut added_spans = text_spans(runtime, sequence, &added)?;
                for span in &mut added_spans {
                    span.start += before;
                    span.end += before;
                }
                if let Widget::Text {
                    text,
                    spans,
                    source,
                    ..
                } = &mut view_mut(runtime, object)?.widget
                {
                    text.push_str(&added);
                    spans.extend(added_spans);
                    *source = None;
                }
                runtime.request_redraw();
            }
            Ok(None)
        })
        .method("length", "()I", |runtime, args| {
            let text = match &view(runtime, this(args))?.widget {
                Widget::Text { text, .. } => text.encode_utf16().count(),
                _ => 0,
            };
            Ok(Some(Value::Int(text as i32)))
        })
        .method(
            "setLines",
            "(I)V",
            change(|data, args| {
                if let Widget::Text { lines, .. } = &mut data.widget {
                    *lines = Some(int(args, 1).max(1));
                }
            }),
        )
        // 아래는 입력창(EditText)의 것이다. 폰에서도 TextView에 있어서 여기에 둔다.
        // 입력창이 아닌 뷰에서는 하는 일이 없다.
        .method("setHint", "(Ljava/lang/CharSequence;)V", |runtime, args| {
            let hint = char_sequence(runtime, args, 1)?;
            with_edit(runtime, this(args), "setHint", |edit| edit.hint = hint)
        })
        .method("setHint", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let hint = match super::resource(runtime, id)? {
                meari_apk::ResValue::String(text) => text,
                _ => return Err(super::wrong_resource(runtime, id, "글자")),
            };
            with_edit(runtime, this(args), "setHint", |edit| edit.hint = hint)
        })
        .method("getHint", "()Ljava/lang/CharSequence;", |runtime, args| {
            let hint = match &view(runtime, this(args))?.widget {
                Widget::Text {
                    edit: Some(edit), ..
                } => edit.hint.clone(),
                _ => return Ok(Some(Value::NULL)),
            };
            Ok(Some(runtime.new_string(&hint)?.into()))
        })
        .method("setTextIsSelectable", "(Z)V", |_, _| Ok(None))
        .method("setRawInputType", "(I)V", |runtime, args| {
            let kind = int(args, 1);
            with_edit(runtime, this(args), "setRawInputType", |edit| {
                edit.input_type = kind;
            })
        })
        .method("setInputType", "(I)V", |runtime, args| {
            let kind = int(args, 1);
            with_edit(runtime, this(args), "setInputType", |edit| {
                edit.input_type = kind;
                // 글자 입력창은 "여러 줄"이라고 하지 않으면 한 줄이다 (폰과 같다).
                edit.single_line = kind & 0x0f != 1 || kind & edit::TYPE_TEXT_FLAG_MULTI_LINE == 0;
            })
        })
        .method("getInputType", "()I", |runtime, args| {
            let kind = match &view(runtime, this(args))?.widget {
                Widget::Text {
                    edit: Some(edit), ..
                } => edit.input_type,
                _ => 0,
            };
            Ok(Some(Value::Int(kind)))
        })
        // 글을 보일 때 바꿔 보이는 것 (비밀번호 가리기 등). 기억만 한다: 가리는 일은 입력 종류가 한다.
        .method(
            "setTransformationMethod",
            "(Landroid/text/method/TransformationMethod;)V",
            |runtime, args| {
                let key = super::TAG_TRANSFORMATION;
                super::set_extra(runtime, this(args), key, reference(args, 1))?;
                Ok(None)
            },
        )
        .method(
            "getTransformationMethod",
            "()Landroid/text/method/TransformationMethod;",
            |runtime, args| {
                let found = super::extra(runtime, this(args), super::TAG_TRANSFORMATION)?;
                Ok(Some(Value::Ref(found)))
            },
        )
        .method("setSingleLine", "()V", |runtime, args| {
            with_edit(runtime, this(args), "setSingleLine", |edit| {
                edit.single_line = true
            })
        })
        .method("setSingleLine", "(Z)V", |runtime, args| {
            let single = int(args, 1) != 0;
            with_edit(runtime, this(args), "setSingleLine", |edit| {
                edit.single_line = single
            })
        })
        .method("setImeOptions", "(I)V", |runtime, args| {
            // 아래 8비트가 Enter를 눌렀을 때의 동작(검색, 보내기 등)이다.
            let action = int(args, 1) & 0xff;
            with_edit(runtime, this(args), "setImeOptions", |edit| {
                edit.ime_action = action
            })
        })
        .method(
            "setOnEditorActionListener",
            "(Landroid/widget/TextView$OnEditorActionListener;)V",
            |runtime, args| {
                let listener = reference(args, 1);
                with_edit(runtime, this(args), "setOnEditorActionListener", |edit| {
                    edit.on_action = listener
                })
            },
        )
        .method(
            "addTextChangedListener",
            "(Landroid/text/TextWatcher;)V",
            |runtime, args| {
                let Some(watcher) = reference(args, 1) else {
                    return Ok(None);
                };
                with_edit(runtime, this(args), "addTextChangedListener", |edit| {
                    edit.watchers.push(watcher)
                })
            },
        )
        .method(
            "removeTextChangedListener",
            "(Landroid/text/TextWatcher;)V",
            |runtime, args| {
                let watcher = reference(args, 1);
                with_edit(runtime, this(args), "removeTextChangedListener", |edit| {
                    edit.watchers.retain(|&kept| Some(kept) != watcher)
                })
            },
        )
        .method(
            "getEditableText",
            "()Landroid/text/Editable;",
            |runtime, args| {
                if !edit::is_edit(runtime, this(args)) {
                    return Ok(Some(Value::NULL));
                }
                Ok(Some(edit::editable(runtime, this(args))?.into()))
            },
        )
        .method("getSelectionStart", "()I", selection)
        .method("getSelectionEnd", "()I", selection)
        .method("getText", "()Ljava/lang/CharSequence;", |runtime, args| {
            let text = match &view(runtime, this(args))?.widget {
                // 앱이 꾸밈 붙은 글을 주었으면 그 글을 그대로 돌려준다.
                Widget::Text {
                    source: Some(source),
                    ..
                } => return Ok(Some((*source).into())),
                Widget::Text { text, .. } => text.clone(),
                _ => String::new(),
            };
            Ok(Some(runtime.new_string(&text)?.into()))
        })
        // 단위 없이 주는 글자 크기는 sp이고, 지금은 1sp를 1픽셀로 본다.
        .method(
            "setTextSize",
            "(F)V",
            change(|data, args| {
                if let Widget::Text { size, .. } = &mut data.widget {
                    *size = Some(float(args, 1).round().max(1.0) as i32);
                }
            }),
        )
        // 단위를 함께 주는 꼴: 어느 단위든 1픽셀로 본다.
        .method(
            "setTextSize",
            "(IF)V",
            change(|data, args| {
                if let Widget::Text { size, .. } = &mut data.widget {
                    *size = Some(float(args, 2).round().max(1.0) as i32);
                }
            }),
        )
        // 글 안의 링크 누르기·글 밀기: 글자 뷰에 그런 것이 없어 받아만 둔다.
        .method(
            "setMovementMethod",
            "(Landroid/text/method/MovementMethod;)V",
            |runtime, _| {
                runtime.notice("TextView.setMovementMethod");
                Ok(None)
            },
        )
        // 글을 바꿔 보여 주는 것(비밀번호 가리기 등)은 입력창이 스스로 한다: 없다고 답한다.
        .method(
            "getTransformationMethod",
            "()Landroid/text/method/TransformationMethod;",
            |_, _| Ok(Some(Value::NULL)),
        )
        // 줄 수: 글이 접힌 줄은 그릴 때만 알 수 있어, 적힌 줄 바꿈만 센다.
        .method("getLineCount", "()I", |runtime, args| {
            let lines = match &view(runtime, this(args))?.widget {
                Widget::Text { text, .. } => text.matches('\n').count() as i32 + 1,
                _ => 0,
            };
            Ok(Some(Value::Int(lines)))
        })
        // 글꼴은 창이 정한 하나뿐이라 바꾸지 못한다. 물으면 기본 글꼴이라고 답한다.
        .method(
            "getTypeface",
            "()Landroid/graphics/Typeface;",
            |runtime, _| {
                let class = runtime.find_class("Landroid/graphics/Typeface;")?;
                runtime.ensure_initialized(class)?;
                let found = runtime.find_static_field(class, "DEFAULT:Landroid/graphics/Typeface;");
                Ok(Some(match found {
                    Some((owner, slot)) => runtime.static_field(owner, slot),
                    None => Value::NULL,
                }))
            },
        )
        .method(
            "setTypeface",
            "(Landroid/graphics/Typeface;)V",
            |runtime, _| {
                runtime.notice("TextView.setTypeface");
                Ok(None)
            },
        )
        .method(
            "setTypeface",
            "(Landroid/graphics/Typeface;I)V",
            |runtime, _| {
                runtime.notice("TextView.setTypeface");
                Ok(None)
            },
        )
        // 지금의 글자색: 앱이 정한 색, 없으면 테마의 글자색.
        .method("getCurrentTextColor", "()I", |runtime, args| {
            let color = current_text_color(runtime, this(args))?;
            Ok(Some(Value::Int(color as i32)))
        })
        .method("getCurrentHintTextColor", "()I", |runtime, _| {
            let dark = runtime.dark_theme();
            Ok(Some(Value::Int(if dark {
                0xFF8A_8A8Au32 as i32
            } else {
                0xFF9E_9E9Eu32 as i32
            })))
        })
        .method(
            "getTextColors",
            "()Landroid/content/res/ColorStateList;",
            |runtime, args| {
                let color = current_text_color(runtime, this(args))?;
                runtime.call(
                    "Landroid/content/res/ColorStateList;",
                    "valueOf(I)Landroid/content/res/ColorStateList;",
                    &[Value::Int(color as i32)],
                )
            },
        )
        .method("getTextSize", "()F", |runtime, args| {
            let size = match view(runtime, this(args))?.widget {
                Widget::Text { size, .. } => size.unwrap_or(super::ui::FONT_PX),
                _ => super::ui::FONT_PX,
            };
            Ok(Some(Value::Float(size as f32)))
        })
        // 줄 높이는 글꼴을 아는 창만 정확히 안다. 여기서는 글자 크기의 1.2배쯤으로 어림한다.
        .method("getLineHeight", "()I", |runtime, args| {
            let size = match view(runtime, this(args))?.widget {
                Widget::Text { size, .. } => size.unwrap_or(super::ui::FONT_PX),
                _ => super::ui::FONT_PX,
            };
            Ok(Some(Value::Int(size + size / 5 + 1)))
        })
        .method(
            "setWidth",
            "(I)V",
            change(|data, args| {
                if let Widget::Text { fixed, .. } = &mut data.widget {
                    fixed.0 = Some(int(args, 1).max(0));
                }
            }),
        )
        .method(
            "setHeight",
            "(I)V",
            change(|data, args| {
                if let Widget::Text { fixed, .. } = &mut data.widget {
                    fixed.1 = Some(int(args, 1).max(0));
                }
            }),
        )
        // 글자 모양 묶음(스타일)을 입힌다: 그 가운데 글자색과 크기를 따른다.
        .method(
            "setTextAppearance",
            "(Landroid/content/Context;I)V",
            |runtime, args| {
                let context = reference(args, 1).or(view(runtime, this(args))?.context);
                set_text_appearance(runtime, this(args), context, int(args, 2))
            },
        )
        .method("setTextAppearance", "(I)V", |runtime, args| {
            let context = view(runtime, this(args))?.context;
            set_text_appearance(runtime, this(args), context, int(args, 1))
        })
        // 상태별 색으로 준 글자색: 평소의 색을 쓴다.
        .method(
            "setTextColor",
            "(Landroid/content/res/ColorStateList;)V",
            |runtime, args| {
                let Some(list) = reference(args, 1) else {
                    return Err(runtime.throw(NULL_POINTER_EXCEPTION, "colors"));
                };
                let found = runtime.call_virtual(list, "getDefaultColor()I", &[])?;
                if let (Some(Value::Int(found)), Widget::Text { color, .. }) =
                    (found, &mut view_mut(runtime, this(args))?.widget)
                {
                    *color = Some(found as u32);
                }
                runtime.request_redraw();
                Ok(None)
            },
        )
        .method(
            "setTextColor",
            "(I)V",
            change(|data, args| {
                if let Widget::Text { color, .. } = &mut data.widget {
                    *color = Some(int(args, 1) as u32);
                }
            }),
        )
        .method(
            "setGravity",
            "(I)V",
            change(|data, args| {
                if let Widget::Text { gravity, .. } = &mut data.widget {
                    *gravity = int(args, 1);
                }
            }),
        )
        // 정하지 않았으면 폰의 기본값(위, 시작 쪽)이다.
        .method("getGravity", "()I", |runtime, args| {
            let gravity = match &view(runtime, this(args))?.widget {
                Widget::Text { gravity, .. } if *gravity != 0 => *gravity,
                _ => 0x0080_0033,
            };
            Ok(Some(Value::Int(gravity)))
        }),
    )?;
    runtime.define_class(with_constructors(
        NativeClass::new(BUTTON, Some(TEXT_VIEW)),
        || Widget::text(true),
    ))?;
    // 입력창. 글자는 `Editable`로 내준다 (`getText().toString()`으로 읽고, 고칠 수도 있다).
    let get_editable = |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
        Ok(Some(edit::editable(runtime, this(args))?.into()))
    };
    runtime.define_class(
        with_constructors(
            NativeClass::new(EDIT_TEXT, Some(TEXT_VIEW)).method(
                "setCursorVisible",
                "(Z)V",
                |runtime, _| {
                    runtime.notice("EditText.setCursorVisible");
                    Ok(None)
                },
            ),
            Widget::edit_text,
        )
        .method("getText", "()Landroid/text/Editable;", get_editable)
        .method("getText", "()Ljava/lang/CharSequence;", get_editable)
        // 골라 둔 범위는 없고 커서 하나만 있다: 범위를 주면 그 끝에 커서를 둔다.
        .method("setSelection", "(I)V", |runtime, args| {
            let at = java_index(runtime, this(args), int(args, 1))?;
            edit::set_cursor(runtime, this(args), at)?;
            Ok(None)
        })
        .method("setSelection", "(II)V", |runtime, args| {
            let at = java_index(runtime, this(args), int(args, 2))?;
            edit::set_cursor(runtime, this(args), at)?;
            Ok(None)
        })
        .method("selectAll", "()V", |runtime, args| {
            edit::set_cursor(runtime, this(args), usize::MAX)?;
            Ok(None)
        }),
    )?;
    Ok(())
}

/// 뷰의 글자를 통째로 바꾼다. 입력창이면 지켜보는 쪽에 알리고 커서를 맨 앞에 둔다.
fn set_text(runtime: &mut Runtime, object: ObjRef, new_text: String) -> Result<()> {
    if edit::is_edit(runtime, object) {
        let end = edit::length(runtime, object)?;
        return edit::replace(runtime, object, 0, end, &new_text, true);
    }
    if let Widget::Text {
        text,
        spans,
        source,
        ..
    } = &mut view_mut(runtime, object)?.widget
    {
        *text = new_text;
        spans.clear();
        *source = None;
    }
    runtime.request_redraw();
    Ok(())
}

/// `setText(CharSequence)`: 글자를 바꾸고, 꾸밈 붙은 글이면 꾸밈도 옮겨 둔다.
fn set_styled_text(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let (object, sequence) = (this(args), reference(args, 1));
    let new_text = char_sequence(runtime, args, 1)?;
    let new_spans = text_spans(runtime, sequence, &new_text)?;
    set_text(runtime, object, new_text)?;
    if edit::is_edit(runtime, object) {
        return Ok(None);
    }
    let styled = runtime.find_class("Landroid/text/Spanned;")?;
    let keep = sequence.filter(|&s| runtime.is_subclass(runtime.class_of(s), styled));
    if let Widget::Text { spans, source, .. } = &mut view_mut(runtime, object)?.widget {
        *spans = new_spans;
        *source = keep;
    }
    Ok(None)
}

/// 글 객체에 붙은 꾸밈 가운데 그릴 줄 아는 것들. 꾸밈 붙은 글이 아니면 비어 있다.
/// 자바가 세는 자리(UTF-16 단위)를 글자 수로 바꾼다.
fn text_spans(
    runtime: &mut Runtime,
    sequence: Option<ObjRef>,
    text: &str,
) -> Result<Vec<super::TextSpan>> {
    use super::SpanStyle;
    let Some(sequence) = sequence else {
        return Ok(Vec::new());
    };
    // 보통의 글(String)이 대부분이다: 자바까지 가지 않는다.
    if runtime.string_value(sequence).is_some() {
        return Ok(Vec::new());
    }
    let described = runtime.call(
        "Ldev/meari/android/Spans;",
        "describe(Ljava/lang/CharSequence;)[I",
        &[sequence.into()],
    )?;
    let numbers: Vec<i32> = match described {
        Some(Value::Ref(Some(array))) => match runtime.array(array) {
            Some(crate::ArrayData::Int(numbers)) => numbers.clone(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let mut spans = Vec::new();
    for quad in numbers.as_chunks::<4>().0 {
        let (Some(start), Some(end)) = (
            edit::char_index(text, quad[0]),
            edit::char_index(text, quad[1]),
        ) else {
            continue;
        };
        let style = match quad[2] {
            1 => SpanStyle::Color(quad[3] as u32),
            2 => SpanStyle::Background(quad[3] as u32),
            3 => SpanStyle::RelativeSize(quad[3] as f32 / 1000.0),
            4 => SpanStyle::AbsoluteSize(quad[3]),
            5 => SpanStyle::Underline,
            6 => SpanStyle::Strike,
            _ => continue,
        };
        if start < end {
            spans.push(super::TextSpan { start, end, style });
        }
    }
    Ok(spans)
}

/// 입력창의 상태를 바꾼다. 입력창이 아닌 뷰에서는 하는 일이 없어서 이름을 적어 둔다.
fn with_edit(
    runtime: &mut Runtime,
    object: ObjRef,
    name: &str,
    change: impl FnOnce(&mut super::Edit),
) -> Result<Option<Value>> {
    match &mut view_mut(runtime, object)?.widget {
        Widget::Text {
            edit: Some(edit), ..
        } => {
            change(edit);
            runtime.request_redraw();
        }
        _ => runtime.notice(format!("TextView.{name} (입력창이 아닌 뷰)")),
    }
    Ok(None)
}

/// 커서의 자리 (자바가 세는 대로 UTF-16 단위). 입력창이 아니면 -1.
fn selection(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let at = match &view(runtime, this(args))?.widget {
        Widget::Text {
            text,
            edit: Some(edit),
            ..
        } => text
            .chars()
            .take(edit.cursor)
            .map(char::len_utf16)
            .sum::<usize>() as i32,
        _ => -1,
    };
    Ok(Some(Value::Int(at)))
}

/// 자바가 준 자리(UTF-16 단위)를 글자 수로 센 자리로. 범위 밖이면 자바 예외.
fn java_index(runtime: &mut Runtime, object: ObjRef, index: i32) -> Result<usize> {
    let text = match &view(runtime, object)?.widget {
        Widget::Text { text, .. } => text.clone(),
        _ => String::new(),
    };
    match edit::char_index(&text, index) {
        Some(at) => Ok(at),
        None => Err(runtime.throw(
            crate::java::INDEX_OUT_OF_BOUNDS_EXCEPTION,
            &format!(
                "setSelection({index}): 글자 수는 {}",
                text.encode_utf16().count()
            ),
        )),
    }
}

/// 부모의 종류에 따른 자식의 기본 크기 (안드로이드의 기본값과 같다).
pub(crate) fn default_layout(kind: GroupKind) -> LayoutParams {
    match kind {
        GroupKind::Linear { vertical: true } => LayoutParams::new(Dim::Match, Dim::Wrap),
        GroupKind::Linear { vertical: false } => LayoutParams::new(Dim::Wrap, Dim::Wrap),
        GroupKind::Frame => LayoutParams::new(Dim::Match, Dim::Match),
        GroupKind::Relative => LayoutParams::new(Dim::Wrap, Dim::Wrap),
        GroupKind::Scroll {
            horizontal: false, ..
        } => LayoutParams::new(Dim::Match, Dim::Wrap),
        GroupKind::Scroll {
            horizontal: true, ..
        } => LayoutParams::new(Dim::Wrap, Dim::Match),
        GroupKind::Grid { .. } | GroupKind::Custom => LayoutParams::new(Dim::Wrap, Dim::Wrap),
    }
}

fn post_to_main(runtime: &mut Runtime, action: Value, delay: i64) -> Result<Option<Value>> {
    runtime.call(
        "Ldev/meari/android/Host;",
        "postToMain(Ljava/lang/Runnable;J)Z",
        &[action, Value::Long(delay)],
    )
}

/// 창 가장자리를 알려 달라고 한 뷰에 알린다 (자바 쪽이 다음 차례에 알리게 맡긴다).
fn send_insets(runtime: &mut Runtime, object: ObjRef) -> Result<Option<Value>> {
    let Some(listener) = view(runtime, object)?.on_insets else {
        return Ok(None);
    };
    runtime.call(
        "Ldev/meari/android/InsetsPost;",
        "send(Landroid/view/View;Landroid/view/View$OnApplyWindowInsetsListener;)V",
        &[object.into(), listener.into()],
    )?;
    Ok(None)
}

/// `View.resolveSize`: 뷰가 바라는 크기를 부모의 조건에 맞춘다.
fn resolve_size(size: i32, spec: i32) -> i32 {
    let given = spec & 0x3FFF_FFFF;
    match spec as u32 >> 30 {
        // 꼭 이 크기.
        1 => given,
        // 이 크기까지.
        2 => size.min(given),
        _ => size,
    }
}
