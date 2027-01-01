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
use super::{view_mut, Dim, GroupKind, LayoutParams, Visibility, Widget, VIEW};
use crate::{ErrorKind, Native, ObjRef, Result, Runtime};

/// 속성 묶음을 담아 생성자에 건네는 객체의 클래스.
pub(crate) const ATTRIBUTES_IMPL: &str = "Lmeari/android/XmlAttributes;";

/// 요소가 이보다 깊게 중첩되면 오류로 멈춘다 (Rust 스택 보호).
const MAX_DEPTH: usize = 64;

// `android.R.attr`의 번호들.
const ATTR_TEXT_SIZE: u32 = 0x0101_0095;
const ATTR_TEXT_COLOR: u32 = 0x0101_0098;
const ATTR_GRAVITY: u32 = 0x0101_00af;
const ATTR_LAYOUT_GRAVITY: u32 = 0x0101_00b3;
const ATTR_ORIENTATION: u32 = 0x0101_00c4;
const ATTR_ID: u32 = 0x0101_00d0;
const ATTR_BACKGROUND: u32 = 0x0101_00d4;
const ATTR_PADDING: u32 = 0x0101_00d5;
const ATTR_PADDING_LEFT: u32 = 0x0101_00d6;
const ATTR_PADDING_BOTTOM: u32 = 0x0101_00d9;
const ATTR_VISIBILITY: u32 = 0x0101_00dc;
const ATTR_ENABLED: u32 = 0x0101_000e;
const ATTR_LAYOUT_WIDTH: u32 = 0x0101_00f4;
const ATTR_LAYOUT_HEIGHT: u32 = 0x0101_00f5;
const ATTR_LAYOUT_MARGIN: u32 = 0x0101_00f6;
const ATTR_LAYOUT_MARGIN_LEFT: u32 = 0x0101_00f7;
const ATTR_LAYOUT_MARGIN_BOTTOM: u32 = 0x0101_00fa;
const ATTR_TEXT: u32 = 0x0101_014f;
const ATTR_LINES: u32 = 0x0101_0154;
const ATTR_LAYOUT_WEIGHT: u32 = 0x0101_0181;

/// 이름만 있고 번호가 없는 속성(일부 도구가 만든 파일)을 위한 이름표.
const NAMES: &[(&str, u32)] = &[
    ("textSize", ATTR_TEXT_SIZE),
    ("textColor", ATTR_TEXT_COLOR),
    ("gravity", ATTR_GRAVITY),
    ("layout_gravity", ATTR_LAYOUT_GRAVITY),
    ("orientation", ATTR_ORIENTATION),
    ("id", ATTR_ID),
    ("background", ATTR_BACKGROUND),
    ("padding", ATTR_PADDING),
    ("paddingLeft", ATTR_PADDING_LEFT),
    ("paddingTop", ATTR_PADDING_LEFT + 1),
    ("paddingRight", ATTR_PADDING_LEFT + 2),
    ("paddingBottom", ATTR_PADDING_BOTTOM),
    ("visibility", ATTR_VISIBILITY),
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
];

fn unsupported(what: String) -> crate::Error {
    ErrorKind::Unsupported(what).into()
}

/// 화면 리소스(`R.layout.*`)를 읽어 뷰들을 만들고 뿌리 뷰를 돌려준다.
pub fn inflate(runtime: &mut Runtime, context: ObjRef, layout: u32) -> Result<ObjRef> {
    let resources = runtime.resources();
    let path = match resources.resolve(layout) {
        Some(ResValue::String(path)) => path.clone(),
        Some(_) => {
            return Err(super::wrong_resource(runtime, layout as i32, "화면 파일"));
        }
        None => {
            let message = format!("Resource ID #0x{layout:x}");
            return Err(runtime.throw(super::RESOURCES_NOT_FOUND, &message));
        }
    };
    let bytes = runtime.read_app_file(&path)?;
    let document = axml::parse(&bytes)?;
    inflate_element(runtime, context, &document.root, 0)
}

fn inflate_element(
    runtime: &mut Runtime,
    context: ObjRef,
    element: &Element,
    depth: usize,
) -> Result<ObjRef> {
    if depth > MAX_DEPTH {
        return Err(unsupported(
            "XML 화면의 요소가 너무 깊게 중첩되어 있습니다".into(),
        ));
    }
    let tag = element.name.as_str();
    if matches!(
        tag,
        "merge" | "include" | "fragment" | "view" | "requestFocus"
    ) {
        return Err(unsupported(format!("XML 화면의 <{tag}>")));
    }
    let class = find_view_class(runtime, tag)?;
    let descriptor = runtime.class(class).descriptor.clone();
    let view_class = runtime.find_class(VIEW)?;
    if !runtime.is_subclass(class, view_class) {
        return Err(
            ErrorKind::InvalidCode(format!("XML 화면의 <{tag}>는 뷰 클래스가 아닙니다")).into(),
        );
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
        let child = inflate_element(runtime, context, child, depth + 1)?;
        add_child(runtime, object, child)?;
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
            match runtime.find_class(&format!("Landroid/view/{tag};")) {
                Ok(class) => Ok(class),
                // 없는 뷰는 android.widget의 이름으로 알린다 (대부분 거기 있다).
                Err(_) => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}

/// 속성 값을 리소스 값으로 바꾼다. 리소스를 가리키면 따라간다.
fn value_of(runtime: &Runtime, value: &XmlValue) -> Option<ResValue> {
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

/// 요소의 속성들을 뷰에 적용한다. 뷰의 `(Context, AttributeSet)` 생성자가 부른다.
/// 아직 뜻을 모르는 속성은 넘어가되 이름을 적어 둔다.
pub(crate) fn apply_attributes(
    runtime: &mut Runtime,
    object: ObjRef,
    attributes: ObjRef,
) -> Result<()> {
    let Native::Attributes(attributes) = &runtime.object(attributes).native else {
        // 앱이 직접 만든 AttributeSet에는 우리가 아는 속성이 없다.
        return Ok(());
    };
    let attributes: Rc<Vec<Attribute>> = attributes.clone();
    let mut layout = LayoutParams::new(Dim::Wrap, Dim::Wrap);
    let mut has_layout = false;
    for attribute in attributes.iter() {
        let id = attribute.resource_id.filter(|id| *id != 0).or_else(|| {
            NAMES
                .iter()
                .find(|(name, _)| *name == attribute.name)
                .map(|(_, id)| *id)
        });
        // 뷰의 번호는 리소스를 가리키는 것이 아니라 번호 그 자체다.
        if id == Some(ATTR_ID) {
            if let XmlValue::Reference(view_id) = attribute.value {
                view_mut(runtime, object)?.id = view_id as i32;
            }
            continue;
        }
        let value = value_of(runtime, &attribute.value);
        let applied = match (id, &value) {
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
        ATTR_BACKGROUND => data.background = Some(color(value)?),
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
                ..
            } => match id {
                ATTR_TEXT => match value {
                    ResValue::String(new_text) => *text = new_text.clone(),
                    _ => return None,
                },
                ATTR_TEXT_SIZE => *size = Some(pixels(value)?.max(1)),
                ATTR_TEXT_COLOR => *text_color = Some(color(value)?),
                ATTR_GRAVITY => *gravity = int(value)?,
                ATTR_LINES => *lines = Some(int(value)?.max(1)),
                _ => return None,
            },
            Widget::Group { kind, gravity, .. } => match id {
                ATTR_GRAVITY => *gravity = int(value)?,
                ATTR_ORIENTATION => match kind {
                    GroupKind::Linear { vertical } => *vertical = int(value)? == 1,
                    GroupKind::Frame => return None,
                },
                _ => return None,
            },
            Widget::Plain => return None,
        },
    }
    Some(())
}
