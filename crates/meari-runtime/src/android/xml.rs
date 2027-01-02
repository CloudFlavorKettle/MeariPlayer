//! 앱 안의 XML(바이너리 XML)을 앱이 직접 읽는 길: 속성 묶음(`AttributeSet`)의 메서드들과,
//! 자바의 `XmlBlock`(XmlPullParser의 구현)이 차례로 밟아 가는 요소 목록.
//!
//! 메아리가 읽은 XML에는 요소와 속성만 있다: 요소 사이의 글(TEXT)과 주석은 남아 있지 않다.

use std::rc::Rc;

use meari_apk::axml::{Attribute, Element, Value as XmlValue};
use meari_apk::resources::{decode_value, Unit};
use meari_apk::ResValue;

use super::inflate::{read_xml, ATTRIBUTES_IMPL};
use crate::native::{int, reference, this};
use crate::{ArrayData, ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const HOST: &str = "Ldev/meari/android/Host;";

/// XML 요소가 이보다 많으면 읽지 않는다.
const MAX_NODES: usize = 200_000;

/// 속성 묶음 객체가 쥔 속성들. 앱에 건넨 XML 읽개(`XmlBlock`)도 속성 묶음 노릇을 하므로,
/// 그것이면 지금 서 있는 요소의 속성들을 준다.
pub(crate) fn attribute_list(runtime: &Runtime, object: ObjRef) -> Option<Rc<Vec<Attribute>>> {
    if let Native::Attributes(list) = &runtime.object(object).native {
        return Some(list.clone());
    }
    match runtime.get_field(object, "current:Landroid/util/AttributeSet;") {
        Ok(Value::Ref(Some(inner))) => match &runtime.object(inner).native {
            Native::Attributes(list) => Some(list.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn list_of(runtime: &Runtime, args: &[Value]) -> Rc<Vec<Attribute>> {
    attribute_list(runtime, this(args)).unwrap_or_default()
}

/// 속성의 값. 리소스를 가리키는 것은 따라가지 않는다.
fn raw(value: &XmlValue) -> ResValue {
    match value {
        XmlValue::String(text) => ResValue::String(text.clone()),
        XmlValue::Int(number) => ResValue::Int(*number),
        XmlValue::Bool(flag) => ResValue::Bool(*flag),
        XmlValue::Reference(id) => ResValue::Reference(*id),
        XmlValue::Other { data_type, data } => decode_value(*data_type, *data, &[]),
    }
}

/// 속성의 값을 글로. 폰에서처럼 리소스를 가리키는 값은 "@번호", 테마 속성은 "?번호"다.
fn text_of(value: &XmlValue) -> String {
    match raw(value) {
        ResValue::String(text) => text,
        ResValue::Int(number) => number.to_string(),
        ResValue::Bool(flag) => flag.to_string(),
        ResValue::Color(color) => format!("#{color:08x}"),
        ResValue::Float(number) => number.to_string(),
        ResValue::Dimension { value, unit } => {
            let unit = match unit {
                Unit::Px => "px",
                Unit::Dp => "dip",
                Unit::Sp => "sp",
                Unit::Pt => "pt",
                Unit::In => "in",
                Unit::Mm => "mm",
            };
            format!("{value:?}{unit}")
        }
        ResValue::Reference(id) => format!("@{id}"),
        ResValue::Null => String::new(),
        ResValue::Other { data_type: 2, data } => format!("?{data}"),
        ResValue::Other { data_type: 6, data } => fraction_text(data),
        ResValue::Other { data, .. } => data.to_string(),
        ResValue::Bag { .. } => String::new(),
    }
}

/// 몫으로 적힌 값("50%", 부모의 몫은 "50%p")을 글로. 값은 24비트 수에 소수점 자리 네 가지
/// 가운데 하나가 붙은 모양이다.
fn fraction_text(data: u32) -> String {
    let mantissa = (data as i32) >> 8;
    let scale = match (data >> 4) & 3 {
        0 => 1.0,
        1 => 1.0 / 128.0,
        2 => 1.0 / 32_768.0,
        _ => 1.0 / 8_388_608.0,
    };
    let percent = mantissa as f64 * scale * 100.0;
    let percent = (percent * 1000.0).round() / 1000.0;
    match data & 0xF {
        1 => format!("{percent:?}%p"),
        _ => format!("{percent:?}%"),
    }
}

/// `(이름 공간, 이름)`으로 속성을 찾는다. 이름 공간을 주지 않으면(null) 이름만 본다.
fn named<'a>(runtime: &Runtime, list: &'a [Attribute], args: &[Value]) -> Option<&'a Attribute> {
    let namespace = reference(args, 1).and_then(|text| runtime.string_value(text));
    let name = reference(args, 2).and_then(|text| runtime.string_value(text))?;
    list.iter().find(|attribute| {
        attribute.name == name
            && match &namespace {
                Some(wanted) if !wanted.is_empty() => {
                    attribute.namespace.as_deref() == Some(wanted.as_str())
                }
                _ => true,
            }
    })
}

fn at<'a>(list: &'a [Attribute], args: &[Value]) -> Option<&'a Attribute> {
    usize::try_from(int(args, 1))
        .ok()
        .and_then(|index| list.get(index))
}

fn text_result(runtime: &mut Runtime, text: Option<String>) -> Result<Option<Value>> {
    Ok(Some(match text {
        Some(text) => runtime.new_string(&text)?.into(),
        None => Value::NULL,
    }))
}

/// 속성의 값을 정수로 (`getAttributeIntValue` 등). 글로 적힌 숫자도 읽는다.
fn as_int(attribute: Option<&Attribute>) -> Option<i32> {
    match raw(&attribute?.value) {
        ResValue::Int(number) => Some(number),
        ResValue::Bool(flag) => Some(flag as i32),
        ResValue::Color(color) => Some(color as i32),
        ResValue::String(text) => {
            let text = text.trim();
            match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
                Some(hex) => u32::from_str_radix(hex, 16).ok().map(|n| n as i32),
                None => text.parse().ok(),
            }
        }
        _ => None,
    }
}

fn as_bool(attribute: Option<&Attribute>) -> Option<bool> {
    match raw(&attribute?.value) {
        ResValue::Bool(flag) => Some(flag),
        ResValue::Int(number) => Some(number != 0),
        ResValue::String(text) => match text.trim() {
            "true" | "TRUE" | "1" => Some(true),
            "false" | "FALSE" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn as_float(attribute: Option<&Attribute>) -> Option<f32> {
    match raw(&attribute?.value) {
        ResValue::Float(number) => Some(number),
        ResValue::Int(number) => Some(number as f32),
        ResValue::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn as_resource(attribute: Option<&Attribute>) -> Option<i32> {
    match attribute?.value {
        XmlValue::Reference(id) => Some(id as i32),
        _ => None,
    }
}

/// 이름만으로(이름 공간 없이) 적힌 속성 하나의 글. `id`·`class`·`style`에 쓴다.
fn plain<'a>(list: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    list.iter()
        .find(|attribute| attribute.name == name && attribute.namespace.is_none())
}

/// 속성 묶음(`AttributeSet`)의 메서드들.
pub(crate) fn attribute_set_methods(class: NativeClass) -> NativeClass {
    let int_or = |pick: fn(Option<&Attribute>) -> Option<i32>, by_name: bool| {
        move |runtime: &mut Runtime, args: &[Value]| {
            let list = list_of(runtime, args);
            let (found, fallback) = if by_name {
                (named(runtime, &list, args), int(args, 3))
            } else {
                (at(&list, args), int(args, 2))
            };
            Ok(Some(Value::Int(pick(found).unwrap_or(fallback))))
        }
    };
    let as_flag: fn(Option<&Attribute>) -> Option<i32> =
        |attribute| as_bool(attribute).map(i32::from);
    const BY_NAME: &str = "(Ljava/lang/String;Ljava/lang/String;I)I";
    class
        .method("getAttributeCount", "()I", |runtime, args| {
            Ok(Some(Value::Int(list_of(runtime, args).len() as i32)))
        })
        .method(
            "getAttributeName",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let list = list_of(runtime, args);
                let name = at(&list, args).map(|attribute| attribute.name.clone());
                text_result(runtime, name)
            },
        )
        .method(
            "getAttributeNamespace",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let list = list_of(runtime, args);
                let namespace = at(&list, args)
                    .map(|attribute| attribute.namespace.clone().unwrap_or_default());
                text_result(runtime, namespace)
            },
        )
        .method(
            "getAttributeValue",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let list = list_of(runtime, args);
                let text = at(&list, args).map(|attribute| text_of(&attribute.value));
                text_result(runtime, text)
            },
        )
        .method(
            "getAttributeValue",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            |runtime, args| {
                let list = list_of(runtime, args);
                let text = named(runtime, &list, args).map(|attribute| text_of(&attribute.value));
                text_result(runtime, text)
            },
        )
        .method("getAttributeNameResource", "(I)I", |runtime, args| {
            let list = list_of(runtime, args);
            let id = at(&list, args).and_then(|attribute| attribute.resource_id);
            Ok(Some(Value::Int(id.unwrap_or(0) as i32)))
        })
        .method(
            "getAttributeResourceValue",
            BY_NAME,
            int_or(as_resource, true),
        )
        .method(
            "getAttributeResourceValue",
            "(II)I",
            int_or(as_resource, false),
        )
        .method("getAttributeIntValue", BY_NAME, int_or(as_int, true))
        .method("getAttributeIntValue", "(II)I", int_or(as_int, false))
        .method(
            "getAttributeUnsignedIntValue",
            BY_NAME,
            int_or(as_int, true),
        )
        .method(
            "getAttributeUnsignedIntValue",
            "(II)I",
            int_or(as_int, false),
        )
        .method(
            "getAttributeBooleanValue",
            "(Ljava/lang/String;Ljava/lang/String;Z)Z",
            int_or(as_flag, true),
        )
        .method("getAttributeBooleanValue", "(IZ)Z", int_or(as_flag, false))
        .method(
            "getAttributeFloatValue",
            "(Ljava/lang/String;Ljava/lang/String;F)F",
            |runtime, args| {
                let list = list_of(runtime, args);
                let fallback = crate::native::float(args, 3);
                let value = as_float(named(runtime, &list, args)).unwrap_or(fallback);
                Ok(Some(Value::Float(value)))
            },
        )
        .method("getAttributeFloatValue", "(IF)F", |runtime, args| {
            let list = list_of(runtime, args);
            let fallback = crate::native::float(args, 2);
            Ok(Some(Value::Float(
                as_float(at(&list, args)).unwrap_or(fallback),
            )))
        })
        // 고를 수 있는 글들 가운데 몇째인가.
        .method(
            "getAttributeListValue",
            "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;I)I",
            |runtime, args| {
                let list = list_of(runtime, args);
                let fallback = int(args, 4);
                let Some(text) = named(runtime, &list, args).map(|found| text_of(&found.value))
                else {
                    return Ok(Some(Value::Int(fallback)));
                };
                let options: Vec<Option<ObjRef>> =
                    match reference(args, 3).and_then(|array| runtime.array(array)) {
                        Some(ArrayData::Ref(slots)) => slots.clone(),
                        _ => Vec::new(),
                    };
                let found = options.iter().position(|option| {
                    option
                        .and_then(|option| runtime.string_value(option))
                        .as_deref()
                        == Some(text.as_str())
                });
                Ok(Some(Value::Int(found.map_or(fallback, |at| at as i32))))
            },
        )
        .method(
            "getPositionDescription",
            "()Ljava/lang/String;",
            |runtime, _| Ok(Some(runtime.new_string("앱 안의 XML")?.into())),
        )
        .method("getIdAttribute", "()Ljava/lang/String;", |runtime, args| {
            let list = list_of(runtime, args);
            let text = plain(&list, "id").map(|attribute| text_of(&attribute.value));
            text_result(runtime, text)
        })
        .method(
            "getClassAttribute",
            "()Ljava/lang/String;",
            |runtime, args| {
                let list = list_of(runtime, args);
                let text = plain(&list, "class").map(|attribute| text_of(&attribute.value));
                text_result(runtime, text)
            },
        )
        .method("getIdAttributeResourceValue", "(I)I", |runtime, args| {
            let list = list_of(runtime, args);
            let id = as_resource(plain(&list, "id")).unwrap_or(int(args, 1));
            Ok(Some(Value::Int(id)))
        })
        .method("getStyleAttribute", "()I", |runtime, args| {
            let list = list_of(runtime, args);
            Ok(Some(Value::Int(
                as_resource(plain(&list, "style")).unwrap_or(0),
            )))
        })
}

/// 요소들을 문서에 나온 차례로 편다: 요소마다 (이름, 이름 공간, 속성 묶음), 요소가 끝나는
/// 자리마다 (이름, 이름 공간, null).
fn flatten(runtime: &mut Runtime, root: &Element) -> Result<Vec<Option<ObjRef>>> {
    enum Step<'a> {
        Open(&'a Element),
        Close(&'a Element),
    }
    let attributes_class = runtime.find_class(ATTRIBUTES_IMPL)?;
    let mut out = Vec::new();
    let mut pending = vec![Step::Open(root)];
    while let Some(step) = pending.pop() {
        if out.len() > MAX_NODES * 3 {
            return Err(ErrorKind::InvalidCode("XML에 요소가 너무 많습니다".into()).into());
        }
        let (element, open) = match step {
            Step::Open(element) => (element, true),
            Step::Close(element) => (element, false),
        };
        out.push(Some(runtime.new_string(&element.name)?));
        out.push(match &element.namespace {
            Some(namespace) => Some(runtime.new_string(namespace)?),
            None => None,
        });
        if open {
            let attributes = runtime.new_object(attributes_class)?;
            runtime.object_mut(attributes).native =
                Native::Attributes(Rc::new(element.attributes.clone()));
            out.push(Some(attributes));
            pending.push(Step::Close(element));
            pending.extend(element.children.iter().rev().map(Step::Open));
        } else {
            out.push(None);
        }
    }
    Ok(out)
}

/// `Resources.getXml` 등: 리소스 번호의 XML을 읽어 갈 것을 만든다.
pub(crate) fn open_parser(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    runtime.call(
        "Ldev/meari/android/XmlBlock;",
        "open(I)Ldev/meari/android/XmlBlock;",
        &[args[1]],
    )
}

pub(crate) fn register(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        HOST,
        "attrNamespace",
        "(Landroid/util/AttributeSet;I)Ljava/lang/String;",
        |runtime, args| {
            let namespace = reference(args, 0)
                .and_then(|object| attribute_list(runtime, object))
                .and_then(|list| {
                    let index = usize::try_from(int(args, 1)).ok()?;
                    Some(list.get(index)?.namespace.clone().unwrap_or_default())
                });
            text_result(runtime, namespace)
        },
    );
    // 속성 묶음에 적힌 자리 값: 너비, 높이, 여백 넷, 정렬, 몫(실수의 비트).
    runtime.register_intrinsic(
        HOST,
        "layoutAttrs",
        "(Landroid/util/AttributeSet;)[I",
        |runtime, args| {
            use super::Dim;
            let layout = match reference(args, 0) {
                Some(attributes) => super::inflate::layout_from_attributes(runtime, attributes),
                None => super::LayoutParams::new(Dim::Wrap, Dim::Wrap),
            };
            let dim = |dim: Dim| match dim {
                Dim::Match => -1,
                Dim::Wrap => -2,
                Dim::Exact(size) => size,
            };
            let values = [
                dim(layout.width),
                dim(layout.height),
                layout.margin[0],
                layout.margin[1],
                layout.margin[2],
                layout.margin[3],
                layout.gravity,
                layout.weight.to_bits() as i32,
            ];
            let ints = runtime.find_class("[I")?;
            let array = runtime.new_array(ints, values.len() as i32)?;
            if let Some(ArrayData::Int(slots)) = runtime.array_mut(array) {
                slots.copy_from_slice(&values);
            }
            Ok(Some(array.into()))
        },
    );
    // 리소스 번호로 XML 파일을 읽어 편 목록을 준다 (`Resources.getXml` 등의 밑).
    runtime.register_intrinsic(
        HOST,
        "xmlNodes",
        "(I)[Ljava/lang/Object;",
        |runtime, args| {
            let document = read_xml(runtime, int(args, 0) as u32, "XML 파일")?;
            // 만드는 동안 수집이 돌지 않으므로(조용한 때에만 돈다) 배열에 담기 전에도 안전하다.
            let nodes = flatten(runtime, &document.root)?;
            let objects = runtime.find_class("[Ljava/lang/Object;")?;
            let array = runtime.new_array(objects, nodes.len() as i32)?;
            if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
                slots.copy_from_slice(&nodes);
            }
            Ok(Some(array.into()))
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attribute(value: XmlValue) -> Attribute {
        Attribute {
            namespace: None,
            name: "x".into(),
            resource_id: None,
            value,
        }
    }

    #[test]
    fn attribute_values_are_read_as_the_asked_kind() {
        let number = attribute(XmlValue::Int(7));
        let flag = attribute(XmlValue::Bool(true));
        let hex = attribute(XmlValue::String(" 0x1F ".into()));
        let word = attribute(XmlValue::String("hello".into()));
        let link = attribute(XmlValue::Reference(0x7f01_0002));

        assert_eq!(as_int(Some(&number)), Some(7));
        assert_eq!(as_int(Some(&flag)), Some(1));
        assert_eq!(as_int(Some(&hex)), Some(31));
        assert_eq!(as_int(Some(&word)), None);
        assert_eq!(as_int(None), None);

        assert_eq!(as_bool(Some(&flag)), Some(true));
        assert_eq!(as_bool(Some(&number)), Some(true));
        assert_eq!(as_bool(Some(&word)), None);

        assert_eq!(as_float(Some(&number)), Some(7.0));
        assert_eq!(
            as_float(Some(&attribute(XmlValue::String("1.5".into())))),
            Some(1.5)
        );

        assert_eq!(as_resource(Some(&link)), Some(0x7f01_0002));
        assert_eq!(as_resource(Some(&number)), None);
        assert_eq!(text_of(&link.value), "@2130771970");

        // 몫: 50% (소수점 아래 23비트 꼴)와 부모의 -100% (정수 꼴).
        assert_eq!(fraction_text((0x40_0000 << 8) | 0x30), "50.0%");
        assert_eq!(fraction_text(((-1i32 as u32) << 8) | 0x01), "-100.0%p");
    }
}
