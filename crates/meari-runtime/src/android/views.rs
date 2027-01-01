//! 뷰 클래스들: View, ViewGroup, LinearLayout, FrameLayout, TableLayout, TableRow,
//! TextView, Button.

use super::inflate;
use super::{
    attach, view, view_mut, Dim, GroupKind, LayoutParams, Parent, ViewData, Visibility, Widget,
    ATTRIBUTE_SET, BUTTON, FRAME_LAYOUT, LINEAR_LAYOUT, ON_CLICK_LISTENER, TABLE_LAYOUT, TABLE_ROW,
    TEXT_VIEW, VIEW, VIEW_GROUP,
};
use crate::java::{NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{float, int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const ON_DRAW: &str = "onDraw(Landroid/graphics/Canvas;)V";

/// `LinearLayout.VERTICAL`.
const VERTICAL: i32 = 1;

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
        if overridden(runtime, "onMeasure(II)V") {
            runtime.notice("View.onMeasure 재정의 (크기는 화면 XML의 값만 본다)");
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
}

/// 자식 뷰를 부모(자식을 담는 뷰)에 붙인다.
pub(crate) fn add_child(runtime: &mut Runtime, parent: ObjRef, child: ObjRef) -> Result<()> {
    if !matches!(view(runtime, parent)?.widget, Widget::Group { .. }) {
        return Err(ErrorKind::Unsupported(format!(
            "{}에 자식 뷰 넣기",
            crate::runtime::binary_name(&runtime.class(runtime.class_of(parent)).descriptor)
        ))
        .into());
    }
    attach(runtime, child, Parent::View(parent))?;
    if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
        children.push(child);
    }
    runtime.request_redraw();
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

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    runtime.define_class(NativeClass::interface(ATTRIBUTE_SET))?;
    runtime.define_class(
        NativeClass::new(inflate::ATTRIBUTES_IMPL, Some(OBJECT)).implements(ATTRIBUTE_SET),
    )?;
    runtime.define_class(
        NativeClass::interface(ON_CLICK_LISTENER)
            .abstract_method("onClick", "(Landroid/view/View;)V"),
    )?;
    runtime.define_class(
        with_constructors(NativeClass::new(VIEW, Some(OBJECT)), || Widget::Plain)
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
            .method(
                "setBackgroundColor",
                "(I)V",
                change(|data, args| data.background = Some(int(args, 1) as u32)),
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
            // 키보드로 옮겨 다니는 초점은 아직 없다. 초점을 얻지 못했다고 대답한다.
            .method("requestFocus", "()Z", |runtime, _| {
                runtime.notice("View.requestFocus (키보드 초점은 아직 없음)");
                Ok(Some(Value::Int(0)))
            })
            .method("setFocusable", "(Z)V", |runtime, _| {
                runtime.notice("View.setFocusable (키보드 초점은 아직 없음)");
                Ok(None)
            })
            // 화면 XML을 다 읽은 뒤 불린다. 앱이 재정의해서 쓴다.
            .method("onFinishInflate", "()V", |_, _| Ok(None))
            // 아래 셋도 앱이 재정의해서 쓴다. 뷰 자체는 할 일이 없다.
            .method("onDraw", "(Landroid/graphics/Canvas;)V", |_, _| Ok(None))
            .method("onSizeChanged", "(IIII)V", |_, _| Ok(None))
            .method("onMeasure", "(II)V", |_, _| Ok(None)),
    )?;

    runtime.define_class(NativeClass::new(VIEW_GROUP, Some(VIEW)).method(
        "addView",
        "(Landroid/view/View;)V",
        |runtime, args| {
            let Some(child) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "addView(null)"));
            };
            add_child(runtime, this(args), child)?;
            Ok(None)
        },
    ))?;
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
    // 표는 세로로 쌓인 줄들이고, 줄은 가로로 놓인 칸들이다. 줄끼리 칸의 너비를
    // 맞추는 일은 아직 하지 않는다.
    runtime.define_class(with_constructors(
        NativeClass::new(TABLE_LAYOUT, Some(LINEAR_LAYOUT)),
        || Widget::group(GroupKind::Linear { vertical: true }),
    ))?;
    runtime.define_class(with_constructors(
        NativeClass::new(TABLE_ROW, Some(LINEAR_LAYOUT)),
        || Widget::group(GroupKind::Linear { vertical: false }),
    ))?;

    runtime.define_class(
        with_constructors(NativeClass::new(TEXT_VIEW, Some(VIEW)), || {
            Widget::text(false)
        })
        .method("setText", "(Ljava/lang/CharSequence;)V", |runtime, args| {
            let new_text = char_sequence(runtime, args, 1)?;
            if let Widget::Text { text, .. } = &mut view_mut(runtime, this(args))?.widget {
                *text = new_text;
            }
            runtime.request_redraw();
            Ok(None)
        })
        .method("setText", "(I)V", |runtime, args| {
            let id = int(args, 1);
            let new_text = match super::resource(runtime, id)? {
                meari_apk::ResValue::String(text) => text,
                _ => return Err(super::wrong_resource(runtime, id, "글자")),
            };
            if let Widget::Text { text, .. } = &mut view_mut(runtime, this(args))?.widget {
                *text = new_text;
            }
            runtime.request_redraw();
            Ok(None)
        })
        .method("getText", "()Ljava/lang/CharSequence;", |runtime, args| {
            let text = match &view(runtime, this(args))?.widget {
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
        ),
    )?;
    runtime.define_class(with_constructors(
        NativeClass::new(BUTTON, Some(TEXT_VIEW)),
        || Widget::text(true),
    ))?;
    Ok(())
}

/// 부모의 종류에 따른 자식의 기본 크기 (안드로이드의 기본값과 같다).
pub(crate) fn default_layout(kind: GroupKind) -> LayoutParams {
    match kind {
        GroupKind::Linear { vertical: true } => LayoutParams::new(Dim::Match, Dim::Wrap),
        GroupKind::Linear { vertical: false } => LayoutParams::new(Dim::Wrap, Dim::Wrap),
        GroupKind::Frame => LayoutParams::new(Dim::Match, Dim::Match),
    }
}
