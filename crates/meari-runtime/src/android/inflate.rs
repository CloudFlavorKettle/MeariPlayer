//! XML 화면 읽기: 앱 안의 화면 파일(`res/layout/*.xml`)로 뷰들을 만든다.
//!
//! 요소 하나가 뷰 하나다. 요소 이름이 클래스 이름이고(`Button`은
//! `android.widget.Button`, 점이 든 이름은 앱의 클래스), 폰에서처럼
//! `(Context, AttributeSet)` 생성자를 불러 만든다. 속성은 뷰의 생성자 안에서
//! 적용된다([`apply_attributes`]).
//!
//! 크기 단위는 아직 화면 밀도를 보지 않는다: 1dp = 1sp = 1픽셀.

use std::rc::Rc;

use meari_apk::axml::{self, Attribute, Element, Value as XmlValue};
use meari_apk::resources::{decode_value, Unit};
use meari_apk::ResValue;

use super::views::add_child;
use super::{view, view_mut, Dim, GroupKind, LayoutParams, Visibility, Widget, VIEW};
use crate::{ErrorKind, Native, ObjRef, Result, Runtime, Value};

/// 속성 묶음을 담아 생성자에 건네는 객체의 클래스.
pub(crate) const ATTRIBUTES_IMPL: &str = "Lmeari/android/XmlAttributes;";

/// 요소가 이보다 깊게 중첩되면 오류로 멈춘다 (Rust 스택 보호).
const MAX_DEPTH: usize = 64;

// `android.R.attr`의 번호들.
const ATTR_TEXT_APPEARANCE: u32 = 0x0101_0034;
const ATTR_TEXT_SIZE: u32 = 0x0101_0095;
const ATTR_TEXT_COLOR: u32 = 0x0101_0098;
const ATTR_GRAVITY: u32 = 0x0101_00af;
const ATTR_LAYOUT_GRAVITY: u32 = 0x0101_00b3;
const ATTR_ORIENTATION: u32 = 0x0101_00c4;
const ATTR_STRETCH_COLUMNS: u32 = 0x0101_0149;
const ATTR_SHRINK_COLUMNS: u32 = 0x0101_014a;
const ATTR_ID: u32 = 0x0101_00d0;
const ATTR_BACKGROUND: u32 = 0x0101_00d4;
const ATTR_PADDING: u32 = 0x0101_00d5;
const ATTR_PADDING_LEFT: u32 = 0x0101_00d6;
const ATTR_PADDING_BOTTOM: u32 = 0x0101_00d9;
const ATTR_VISIBILITY: u32 = 0x0101_00dc;
/// 모양 값들: alpha, transformPivotX·Y, translationX·Y, scaleX·Y, rotation이 차례로 이어진다.
const ATTR_ALPHA: u32 = 0x0101_031f;
const ATTR_ROTATION: u32 = 0x0101_0326;
const ATTR_ENABLED: u32 = 0x0101_000e;
const ATTR_LAYOUT_WIDTH: u32 = 0x0101_00f4;
const ATTR_LAYOUT_HEIGHT: u32 = 0x0101_00f5;
const ATTR_LAYOUT_MARGIN: u32 = 0x0101_00f6;
const ATTR_LAYOUT_MARGIN_LEFT: u32 = 0x0101_00f7;
const ATTR_LAYOUT_MARGIN_BOTTOM: u32 = 0x0101_00fa;
const ATTR_TEXT: u32 = 0x0101_014f;
const ATTR_LINES: u32 = 0x0101_0154;
const ATTR_HINT: u32 = 0x0101_0150;
const ATTR_PASSWORD: u32 = 0x0101_015c;
const ATTR_SINGLE_LINE: u32 = 0x0101_015d;
const ATTR_MAX_LENGTH: u32 = 0x0101_0160;
const ATTR_INPUT_TYPE: u32 = 0x0101_0220;
const ATTR_IME_OPTIONS: u32 = 0x0101_0264;
const ATTR_LAYOUT_WEIGHT: u32 = 0x0101_0181;
// RelativeLayout의 규칙들: 형제를 가리키는 것(toLeftOf … alignBottom)과 부모에 맞추는 것
// (alignParentLeft … centerVertical). 번호가 규칙 번호와 같은 순서로 이어져 있다.
const ATTR_LAYOUT_TO_LEFT_OF: u32 = 0x0101_0182;
const ATTR_LAYOUT_ALIGN_BOTTOM: u32 = 0x0101_018a;
const ATTR_LAYOUT_ALIGN_PARENT_LEFT: u32 = 0x0101_018b;
const ATTR_LAYOUT_CENTER_VERTICAL: u32 = 0x0101_0191;
const ATTR_HEIGHT: u32 = 0x0101_0155;
const ATTR_WIDTH: u32 = 0x0101_0159;
const ATTR_KEEP_SCREEN_ON: u32 = 0x0101_0216;
const ATTR_ON_CLICK: u32 = 0x0101_026f;
const ATTR_FOCUSABLE: u32 = 0x0101_00da;
const ATTR_CLICKABLE: u32 = 0x0101_00e5;
const ATTR_MIN_WIDTH: u32 = 0x0101_013f;
const ATTR_MIN_HEIGHT: u32 = 0x0101_0140;
const ATTR_MAX_LINES: u32 = 0x0101_0153;
const ATTR_TAG: u32 = 0x0101_00d1;
const ATTR_FILL_VIEWPORT: u32 = 0x0101_017a;
const ATTR_ROW_COUNT: u32 = 0x0101_0375;
const ATTR_COLUMN_COUNT: u32 = 0x0101_0377;
const ATTR_LAYOUT_COLUMN: u32 = 0x0101_014c;
// 격자 안에서의 자리: 줄, 차지하는 줄 수, 차지하는 칸 수 (번호가 이어져 있다).
const ATTR_LAYOUT_ROW: u32 = 0x0101_037b;
const ATTR_LAYOUT_COLUMN_SPAN: u32 = 0x0101_037d;

/// 뷰 클래스가 스스로 읽는 속성들 (자바로 쓴 뷰가 생성자에서 읽는다). 여기서는 넘긴다.
const READ_BY_VIEWS: &[&str] = &[
    "inflatedId",
    "src",
    "checked",
    "max",
    "progress",
    "entries",
    "scaleType",
    "choiceMode",
    "prompt",
    "textOn",
    "textOff",
    "indeterminate",
    "dividerHeight",
    "numColumns",
    "columnWidth",
    "horizontalSpacing",
    "verticalSpacing",
    "stretchMode",
    "stackFromBottom",
    "transcriptMode",
    "style",
    // `<view class="…">`의 클래스 이름: 뷰를 만들 때 이미 읽었다.
    "class",
];

/// "시작·끝" 쪽을 말하는 속성(`paddingStart`, `layout_alignParentEnd` 등)을 "왼쪽·오른쪽"
/// 속성으로 바꾼다. 메아리는 글을 왼쪽에서 오른쪽으로만 놓으므로 시작이 왼쪽이다.
fn left_to_right(id: u32) -> u32 {
    match id {
        // paddingStart, paddingEnd
        0x0101_03b3 => ATTR_PADDING_LEFT,
        0x0101_03b4 => ATTR_PADDING_LEFT + 2,
        // layout_marginStart, layout_marginEnd
        0x0101_03b5 => ATTR_LAYOUT_MARGIN_LEFT,
        0x0101_03b6 => ATTR_LAYOUT_MARGIN_LEFT + 2,
        // layout_toStartOf, layout_toEndOf
        0x0101_03b7 => ATTR_LAYOUT_TO_LEFT_OF,
        0x0101_03b8 => ATTR_LAYOUT_TO_LEFT_OF + 1,
        // layout_alignStart, layout_alignEnd
        0x0101_03b9 => ATTR_LAYOUT_TO_LEFT_OF + 5,
        0x0101_03ba => ATTR_LAYOUT_TO_LEFT_OF + 7,
        // layout_alignParentStart, layout_alignParentEnd
        0x0101_03bb => ATTR_LAYOUT_ALIGN_PARENT_LEFT,
        0x0101_03bc => ATTR_LAYOUT_ALIGN_PARENT_LEFT + 2,
        other => other,
    }
}

/// 이름만 있고 번호가 없는 속성(일부 도구가 만든 파일)을 위한 이름표.
const NAMES: &[(&str, u32)] = &[
    ("textAppearance", ATTR_TEXT_APPEARANCE),
    ("textSize", ATTR_TEXT_SIZE),
    ("textColor", ATTR_TEXT_COLOR),
    ("gravity", ATTR_GRAVITY),
    ("layout_gravity", ATTR_LAYOUT_GRAVITY),
    ("orientation", ATTR_ORIENTATION),
    ("id", ATTR_ID),
    ("background", ATTR_BACKGROUND),
    ("padding", ATTR_PADDING),
    ("paddingStart", 0x0101_03b3),
    ("paddingEnd", 0x0101_03b4),
    ("layout_marginStart", 0x0101_03b5),
    ("layout_marginEnd", 0x0101_03b6),
    ("layout_toStartOf", 0x0101_03b7),
    ("layout_toEndOf", 0x0101_03b8),
    ("layout_alignStart", 0x0101_03b9),
    ("layout_alignEnd", 0x0101_03ba),
    ("layout_alignParentStart", 0x0101_03bb),
    ("layout_alignParentEnd", 0x0101_03bc),
    ("paddingLeft", ATTR_PADDING_LEFT),
    ("paddingTop", ATTR_PADDING_LEFT + 1),
    ("paddingRight", ATTR_PADDING_LEFT + 2),
    ("paddingBottom", ATTR_PADDING_BOTTOM),
    ("visibility", ATTR_VISIBILITY),
    ("alpha", ATTR_ALPHA),
    ("transformPivotX", ATTR_ALPHA + 1),
    ("transformPivotY", ATTR_ALPHA + 2),
    ("translationX", ATTR_ALPHA + 3),
    ("translationY", ATTR_ALPHA + 4),
    ("scaleX", ATTR_ALPHA + 5),
    ("scaleY", ATTR_ALPHA + 6),
    ("rotation", ATTR_ROTATION),
    ("enabled", ATTR_ENABLED),
    ("layout_width", ATTR_LAYOUT_WIDTH),
    ("layout_height", ATTR_LAYOUT_HEIGHT),
    ("layout_margin", ATTR_LAYOUT_MARGIN),
    ("layout_marginLeft", ATTR_LAYOUT_MARGIN_LEFT),
    ("layout_marginTop", ATTR_LAYOUT_MARGIN_LEFT + 1),
    ("layout_marginRight", ATTR_LAYOUT_MARGIN_LEFT + 2),
    ("layout_marginBottom", ATTR_LAYOUT_MARGIN_BOTTOM),
    ("text", ATTR_TEXT),
    ("lines", ATTR_LINES),
    ("layout_weight", ATTR_LAYOUT_WEIGHT),
    ("fillViewport", ATTR_FILL_VIEWPORT),
    ("rowCount", ATTR_ROW_COUNT),
    ("columnCount", ATTR_COLUMN_COUNT),
    ("layout_column", ATTR_LAYOUT_COLUMN),
    ("layout_row", ATTR_LAYOUT_ROW),
    ("layout_rowSpan", ATTR_LAYOUT_ROW + 1),
    ("layout_columnSpan", ATTR_LAYOUT_COLUMN_SPAN),
    ("layout_toLeftOf", ATTR_LAYOUT_TO_LEFT_OF),
    ("layout_toRightOf", ATTR_LAYOUT_TO_LEFT_OF + 1),
    ("layout_above", ATTR_LAYOUT_TO_LEFT_OF + 2),
    ("layout_below", ATTR_LAYOUT_TO_LEFT_OF + 3),
    ("layout_alignBaseline", ATTR_LAYOUT_TO_LEFT_OF + 4),
    ("layout_alignLeft", ATTR_LAYOUT_TO_LEFT_OF + 5),
    ("layout_alignTop", ATTR_LAYOUT_TO_LEFT_OF + 6),
    ("layout_alignRight", ATTR_LAYOUT_TO_LEFT_OF + 7),
    ("layout_alignBottom", ATTR_LAYOUT_ALIGN_BOTTOM),
    ("layout_alignParentLeft", ATTR_LAYOUT_ALIGN_PARENT_LEFT),
    ("layout_alignParentTop", ATTR_LAYOUT_ALIGN_PARENT_LEFT + 1),
    ("layout_alignParentRight", ATTR_LAYOUT_ALIGN_PARENT_LEFT + 2),
    (
        "layout_alignParentBottom",
        ATTR_LAYOUT_ALIGN_PARENT_LEFT + 3,
    ),
    ("layout_centerInParent", ATTR_LAYOUT_ALIGN_PARENT_LEFT + 4),
    ("layout_centerHorizontal", ATTR_LAYOUT_ALIGN_PARENT_LEFT + 5),
    ("layout_centerVertical", ATTR_LAYOUT_CENTER_VERTICAL),
    ("height", ATTR_HEIGHT),
    ("width", ATTR_WIDTH),
    ("keepScreenOn", ATTR_KEEP_SCREEN_ON),
    ("onClick", ATTR_ON_CLICK),
    ("focusable", ATTR_FOCUSABLE),
    ("clickable", ATTR_CLICKABLE),
    ("minWidth", ATTR_MIN_WIDTH),
    ("minHeight", ATTR_MIN_HEIGHT),
    ("maxLines", ATTR_MAX_LINES),
    ("tag", ATTR_TAG),
];

fn unsupported(what: String) -> crate::Error {
    ErrorKind::Unsupported(what).into()
}

/// 리소스 번호가 가리키는 XML 파일을 읽는다. `what`은 오류에 적을 파일의 종류.
pub(crate) fn read_xml(runtime: &mut Runtime, id: u32, what: &str) -> Result<axml::Document> {
    let resources = runtime.resources();
    let path = match resources.resolve(id) {
        Some(ResValue::String(path)) => path.clone(),
        Some(_) => {
            return Err(super::wrong_resource(runtime, id as i32, what));
        }
        None => {
            let message = format!("Resource ID #0x{id:x}");
            return Err(runtime.throw(super::RESOURCES_NOT_FOUND, &message));
        }
    };
    // 고칠 때 쓰는 것: 환경 변수 MEARI_TREE가 있으면 읽는 XML 파일을 표준 오류에 적는다.
    if std::env::var_os("MEARI_TREE").is_some() {
        eprintln!("[XML] {what} #0x{id:x} = {path}");
    }
    let bytes = runtime.read_app_file(&path)?;
    Ok(axml::parse(&bytes)?)
}

/// 화면 리소스(`R.layout.*`)를 읽어 뷰들을 만들고 뿌리 뷰를 돌려준다.
const LAYOUT_INFLATER: &str = "Landroid/view/LayoutInflater;";

/// 화면 XML에서 뷰를 만드는 데 필요한 것: 만들 곳(Context)과, 앱이 공장을 끼워 넣은
/// `LayoutInflater`가 있으면 그것.
#[derive(Clone, Copy)]
struct Maker {
    context: ObjRef,
    inflater: Option<ObjRef>,
}

/// 화면 파일을 읽어 뷰를 만든다. `inflater`를 주지 않으면 그 Context에 공장을 끼운
/// `LayoutInflater`가 있는지 찾아본다 (`setContentView(int)`도 폰에서처럼 공장을 거친다).
pub fn inflate(
    runtime: &mut Runtime,
    context: ObjRef,
    layout: u32,
    inflater: Option<ObjRef>,
) -> Result<ObjRef> {
    let inflater = match inflater {
        Some(inflater) => Some(inflater),
        None => match runtime.call(
            LAYOUT_INFLATER,
            "withFactory(Landroid/content/Context;)Landroid/view/LayoutInflater;",
            &[context.into()],
        )? {
            Some(Value::Ref(found)) => found,
            _ => None,
        },
    };
    let context = Maker { context, inflater };
    let document = read_xml(runtime, layout, "화면 파일")?;
    let mut views = inflate_any(runtime, context, &document.root, None, 0)?;
    if views.len() == 1 {
        return Ok(views.remove(0));
    }
    // 뿌리가 <merge>인 화면: 자식들을 담을 뷰가 따로 없으니 겹쳐 놓는 틀에 담는다.
    let class = runtime.find_class("Landroid/widget/FrameLayout;")?;
    let frame = runtime.new_object(class)?;
    runtime.call(
        "Landroid/widget/FrameLayout;",
        "<init>(Landroid/content/Context;)V",
        &[frame.into(), context.context.into()],
    )?;
    for view in views {
        add_child(runtime, frame, view)?;
    }
    Ok(frame)
}

/// `android:name` (조각의 클래스 이름).
const ATTR_NAME: u32 = 0x0101_0003;
const FRAGMENTS: &str = "Landroid/app/FragmentManagerImpl;";

/// 요소 하나를 뷰들로 만든다. 보통은 하나이고, `<merge>`와 그것을 가리키는 `<include>`는
/// 여럿일 수 있다.
fn inflate_any(
    runtime: &mut Runtime,
    context: Maker,
    element: &Element,
    parent: Option<ObjRef>,
    depth: usize,
) -> Result<Vec<ObjRef>> {
    if depth > MAX_DEPTH {
        return Err(unsupported(
            "XML 화면의 요소가 너무 깊게 중첩되어 있습니다".into(),
        ));
    }
    match element.name.as_str() {
        // 담는 뷰 없이 자식들만 내놓는다.
        "merge" => {
            let mut views = Vec::new();
            for child in &element.children {
                views.extend(inflate_any(runtime, context, child, parent, depth + 1)?);
            }
            Ok(views)
        }
        // 다른 화면 파일을 이 자리에 넣는다.
        "include" => {
            let layout = element
                .attributes
                .iter()
                .find(|attribute| attribute.name == "layout" && attribute.resource_id.is_none());
            let Some(XmlValue::Reference(layout)) = layout.map(|attribute| &attribute.value) else {
                return Err(ErrorKind::InvalidCode(
                    "XML 화면의 <include>에 layout 속성이 없습니다".into(),
                )
                .into());
            };
            let document = read_xml(runtime, *layout, "화면 파일")?;
            let views = inflate_any(runtime, context, &document.root, parent, depth + 1)?;
            // <include>에 적힌 번호와 자리 속성은 넣은 뷰(하나일 때)의 것을 덮는다.
            if let [view] = views[..] {
                apply_outer(runtime, view, element)?;
            }
            Ok(views)
        }
        // 화면 조각: 조각을 만들고, 조각이 만든 뷰를 이 자리에 넣는다.
        "fragment" => {
            // 앱이 가져온 조각 부품(AndroidX 등)은 화면(Activity)이 이 요소를 스스로 받는다.
            let attributes_class = runtime.find_class(ATTRIBUTES_IMPL)?;
            let attributes = runtime.new_object(attributes_class)?;
            runtime.object_mut(attributes).native =
                Native::Attributes(Rc::new(element.attributes.clone()));
            if let Some(view) = ask_screen(runtime, context, parent, "fragment", attributes)? {
                apply_outer(runtime, view, element)?;
                return Ok(vec![view]);
            }
            let text = |wanted: &dyn Fn(&Attribute) -> bool| {
                element
                    .attributes
                    .iter()
                    .find(|attribute| wanted(attribute))
                    .and_then(|attribute| match &attribute.value {
                        XmlValue::String(text) => Some(text.clone()),
                        _ => None,
                    })
            };
            let name = text(&|a| a.name == "class" && a.resource_id.is_none())
                .or_else(|| text(&|a| a.resource_id == Some(ATTR_NAME) || a.name == "name"));
            let Some(name) = name else {
                return Err(ErrorKind::InvalidCode(
                    "XML 화면의 <fragment>에 클래스 이름이 없습니다".into(),
                )
                .into());
            };
            let tag = text(&|a| a.resource_id == Some(ATTR_TAG) || a.name == "tag");
            let id = element
                .attributes
                .iter()
                .find(|a| a.resource_id == Some(ATTR_ID) || a.name == "id")
                .and_then(|attribute| match attribute.value {
                    XmlValue::Reference(id) => Some(id as i32),
                    _ => None,
                })
                .unwrap_or(0);
            let name = runtime.new_string(&name)?;
            let tag = match tag {
                Some(tag) => Some(runtime.new_string(&tag)?),
                None => None,
            };
            let made = runtime.call(
                FRAGMENTS,
                concat!(
                    "inflate(Landroid/content/Context;Ljava/lang/String;ILjava/lang/String;)",
                    "Landroid/view/View;"
                ),
                &[
                    context.context.into(),
                    name.into(),
                    Value::Int(id),
                    Value::Ref(tag),
                ],
            )?;
            let Some(Value::Ref(Some(view))) = made else {
                return Err(runtime.throw(
                    "Ljava/lang/IllegalStateException;",
                    "XML 화면의 <fragment>가 뷰를 만들지 않았습니다",
                ));
            };
            apply_outer(runtime, view, element)?;
            Ok(vec![view])
        }
        _ => Ok(vec![inflate_element(
            runtime, context, element, parent, depth,
        )?]),
    }
}

/// 화면(Activity)이 화면 XML의 요소를 스스로 만들겠다고 했으면(`onCreateView`를 재정의했으면)
/// 화면에 묻는다. 화면이 준 뷰, 또는 없음.
fn ask_screen(
    runtime: &mut Runtime,
    context: Maker,
    parent: Option<ObjRef>,
    tag: &str,
    attributes: ObjRef,
) -> Result<Option<ObjRef>> {
    const LONG: &str = concat!(
        "onCreateView(Landroid/view/View;Ljava/lang/String;",
        "Landroid/content/Context;Landroid/util/AttributeSet;)Landroid/view/View;"
    );
    const SHORT: &str = concat!(
        "onCreateView(Ljava/lang/String;Landroid/content/Context;",
        "Landroid/util/AttributeSet;)Landroid/view/View;"
    );
    if !matches!(runtime.object(context.context).native, Native::Activity(_)) {
        return Ok(None);
    }
    let base = runtime.find_class(super::ACTIVITY)?;
    let class = runtime.class_of(context.context);
    let overridden = [LONG, SHORT]
        .iter()
        .any(|key| runtime.find_virtual(class, key) != runtime.find_method(base, key));
    if !overridden {
        return Ok(None);
    }
    let name = runtime.new_string(tag)?;
    let answer = runtime.call_virtual(
        context.context,
        LONG,
        &[
            Value::Ref(parent),
            name.into(),
            context.context.into(),
            attributes.into(),
        ],
    )?;
    Ok(match answer {
        Some(Value::Ref(Some(view))) => Some(view),
        _ => None,
    })
}

/// `<include>`·`<fragment>` 요소에 적힌 속성(번호, 자리 등)을 그 자리에 들어온 뷰에 적용한다.
fn apply_outer(runtime: &mut Runtime, view: ObjRef, element: &Element) -> Result<()> {
    let kept: Vec<Attribute> = element
        .attributes
        .iter()
        .filter(|attribute| {
            !matches!(attribute.name.as_str(), "layout" | "class")
                && !matches!(attribute.resource_id, Some(ATTR_NAME | ATTR_TAG))
        })
        .cloned()
        .collect();
    if kept.is_empty() {
        return Ok(());
    }
    let attributes_class = runtime.find_class(ATTRIBUTES_IMPL)?;
    let attributes = runtime.new_object(attributes_class)?;
    runtime.object_mut(attributes).native = Native::Attributes(Rc::new(kept));
    apply_attributes(runtime, view, attributes)
}

const PREFERENCE: &str = "Landroid/preference/Preference;";
const ADD_PREFERENCE: &str = "addPreference(Landroid/preference/Preference;)Z";

/// 설정 화면 리소스(`R.xml.*`)를 읽어 설정 항목들을 만들고 `root`(묶음)에 넣는다.
/// 요소 하나가 항목 하나이고, 폰에서처럼 `(Context, AttributeSet)` 생성자로 만든다.
pub fn inflate_preferences(
    runtime: &mut Runtime,
    context: ObjRef,
    xml: u32,
    root: ObjRef,
) -> Result<()> {
    let document = read_xml(runtime, xml, "설정 화면 파일")?;
    // 뿌리 요소(PreferenceScreen)는 `root`가 대신한다.
    for child in &document.root.children {
        let child = inflate_preference(runtime, context, child, 1)?;
        runtime.call_virtual(root, ADD_PREFERENCE, &[child.into()])?;
    }
    Ok(())
}

fn inflate_preference(
    runtime: &mut Runtime,
    context: ObjRef,
    element: &Element,
    depth: usize,
) -> Result<ObjRef> {
    if depth > MAX_DEPTH {
        return Err(unsupported(
            "설정 화면의 요소가 너무 깊게 중첩되어 있습니다".into(),
        ));
    }
    let tag = element.name.as_str();
    let descriptor = match tag.contains('.') {
        true => format!("L{};", tag.replace('.', "/")),
        false => format!("Landroid/preference/{tag};"),
    };
    let class = runtime.find_class(&descriptor)?;
    let base = runtime.find_class(PREFERENCE)?;
    if !runtime.is_subclass(class, base) {
        return Err(ErrorKind::InvalidCode(format!(
            "설정 화면의 <{tag}>는 설정 항목 클래스가 아닙니다"
        ))
        .into());
    }
    let object = runtime.new_object(class)?;
    let attributes_class = runtime.find_class(ATTRIBUTES_IMPL)?;
    let attributes = runtime.new_object(attributes_class)?;
    runtime.object_mut(attributes).native = Native::Attributes(Rc::new(element.attributes.clone()));
    runtime.call(
        &descriptor,
        "<init>(Landroid/content/Context;Landroid/util/AttributeSet;)V",
        &[object.into(), context.into(), attributes.into()],
    )?;
    for child in &element.children {
        let child = inflate_preference(runtime, context, child, depth + 1)?;
        runtime.call_virtual(object, ADD_PREFERENCE, &[child.into()])?;
    }
    Ok(object)
}

/// 속성 묶음에서 이름이 `name`인 속성의 값. 리소스를 가리키면 따라간다.
fn attribute_value(runtime: &Runtime, attributes: ObjRef, name: &str) -> Option<ResValue> {
    let attributes = super::xml::attribute_list(runtime, attributes)?;
    let attribute = attributes.iter().find(|attribute| attribute.name == name)?;
    match &attribute.value {
        // 묶음(배열)은 따라가지 않고 그대로 꺼낸다.
        XmlValue::Reference(id) => match runtime.resources().get(*id) {
            Some(bag @ ResValue::Bag { .. }) => Some(bag.clone()),
            _ => value_of(runtime, &attribute.value),
        },
        value => value_of(runtime, value),
    }
}

/// 값을 글자로. 글자로 나타낼 수 없는 값은 `None`.
fn value_text(runtime: &Runtime, value: &ResValue) -> Option<String> {
    Some(match value {
        ResValue::String(text) => text.clone(),
        ResValue::Int(number) => number.to_string(),
        ResValue::Bool(flag) => flag.to_string(),
        ResValue::Float(number) => number.to_string(),
        // 크기는 픽셀 수로 ("4dp" → "4").
        ResValue::Dimension { .. } => pixels(value)?.to_string(),
        ResValue::Reference(id) => return value_text(runtime, runtime.resources().resolve(*id)?),
        _ => return None,
    })
}

/// `Host.attr`: 속성 하나를 글자로. 없으면 `None`.
pub(crate) fn attribute_text(runtime: &Runtime, attributes: ObjRef, name: &str) -> Option<String> {
    value_text(runtime, &attribute_value(runtime, attributes, name)?)
}

/// `Host.attrArray`: 글자 배열 리소스를 가리키는 속성의 글자들.
pub(crate) fn attribute_texts(
    runtime: &Runtime,
    attributes: ObjRef,
    name: &str,
) -> Option<Vec<String>> {
    match attribute_value(runtime, attributes, name)? {
        ResValue::Bag { items, .. } => Some(bag_texts(runtime, &items)),
        _ => None,
    }
}

/// 묶음(배열 리소스)의 값들을 글자로.
pub(crate) fn bag_texts(runtime: &Runtime, items: &[(u32, ResValue)]) -> Vec<String> {
    items
        .iter()
        .map(|(_, value)| value_text(runtime, value).unwrap_or_default())
        .collect()
}

fn inflate_element(
    runtime: &mut Runtime,
    context: Maker,
    element: &Element,
    parent: Option<ObjRef>,
    depth: usize,
) -> Result<ObjRef> {
    if depth > MAX_DEPTH {
        return Err(unsupported(
            "XML 화면의 요소가 너무 깊게 중첩되어 있습니다".into(),
        ));
    }
    // `<view class="이름">`: 클래스 이름을 속성으로 적은 꼴 (안쪽 클래스를 적을 때 쓴다).
    let tag = match element.name.as_str() {
        "view" => element
            .attributes
            .iter()
            .find(|attribute| attribute.name == "class" && attribute.namespace.is_none())
            .and_then(|attribute| match &attribute.value {
                XmlValue::String(name) => Some(name.as_str()),
                _ => None,
            })
            .ok_or_else(|| unsupported("XML 화면의 <view>에 class 속성이 없습니다".into()))?,
        name => name,
    };
    let attributes_class = runtime.find_class(ATTRIBUTES_IMPL)?;
    let attributes = runtime.new_object(attributes_class)?;
    runtime.object_mut(attributes).native = Native::Attributes(Rc::new(element.attributes.clone()));

    // 앱이 끼워 넣은 공장이 있으면 먼저 묻는다. 공장이 뷰를 주면 그것을 쓴다.
    let mut made = None;
    if let Some(inflater) = context.inflater {
        let name = runtime.new_string(tag)?;
        let answer = runtime.call_virtual(
            inflater,
            concat!(
                "viaFactory(Landroid/view/View;Ljava/lang/String;Landroid/util/AttributeSet;)",
                "Landroid/view/View;"
            ),
            &[Value::Ref(parent), name.into(), attributes.into()],
        )?;
        if let Some(Value::Ref(Some(view))) = answer {
            made = Some(view);
        }
    }
    // 그다음은 폰에서처럼 화면(Activity)에 묻는다 (화면이 스스로 만드는 요소가 있다).
    if made.is_none() {
        made = ask_screen(runtime, context, parent, tag, attributes)?;
    }
    let object = match made {
        Some(view) => view,
        None => {
            let class = find_view_class(runtime, tag)?;
            let descriptor = runtime.class(class).descriptor.clone();
            let view_class = runtime.find_class(VIEW)?;
            if !runtime.is_subclass(class, view_class) {
                return Err(ErrorKind::InvalidCode(format!(
                    "XML 화면의 <{tag}>는 뷰 클래스가 아닙니다"
                ))
                .into());
            }
            let object = runtime.new_object(class)?;
            runtime.call(
                &descriptor,
                "<init>(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                &[object.into(), context.context.into(), attributes.into()],
            )?;
            object
        }
    };

    // 앱의 묶음이 자식에게 줄 자리 값(LayoutParams)을 스스로 만들면, 그것을 쓴다.
    if let Some(parent) = parent {
        const GENERATE: &str =
            "generateLayoutParams(Landroid/util/AttributeSet;)Landroid/view/ViewGroup$LayoutParams;";
        let base = runtime.find_class(super::VIEW_GROUP)?;
        let class = runtime.class_of(parent);
        if runtime.is_subclass(class, base)
            && runtime.find_virtual(class, GENERATE) != runtime.find_method(base, GENERATE)
        {
            if let Some(Value::Ref(Some(params))) =
                runtime.call_virtual(parent, GENERATE, &[attributes.into()])?
            {
                view_mut(runtime, object)?.layout_object = Some(params);
            }
        }
    }

    for child in &element.children {
        // <requestFocus/>: 이 뷰가 키 입력을 받게 한다.
        if child.name == "requestFocus" {
            if super::view(runtime, object)?.focusable {
                runtime.set_focused_view(Some(object));
            }
            continue;
        }
        for child in inflate_any(runtime, context, child, Some(object), depth + 1)? {
            add_child(runtime, object, child)?;
        }
    }
    runtime.call_virtual(object, "onFinishInflate()V", &[])?;
    Ok(object)
}

/// 요소 이름으로 뷰 클래스를 찾는다. 점이 없으면 안드로이드의 뷰다.
pub(crate) fn find_view_class(runtime: &mut Runtime, tag: &str) -> Result<crate::ClassId> {
    if tag.contains('.') {
        return runtime.find_class(&format!("L{};", tag.replace('.', "/")));
    }
    let widget = format!("Landroid/widget/{tag};");
    match runtime.find_class(&widget) {
        Ok(class) => Ok(class),
        Err(error) if matches!(error.kind, ErrorKind::ClassNotFound(_)) => {
            // 폰에서처럼 android.view와 android.webkit(WebView)에서도 찾는다.
            for package in ["view", "webkit"] {
                if let Ok(class) = runtime.find_class(&format!("Landroid/{package}/{tag};")) {
                    return Ok(class);
                }
            }
            // 없는 뷰는 android.widget의 이름으로 알린다 (대부분 거기 있다).
            Err(error)
        }
        Err(error) => Err(error),
    }
}

/// 속성 값을 리소스 값으로 바꾼다. 리소스를 가리키면 따라간다.
pub(crate) fn value_of(runtime: &Runtime, value: &XmlValue) -> Option<ResValue> {
    match value {
        XmlValue::String(text) => Some(ResValue::String(text.clone())),
        XmlValue::Int(number) => Some(ResValue::Int(*number)),
        XmlValue::Bool(flag) => Some(ResValue::Bool(*flag)),
        XmlValue::Reference(id) => runtime.resources().resolve(*id).cloned(),
        XmlValue::Other { data_type, data } => Some(decode_value(*data_type, *data, &[])),
    }
}

/// 크기 값을 픽셀로. 지금은 화면 밀도를 보지 않아 dp와 sp가 픽셀과 같다.
fn pixels(value: &ResValue) -> Option<i32> {
    match value {
        ResValue::Dimension { value, unit } => {
            let px = match unit {
                Unit::Px | Unit::Dp | Unit::Sp => *value,
                Unit::Pt => *value * 160.0 / 72.0,
                Unit::In => *value * 160.0,
                Unit::Mm => *value * 160.0 / 25.4,
            };
            Some(px.round() as i32)
        }
        ResValue::Int(number) => Some(*number),
        _ => None,
    }
}

pub(crate) fn pixels_of(value: &ResValue) -> Option<i32> {
    pixels(value)
}

pub(crate) fn color_of(value: &ResValue) -> Option<u32> {
    color(value)
}

fn size(value: &ResValue) -> Option<Dim> {
    match value {
        // match_parent(-1, 옛 이름 fill_parent)와 wrap_content(-2)
        ResValue::Int(-1) => Some(Dim::Match),
        ResValue::Int(-2) => Some(Dim::Wrap),
        other => pixels(other).map(|px| Dim::Exact(px.max(0))),
    }
}

fn color(value: &ResValue) -> Option<u32> {
    match value {
        ResValue::Color(color) => Some(*color),
        _ => None,
    }
}

/// 뷰에 적용할 속성 하나: 화면 XML의 요소에 적힌 것이거나 스타일에서 온 것.
struct Item {
    name: String,
    /// 속성의 번호 (`android.R.attr`).
    resource_id: Option<u32>,
    /// 값이 리소스를 가리키면 그 번호.
    reference: Option<u32>,
    /// 값이 글자이면 그 글자.
    text: Option<String>,
    /// 값. 리소스를 가리키면 따라간 것.
    value: Option<ResValue>,
}

/// 스타일의 항목들을 모은다. 물려받은 스타일의 것이 먼저다 (나중 것이 덮는다).
/// 안드로이드 자체의 스타일(번호가 0x01로 시작)은 메아리에 없어서 건너뛴다.
fn style_items(runtime: &Runtime, style: u32, depth: usize, items: &mut Vec<Item>) {
    let resources = runtime.resources();
    let Some(ResValue::Bag { parent, items: own }) = resources.get(style) else {
        return;
    };
    if *parent != 0 && depth < 16 {
        style_items(runtime, *parent, depth + 1, items);
    }
    for (attribute, value) in own {
        let reference = match value {
            ResValue::Reference(id) => Some(*id),
            _ => None,
        };
        items.push(Item {
            name: String::new(),
            resource_id: Some(*attribute),
            reference,
            text: match value {
                ResValue::String(text) => Some(text.clone()),
                _ => None,
            },
            value: match reference {
                Some(id) => resources.resolve(id).cloned(),
                None => Some(value.clone()),
            },
        });
    }
}

/// 요소의 속성들을 뷰에 적용한다. 뷰의 `(Context, AttributeSet)` 생성자가 부른다.
/// 아직 뜻을 모르는 속성은 넘어가되 이름을 적어 둔다.
pub(crate) fn apply_attributes(
    runtime: &mut Runtime,
    object: ObjRef,
    attributes: ObjRef,
) -> Result<()> {
    let Some(attributes) = super::xml::attribute_list(runtime, attributes) else {
        // 앱이 직접 만든 AttributeSet에는 우리가 아는 속성이 없다.
        return Ok(());
    };
    let attributes: Rc<Vec<Attribute>> = attributes;
    let mut layout = LayoutParams::new(Dim::Wrap, Dim::Wrap);
    let mut has_layout = false;
    // 스타일에 적힌 속성이 먼저이고, 요소에 직접 적힌 속성이 그것을 덮는다.
    let mut items = Vec::new();
    let style = attributes
        .iter()
        .find(|attribute| attribute.name == "style" && attribute.namespace.is_none());
    if let Some(XmlValue::Reference(style)) = style.map(|attribute| &attribute.value) {
        style_items(runtime, *style, 0, &mut items);
    }
    for attribute in attributes.iter() {
        items.push(Item {
            name: attribute.name.clone(),
            resource_id: attribute.resource_id,
            reference: match attribute.value {
                XmlValue::Reference(id) => Some(id),
                _ => None,
            },
            text: match &attribute.value {
                XmlValue::String(text) => Some(text.clone()),
                _ => None,
            },
            value: value_of(runtime, &attribute.value),
        });
    }
    // 테마의 값으로 적힌 것(`?attr/…`)은 이 뷰의 Context의 테마에서 찾아 바꾼다.
    let is_themed = |item: &Item| matches!(item.value, Some(ResValue::Other { data_type: 2, .. }));
    let context = view(runtime, object)?.context;
    let mut theme = Vec::new();
    if items.iter().any(is_themed) {
        theme = super::parts::theme_styles(runtime, context)?;
        for item in items.iter_mut().filter(|item| is_themed(item)) {
            let Some(value) = item.value.take() else {
                continue;
            };
            let (found, reference) = super::parts::through_theme(runtime, &theme, &value);
            item.text = match &found {
                Some(ResValue::String(text)) => Some(text.clone()),
                _ => None,
            };
            item.reference = (reference != 0).then_some(reference);
            // 테마에 없는 값(안드로이드 자체의 테마가 정해 주는 것)은 그대로 두어 이름이 적히게 한다.
            item.value = found.or(Some(value));
        }
    }
    for attribute in &items {
        // 이름이 있으면 이름으로 찾는다 (번호는 이름이 없는 파일에서만 쓴다).
        let id = NAMES
            .iter()
            .find(|(name, _)| *name == attribute.name)
            .map(|(_, id)| *id)
            .or(attribute.resource_id.filter(|id| *id != 0))
            .map(left_to_right);
        // 뷰의 번호는 리소스를 가리키는 것이 아니라 번호 그 자체다.
        if id == Some(ATTR_ID) {
            if let Some(view_id) = attribute.reference {
                view_mut(runtime, object)?.id = view_id as i32;
            }
            continue;
        }
        // 형제 뷰를 가리키는 규칙의 값도 뷰의 번호다.
        if let (Some(id @ ATTR_LAYOUT_TO_LEFT_OF..=ATTR_LAYOUT_ALIGN_BOTTOM), Some(view_id)) =
            (id, attribute.reference)
        {
            layout.rules[(id - ATTR_LAYOUT_TO_LEFT_OF) as usize] = view_id as i32;
            has_layout = true;
            continue;
        }
        // 눌렸을 때 부를 메서드의 이름.
        if let (Some(ATTR_ON_CLICK), Some(name)) = (id, &attribute.text) {
            view_mut(runtime, object)?.click_method = Some(name.clone());
            continue;
        }
        // 화면이 꺼지지 않게 해 달라는 부탁: 창은 스스로 꺼지지 않는다.
        if id == Some(ATTR_KEEP_SCREEN_ON) {
            continue;
        }
        if READ_BY_VIEWS.contains(&attribute.name.as_str()) {
            continue;
        }
        // 바탕이 그림이나 XML로 된 도형이면 그릴 것을 만들어 단다.
        if let (Some(ATTR_BACKGROUND), Some(target)) = (id, attribute.reference) {
            if super::parts::resource_file(runtime, target).is_some() || target >> 24 == 0x01 {
                let context = view(runtime, object)?.context;
                let made = runtime.call(
                    "Ldev/meari/android/Host;",
                    "drawable(Landroid/content/Context;I)Landroid/graphics/drawable/Drawable;",
                    &[Value::Ref(context), Value::Int(target as i32)],
                )?;
                if let Some(Value::Ref(Some(drawable))) = made {
                    super::views::set_backdrop(runtime, object, Some(drawable))?;
                }
                continue;
            }
        }
        // 글자 모양 묶음: 그 스타일의 글자색과 크기를, 아직 정해지지 않은 것만 채운다.
        if let (Some(ATTR_TEXT_APPEARANCE), Some(style)) = (id, attribute.reference) {
            let (new_color, new_size) = super::parts::text_appearance(runtime, context, style)?;
            if let Widget::Text { size, color, .. } = &mut view_mut(runtime, object)?.widget {
                *color = color.or(new_color);
                *size = size.or(new_size);
            }
            continue;
        }
        // 상태별 색(눌렸을 때 다른 색 등)으로 적힌 글자색은 평소의 색을 쓴다.
        if let (Some(ATTR_TEXT_COLOR), Some(ResValue::String(_)), Some(target)) =
            (id, &attribute.value, attribute.reference)
        {
            let reference = ResValue::Reference(target);
            if let Some(found) = super::parts::text_color(runtime, &theme, &reference)? {
                if let Widget::Text { color, .. } = &mut view_mut(runtime, object)?.widget {
                    *color = Some(found);
                }
                continue;
            }
        }
        if let (Some(ATTR_TAG), Some(tag)) = (id, &attribute.text) {
            let tag = runtime.new_string(tag)?;
            view_mut(runtime, object)?.tag = Some(tag);
            continue;
        }
        let applied = match (id, &attribute.value) {
            (Some(id), Some(value)) => apply_layout(&mut layout, id, value)
                .inspect(|_| has_layout = true)
                .or_else(|| apply_view(view_mut(runtime, object).ok()?, id, value)),
            _ => None,
        };
        if applied.is_none() {
            let name = match attribute.name.as_str() {
                "" => format!("{:#010x}", attribute.resource_id.unwrap_or(0)),
                name => name.to_string(),
            };
            runtime.notice(format!("XML 화면의 속성 {name}"));
        }
    }
    if has_layout {
        view_mut(runtime, object)?.layout = Some(layout);
    }
    Ok(())
}

/// 속성 묶음에 적힌 자리 값(`layout_width`, 여백 등)만 읽는다. 앱이 만든 `LayoutParams`의
/// `(Context, AttributeSet)` 생성자가 쓴다.
pub(crate) fn layout_from_attributes(runtime: &Runtime, attributes: ObjRef) -> LayoutParams {
    let mut layout = LayoutParams::new(Dim::Wrap, Dim::Wrap);
    let Some(attributes) = super::xml::attribute_list(runtime, attributes) else {
        return layout;
    };
    let mut items = Vec::new();
    let style = attributes
        .iter()
        .find(|attribute| attribute.name == "style" && attribute.namespace.is_none());
    if let Some(XmlValue::Reference(style)) = style.map(|attribute| &attribute.value) {
        style_items(runtime, *style, 0, &mut items);
    }
    for attribute in attributes.iter() {
        items.push(Item {
            name: attribute.name.clone(),
            resource_id: attribute.resource_id,
            reference: None,
            text: None,
            value: value_of(runtime, &attribute.value),
        });
    }
    for item in &items {
        let id = NAMES
            .iter()
            .find(|(name, _)| *name == item.name)
            .map(|(_, id)| *id)
            .or(item.resource_id.filter(|id| *id != 0))
            .map(left_to_right);
        if let (Some(id), Some(value)) = (id, &item.value) {
            apply_layout(&mut layout, id, value);
        }
    }
    layout
}

/// `layout_` 속성. 알아들었으면 `Some`.
fn apply_layout(layout: &mut LayoutParams, id: u32, value: &ResValue) -> Option<()> {
    match id {
        ATTR_LAYOUT_WIDTH => layout.width = size(value)?,
        ATTR_LAYOUT_HEIGHT => layout.height = size(value)?,
        ATTR_LAYOUT_WEIGHT => {
            layout.weight = match value {
                ResValue::Float(weight) => *weight,
                ResValue::Int(weight) => *weight as f32,
                _ => return None,
            }
        }
        ATTR_LAYOUT_MARGIN => layout.margin = [pixels(value)?; 4],
        ATTR_LAYOUT_MARGIN_LEFT..=ATTR_LAYOUT_MARGIN_BOTTOM => {
            layout.margin[(id - ATTR_LAYOUT_MARGIN_LEFT) as usize] = pixels(value)?
        }
        ATTR_LAYOUT_GRAVITY => match value {
            ResValue::Int(gravity) => layout.gravity = *gravity,
            _ => return None,
        },
        ATTR_LAYOUT_COLUMN | ATTR_LAYOUT_ROW..=ATTR_LAYOUT_COLUMN_SPAN => {
            let ResValue::Int(number) = value else {
                return None;
            };
            match id {
                ATTR_LAYOUT_ROW => layout.cell[0] = (*number).max(0),
                ATTR_LAYOUT_COLUMN => layout.cell[1] = (*number).max(0),
                // 차지하는 줄 수, 칸 수.
                _ => layout.cell[(id - ATTR_LAYOUT_ROW + 1) as usize] = (*number).max(1),
            }
        }
        ATTR_LAYOUT_ALIGN_PARENT_LEFT..=ATTR_LAYOUT_CENTER_VERTICAL => match value {
            ResValue::Bool(on) => {
                let rule = super::RULE_PARENT_LEFT + (id - ATTR_LAYOUT_ALIGN_PARENT_LEFT) as usize;
                layout.rules[rule] = if *on { -1 } else { 0 };
            }
            _ => return None,
        },
        _ => return None,
    }
    Some(())
}

/// 뷰 자신의 속성. 알아들었으면 `Some`.
fn apply_view(data: &mut super::ViewData, id: u32, value: &ResValue) -> Option<()> {
    let int = |value: &ResValue| match value {
        ResValue::Int(number) => Some(*number),
        _ => None,
    };
    match id {
        ATTR_VISIBILITY => {
            data.visibility = match int(value)? {
                1 => Visibility::Invisible,
                2 => Visibility::Gone,
                _ => Visibility::Visible,
            }
        }
        ATTR_ENABLED => match value {
            ResValue::Bool(enabled) => data.enabled = *enabled,
            _ => return None,
        },
        ATTR_ALPHA..=ATTR_ROTATION => {
            // 옮기는 만큼과 가운데는 크기로, 나머지는 그냥 수로 적는다.
            let number = match value {
                ResValue::Float(number) => *number,
                ResValue::Int(number) => *number as f32,
                other => pixels(other)? as f32,
            };
            if !number.is_finite() {
                return None;
            }
            match id - ATTR_ALPHA {
                0 => data.shape[0] = number.clamp(0.0, 1.0),
                1 => data.pivot = Some((number, data.pivot.map_or(0.0, |pivot| pivot.1))),
                2 => data.pivot = Some((data.pivot.map_or(0.0, |pivot| pivot.0), number)),
                3 => data.shape[1] = number,
                4 => data.shape[2] = number,
                5 => data.shape[3] = number,
                6 => data.shape[4] = number,
                _ => data.shape[5] = number,
            }
        }
        ATTR_BACKGROUND => data.background = Some(color(value)?),
        ATTR_FOCUSABLE => match value {
            ResValue::Bool(focusable) => data.focusable = *focusable,
            _ => return None,
        },
        ATTR_CLICKABLE => match value {
            ResValue::Bool(clickable) => data.clickable = *clickable,
            _ => return None,
        },
        ATTR_STRETCH_COLUMNS | ATTR_SHRINK_COLUMNS => {
            let table = data.table.as_mut()?;
            let columns = match value {
                ResValue::String(text) => super::Columns::parse(text),
                other => super::Columns::parse(&int(other)?.to_string()),
            };
            if id == ATTR_STRETCH_COLUMNS {
                table.stretch = columns;
            } else {
                table.shrink = columns;
            }
        }
        ATTR_MIN_WIDTH => data.min_size.0 = pixels(value)?.max(0),
        ATTR_MIN_HEIGHT => data.min_size.1 = pixels(value)?.max(0),
        ATTR_PADDING => data.padding = Some([pixels(value)?; 4]),
        ATTR_PADDING_LEFT..=ATTR_PADDING_BOTTOM => {
            let mut padding = data
                .padding
                .unwrap_or(super::ui::default_padding(&data.widget));
            padding[(id - ATTR_PADDING_LEFT) as usize] = pixels(value)?;
            data.padding = Some(padding);
        }
        _ => match &mut data.widget {
            Widget::Text {
                text,
                size,
                color: text_color,
                gravity,
                lines,
                fixed,
                edit,
                ..
            } => match id {
                ATTR_WIDTH => fixed.0 = Some(pixels(value)?.max(0)),
                ATTR_HEIGHT => fixed.1 = Some(pixels(value)?.max(0)),
                ATTR_TEXT => match value {
                    ResValue::String(new_text) => *text = new_text.clone(),
                    _ => return None,
                },
                ATTR_TEXT_SIZE => *size = Some(pixels(value)?.max(1)),
                ATTR_TEXT_COLOR => *text_color = Some(color(value)?),
                ATTR_GRAVITY => *gravity = int(value)?,
                ATTR_LINES => *lines = Some(int(value)?.max(1)),
                // 줄 수의 한도: 한 줄로 정한 것만 따른다 (글이 길어도 줄을 바꾸지 않는다).
                ATTR_MAX_LINES => {
                    if int(value)? == 1 {
                        *lines = Some(1);
                    }
                }
                // 입력창의 속성들. 입력창이 아닌 뷰에서는 모르는 속성이다.
                _ => {
                    let edit = edit.as_mut()?;
                    match id {
                        ATTR_HINT => match value {
                            ResValue::String(hint) => edit.hint = hint.clone(),
                            _ => return None,
                        },
                        ATTR_INPUT_TYPE => {
                            let kind = int(value)?;
                            edit.input_type = kind;
                            edit.single_line = kind & 0x0f != 1
                                || kind & super::edit::TYPE_TEXT_FLAG_MULTI_LINE == 0;
                        }
                        ATTR_SINGLE_LINE => match value {
                            ResValue::Bool(single) => edit.single_line = *single,
                            _ => return None,
                        },
                        ATTR_PASSWORD => match value {
                            // 옛 속성: 글자 비밀번호 입력창과 같다.
                            ResValue::Bool(true) => {
                                edit.input_type = 0x81;
                                edit.single_line = true;
                            }
                            ResValue::Bool(false) => {}
                            _ => return None,
                        },
                        ATTR_MAX_LENGTH => edit.max_length = usize::try_from(int(value)?).ok(),
                        ATTR_IME_OPTIONS => edit.ime_action = int(value)? & 0xff,
                        _ => return None,
                    }
                }
            },
            Widget::Group { kind, gravity, .. } => match id {
                ATTR_GRAVITY => *gravity = int(value)?,
                ATTR_ORIENTATION => match kind {
                    GroupKind::Linear { vertical } | GroupKind::Grid { vertical, .. } => {
                        *vertical = int(value)? == 1
                    }
                    GroupKind::Frame
                    | GroupKind::Relative
                    | GroupKind::Scroll { .. }
                    | GroupKind::Custom => return None,
                },
                ATTR_COLUMN_COUNT | ATTR_ROW_COUNT => match kind {
                    GroupKind::Grid { columns, rows, .. } => {
                        let count = int(value)?.max(0);
                        if id == ATTR_COLUMN_COUNT {
                            *columns = count;
                        } else {
                            *rows = count;
                        }
                    }
                    _ => return None,
                },
                // 밀어 보는 뷰만 쓰는 속성이지만 다른 뷰에 적혀 있어도 폰은 그냥 넘긴다.
                ATTR_FILL_VIEWPORT => {
                    if let GroupKind::Scroll { fill, .. } = kind {
                        *fill = matches!(value, ResValue::Bool(true));
                    }
                }
                _ => return None,
            },
            Widget::Plain => return None,
        },
    }
    Some(())
}
