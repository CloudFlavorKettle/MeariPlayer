//! 안드로이드 API의 네이티브 구현.
//!
//! 테스트 앱에 필요한 것부터 최소한으로 채운다. 여기에 없는 클래스나 메서드를
//! 앱이 쓰면 `ClassNotFound`·`MethodNotFound` 오류에 이름이 담겨 나온다.
//!
//! 뷰의 상태([`ViewData`])는 자바 객체의 네이티브 데이터에 들어 있고, 배치와
//! 그리기는 [`ui`]가 맡는다.

pub mod ui;

use crate::canvas::Rect;
use crate::java::{ILLEGAL_STATE_EXCEPTION, NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

pub const CONTEXT: &str = "Landroid/content/Context;";
pub const ACTIVITY: &str = "Landroid/app/Activity;";
pub const RESOURCES: &str = "Landroid/content/res/Resources;";
pub const RESOURCES_NOT_FOUND: &str = "Landroid/content/res/Resources$NotFoundException;";
pub const BUNDLE: &str = "Landroid/os/Bundle;";
pub const VIEW: &str = "Landroid/view/View;";
pub const ON_CLICK_LISTENER: &str = "Landroid/view/View$OnClickListener;";
pub const VIEW_GROUP: &str = "Landroid/view/ViewGroup;";
pub const LINEAR_LAYOUT: &str = "Landroid/widget/LinearLayout;";
pub const TEXT_VIEW: &str = "Landroid/widget/TextView;";
pub const BUTTON: &str = "Landroid/widget/Button;";

/// `LinearLayout.VERTICAL`.
const VERTICAL: i32 = 1;
const VIEW_INIT: &str = "(Landroid/content/Context;)V";

/// `android.app.Activity`의 상태.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActivityData {
    /// `setContentView`로 지정한 화면의 뿌리 뷰.
    pub content: Option<ObjRef>,
}

/// `android.view.View`의 상태.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewData {
    pub widget: Widget,
    /// `setOnClickListener`로 등록한 처리기.
    pub on_click: Option<ObjRef>,
    pub parent: Parent,
    /// 마지막 배치에서 정해진 창 안의 자리.
    pub frame: Rect,
}

/// 뷰의 종류와 종류별 상태.
#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    /// 아무것도 그리지 않는 기본 뷰.
    Plain,
    /// TextView. `button`이면 Button.
    Text { text: String, button: bool },
    /// 자식들을 한 줄로 늘어놓는 LinearLayout.
    Linear {
        vertical: bool,
        children: Vec<ObjRef>,
    },
}

/// 뷰가 어디에 붙어 있는가. 뷰는 한 곳에만 붙을 수 있다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Parent {
    None,
    View(ObjRef),
    /// Activity의 화면 뿌리.
    Window,
}

impl ViewData {
    fn new(widget: Widget) -> Box<ViewData> {
        Box::new(ViewData {
            widget,
            on_click: None,
            parent: Parent::None,
            frame: Rect::default(),
        })
    }
}

/// 객체의 뷰 상태. 뷰가 아니거나 생성자를 거치지 않았으면 오류.
pub fn view(runtime: &Runtime, object: ObjRef) -> Result<&ViewData> {
    match &runtime.object(object).native {
        Native::View(data) => Ok(data),
        _ => Err(not_a_view()),
    }
}

pub fn view_mut(runtime: &mut Runtime, object: ObjRef) -> Result<&mut ViewData> {
    match &mut runtime.object_mut(object).native {
        Native::View(data) => Ok(data),
        _ => Err(not_a_view()),
    }
}

fn not_a_view() -> crate::Error {
    ErrorKind::InvalidCode("뷰가 아니거나 생성자를 거치지 않은 객체를 뷰로 썼습니다".into()).into()
}

/// 객체의 Activity 상태.
pub fn activity(runtime: &Runtime, object: ObjRef) -> Result<&ActivityData> {
    match &runtime.object(object).native {
        Native::Activity(data) => Ok(data),
        _ => Err(ErrorKind::InvalidCode(
            "Activity가 아니거나 생성자를 거치지 않은 객체를 Activity로 썼습니다".into(),
        )
        .into()),
    }
}

/// 뷰 생성자를 만든다: 객체에 주어진 종류의 뷰 상태를 붙인다.
fn view_init(widget: fn() -> Widget) -> impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> {
    move |runtime, args| {
        runtime.object_mut(this(args)).native = Native::View(ViewData::new(widget()));
        Ok(None)
    }
}

/// 자식 뷰를 부모에 붙일 수 있는지 확인하고 붙었다고 표시한다.
fn attach(runtime: &mut Runtime, child: ObjRef, parent: Parent) -> Result<()> {
    if parent == Parent::View(child) {
        return Err(runtime.throw(ILLEGAL_STATE_EXCEPTION, "뷰를 자기 자신에 넣을 수 없습니다"));
    }
    if view(runtime, child)?.parent != Parent::None {
        return Err(runtime.throw(
            ILLEGAL_STATE_EXCEPTION,
            "이미 다른 곳에 붙어 있는 뷰입니다. 먼저 원래 부모에서 떼어야 합니다",
        ));
    }
    view_mut(runtime, child)?.parent = parent;
    Ok(())
}

/// `Context.MODE_APPEND`: 파일을 비우지 않고 이어 쓴다.
const MODE_APPEND: i32 = 0x8000;

/// 실행 중인 앱의 패키지 이름.
fn package(runtime: &mut Runtime) -> Result<String> {
    match runtime.package() {
        Some(package) => Ok(package.to_string()),
        None => Err(runtime.throw(
            ILLEGAL_STATE_EXCEPTION,
            "앱 없이 만든 Context에는 패키지 이름과 저장 폴더가 없습니다",
        )),
    }
}

/// 앱이 보는 자기 데이터 폴더 (`/data/data/<패키지>`).
pub fn data_dir(package: &str) -> String {
    format!("/data/data/{package}")
}

/// 앱 데이터 폴더 안의 폴더를 (없으면 만들고) `java.io.File`로 돌려준다.
fn app_dir(runtime: &mut Runtime, name: &str) -> Result<Option<Value>> {
    let path = format!("{}/{name}", data_dir(&package(runtime)?));
    // 저장 폴더가 이 컴퓨터에 이어져 있지 않으면 만들 수 없다. 그래도 경로는 돌려준다.
    if let Some(host) = runtime.host_path(&path) {
        let _ = std::fs::create_dir_all(host);
    }
    Ok(Some(crate::files::new_file(runtime, &path)?.into()))
}

/// `openFileInput` 등에 준 파일 이름. 폴더 구분자가 들어 있으면 안 된다.
fn file_name(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<String> {
    let Some(name) = reference(args, index).and_then(|name| runtime.string_value(name)) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "파일 이름이 null입니다"));
    };
    if name.contains('/') {
        let message = format!("File {name} contains a path separator");
        return Err(runtime.throw("Ljava/lang/IllegalArgumentException;", &message));
    }
    Ok(name)
}

/// 앱의 `files` 폴더 안에 있는 파일의 `java.io.File`.
fn app_file(runtime: &mut Runtime, name: &str) -> Result<Value> {
    app_dir(runtime, "files")?;
    let path = format!("{}/files/{name}", data_dir(&package(runtime)?));
    Ok(crate::files::new_file(runtime, &path)?.into())
}

/// 파일 스트림 객체를 만들어 생성자를 부른다.
fn stream(
    runtime: &mut Runtime,
    class: &str,
    constructor: &str,
    args: &[Value],
) -> Result<Option<Value>> {
    let id = runtime.find_class(class)?;
    let object = runtime.new_object(id)?;
    let mut all = vec![Value::from(object)];
    all.extend_from_slice(args);
    runtime.call(class, &format!("<init>{constructor}"), &all)?;
    Ok(Some(object.into()))
}

/// 리소스 번호로 값을 찾는다. 없으면 폰에서처럼 `Resources.NotFoundException`.
fn resource(runtime: &mut Runtime, id: i32) -> Result<meari_apk::ResValue> {
    let resources = runtime.resources();
    match resources.resolve(id as u32) {
        Some(value) => Ok(value.clone()),
        None => {
            let message = format!("Resource ID #0x{:x}", id as u32);
            Err(runtime.throw(RESOURCES_NOT_FOUND, &message))
        }
    }
}

/// 리소스가 기대한 종류가 아닐 때.
fn wrong_resource(runtime: &mut Runtime, id: i32, wanted: &str) -> crate::Error {
    let message = format!(
        "Resource ID #0x{:x} ({})은(는) {wanted}이(가) 아닙니다",
        id as u32,
        runtime.resources().describe(id as u32)
    );
    runtime.throw(RESOURCES_NOT_FOUND, &message)
}

/// `getString(int)`·`getText(int)`: 글자 리소스.
fn resource_string(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let id = int(args, 1);
    match resource(runtime, id)? {
        meari_apk::ResValue::String(text) => Ok(Some(runtime.new_string(&text)?.into())),
        _ => Err(wrong_resource(runtime, id, "글자")),
    }
}

/// 안드로이드 클래스들을 런타임에 등록한다.
pub fn register(runtime: &mut Runtime) -> Result<()> {
    runtime.define_class(NativeClass::new(
        RESOURCES_NOT_FOUND,
        Some(crate::java::RUNTIME_EXCEPTION),
    ))?;
    runtime.define_class(
        NativeClass::new(RESOURCES, Some(OBJECT))
            .method("getString", "(I)Ljava/lang/String;", resource_string)
            .method("getText", "(I)Ljava/lang/CharSequence;", resource_string)
            .method("getColor", "(I)I", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Color(color) => Ok(Some(Value::Int(color as i32))),
                    _ => Err(wrong_resource(runtime, id, "색")),
                }
            })
            .method("getInteger", "(I)I", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Int(number) => Ok(Some(Value::Int(number))),
                    _ => Err(wrong_resource(runtime, id, "정수")),
                }
            })
            .method("getBoolean", "(I)Z", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Bool(flag) => Ok(Some(Value::Int(flag as i32))),
                    _ => Err(wrong_resource(runtime, id, "참·거짓")),
                }
            }),
    )?;
    runtime.define_class(
        NativeClass::new(CONTEXT, Some(OBJECT))
            .method("getString", "(I)Ljava/lang/String;", resource_string)
            .method("getText", "(I)Ljava/lang/CharSequence;", resource_string)
            .method(
                "getResources",
                "()Landroid/content/res/Resources;",
                |runtime, _| {
                    let class = runtime.find_class(RESOURCES)?;
                    Ok(Some(runtime.new_object(class)?.into()))
                },
            )
            .method("getPackageName", "()Ljava/lang/String;", |runtime, _| {
                let package = package(runtime)?;
                Ok(Some(runtime.new_string(&package)?.into()))
            })
            // 앱의 저장 폴더들. 폰에서처럼, 부르면 폴더가 없을 때 만들어 준다.
            .method("getFilesDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "files")
            })
            .method("getCacheDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "cache")
            })
            .method(
                "getDir",
                "(Ljava/lang/String;I)Ljava/io/File;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    app_dir(runtime, &format!("app_{name}"))
                },
            )
            .method(
                "openFileInput",
                "(Ljava/lang/String;)Ljava/io/FileInputStream;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    let file = app_file(runtime, &name)?;
                    stream(
                        runtime,
                        "Ljava/io/FileInputStream;",
                        "(Ljava/io/File;)V",
                        &[file],
                    )
                },
            )
            .method(
                "openFileOutput",
                "(Ljava/lang/String;I)Ljava/io/FileOutputStream;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    let file = app_file(runtime, &name)?;
                    let append = Value::Int((int(args, 2) & MODE_APPEND != 0) as i32);
                    stream(
                        runtime,
                        "Ljava/io/FileOutputStream;",
                        "(Ljava/io/File;Z)V",
                        &[file, append],
                    )
                },
            )
            .method("deleteFile", "(Ljava/lang/String;)Z", |runtime, args| {
                let name = file_name(runtime, args, 1)?;
                let file = app_file(runtime, &name)?;
                let Value::Ref(Some(file)) = file else {
                    return Ok(Some(Value::Int(0)));
                };
                runtime.call_virtual(file, "delete()Z", &[])
            })
            .method("fileList", "()[Ljava/lang/String;", |runtime, _| {
                let Some(Value::Ref(Some(dir))) = app_dir(runtime, "files")? else {
                    return Ok(Some(Value::NULL));
                };
                runtime.call_virtual(dir, "list()[Ljava/lang/String;", &[])
            }),
    )?;
    runtime.define_class(NativeClass::new(BUNDLE, Some(OBJECT)))?;

    runtime.define_class(
        NativeClass::new(ACTIVITY, Some(CONTEXT))
            .method("<init>", "()V", |runtime, args| {
                runtime.object_mut(this(args)).native = Native::Activity(ActivityData::default());
                Ok(None)
            })
            .method("onCreate", "(Landroid/os/Bundle;)V", |_, _| Ok(None))
            .method(
                "setContentView",
                "(Landroid/view/View;)V",
                |runtime, args| {
                    let Some(content) = reference(args, 1) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "setContentView(null)"));
                    };
                    activity(runtime, this(args))?;
                    attach(runtime, content, Parent::Window)?;
                    if let Native::Activity(data) = &mut runtime.object_mut(this(args)).native {
                        // 전에 있던 화면은 떼어 낸다.
                        if let Some(old) = data.content.replace(content) {
                            view_mut(runtime, old)?.parent = Parent::None;
                        }
                    }
                    runtime.request_redraw();
                    Ok(None)
                },
            ),
    )?;

    runtime.define_class(
        NativeClass::interface(ON_CLICK_LISTENER)
            .abstract_method("onClick", "(Landroid/view/View;)V"),
    )?;
    runtime.define_class(
        NativeClass::new(VIEW, Some(OBJECT))
            .method("<init>", VIEW_INIT, view_init(|| Widget::Plain))
            .method(
                "setOnClickListener",
                "(Landroid/view/View$OnClickListener;)V",
                |runtime, args| {
                    view_mut(runtime, this(args))?.on_click = reference(args, 1);
                    Ok(None)
                },
            ),
    )?;

    runtime.define_class(NativeClass::new(VIEW_GROUP, Some(VIEW)).method(
        "addView",
        "(Landroid/view/View;)V",
        |runtime, args| {
            let parent = this(args);
            let Some(child) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "addView(null)"));
            };
            if !matches!(view(runtime, parent)?.widget, Widget::Linear { .. }) {
                return Err(ErrorKind::Unsupported(
                    "LinearLayout이 아닌 ViewGroup의 addView".into(),
                )
                .into());
            }
            attach(runtime, child, Parent::View(parent))?;
            if let Widget::Linear { children, .. } = &mut view_mut(runtime, parent)?.widget {
                children.push(child);
            }
            runtime.request_redraw();
            Ok(None)
        },
    ))?;
    runtime.define_class(
        NativeClass::new(LINEAR_LAYOUT, Some(VIEW_GROUP))
            .method(
                "<init>",
                VIEW_INIT,
                // LinearLayout은 따로 정하지 않으면 가로 방향이다.
                view_init(|| Widget::Linear {
                    vertical: false,
                    children: Vec::new(),
                }),
            )
            .method("setOrientation", "(I)V", |runtime, args| {
                if let Widget::Linear { vertical, .. } = &mut view_mut(runtime, this(args))?.widget
                {
                    *vertical = int(args, 1) == VERTICAL;
                }
                runtime.request_redraw();
                Ok(None)
            }),
    )?;

    runtime.define_class(
        NativeClass::new(TEXT_VIEW, Some(VIEW))
            .method(
                "<init>",
                VIEW_INIT,
                view_init(|| Widget::Text {
                    text: String::new(),
                    button: false,
                }),
            )
            .method("setText", "(Ljava/lang/CharSequence;)V", |runtime, args| {
                // CharSequence는 String이 아닐 수도 있으므로 toString()을 거친다.
                let new_text = match reference(args, 1) {
                    Some(sequence) => {
                        let key = "toString()Ljava/lang/String;";
                        match runtime.call_virtual(sequence, key, &[])? {
                            Some(Value::Ref(Some(string))) => {
                                runtime.string_value(string).unwrap_or_default()
                            }
                            _ => String::new(),
                        }
                    }
                    None => String::new(),
                };
                if let Widget::Text { text, .. } = &mut view_mut(runtime, this(args))?.widget {
                    *text = new_text;
                }
                runtime.request_redraw();
                Ok(None)
            }),
    )?;
    runtime.define_class(NativeClass::new(BUTTON, Some(TEXT_VIEW)).method(
        "<init>",
        VIEW_INIT,
        view_init(|| Widget::Text {
            text: String::new(),
            button: true,
        }),
    ))?;
    Ok(())
}
