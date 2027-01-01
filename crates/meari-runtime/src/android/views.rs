//! 뷰 클래스들: View, ViewGroup, LinearLayout, FrameLayout, RelativeLayout, ScrollView,
//! TableLayout, TableRow, TextView, Button.

use super::edit;
use super::inflate;
use super::{
    attach, view, view_mut, Dim, GroupKind, LayoutParams, Parent, ViewData, Visibility, Widget,
    ATTRIBUTE_SET, BUTTON, EDIT_TEXT, FRAME_LAYOUT, LINEAR_LAYOUT, ON_CLICK_LISTENER,
    RELATIVE_LAYOUT, SCROLL_VIEW, TABLE_LAYOUT, TABLE_ROW, TEXT_VIEW, VIEW, VIEW_GROUP,
};
use crate::java::{NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{float, int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const ON_DRAW: &str = "onDraw(Landroid/graphics/Canvas;)V";

/// `LinearLayout.VERTICAL`.
const VERTICAL: i32 = 1;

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
        data.touch_hook = overridden(runtime, ON_TOUCH_EVENT);
        data.context = reference(args, 1);
        // 입력창은 따로 정하지 않아도 키 입력을 받는다.
        data.focusable = matches!(data.widget, Widget::Text { edit: Some(_), .. });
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

/// 자식을 담는 뷰의 자식들. 자식을 담지 않는 뷰면 비어 있다.
fn children_of(runtime: &Runtime, parent: ObjRef) -> Result<Vec<ObjRef>> {
    Ok(match &view(runtime, parent)?.widget {
        Widget::Group { children, .. } => children.clone(),
        _ => Vec::new(),
    })
}

/// 자식 뷰를 부모에서 뗀다. 그 부모의 자식이 아니면 아무 일도 없다.
fn remove_child(runtime: &mut Runtime, parent: ObjRef, child: ObjRef) -> Result<()> {
    let mut removed = false;
    if let Widget::Group { children, .. } = &mut view_mut(runtime, parent)?.widget {
        let before = children.len();
        children.retain(|other| *other != child);
        removed = children.len() != before;
    }
    if removed {
        view_mut(runtime, child)?.parent = Parent::None;
        runtime.request_redraw();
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
        NativeClass::interface("Landroid/view/View$OnTouchListener;").abstract_method(
            "onTouch",
            "(Landroid/view/View;Landroid/view/MotionEvent;)Z",
        ),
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
                let handler = data.on_click.is_some() || data.click_method.is_some();
                Ok(Some(Value::Int((data.clickable && handler) as i32)))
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
            .method("onSizeChanged", "(IIII)V", |_, _| Ok(None))
            .method("onMeasure", "(II)V", |_, _| Ok(None)),
    )?;

    runtime.define_class(
        NativeClass::new(VIEW_GROUP, Some(VIEW))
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
    runtime.define_class(
        with_constructors(NativeClass::new(SCROLL_VIEW, Some(FRAME_LAYOUT)), || {
            Widget::group(GroupKind::Scroll)
        })
        .method("getScrollY", "()I", |runtime, args| {
            Ok(Some(Value::Int(view(runtime, this(args))?.scroll)))
        })
        .method(
            "scrollTo",
            "(II)V",
            change(|data, args| data.scroll = int(args, 2).max(0)),
        )
        .method(
            "scrollBy",
            "(II)V",
            change(|data, args| data.scroll = (data.scroll + int(args, 2)).max(0)),
        ),
    )?;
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
        NativeClass::interface(edit::ON_EDITOR_ACTION_LISTENER).abstract_method(
            "onEditorAction",
            "(Landroid/widget/TextView;ILandroid/view/KeyEvent;)Z",
        ),
    )?;
    runtime.define_class(
        with_constructors(NativeClass::new(TEXT_VIEW, Some(VIEW)), || {
            Widget::text(false)
        })
        .method("setText", "(Ljava/lang/CharSequence;)V", |runtime, args| {
            let new_text = char_sequence(runtime, args, 1)?;
            set_text(runtime, this(args), new_text)?;
            Ok(None)
        })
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
            } else if let Widget::Text { text, .. } = &mut view_mut(runtime, object)?.widget {
                text.push_str(&added);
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
    // 입력창. 글자는 `Editable`로 내준다 (`getText().toString()`으로 읽고, 고칠 수도 있다).
    let get_editable = |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
        Ok(Some(edit::editable(runtime, this(args))?.into()))
    };
    runtime.define_class(
        with_constructors(
            NativeClass::new(EDIT_TEXT, Some(TEXT_VIEW)),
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
    if let Widget::Text { text, .. } = &mut view_mut(runtime, object)?.widget {
        *text = new_text;
    }
    runtime.request_redraw();
    Ok(())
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
        GroupKind::Scroll => LayoutParams::new(Dim::Match, Dim::Wrap),
    }
}

fn post_to_main(runtime: &mut Runtime, action: Value, delay: i64) -> Result<Option<Value>> {
    runtime.call(
        "Ldev/meari/android/Host;",
        "postToMain(Ljava/lang/Runnable;J)Z",
        &[action, Value::Long(delay)],
    )
}
