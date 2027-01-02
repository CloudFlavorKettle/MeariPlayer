//! 자바로 쓴 안드로이드 부품이 런타임에 묻는 것들: 앱 안의 파일과 그림, XML로 된 그릴 것
//! (도형, 상태별 묶음, 겹친 장들), 메뉴 XML, 값 묶음(`TypedArray`), 클립보드.

use std::cell::RefCell;
use std::rc::Rc;

use meari_apk::axml::{Attribute, Element, Value as XmlValue};
use meari_apk::ResValue;

use super::inflate::{color_of, pixels_of, read_xml, value_of};
use crate::java::NULL_POINTER_EXCEPTION;
use crate::native::{int, reference};
use crate::pixmap::Pixmap;
use crate::{ArrayData, ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

const HOST: &str = "Ldev/meari/android/Host;";
const DRAWABLE: &str = "Landroid/graphics/drawable/Drawable;";

/// XML이 이보다 깊게 중첩되면 오류로 멈춘다 (Rust 스택 보호).
const MAX_DEPTH: usize = 32;

/// 화면 밀도의 기준 (mdpi). 메아리는 1dp를 1픽셀로 본다.
const BASE_DENSITY: u32 = 160;
/// 밀도와 상관없는 그림(`drawable-nodpi`)의 밀도 값.
const DENSITY_NONE: u16 = 0xFFFF;
/// 어느 밀도에나 쓰는 것(`drawable-anydpi`. 보통 벡터 XML)의 밀도 값.
const DENSITY_ANY: u16 = 0xFFFE;

// `android.R.attr`의 번호들. 이름이 없는 파일에서만 쓴다.
const ATTR_ICON: u32 = 0x0101_0002;
const ATTR_ENABLED: u32 = 0x0101_000e;
const ATTR_ID: u32 = 0x0101_00d0;
const ATTR_CHECKED: u32 = 0x0101_0106;
const ATTR_SRC: u32 = 0x0101_0119;
const ATTR_HEIGHT: u32 = 0x0101_0155;
const ATTR_WIDTH: u32 = 0x0101_0159;
const ATTR_VISIBLE: u32 = 0x0101_0194;
const ATTR_DRAWABLE: u32 = 0x0101_0199;
const ATTR_SHAPE: u32 = 0x0101_019b;
const ATTR_START_COLOR: u32 = 0x0101_019d;
const ATTR_END_COLOR: u32 = 0x0101_019e;
const ATTR_ANGLE: u32 = 0x0101_01a0;
const ATTR_COLOR: u32 = 0x0101_01a5;
const ATTR_RADIUS: u32 = 0x0101_01a8;
const ATTR_LEFT: u32 = 0x0101_01ad;
const ATTR_GRAVITY: u32 = 0x0101_00af;
const ATTR_CHECKABLE_BEHAVIOR: u32 = 0x0101_01e0;
const ATTR_TITLE: u32 = 0x0101_01e1;
const ATTR_CHECKABLE: u32 = 0x0101_01e5;
const ATTR_ORDER_IN_CATEGORY: u32 = 0x0101_01ea;

/// 클립보드. 창을 가진 쪽(플레이어)이 이 컴퓨터의 클립보드와 잇는다.
pub trait Clipboard {
    /// 클립보드에 든 글자. 글자가 없으면 `None`.
    fn text(&mut self) -> Option<String>;
    fn set_text(&mut self, text: &str);
}

/// 이 프로그램 안에서만 기억하는 클립보드 (창 없이 돌 때와 테스트에서 쓴다).
#[derive(Default)]
pub struct MemoryClipboard(Option<String>);

impl Clipboard for MemoryClipboard {
    fn text(&mut self) -> Option<String> {
        self.0.clone()
    }

    fn set_text(&mut self, text: &str) {
        self.0 = Some(text.to_string());
    }
}

/// "아니다"(false)라고만 답하는 메서드.
fn no(_: &mut Runtime, _: &[Value]) -> Result<Option<Value>> {
    Ok(Some(Value::Int(0)))
}

fn text_argument(runtime: &Runtime, args: &[Value], index: usize) -> Option<String> {
    reference(args, index).and_then(|text| runtime.string_value(text))
}

fn string_or_null(runtime: &mut Runtime, text: Option<String>) -> Result<Option<Value>> {
    Ok(Some(match text {
        Some(text) => runtime.new_string(&text)?.into(),
        None => Value::NULL,
    }))
}

/// 요소의 속성을 이름으로 찾는다. 이름이 비어 있는 파일이면 번호로 찾는다.
fn attribute<'a>(element: &'a Element, name: &str, id: u32) -> Option<&'a Attribute> {
    element.attributes.iter().find(|attribute| {
        attribute.name == name || (attribute.name.is_empty() && attribute.resource_id == Some(id))
    })
}

fn attribute_value(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<ResValue> {
    value_of(runtime, &attribute(element, name, id)?.value)
}

fn attribute_int(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<i32> {
    match attribute_value(runtime, element, name, id)? {
        ResValue::Int(number) => Some(number),
        ResValue::Float(number) => Some(number as i32),
        _ => None,
    }
}

fn attribute_bool(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<bool> {
    match attribute_value(runtime, element, name, id)? {
        ResValue::Bool(flag) => Some(flag),
        _ => None,
    }
}

fn attribute_color(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<u32> {
    color_of(&attribute_value(runtime, element, name, id)?)
}

fn attribute_pixels(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<i32> {
    pixels_of(&attribute_value(runtime, element, name, id)?)
}

/// 파일로 된 리소스(그림, XML)의 APK 안 경로와 그 파일이 맞춰진 화면 밀도.
///
/// 밀도별로 여러 장이 있으면 기준 밀도(160) 이상에서 가장 가까운 것을 고른다: 큰 그림을
/// 줄이는 편이 작은 그림을 늘이는 것보다 낫다. 밀도와 무관한 것(anydpi: 벡터 XML)은 맨 뒤다.
/// XML로 적은 상태별 색(`res/color`의 `<selector>`)을 읽어 `ColorStateList`를 만든다. 그런
/// 리소스가 아니면 "색이 아니다"라는 자바 예외다.
pub(crate) fn color_states(runtime: &mut Runtime, id: i32) -> Result<Option<Value>> {
    let is_xml = resource_file(runtime, id as u32).is_some_and(|(path, _)| path.ends_with(".xml"));
    if !is_xml {
        return Err(super::wrong_resource(runtime, id, "색"));
    }
    // 색에 적힌 테마 값(`?attr/…`)은 맨 위 화면의 테마에서 찾는다.
    let context = super::screens::top(runtime);
    host(
        runtime,
        "colorStates(Landroid/content/Context;I)Landroid/content/res/ColorStateList;",
        &[Value::Ref(context), Value::Int(id)],
    )
}

/// 상태별 색 리소스의 평소 색 (`getColor`가 그런 리소스를 받았을 때).
pub(crate) fn default_color(runtime: &mut Runtime, id: i32) -> Result<Option<Value>> {
    match color_states(runtime, id)? {
        Some(Value::Ref(Some(list))) => runtime.call_virtual(list, "getDefaultColor()I", &[]),
        _ => Ok(Some(Value::Int(0))),
    }
}

pub(crate) fn resource_file(runtime: &Runtime, id: u32) -> Option<(String, u16)> {
    let resources = runtime.resources();
    let mut id = id;
    for _ in 0..8 {
        if resources.name(id)?.0 == "string" {
            return None;
        }
        let variants = resources.variants(id);
        let plain = || {
            variants
                .iter()
                .filter(|(config, _)| config.language.is_empty())
        };
        let (config, value) = resources
            .oriented(variants)
            .or_else(|| meari_apk::resources::base_variant(variants))
            .or_else(|| {
                plain()
                    .filter(|(config, _)| {
                        u32::from(config.density) >= BASE_DENSITY && config.density < DENSITY_ANY
                    })
                    .min_by_key(|(config, _)| config.density)
            })
            .or_else(|| plain().find(|(config, _)| config.density == DENSITY_NONE))
            .or_else(|| {
                plain()
                    .filter(|(config, _)| config.density < DENSITY_ANY)
                    .max_by_key(|(config, _)| config.density)
            })
            .or(variants.first())?;
        match value {
            ResValue::String(path) => return Some((path.clone(), config.density)),
            ResValue::Reference(next) => id = *next,
            _ => return None,
        }
    }
    None
}

/// PNG 파일의 내용을 그림으로. `density`가 기준보다 높으면 그만큼 줄인다.
/// 읽을 수 없으면 `None`.
pub(crate) fn decode_image(data: &[u8], density: u16) -> Option<Pixmap> {
    let mut decoder = png::Decoder::new(data);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
        return None;
    }
    let channels = info.color_type.samples();
    let bytes = buffer.get(..width * height * channels)?;
    let pixels: Vec<u32> = bytes
        .chunks_exact(channels)
        .map(|pixel| {
            let (r, g, b, a) = match *pixel {
                [gray] => (gray, gray, gray, 255),
                [gray, alpha] => (gray, gray, gray, alpha),
                [r, g, b] => (r, g, b, 255),
                [r, g, b, a] => (r, g, b, a),
                _ => (0, 0, 0, 0),
            };
            crate::pixmap::premultiply(
                u32::from(a) << 24 | u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b),
            )
        })
        .collect();
    let density = u32::from(density);
    if density <= BASE_DENSITY || density >= u32::from(DENSITY_ANY) {
        return Pixmap::from_pixels(width as i32, height as i32, pixels);
    }
    // 줄인다: 줄어든 그림의 점 하나는 원래 그림에서 그 자리에 해당하는 점들의 평균이다.
    let scale =
        |size: usize| ((size as u32 * BASE_DENSITY + density / 2) / density).max(1) as usize;
    let (small_w, small_h) = (scale(width), scale(height));
    let mut small = Vec::with_capacity(small_w * small_h);
    for y in 0..small_h {
        let (top, bottom) = (
            y * height / small_h,
            ((y + 1) * height / small_h).max(y * height / small_h + 1),
        );
        for x in 0..small_w {
            let (left, right) = (
                x * width / small_w,
                ((x + 1) * width / small_w).max(x * width / small_w + 1),
            );
            let mut sum = [0u32; 4];
            for row in top..bottom.min(height) {
                for pixel in &pixels[row * width + left..row * width + right.min(width)] {
                    for (at, total) in sum.iter_mut().enumerate() {
                        *total += (pixel >> (at * 8)) & 0xFF;
                    }
                }
            }
            let count = ((bottom.min(height) - top) * (right.min(width) - left)).max(1) as u32;
            small.push(
                sum.iter()
                    .enumerate()
                    .map(|(at, total)| ((total + count / 2) / count) << (at * 8))
                    .sum(),
            );
        }
    }
    Pixmap::from_pixels(small_w as i32, small_h as i32, small)
}

/// `View.getDrawingCache`: 뷰가 그려진 모습. 메아리가 그림으로 쥐고 있는 것(바탕색, 바탕 그림,
/// `onDraw`가 마지막으로 그린 것)만 겹쳐 준다: 글자·단추 같은 기본 뷰와 자식 뷰들은 창에 바로
/// 그려져서 담기지 않는다. 스스로 그린 적이 없는 뷰에는 null이다.
pub(crate) fn snapshot(runtime: &mut Runtime, object: ObjRef) -> Result<Option<Value>> {
    use crate::pixmap::Clip;
    let data = super::view(runtime, object)?;
    let (width, height) = (data.frame.width, data.frame.height);
    let layers = [data.backdrop_picture.clone(), data.picture.clone()];
    if layers.iter().all(Option::is_none) {
        runtime.notice("View.getDrawingCache (스스로 그리는 뷰가 아니면 없다고 답한다)");
        return Ok(Some(Value::NULL));
    }
    let Some(mut pixmap) = Pixmap::new(width, height, data.background.unwrap_or(0)) else {
        return Ok(Some(Value::NULL));
    };
    let whole = Clip::new(0, 0, width, height);
    for layer in layers.iter().flatten() {
        let layer = layer.borrow();
        let to = (0.0, 0.0, layer.width() as f32, layer.height() as f32);
        pixmap.draw_pixmap(&layer, layer.bounds(), to, 255, whole);
    }
    let bitmap = new_bitmap(runtime, pixmap)?;
    Ok(Some(bitmap.into()))
}

/// 그림을 쥔 `Bitmap` 객체를 만든다.
fn new_bitmap(runtime: &mut Runtime, pixmap: Pixmap) -> Result<ObjRef> {
    let class = runtime.find_class("Landroid/graphics/Bitmap;")?;
    let bitmap = runtime.new_object(class)?;
    runtime.object_mut(bitmap).native = Native::Pixmap(Rc::new(RefCell::new(pixmap)));
    Ok(bitmap)
}

/// 값을 자바 객체로: 글자는 String, 정수·색·참거짓은 Integer, 실수와 크기(픽셀)는 Float.
fn boxed(runtime: &mut Runtime, value: &ResValue) -> Result<Option<ObjRef>> {
    let integer = |runtime: &mut Runtime, number: i32| {
        runtime.call(
            "Ljava/lang/Integer;",
            "valueOf(I)Ljava/lang/Integer;",
            &[Value::Int(number)],
        )
    };
    let real = |runtime: &mut Runtime, number: f32| {
        runtime.call(
            "Ljava/lang/Float;",
            "valueOf(F)Ljava/lang/Float;",
            &[Value::Float(number)],
        )
    };
    let made = match value {
        ResValue::String(text) => return Ok(Some(runtime.new_string(text)?)),
        ResValue::Int(number) => integer(runtime, *number)?,
        ResValue::Bool(flag) => integer(runtime, *flag as i32)?,
        ResValue::Color(color) => integer(runtime, *color as i32)?,
        ResValue::Float(number) => real(runtime, *number)?,
        ResValue::Dimension { .. } => match pixels_of(value) {
            Some(px) => real(runtime, px as f32)?,
            None => None,
        },
        _ => None,
    };
    Ok(match made {
        Some(Value::Ref(object)) => object,
        _ => None,
    })
}

/// 값들과, 값이 가리키던 리소스 번호들로 `TypedArray`를 만든다.
fn typed_array(
    runtime: &mut Runtime,
    context: Option<ObjRef>,
    items: &[(Option<ResValue>, u32)],
) -> Result<Option<Value>> {
    let objects = runtime.find_class("[Ljava/lang/Object;")?;
    let values = runtime.new_array(objects, items.len() as i32)?;
    let ints = runtime.find_class("[I")?;
    let references = runtime.new_array(ints, items.len() as i32)?;
    for (at, (value, id)) in items.iter().enumerate() {
        let object = match value {
            Some(value) => boxed(runtime, value)?,
            None => None,
        };
        if let Some(ArrayData::Ref(slots)) = runtime.array_mut(values) {
            slots[at] = object;
        }
        if let Some(ArrayData::Int(slots)) = runtime.array_mut(references) {
            slots[at] = *id as i32;
        }
    }
    let class = "Landroid/content/res/TypedArray;";
    let id = runtime.find_class(class)?;
    let array = runtime.new_object(id)?;
    runtime.call(
        class,
        "<init>(Landroid/content/Context;[Ljava/lang/Object;[I)V",
        &[
            array.into(),
            Value::Ref(context),
            values.into(),
            references.into(),
        ],
    )?;
    Ok(Some(array.into()))
}

/// XML이나 묶음에 적힌 값 하나를 (값, 가리키던 리소스 번호)로.
fn entry(runtime: &Runtime, value: &ResValue) -> (Option<ResValue>, u32) {
    match value {
        ResValue::Reference(id) => (runtime.resources().resolve(*id).cloned(), *id),
        other => (Some(other.clone()), 0),
    }
}

/// `Resources.obtainTypedArray`: 배열 리소스의 값들.
pub(crate) fn resource_array(runtime: &mut Runtime, id: i32) -> Result<Option<Value>> {
    let resources = runtime.resources();
    let items: Vec<_> = match resources.get(id as u32) {
        Some(ResValue::Bag { items, .. }) => items
            .iter()
            .map(|(_, value)| entry(runtime, value))
            .collect(),
        Some(_) => return Err(super::wrong_resource(runtime, id, "배열")),
        None => {
            let message = format!("Resource ID #0x{:x}", id as u32);
            return Err(runtime.throw(super::RESOURCES_NOT_FOUND, &message));
        }
    };
    typed_array(runtime, None, &items)
}

/// 테마를 이루는 스타일들에서 속성 하나를 찾는다. 나중에 입힌 스타일이 먼저이고, 스타일마다
/// 물려받은 스타일을 거슬러 올라간다. 안드로이드 자체의 스타일(번호가 0x01로 시작)은
/// 메아리에 없어서 거기서 끝난다.
fn theme_item(runtime: &Runtime, styles: &[u32], attribute: u32) -> Option<ResValue> {
    let resources = runtime.resources();
    for &style in styles.iter().rev() {
        let mut id = style;
        for _ in 0..64 {
            let Some(ResValue::Bag { parent, items }) = resources.get(id) else {
                break;
            };
            if let Some((_, value)) = items.iter().find(|(key, _)| *key == attribute) {
                return Some(value.clone());
            }
            if *parent == 0 {
                break;
            }
            id = *parent;
        }
    }
    // 앱의 스타일 어디에도 없으면, 폰에서는 맨 밑의 안드로이드 자체 테마가 답한다. 메아리에는
    // 그 테마가 없지만, 앱의 부품이 "있어야 한다"고 확인하는 값 몇 개는 여기서 답한다.
    PLATFORM_THEME
        .iter()
        .find(|(known, _)| *known == attribute)
        .map(|(_, value)| ResValue::Reference(*value))
}

/// 안드로이드 자체 테마가 정해 주는 값 가운데 메아리가 답하는 것: (속성 번호, 가리키는 리소스).
const PLATFORM_THEME: &[(u32, u32)] = &[
    // android:textAppearance → @android:style/TextAppearance.Material
    (0x0101_0034, 16974317),
];

/// 값 하나를 (값, 가리키던 리소스 번호)로. 테마 속성을 가리키는 값(`?attr/…`)은 테마에서
/// 찾아 바꾸고, 리소스를 가리키는 값은 그 리소스의 값으로 바꾼다.
pub(crate) fn through_theme(
    runtime: &Runtime,
    styles: &[u32],
    value: &ResValue,
) -> (Option<ResValue>, u32) {
    let mut value = value.clone();
    for _ in 0..16 {
        match value {
            ResValue::Other { data_type: 2, data } => match theme_item(runtime, styles, data) {
                Some(found) => value = found,
                None => return (None, 0),
            },
            ResValue::Reference(0) => return (None, 0),
            ResValue::Reference(id) => return (runtime.resources().resolve(id).cloned(), id),
            other => return (Some(other), 0),
        }
    }
    (None, 0)
}

/// 그 Context의 테마 객체 (자바의 `Themes`가 Context마다 하나씩 쥐고 있다).
fn theme_of(runtime: &mut Runtime, context: ObjRef) -> Result<Option<ObjRef>> {
    let theme = runtime.call(
        "Ldev/meari/android/Themes;",
        "of(Landroid/content/Context;)Landroid/content/res/Resources$Theme;",
        &[context.into()],
    )?;
    let Some(Value::Ref(Some(theme))) = theme else {
        return Ok(None);
    };
    runtime.call_virtual(
        theme,
        "attach(Landroid/content/Context;)V",
        &[context.into()],
    )?;
    Ok(Some(theme))
}

/// 그 Context에 입혀진 테마의 스타일들.
pub(crate) fn theme_styles(runtime: &mut Runtime, context: Option<ObjRef>) -> Result<Vec<u32>> {
    let Some(context) = context else {
        return Ok(Vec::new());
    };
    let Some(theme) = theme_of(runtime, context)? else {
        return Ok(Vec::new());
    };
    let styles = runtime.call_virtual(theme, "styles()[I", &[])?;
    Ok(match styles {
        Some(Value::Ref(array)) => ids_of(runtime, array),
        _ => Vec::new(),
    })
}

fn ids_of(runtime: &Runtime, array: Option<ObjRef>) -> Vec<u32> {
    match array.and_then(|array| runtime.array(array)) {
        Some(ArrayData::Int(ids)) => ids.iter().map(|id| *id as u32).collect(),
        _ => Vec::new(),
    }
}

/// 스타일 하나(와 물려받은 것들)에서 속성을 찾는다.
fn style_item(runtime: &Runtime, style: u32, attribute: u32) -> Option<ResValue> {
    if style == 0 {
        return None;
    }
    theme_item(runtime, &[style], attribute)
}

/// 글자 모양 묶음(`textAppearance` 스타일)에서 메아리가 그릴 줄 아는 것을 꺼낸다: (글자색, 글자
/// 크기). 값이 테마를 가리키면 그 Context의 테마에서 찾고, 상태별 색이면 평소의 색을 쓴다.
pub(crate) fn text_appearance(
    runtime: &mut Runtime,
    context: Option<ObjRef>,
    style: u32,
) -> Result<(Option<u32>, Option<i32>)> {
    if style == 0 {
        return Ok((None, None));
    }
    let styles = theme_styles(runtime, context)?;
    let (color, size) = appearance_items(runtime, style);
    let color = match color {
        Some(value) => text_color(runtime, &styles, &value)?,
        None => None,
    };
    let size = size
        .and_then(|value| through_theme(runtime, &styles, &value).0)
        .and_then(|value| super::inflate::pixels_of(&value))
        .map(|size| size.max(1));
    Ok((color, size))
}

/// 글자 모양 묶음과 물려받은 것들에서 (글자색, 글자 크기)로 적힌 값을 찾는다. 요즘 앱의 묶음은
/// 거의 안드로이드 자체의 묶음을 물려받기만 하므로, 거기에 닿으면 아래 표에서 찾는다.
fn appearance_items(runtime: &Runtime, style: u32) -> (Option<ResValue>, Option<ResValue>) {
    const ATTR_TEXT_SIZE: u32 = 0x0101_0095;
    const ATTR_TEXT_COLOR: u32 = 0x0101_0098;
    let resources = runtime.resources();
    let (mut color, mut size) = (None, None);
    let mut id = style;
    for _ in 0..64 {
        if id >> 24 == 0x01 {
            if let Some((_, points, tone)) = PLATFORM_TEXT.iter().find(|(known, ..)| *known == id) {
                size = size.or(Some(ResValue::Int(*points)));
                if *tone != 0 {
                    color = color.or(Some(ResValue::Other {
                        data_type: 2,
                        data: *tone,
                    }));
                }
            }
            break;
        }
        let Some(ResValue::Bag { parent, items }) = resources.get(id) else {
            break;
        };
        let own = |attribute: u32| {
            items
                .iter()
                .find(|(key, _)| *key == attribute)
                .map(|(_, value)| value.clone())
        };
        color = color.or_else(|| own(ATTR_TEXT_COLOR));
        size = size.or_else(|| own(ATTR_TEXT_SIZE));
        if *parent == 0 || (color.is_some() && size.is_some()) {
            break;
        }
        id = *parent;
    }
    (color, size)
}

/// 테마의 글자색 속성들: 보통 글자, 덜 중요한 글자, 바탕이 반대일 때의 글자.
const TONE_PRIMARY: u32 = 0x0101_0036;
const TONE_SECONDARY: u32 = 0x0101_0038;
const TONE_INVERSE: u32 = 0x0101_0039;

/// 안드로이드 자체의 글자 모양 묶음 (`android.R.style.TextAppearance…`): (번호, 글자 크기,
/// 글자색을 정하는 테마 속성). 크기는 머티리얼 디자인이 공개한 글자 크기 표의 값이다.
const PLATFORM_TEXT: &[(u32, i32, u32)] = &[
    (16973886, 16, 0),               // TextAppearance
    (16973890, 22, TONE_PRIMARY),    // Large
    (16973892, 18, TONE_SECONDARY),  // Medium
    (16973894, 14, TONE_SECONDARY),  // Small
    (16974255, 22, TONE_PRIMARY),    // DeviceDefault.Large
    (16974257, 18, TONE_SECONDARY),  // DeviceDefault.Medium
    (16974259, 14, TONE_SECONDARY),  // DeviceDefault.Small
    (16974317, 16, TONE_PRIMARY),    // Material
    (16974318, 14, TONE_PRIMARY),    // Button
    (16974319, 14, TONE_PRIMARY),    // Body2
    (16974320, 14, TONE_PRIMARY),    // Body1
    (16974321, 12, TONE_SECONDARY),  // Caption
    (16974322, 20, TONE_PRIMARY),    // DialogWindowTitle
    (16974323, 112, TONE_SECONDARY), // Display4
    (16974324, 56, TONE_SECONDARY),  // Display3
    (16974325, 45, TONE_SECONDARY),  // Display2
    (16974326, 34, TONE_SECONDARY),  // Display1
    (16974327, 24, TONE_PRIMARY),    // Headline
    (16974328, 16, TONE_INVERSE),    // Inverse
    (16974329, 22, TONE_PRIMARY),    // Large
    (16974330, 22, TONE_INVERSE),    // Large.Inverse
    (16974331, 18, TONE_SECONDARY),  // Medium
    (16974332, 18, TONE_INVERSE),    // Medium.Inverse
    (16974333, 16, TONE_PRIMARY),    // Menu
    (16974340, 14, TONE_SECONDARY),  // SearchResult.Subtitle
    (16974341, 18, TONE_PRIMARY),    // SearchResult.Title
    (16974342, 14, TONE_SECONDARY),  // Small
    (16974343, 14, TONE_INVERSE),    // Small.Inverse
    (16974344, 16, TONE_PRIMARY),    // Subhead
    (16974345, 20, TONE_PRIMARY),    // Title
    (16974346, 20, TONE_PRIMARY),    // WindowTitle
    (16974347, 16, TONE_PRIMARY),    // Widget
    (16974348, 14, TONE_PRIMARY),    // Widget.ActionBar.Menu
    (16974349, 16, TONE_SECONDARY),  // Widget.ActionBar.Subtitle
    (16974350, 16, TONE_INVERSE),    // Widget.ActionBar.Subtitle.Inverse
    (16974351, 20, TONE_PRIMARY),    // Widget.ActionBar.Title
    (16974352, 20, TONE_INVERSE),    // Widget.ActionBar.Title.Inverse
    (16974353, 16, TONE_SECONDARY),  // Widget.ActionMode.Subtitle
    (16974354, 16, TONE_INVERSE),    // Widget.ActionMode.Subtitle.Inverse
    (16974355, 20, TONE_PRIMARY),    // Widget.ActionMode.Title
    (16974356, 20, TONE_INVERSE),    // Widget.ActionMode.Title.Inverse
    (16974357, 14, TONE_PRIMARY),    // Widget.Button
    (16974359, 16, TONE_PRIMARY),    // Widget.DropDownItem
    (16974360, 16, TONE_PRIMARY),    // Widget.EditText
    (16974362, 16, TONE_PRIMARY),    // Widget.PopupMenu
    (16974363, 16, TONE_PRIMARY),    // Widget.PopupMenu.Large
    (16974364, 14, TONE_SECONDARY),  // Widget.PopupMenu.Small
    (16974365, 14, TONE_PRIMARY),    // Widget.TabWidget
    (16974366, 16, TONE_PRIMARY),    // Widget.TextView
    (16974367, 16, TONE_PRIMARY),    // Widget.TextView.PopupMenu
    (16974368, 16, TONE_PRIMARY),    // Widget.TextView.SpinnerItem
    (16974369, 16, TONE_SECONDARY),  // Widget.Toolbar.Subtitle
    (16974370, 20, TONE_PRIMARY),    // Widget.Toolbar.Title
];

/// 글자색으로 적힌 값을 색으로: 색 그대로이거나, 테마를 거치거나, 상태별 색의 평소 색.
pub(crate) fn text_color(
    runtime: &mut Runtime,
    styles: &[u32],
    value: &ResValue,
) -> Result<Option<u32>> {
    let (found, reference) = through_theme(runtime, styles, value);
    Ok(match found {
        Some(ResValue::Color(color)) => Some(color),
        Some(ResValue::String(path)) if path.starts_with("res/") && reference != 0 => {
            match default_color(runtime, reference as i32)? {
                Some(Value::Int(color)) if color != 0 => Some(color as u32),
                _ => None,
            }
        }
        _ => None,
    })
}

/// 값이 가리키는 스타일의 번호 (`@style/…`, 또는 테마를 거쳐 `?attr/…`).
fn style_of(runtime: &Runtime, styles: &[u32], value: &ResValue) -> u32 {
    let mut value = value.clone();
    for _ in 0..16 {
        match value {
            ResValue::Reference(id) => return id,
            ResValue::Other { data_type: 2, data } => match theme_item(runtime, styles, data) {
                Some(found) => value = found,
                None => return 0,
            },
            _ => return 0,
        }
    }
    0
}

/// `obtainStyledAttributes`: `wanted`(속성 번호들)의 값을 그 순서대로 찾는다. 폰에서처럼 찾는
/// 차례는 화면 XML의 속성 → XML의 `style` → 기본 스타일(테마 속성이 가리키는 것, 없으면
/// 번호로 준 것) → 테마다.
pub(crate) fn styled_attributes(
    runtime: &mut Runtime,
    context: Option<ObjRef>,
    styles: &[u32],
    attributes: Option<ObjRef>,
    default_attribute: u32,
    default_style: u32,
    wanted: Option<ObjRef>,
) -> Result<Option<Value>> {
    let wanted = ids_of(runtime, wanted);
    let from_xml: Option<Rc<Vec<Attribute>>> = match attributes {
        Some(attributes) => super::xml::attribute_list(runtime, attributes),
        None => None,
    };
    let raw = |value: &XmlValue| match value {
        XmlValue::Reference(target) => Some(ResValue::Reference(*target)),
        value => value_of(runtime, value),
    };
    let xml_style = from_xml
        .iter()
        .flat_map(|list| list.iter())
        .find(|attribute| attribute.name == "style" && attribute.namespace.is_none())
        .and_then(|attribute| raw(&attribute.value))
        .map_or(0, |value| style_of(runtime, styles, &value));
    let fallback = match theme_item(runtime, styles, default_attribute) {
        Some(value) if default_attribute != 0 => style_of(runtime, styles, &value),
        _ => default_style,
    };
    let items: Vec<_> = wanted
        .iter()
        .map(|id| {
            let found = from_xml
                .iter()
                .flat_map(|list| list.iter())
                .find(|attribute| attribute.resource_id == Some(*id))
                .and_then(|attribute| raw(&attribute.value))
                .or_else(|| style_item(runtime, xml_style, *id))
                .or_else(|| style_item(runtime, fallback, *id))
                .or_else(|| theme_item(runtime, styles, *id));
            match found {
                Some(value) => through_theme(runtime, styles, &value),
                None => (None, 0),
            }
        })
        .collect();
    typed_array(runtime, context, &items)
}

/// 테마에서 속성 하나를 찾아 `TypedValue`에 적는다 (`Theme.resolveAttribute`).
fn theme_value(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let styles = ids_of(runtime, reference(args, 0));
    let attribute = int(args, 1) as u32;
    let Some(out) = reference(args, 2) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "outValue == null"));
    };
    let resolve = int(args, 3) != 0;
    let Some(found) = theme_item(runtime, &styles, attribute) else {
        return Ok(Some(Value::Int(0)));
    };
    // 가리키는 것을 따라가지 않기로 했으면 가리키는 번호 그대로 적는다.
    let (value, id) = match (&found, resolve) {
        (ResValue::Reference(id), false) => (Some(found.clone()), *id),
        _ => through_theme(runtime, &styles, &found),
    };
    let found = fill_typed_value(runtime, out, value.as_ref(), id)?;
    Ok(Some(Value::Int(found as i32)))
}

/// 값 하나를 자바의 `TypedValue`에 적는다. 적을 수 없는 값이면 false.
fn fill_typed_value(
    runtime: &mut Runtime,
    out: ObjRef,
    value: Option<&ResValue>,
    id: u32,
) -> Result<bool> {
    let (kind, data, text) = match value {
        Some(ResValue::Reference(id)) => (1, *id as i32, None),
        Some(ResValue::String(text)) => (3, 0, Some(text.clone())),
        Some(ResValue::Float(number)) => (4, number.to_bits() as i32, None),
        Some(ResValue::Dimension { value, unit }) => {
            // 폰의 모양: 위 24비트가 숫자(여기서는 소수점 아래 8비트), 아래 4비트가 단위.
            let unit = match unit {
                meari_apk::resources::Unit::Px => 0,
                meari_apk::resources::Unit::Dp => 1,
                meari_apk::resources::Unit::Sp => 2,
                meari_apk::resources::Unit::Pt => 3,
                meari_apk::resources::Unit::In => 4,
                meari_apk::resources::Unit::Mm => 5,
            };
            let mantissa = (*value * 256.0).round() as i32;
            (5, (mantissa << 8) | (1 << 4) | unit, None)
        }
        Some(ResValue::Int(number)) => (0x10, *number, None),
        Some(ResValue::Bool(flag)) => (0x12, if *flag { -1 } else { 0 }, None),
        Some(ResValue::Color(color)) => (0x1c, *color as i32, None),
        // 묶음(스타일 등)은 번호로만 알려 준다.
        Some(ResValue::Bag { .. }) | None if id != 0 => (1, id as i32, None),
        _ => return Ok(false),
    };
    let text = match text {
        Some(text) => Some(runtime.new_string(&text)?),
        None => None,
    };
    runtime.call(
        "Landroid/util/TypedValue;",
        "fill(IILjava/lang/CharSequence;I)V",
        &[
            out.into(),
            Value::Int(kind),
            Value::Int(data),
            Value::Ref(text),
            Value::Int(id as i32),
        ],
    )?;
    Ok(true)
}

/// 리소스 번호로 그릴 것을 만든다 (자바의 `Host.drawable`).
fn drawable(runtime: &mut Runtime, context: Option<ObjRef>, id: u32) -> Result<Option<ObjRef>> {
    let made = runtime.call(
        HOST,
        "drawable(Landroid/content/Context;I)Landroid/graphics/drawable/Drawable;",
        &[Value::Ref(context), Value::Int(id as i32)],
    )?;
    Ok(match made {
        Some(Value::Ref(object)) => object,
        _ => None,
    })
}

/// 속성이나 자식 요소로 적힌 "그릴 것" 하나: `android:drawable`이 가리키는 리소스나 색,
/// 없으면 첫 자식 요소.
fn item_drawable(
    runtime: &mut Runtime,
    context: Option<ObjRef>,
    item: &Element,
    depth: usize,
) -> Result<Option<ObjRef>> {
    if let Some(attribute) = attribute(item, "drawable", ATTR_DRAWABLE) {
        if let XmlValue::Reference(id) = attribute.value {
            return drawable(runtime, context, id);
        }
        if let Some(color) = value_of(runtime, &attribute.value)
            .as_ref()
            .and_then(color_of)
        {
            return color_drawable(runtime, color);
        }
    }
    match item.children.first() {
        Some(child) => drawable_element(runtime, context, child, depth + 1),
        None => Ok(None),
    }
}

fn color_drawable(runtime: &mut Runtime, color: u32) -> Result<Option<ObjRef>> {
    let made = runtime.call(
        HOST,
        "colorDrawable(I)Landroid/graphics/drawable/Drawable;",
        &[Value::Int(color as i32)],
    )?;
    Ok(match made {
        Some(Value::Ref(object)) => object,
        _ => None,
    })
}

fn new_object(
    runtime: &mut Runtime,
    class: &str,
    constructor: &str,
    args: &[Value],
) -> Result<ObjRef> {
    let id = runtime.find_class(class)?;
    let object = runtime.new_object(id)?;
    let mut all = vec![Value::from(object)];
    all.extend_from_slice(args);
    runtime.call(class, &format!("<init>{constructor}"), &all)?;
    Ok(object)
}

fn int_array(runtime: &mut Runtime, values: &[i32]) -> Result<ObjRef> {
    let class = runtime.find_class("[I")?;
    let array = runtime.new_array(class, values.len() as i32)?;
    if let Some(ArrayData::Int(slots)) = runtime.array_mut(array) {
        slots.copy_from_slice(values);
    }
    Ok(array)
}

/// XML 요소 하나로 그릴 것을 만든다. 모르는 종류면 이름을 적어 두고 `None`.
fn drawable_element(
    runtime: &mut Runtime,
    context: Option<ObjRef>,
    element: &Element,
    depth: usize,
) -> Result<Option<ObjRef>> {
    if depth > MAX_DEPTH {
        return Err(
            ErrorKind::Unsupported("XML 그림의 요소가 너무 깊게 중첩되어 있습니다".into()).into(),
        );
    }
    match element.name.as_str() {
        "shape" => {
            let shape = attribute_int(runtime, element, "shape", ATTR_SHAPE).unwrap_or(0);
            let child = |name: &str| element.children.iter().find(|child| child.name == name);
            let solid = child("solid")
                .and_then(|solid| attribute_color(runtime, solid, "color", ATTR_COLOR));
            let gradient = child("gradient").and_then(|gradient| {
                let start = attribute_color(runtime, gradient, "startColor", ATTR_START_COLOR)?;
                let end = attribute_color(runtime, gradient, "endColor", ATTR_END_COLOR)?;
                let mut colors = vec![start as i32];
                if let Some(center) = attribute_color(runtime, gradient, "centerColor", 0) {
                    colors.push(center as i32);
                }
                colors.push(end as i32);
                let angle = attribute_int(runtime, gradient, "angle", ATTR_ANGLE).unwrap_or(0);
                Some((colors, angle))
            });
            let radius = child("corners")
                .and_then(|corners| attribute_pixels(runtime, corners, "radius", ATTR_RADIUS))
                .unwrap_or(0);
            let stroke = child("stroke").map(|stroke| {
                (
                    attribute_pixels(runtime, stroke, "width", ATTR_WIDTH).unwrap_or(0),
                    attribute_color(runtime, stroke, "color", ATTR_COLOR).unwrap_or(0),
                )
            });
            let size = child("size").map(|size| {
                (
                    attribute_pixels(runtime, size, "width", ATTR_WIDTH).unwrap_or(-1),
                    attribute_pixels(runtime, size, "height", ATTR_HEIGHT).unwrap_or(-1),
                )
            });
            let (colors, angle) = match gradient {
                Some((colors, angle)) => (Value::from(int_array(runtime, &colors)?), angle),
                None => (Value::NULL, 0),
            };
            let (stroke_width, stroke_color) = stroke.unwrap_or((0, 0));
            let (width, height) = size.unwrap_or((-1, -1));
            let made = runtime.call(
                HOST,
                "makeShape(IZI[IIFIIII)Landroid/graphics/drawable/Drawable;",
                &[
                    Value::Int(shape),
                    Value::Int(solid.is_some() as i32),
                    Value::Int(solid.unwrap_or(0) as i32),
                    colors,
                    Value::Int(angle),
                    Value::Float(radius as f32),
                    Value::Int(stroke_width),
                    Value::Int(stroke_color as i32),
                    Value::Int(width),
                    Value::Int(height),
                ],
            )?;
            let made = match made {
                Some(Value::Ref(Some(object))) => object,
                _ => return Ok(None),
            };
            // 모서리마다 다른 둥글기: 왼쪽 위, 오른쪽 위, 오른쪽 아래, 왼쪽 아래.
            if let Some(corners) = child("corners") {
                let names = [
                    ("topLeftRadius", ATTR_RADIUS + 1),
                    ("topRightRadius", ATTR_RADIUS + 2),
                    ("bottomRightRadius", ATTR_RADIUS + 4),
                    ("bottomLeftRadius", ATTR_RADIUS + 3),
                ];
                let each: Vec<Option<i32>> = names
                    .iter()
                    .map(|(name, id)| attribute_pixels(runtime, corners, name, *id))
                    .collect();
                if each.iter().any(Option::is_some) {
                    let class = runtime.find_class("[F")?;
                    let array = runtime.new_array(class, 8)?;
                    if let Some(ArrayData::Float(slots)) = runtime.array_mut(array) {
                        for (at, corner) in each.iter().enumerate() {
                            let value = corner.unwrap_or(radius) as f32;
                            slots[at * 2] = value;
                            slots[at * 2 + 1] = value;
                        }
                    }
                    runtime.call_virtual(made, "setCornerRadii([F)V", &[array.into()])?;
                }
            }
            Ok(Some(made))
        }
        "vector" => vector(runtime, element).map(Some),
        // 움직이는 벡터 그림: 움직임은 없고 바탕 그림(drawable 속성)만 그린다.
        "animated-vector" => {
            runtime.notice("<animated-vector> (움직이지 않는 그림으로 보임)");
            item_drawable(runtime, context, element, depth)
        }
        "selector" => {
            let list = new_object(
                runtime,
                "Landroid/graphics/drawable/StateListDrawable;",
                "()V",
                &[],
            )?;
            for item in element.children.iter().filter(|child| child.name == "item") {
                // 조건: 이름이 state_로 시작하는 속성들. 거짓이면 번호에 음수를 붙인다.
                let states: Vec<i32> = item
                    .attributes
                    .iter()
                    .filter(|attribute| attribute.name.starts_with("state_"))
                    .map(|attribute| {
                        let id = attribute.resource_id.unwrap_or(1) as i32;
                        match attribute.value {
                            XmlValue::Bool(false) => -id,
                            _ => id,
                        }
                    })
                    .collect();
                let Some(shown) = item_drawable(runtime, context, item, depth)? else {
                    continue;
                };
                let states = int_array(runtime, &states)?;
                runtime.call_virtual(
                    list,
                    "addState([ILandroid/graphics/drawable/Drawable;)V",
                    &[states.into(), shown.into()],
                )?;
            }
            Ok(Some(list))
        }
        "layer-list" | "inset" | "transition" => {
            // <inset>은 장 하나짜리 겹침과 같다: 자신의 속성이 그 장의 들여 그리기다.
            let items: Vec<&Element> = match element.name.as_str() {
                "inset" => vec![element],
                _ => element
                    .children
                    .iter()
                    .filter(|child| child.name == "item")
                    .collect(),
            };
            let mut layers = Vec::new();
            for item in items {
                if let Some(layer) = item_drawable(runtime, context, item, depth)? {
                    let inset = |name: &str, at: u32| {
                        attribute_pixels(runtime, item, name, ATTR_LEFT + at)
                            .or_else(|| {
                                let name =
                                    format!("inset{}{}", name[..1].to_uppercase(), &name[1..]);
                                attribute_pixels(runtime, item, &name, 0)
                            })
                            .unwrap_or(0)
                    };
                    let insets = [
                        inset("left", 0),
                        inset("top", 1),
                        inset("right", 2),
                        inset("bottom", 3),
                    ];
                    // 장의 크기와 놓을 자리 (안드로이드 6.0부터).
                    let size = (
                        attribute_pixels(runtime, item, "width", ATTR_WIDTH).unwrap_or(-1),
                        attribute_pixels(runtime, item, "height", ATTR_HEIGHT).unwrap_or(-1),
                    );
                    let gravity =
                        attribute_int(runtime, item, "gravity", ATTR_GRAVITY).unwrap_or(0);
                    let id = match attribute(item, "id", ATTR_ID).map(|a| &a.value) {
                        Some(XmlValue::Reference(id)) => *id as i32,
                        _ => 0,
                    };
                    layers.push((layer, insets, size, gravity, id));
                }
            }
            let class = runtime.find_class(&format!("[{DRAWABLE}"))?;
            let array = runtime.new_array(class, layers.len() as i32)?;
            if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
                for (at, (layer, ..)) in layers.iter().enumerate() {
                    slots[at] = Some(*layer);
                }
            }
            let made = new_object(
                runtime,
                "Landroid/graphics/drawable/LayerDrawable;",
                "([Landroid/graphics/drawable/Drawable;)V",
                &[array.into()],
            )?;
            for (at, (_, insets, size, gravity, id)) in layers.iter().enumerate() {
                let index = Value::Int(at as i32);
                if *id != 0 {
                    // 장의 번호: 앱이 장 하나를 번호로 찾는다 (findDrawableByLayerId).
                    runtime.call_virtual(made, "setId(II)V", &[index, Value::Int(*id)])?;
                }
                let mut args = vec![index];
                args.extend(insets.iter().map(|inset| Value::Int(*inset)));
                runtime.call_virtual(made, "setLayerInset(IIIII)V", &args)?;
                if *size != (-1, -1) {
                    let args = [index, Value::Int(size.0), Value::Int(size.1)];
                    runtime.call_virtual(made, "setLayerSize(III)V", &args)?;
                }
                if *gravity != 0 {
                    let args = [index, Value::Int(*gravity)];
                    runtime.call_virtual(made, "setLayerGravity(II)V", &args)?;
                }
            }
            Ok(Some(made))
        }
        // 단계에 따라 줄여 그리기·잘라 그리기: 단계는 없고 안의 것을 온전히 그린다.
        "scale" | "clip" => item_drawable(runtime, context, element, depth),
        "rotate" => {
            // 돌려 그리기: 안의 것은 drawable 속성이나 자식 요소다.
            let Some(inner) = item_drawable(runtime, context, element, depth)? else {
                return Ok(None);
            };
            let degrees = |name: &str| {
                attribute_float(runtime, element, name, 0)
                    .filter(|value| value.is_finite())
                    .unwrap_or(0.0)
            };
            let (from, to) = (degrees("fromDegrees"), degrees("toDegrees"));
            let made = new_object(
                runtime,
                "Landroid/graphics/drawable/RotateDrawable;",
                "(Landroid/graphics/drawable/Drawable;FF)V",
                &[inner.into(), Value::Float(from), Value::Float(to)],
            )?;
            Ok(Some(made))
        }
        "bitmap" | "nine-patch" => match attribute(element, "src", ATTR_SRC).map(|a| &a.value) {
            Some(XmlValue::Reference(id)) => drawable(runtime, context, *id),
            _ => Ok(None),
        },
        "color" => match attribute_color(runtime, element, "color", ATTR_COLOR) {
            Some(color) => color_drawable(runtime, color),
            None => Ok(None),
        },
        // 눌렀을 때 퍼지는 물결: 물결은 그리지 않고 바탕에 깔린 것만 그린다.
        "ripple" => match element.children.iter().find(|child| child.name == "item") {
            Some(item) => item_drawable(runtime, context, item, depth),
            None => Ok(None),
        },
        other => {
            runtime.notice(format!("XML 그림의 <{other}>"));
            Ok(None)
        }
    }
}

fn attribute_float(runtime: &Runtime, element: &Element, name: &str, id: u32) -> Option<f32> {
    match attribute_value(runtime, element, name, id)? {
        ResValue::Float(number) => Some(number),
        ResValue::Int(number) => Some(number as f32),
        value @ ResValue::Dimension { .. } => pixels_of(&value).map(|px| px as f32),
        _ => None,
    }
}

/// 두 변환을 잇는다: `inner`를 먼저 하고 `outer`를 한다. 변환은 (a, b, c, d, e, f)로
/// x' = a·x + c·y + e, y' = b·x + d·y + f.
fn compose(outer: [f32; 6], inner: [f32; 6]) -> [f32; 6] {
    [
        outer[0] * inner[0] + outer[2] * inner[1],
        outer[1] * inner[0] + outer[3] * inner[1],
        outer[0] * inner[2] + outer[2] * inner[3],
        outer[1] * inner[2] + outer[3] * inner[3],
        outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
        outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
    ]
}

/// `<vector>`: 선과 굽은 선으로 적힌 그림.
fn vector(runtime: &mut Runtime, element: &Element) -> Result<ObjRef> {
    let width = attribute_pixels(runtime, element, "width", ATTR_WIDTH).unwrap_or(24);
    let height = attribute_pixels(runtime, element, "height", ATTR_HEIGHT).unwrap_or(24);
    let viewport = (
        attribute_float(runtime, element, "viewportWidth", 0x0101_0402).unwrap_or(width as f32),
        attribute_float(runtime, element, "viewportHeight", 0x0101_0403).unwrap_or(height as f32),
    );
    let made = new_object(
        runtime,
        "Landroid/graphics/drawable/VectorDrawable;",
        "(IIFF)V",
        &[
            Value::Int(width),
            Value::Int(height),
            Value::Float(viewport.0),
            Value::Float(viewport.1),
        ],
    )?;
    const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    vector_children(runtime, made, element, IDENTITY, 0)?;
    Ok(made)
}

fn vector_children(
    runtime: &mut Runtime,
    vector: ObjRef,
    parent: &Element,
    matrix: [f32; 6],
    depth: usize,
) -> Result<()> {
    if depth > MAX_DEPTH {
        let what = "XML 그림의 묶음이 너무 깊게 중첩되어 있습니다";
        return Err(ErrorKind::Unsupported(what.into()).into());
    }
    for child in &parent.children {
        match child.name.as_str() {
            "group" => {
                let number = |runtime: &Runtime, name: &str, id: u32, default: f32| {
                    attribute_float(runtime, child, name, id).unwrap_or(default)
                };
                let pivot = (
                    number(runtime, "pivotX", 0x0101_01b5, 0.0),
                    number(runtime, "pivotY", 0x0101_01b6, 0.0),
                );
                let scale = (
                    number(runtime, "scaleX", 0x0101_0324, 1.0),
                    number(runtime, "scaleY", 0x0101_0325, 1.0),
                );
                let turn = number(runtime, "rotation", 0x0101_0326, 0.0).to_radians();
                let shift = (
                    number(runtime, "translateX", 0x0101_045a, 0.0),
                    number(runtime, "translateY", 0x0101_045b, 0.0),
                );
                // 중심점을 원점으로 옮기고, 늘이고, 돌리고, 제자리로 돌려놓으며 옮긴다.
                let (sin, cos) = turn.sin_cos();
                let local = compose(
                    [1.0, 0.0, 0.0, 1.0, shift.0 + pivot.0, shift.1 + pivot.1],
                    compose(
                        [cos, sin, -sin, cos, 0.0, 0.0],
                        compose(
                            [scale.0, 0.0, 0.0, scale.1, 0.0, 0.0],
                            [1.0, 0.0, 0.0, 1.0, -pivot.0, -pivot.1],
                        ),
                    ),
                );
                vector_children(runtime, vector, child, compose(matrix, local), depth + 1)?;
            }
            "path" => {
                let Some(ResValue::String(data)) =
                    attribute_value(runtime, child, "pathData", 0x0101_0405)
                else {
                    continue;
                };
                let faded = |color: Option<u32>, alpha: Option<f32>| {
                    let color = color.unwrap_or(0);
                    let alpha = alpha.unwrap_or(1.0).clamp(0.0, 1.0);
                    let faded = ((color >> 24) as f32 * alpha).round() as u32;
                    (color & 0x00FF_FFFF) | (faded << 24)
                };
                let fill = faded(
                    attribute_color(runtime, child, "fillColor", 0x0101_0404),
                    attribute_float(runtime, child, "fillAlpha", 0x0101_04cc),
                );
                let stroke = faded(
                    attribute_color(runtime, child, "strokeColor", 0x0101_0406),
                    attribute_float(runtime, child, "strokeAlpha", 0x0101_04cb),
                );
                let stroke_width =
                    attribute_float(runtime, child, "strokeWidth", 0x0101_0407).unwrap_or(0.0);
                let even_odd = attribute_int(runtime, child, "fillType", 0x0101_051e) == Some(1);
                let data = runtime.new_string(&data)?;
                let class = runtime.find_class("[F")?;
                let array = runtime.new_array(class, 6)?;
                if let Some(ArrayData::Float(slots)) = runtime.array_mut(array) {
                    slots.copy_from_slice(&matrix);
                }
                runtime.call_virtual(
                    vector,
                    "addPath(Ljava/lang/String;IIFZ[F)V",
                    &[
                        data.into(),
                        Value::Int(fill as i32),
                        Value::Int(stroke as i32),
                        Value::Float(stroke_width),
                        Value::Int(even_odd as i32),
                        array.into(),
                    ],
                )?;
            }
            other => runtime.notice(format!("XML 그림(vector)의 <{other}>")),
        }
    }
    Ok(())
}

/// 메뉴 XML의 항목들을 `menu`에 넣는다.
fn menu_items(
    runtime: &mut Runtime,
    element: &Element,
    menu: ObjRef,
    group: i32,
    depth: usize,
) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(ErrorKind::Unsupported("메뉴 XML이 너무 깊게 중첩되어 있습니다".into()).into());
    }
    for child in &element.children {
        let id = match attribute(child, "id", ATTR_ID).map(|a| &a.value) {
            Some(XmlValue::Reference(id)) => *id as i32,
            _ => 0,
        };
        match child.name.as_str() {
            "group" => {
                menu_items(runtime, child, menu, id, depth + 1)?;
                let behavior =
                    attribute_int(runtime, child, "checkableBehavior", ATTR_CHECKABLE_BEHAVIOR);
                if let Some(behavior @ 1..=2) = behavior {
                    runtime.call_virtual(
                        menu,
                        "setGroupCheckable(IZZ)V",
                        &[
                            Value::Int(id),
                            Value::Int(1),
                            Value::Int((behavior == 2) as i32),
                        ],
                    )?;
                }
            }
            "item" => {
                let title = match attribute_value(runtime, child, "title", ATTR_TITLE) {
                    Some(ResValue::String(title)) => title,
                    _ => String::new(),
                };
                let order =
                    attribute_int(runtime, child, "orderInCategory", ATTR_ORDER_IN_CATEGORY)
                        .unwrap_or(0);
                let title = runtime.new_string(&title)?;
                let args = [
                    Value::Int(group),
                    Value::Int(id),
                    Value::Int(order),
                    title.into(),
                ];
                if let Some(inner) = child.children.iter().find(|inner| inner.name == "menu") {
                    let key = "addSubMenu(IIILjava/lang/CharSequence;)Landroid/view/SubMenu;";
                    if let Some(Value::Ref(Some(sub))) = runtime.call_virtual(menu, key, &args)? {
                        menu_items(runtime, inner, sub, 0, depth + 1)?;
                    }
                    continue;
                }
                let key = "add(IIILjava/lang/CharSequence;)Landroid/view/MenuItem;";
                let Some(Value::Ref(Some(item))) = runtime.call_virtual(menu, key, &args)? else {
                    continue;
                };
                for (name, attr, setter) in [
                    (
                        "visible",
                        ATTR_VISIBLE,
                        "setVisible(Z)Landroid/view/MenuItem;",
                    ),
                    (
                        "enabled",
                        ATTR_ENABLED,
                        "setEnabled(Z)Landroid/view/MenuItem;",
                    ),
                    (
                        "checkable",
                        ATTR_CHECKABLE,
                        "setCheckable(Z)Landroid/view/MenuItem;",
                    ),
                    (
                        "checked",
                        ATTR_CHECKED,
                        "setChecked(Z)Landroid/view/MenuItem;",
                    ),
                ] {
                    if let Some(flag) = attribute_bool(runtime, child, name, attr) {
                        runtime.call_virtual(item, setter, &[Value::Int(flag as i32)])?;
                    }
                }
                // 항목의 그림은 보여 주지 않는다.
                let _ = ATTR_ICON;
            }
            other => runtime.notice(format!("메뉴 XML의 <{other}>")),
        }
    }
    Ok(())
}

/// `Host`의 정적 메서드를 인자 그대로 부른다.
fn host(runtime: &mut Runtime, key: &str, args: &[Value]) -> Result<Option<Value>> {
    runtime.call(HOST, key, args)
}

fn not_found(runtime: &mut Runtime, id: i32) -> crate::Error {
    let message = format!("Resource ID #0x{:x}", id as u32);
    runtime.throw(super::RESOURCES_NOT_FOUND, &message)
}

/// 크기 리소스를 픽셀로.
fn dimension(runtime: &mut Runtime, id: i32) -> Result<i32> {
    let value = super::resource(runtime, id)?;
    match pixels_of(&value) {
        Some(px) => Ok(px),
        None => Err(super::wrong_resource(runtime, id, "크기")),
    }
}

/// 서식이 든 글자 리소스에 값을 채운다 (`getString(id, 값들)`).
fn formatted(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let id = int(args, 1);
    let text = match super::resource(runtime, id)? {
        ResValue::String(text) => text,
        _ => return Err(super::wrong_resource(runtime, id, "글자")),
    };
    let text = runtime.new_string(&text)?;
    host(
        runtime,
        "format(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
        &[text.into(), args[2]],
    )
}

/// 묶음(배열) 리소스의 항목들.
fn bag(runtime: &mut Runtime, id: i32, what: &str) -> Result<Vec<(u32, ResValue)>> {
    let resources = runtime.resources();
    match resources.get(id as u32) {
        Some(ResValue::Bag { items, .. }) => Ok(items.clone()),
        Some(_) => Err(super::wrong_resource(runtime, id, what)),
        None => Err(not_found(runtime, id)),
    }
}

fn drawable_method(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let made = drawable(runtime, None, int(args, 1) as u32)?;
    Ok(Some(Value::Ref(made)))
}

fn text_array(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let items = bag(runtime, int(args, 1), "글자 배열")?;
    let texts = super::inflate::bag_texts(runtime, &items);
    Ok(Some(super::string_array(runtime, &texts)?.into()))
}

/// 수에 따라 달라지는 글자(복수형)를 고른다. 언어별 규칙은 보지 않고, 하나일 때와
/// 그 밖으로만 나눈다.
fn quantity_text(runtime: &mut Runtime, args: &[Value]) -> Result<String> {
    const OTHER: u32 = 0x0100_0004;
    const ONE: u32 = 0x0100_0006;
    let items = bag(runtime, int(args, 1), "복수형 글자")?;
    let pick = |key: u32| items.iter().find(|(item, _)| *item == key);
    let wanted = if int(args, 2) == 1 { ONE } else { OTHER };
    let chosen = pick(wanted).or_else(|| pick(OTHER)).or(items.first());
    Ok(match chosen {
        Some((_, value)) => super::inflate::bag_texts(runtime, &[(0, value.clone())])
            .pop()
            .unwrap_or_default(),
        None => String::new(),
    })
}

/// `Resources`에 더 다는 메서드들.
pub(crate) fn resources_methods(class: NativeClass) -> NativeClass {
    class
        .static_method(
            "getSystem",
            "()Landroid/content/res/Resources;",
            |runtime, _| {
                let class = runtime.find_class(super::RESOURCES)?;
                Ok(Some(runtime.new_object(class)?.into()))
            },
        )
        .method(
            "getString",
            "(I[Ljava/lang/Object;)Ljava/lang/String;",
            formatted,
        )
        .method(
            "getDrawable",
            "(I)Landroid/graphics/drawable/Drawable;",
            drawable_method,
        )
        .method(
            "getDrawable",
            "(ILandroid/content/res/Resources$Theme;)Landroid/graphics/drawable/Drawable;",
            drawable_method,
        )
        .method(
            "obtainTypedArray",
            "(I)Landroid/content/res/TypedArray;",
            |runtime, args| resource_array(runtime, int(args, 1)),
        )
        // 설정(언어 등)을 바꾸라는 말: 메아리의 리소스는 설정에 따라 달라지지 않는다.
        .method(
            "updateConfiguration",
            "(Landroid/content/res/Configuration;Landroid/util/DisplayMetrics;)V",
            |runtime, _| {
                runtime.notice("Resources.updateConfiguration");
                Ok(None)
            },
        )
        .method(
            "getConfiguration",
            "()Landroid/content/res/Configuration;",
            |runtime, _| {
                let made = new_object(runtime, "Landroid/content/res/Configuration;", "()V", &[])?;
                Ok(Some(made.into()))
            },
        )
        // 리소스 하나의 값을 TypedValue에 적는다. 테마 없이 찾으므로 스타일 하나짜리 테마에서
        // 찾는 것과 같은 길을 쓴다.
        .method(
            "getValue",
            "(ILandroid/util/TypedValue;Z)V",
            |runtime, args| {
                let id = int(args, 1);
                let Some(out) = reference(args, 2) else {
                    return Err(runtime.throw(NULL_POINTER_EXCEPTION, "outValue == null"));
                };
                // 안드로이드 자체의 그림은 메아리에 없다: 그림 파일을 가리키는 값인 것처럼 답하고
                // (앱의 부품이 종류를 보려고 먼저 묻는다), 그림을 달라고 하면 null을 준다.
                if (id as u32) >> 16 == 0x0108 && runtime.resources().resolve(id as u32).is_none() {
                    let path =
                        ResValue::String(format!("res/drawable/android_{:04x}.png", id & 0xffff));
                    fill_typed_value(runtime, out, Some(&path), id as u32)?;
                    return Ok(None);
                }
                super::resource(runtime, id)?;
                let value = ResValue::Reference(id as u32);
                let found = if int(args, 3) != 0 {
                    through_theme(runtime, &[], &value)
                } else {
                    match runtime.resources().get(id as u32) {
                        Some(ResValue::Reference(next)) => {
                            (Some(ResValue::Reference(*next)), *next)
                        }
                        _ => through_theme(runtime, &[], &value),
                    }
                };
                if !fill_typed_value(runtime, out, found.0.as_ref(), found.1)? {
                    return Err(super::wrong_resource(runtime, id, "값 하나"));
                }
                Ok(None)
            },
        )
        .method("getDimension", "(I)F", |runtime, args| {
            Ok(Some(Value::Float(dimension(runtime, int(args, 1))? as f32)))
        })
        .method("getDimensionPixelSize", "(I)I", |runtime, args| {
            Ok(Some(Value::Int(dimension(runtime, int(args, 1))?)))
        })
        .method("getDimensionPixelOffset", "(I)I", |runtime, args| {
            Ok(Some(Value::Int(dimension(runtime, int(args, 1))?)))
        })
        .method("getIntArray", "(I)[I", |runtime, args| {
            let items = bag(runtime, int(args, 1), "정수 배열")?;
            let numbers: Vec<i32> = items
                .iter()
                .map(|(_, value)| match entry(runtime, value).0 {
                    Some(ResValue::Int(number)) => number,
                    Some(ResValue::Color(color)) => color as i32,
                    _ => 0,
                })
                .collect();
            Ok(Some(int_array(runtime, &numbers)?.into()))
        })
        .method("getTextArray", "(I)[Ljava/lang/CharSequence;", text_array)
        .method(
            "getQuantityString",
            "(II)Ljava/lang/String;",
            |runtime, args| {
                let text = quantity_text(runtime, args)?;
                Ok(Some(runtime.new_string(&text)?.into()))
            },
        )
        .method(
            "getQuantityString",
            "(II[Ljava/lang/Object;)Ljava/lang/String;",
            |runtime, args| {
                let text = quantity_text(runtime, args)?;
                let text = runtime.new_string(&text)?;
                host(
                    runtime,
                    "format(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
                    &[text.into(), args[3]],
                )
            },
        )
        .method(
            "openRawResource",
            "(I)Ljava/io/InputStream;",
            |runtime, args| host(runtime, "openRaw(I)Ljava/io/InputStream;", &[args[1]]),
        )
        .method(
            "openRawResourceFd",
            "(I)Landroid/content/res/AssetFileDescriptor;",
            |runtime, args| {
                host(
                    runtime,
                    "openRawFd(I)Landroid/content/res/AssetFileDescriptor;",
                    &[args[1]],
                )
            },
        )
        .method(
            "getAssets",
            "()Landroid/content/res/AssetManager;",
            |runtime, _| {
                let made = new_object(runtime, "Landroid/content/res/AssetManager;", "()V", &[])?;
                Ok(Some(made.into()))
            },
        )
        .method(
            "getColorStateList",
            "(I)Landroid/content/res/ColorStateList;",
            |runtime, args| {
                let id = int(args, 1);
                match super::resource(runtime, id)? {
                    ResValue::Color(color) => host(
                        runtime,
                        "colors(I)Landroid/content/res/ColorStateList;",
                        &[Value::Int(color as i32)],
                    ),
                    _ => color_states(runtime, id),
                }
            },
        )
        .method(
            "getIdentifier",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
            |runtime, args| {
                let name = text_argument(runtime, args, 1).unwrap_or_default();
                let kind = text_argument(runtime, args, 2);
                // 이름은 "종류/이름"이나 "패키지:종류/이름"으로도 올 수 있다.
                let name = name.rsplit(':').next().unwrap_or_default().to_string();
                let (kind, name) = match name.split_once('/') {
                    Some((kind, name)) => (kind.to_string(), name.to_string()),
                    None => (kind.unwrap_or_default(), name),
                };
                let mut id = runtime.resources().find(&kind, &name).unwrap_or(0) as i32;
                // 안드로이드 자체의 것 가운데 앱이 이름으로 찾는 것: 화면 위쪽의 띠.
                let package = text_argument(runtime, args, 3).unwrap_or_default();
                if id == 0 && package == "android" && kind == "id" && name == "action_bar" {
                    id = super::ACTION_BAR_ID;
                }
                Ok(Some(Value::Int(id)))
            },
        )
        .method(
            "getResourceEntryName",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let id = int(args, 1);
                match runtime
                    .resources()
                    .name(id as u32)
                    .map(|(_, name)| name.to_string())
                {
                    Some(name) => Ok(Some(runtime.new_string(&name)?.into())),
                    None => Err(not_found(runtime, id)),
                }
            },
        )
        .method(
            "getResourceTypeName",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let id = int(args, 1);
                match runtime
                    .resources()
                    .name(id as u32)
                    .map(|(kind, _)| kind.to_string())
                {
                    Some(kind) => Ok(Some(runtime.new_string(&kind)?.into())),
                    None => Err(not_found(runtime, id)),
                }
            },
        )
        .method(
            "getResourcePackageName",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let id = int(args, 1);
                if runtime.resources().name(id as u32).is_none() {
                    return Err(not_found(runtime, id));
                }
                let package = runtime.package().unwrap_or("app").to_string();
                Ok(Some(runtime.new_string(&package)?.into()))
            },
        )
        .method(
            "getResourceName",
            "(I)Ljava/lang/String;",
            |runtime, args| {
                let id = int(args, 1);
                let package = runtime.package().unwrap_or("app").to_string();
                let name = runtime
                    .resources()
                    .name(id as u32)
                    .map(|(kind, name)| format!("{package}:{kind}/{name}"));
                match name {
                    Some(name) => Ok(Some(runtime.new_string(&name)?.into())),
                    None => Err(not_found(runtime, id)),
                }
            },
        )
}

/// 앱 전체에 하나 있는 객체. 매니페스트에 클래스가 없으면 빈 `Application`을 만든다.
pub(crate) fn application(runtime: &mut Runtime) -> Result<ObjRef> {
    if let Some(application) = runtime.application {
        return Ok(application);
    }
    let made = new_object(runtime, "Landroid/app/Application;", "()V", &[])?;
    runtime.application = Some(made);
    Ok(made)
}

/// 매니페스트에 적힌 앱 클래스를 만들고 `onCreate`를 부른다 (첫 화면보다 먼저).
///
/// 그 사이에 폰에서처럼 매니페스트의 자료 창구(`<provider>`)들을 만들어 연다: 앱의 부품들이
/// 이 창구를 "앱이 켜질 때 한 번 불리는 곳"으로 쓴다 (AndroidX의 시작 준비 등). 앱 클래스가
/// 없는 앱(`descriptor`가 `None`)도 창구는 연다.
pub(crate) fn start_application(runtime: &mut Runtime, descriptor: Option<&str>) -> Result<()> {
    if let Some(descriptor) = descriptor {
        let class = runtime.find_class(descriptor)?;
        let base = runtime.find_class("Landroid/app/Application;")?;
        if !runtime.is_subclass(class, base) {
            return Err(ErrorKind::Apk(format!(
                "매니페스트의 앱 클래스 {descriptor}가 android.app.Application을 상속하지 않습니다"
            ))
            .into());
        }
        let made = new_object(runtime, descriptor, "()V", &[])?;
        runtime.application = Some(made);
    }
    if !runtime.providers.is_empty() {
        // 창구는 앱 전체의 Context를 받는다: 앱 클래스를 따로 두지 않은 앱이면 기본 것을 만든다.
        application(runtime)?;
        runtime.call(
            "Landroid/content/ContentResolver;",
            "startProviders()V",
            &[],
        )?;
    }
    if descriptor.is_some() {
        let made = application(runtime)?;
        runtime.call_virtual(made, "onCreate()V", &[])?;
    }
    Ok(())
}

fn styled(
    runtime: &mut Runtime,
    args: &[Value],
    attributes: Option<usize>,
    wanted: usize,
    default_attribute: Option<usize>,
    default_style: Option<usize>,
) -> Result<Option<Value>> {
    let context = reference(args, 0);
    let styles = theme_styles(runtime, context)?;
    styled_attributes(
        runtime,
        context,
        &styles,
        attributes.and_then(|at| reference(args, at)),
        default_attribute.map_or(0, |at| int(args, at) as u32),
        default_style.map_or(0, |at| int(args, at) as u32),
        reference(args, wanted),
    )
}

/// `Context`에 더 다는 메서드들.
pub(crate) fn context_methods(class: NativeClass) -> NativeClass {
    let class = class
        .method("<init>", "()V", |_, _| Ok(None))
        .method(
            "getString",
            "(I[Ljava/lang/Object;)Ljava/lang/String;",
            formatted,
        )
        .method(
            "getApplicationContext",
            "()Landroid/content/Context;",
            |runtime, _| Ok(Some(application(runtime)?.into())),
        )
        // 폰을 풀기 전에도 쓸 수 있는 저장소를 보는 Context. 메아리에는 그런 구분이 없다.
        .method(
            "createDeviceProtectedStorageContext",
            "()Landroid/content/Context;",
            |_, args| Ok(Some(args[0])),
        )
        .method("isDeviceProtectedStorage", "()Z", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method(
            "getAssets",
            "()Landroid/content/res/AssetManager;",
            |runtime, _| {
                let made = new_object(runtime, "Landroid/content/res/AssetManager;", "()V", &[])?;
                Ok(Some(made.into()))
            },
        )
        .method("getColor", "(I)I", |runtime, args| {
            let id = int(args, 1);
            match super::resource(runtime, id)? {
                ResValue::Color(color) => Ok(Some(Value::Int(color as i32))),
                _ => default_color(runtime, id),
            }
        })
        .method(
            "getDrawable",
            "(I)Landroid/graphics/drawable/Drawable;",
            |runtime, args| {
                let made = drawable(runtime, reference(args, 0), int(args, 1) as u32)?;
                Ok(Some(Value::Ref(made)))
            },
        )
        .method(
            "obtainStyledAttributes",
            "([I)Landroid/content/res/TypedArray;",
            |runtime, args| styled(runtime, args, None, 1, None, None),
        )
        .method(
            "obtainStyledAttributes",
            "(I[I)Landroid/content/res/TypedArray;",
            |runtime, args| styled(runtime, args, None, 2, None, Some(1)),
        )
        .method(
            "obtainStyledAttributes",
            "(Landroid/util/AttributeSet;[I)Landroid/content/res/TypedArray;",
            |runtime, args| styled(runtime, args, Some(1), 2, None, None),
        )
        .method(
            "obtainStyledAttributes",
            "(Landroid/util/AttributeSet;[III)Landroid/content/res/TypedArray;",
            |runtime, args| styled(runtime, args, Some(1), 2, Some(3), Some(4)),
        )
        .method(
            "getPackageManager",
            "()Landroid/content/pm/PackageManager;",
            |runtime, _| {
                let made = new_object(runtime, "Landroid/content/pm/PackageManager;", "()V", &[])?;
                Ok(Some(made.into()))
            },
        )
        .method("getMainLooper", "()Landroid/os/Looper;", |runtime, _| {
            runtime.call(
                "Landroid/os/Looper;",
                "getMainLooper()Landroid/os/Looper;",
                &[],
            )
        })
        // 공유 저장소가 여럿일 때의 이 앱 자리들: 메아리에는 하나뿐이다.
        .method(
            "getExternalFilesDirs",
            "(Ljava/lang/String;)[Ljava/io/File;",
            |runtime, args| {
                let one = runtime.call_virtual(
                    crate::native::this(args),
                    "getExternalFilesDir(Ljava/lang/String;)Ljava/io/File;",
                    &[args[1]],
                )?;
                let files = runtime.find_class("[Ljava/io/File;")?;
                let array = runtime.new_array(files, 1)?;
                if let (Some(ArrayData::Ref(slots)), Some(Value::Ref(file))) =
                    (runtime.array_mut(array), one)
                {
                    slots[0] = file;
                }
                Ok(Some(array.into()))
            },
        )
        // 공유 저장소 안의 이 앱 자리: 폰과 같은 경로(Android/data/<패키지>/…)다.
        .method(
            "getExternalFilesDir",
            "(Ljava/lang/String;)Ljava/io/File;",
            |runtime, args| {
                let package = super::package(runtime)?;
                let mut sub = format!("Android/data/{package}/files");
                if let Some(kind) = reference(args, 1).and_then(|kind| runtime.string_value(kind)) {
                    sub = format!("{sub}/{kind}");
                }
                super::shared_dir(runtime, &sub, "Context.getExternalFilesDir")
            },
        )
        .method("getExternalCacheDir", "()Ljava/io/File;", |runtime, _| {
            let package = super::package(runtime)?;
            let sub = format!("Android/data/{package}/cache");
            super::shared_dir(runtime, &sub, "Context.getExternalCacheDir")
        })
        .method("getObbDir", "()Ljava/io/File;", |runtime, _| {
            let package = super::package(runtime)?;
            let sub = format!("Android/obb/{package}");
            super::shared_dir(runtime, &sub, "Context.getObbDir")
        })
        // 권한을 묻는 것: 메아리는 앱을 앱 폴더 안에 가둬 두고, 권한이 지키는 것들(연락처,
        // 위치 등)은 아예 없다. 허락됐다고 대답한다.
        .method("checkSelfPermission", "(Ljava/lang/String;)I", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method("checkPermission", "(Ljava/lang/String;II)I", |_, _| {
            Ok(Some(Value::Int(0)))
        })
        .method("isRestricted", "()Z", |_, _| Ok(Some(Value::Int(0))))
        // 설정이 바뀔 때 알려 달라는 것: 메아리에서는 바뀌지 않는다.
        .method(
            "registerComponentCallbacks",
            "(Landroid/content/ComponentCallbacks;)V",
            |_, _| Ok(None),
        )
        .method(
            "unregisterComponentCallbacks",
            "(Landroid/content/ComponentCallbacks;)V",
            |_, _| Ok(None),
        )
        .method(
            "getColorStateList",
            "(I)Landroid/content/res/ColorStateList;",
            |runtime, args| {
                let resources = runtime.call_virtual(
                    super::this(args),
                    "getResources()Landroid/content/res/Resources;",
                    &[],
                )?;
                match resources {
                    Some(Value::Ref(Some(resources))) => runtime.call_virtual(
                        resources,
                        "getColorStateList(I)Landroid/content/res/ColorStateList;",
                        &[args[1]],
                    ),
                    _ => Ok(Some(Value::NULL)),
                }
            },
        )
        .method(
            "getApplicationInfo",
            "()Landroid/content/pm/ApplicationInfo;",
            |runtime, _| {
                runtime.call(
                    "Landroid/content/pm/PackageManager;",
                    "appInfo()Landroid/content/pm/ApplicationInfo;",
                    &[],
                )
            },
        )
        // 맡긴 일을 메인 스레드에서 돌리는 실행기.
        .method(
            "getMainExecutor",
            "()Ljava/util/concurrent/Executor;",
            |runtime, _| {
                runtime.call(
                    "Ldev/meari/android/MainExecutor;",
                    "get()Ljava/util/concurrent/Executor;",
                    &[],
                )
            },
        )
        .method(
            "checkCallingOrSelfPermission",
            "(Ljava/lang/String;)I",
            |_, _| Ok(Some(Value::Int(0))),
        );
    super::views::ignored(
        class,
        "Context",
        &[
        ],
    )
    // 서비스와 방송 받기: 자바 쪽(`Components`)이 맡는다. 이 Context와 받은 값들을 그대로 넘긴다.
    .method(
        "startService",
        "(Landroid/content/Intent;)Landroid/content/ComponentName;",
        |runtime, args| {
            components(
                runtime,
                "startService(Landroid/content/Context;Landroid/content/Intent;)Landroid/content/ComponentName;",
                &args[..2],
            )
        },
    )
    .method(
        "startForegroundService",
        "(Landroid/content/Intent;)Landroid/content/ComponentName;",
        |runtime, args| {
            components(
                runtime,
                "startService(Landroid/content/Context;Landroid/content/Intent;)Landroid/content/ComponentName;",
                &args[..2],
            )
        },
    )
    .method("stopService", "(Landroid/content/Intent;)Z", |runtime, args| {
        components(
            runtime,
            "stopService(Landroid/content/Context;Landroid/content/Intent;)Z",
            &args[..2],
        )
    })
    .method(
        "bindService",
        "(Landroid/content/Intent;Landroid/content/ServiceConnection;I)Z",
        |runtime, args| {
            components(
                runtime,
                "bindService(Landroid/content/Context;Landroid/content/Intent;Landroid/content/ServiceConnection;I)Z",
                &args[..4],
            )
        },
    )
    .method(
        "unbindService",
        "(Landroid/content/ServiceConnection;)V",
        |runtime, args| {
            components(
                runtime,
                "unbindService(Landroid/content/Context;Landroid/content/ServiceConnection;)V",
                &args[..2],
            )
        },
    )
    .method(
        "registerReceiver",
        "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
        |runtime, args| components(runtime, REGISTER_RECEIVER, &args[..3]),
    )
    // 누가 보낸 것을 받을지 정하는 꼴(안드로이드 13): 앱 밖에서 오는 방송이 없으니 같다.
    .method(
        "registerReceiver",
        "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;I)Landroid/content/Intent;",
        |runtime, args| components(runtime, REGISTER_RECEIVER, &args[..3]),
    )
    .method(
        "registerReceiver",
        "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;Ljava/lang/String;Landroid/os/Handler;)Landroid/content/Intent;",
        |runtime, args| components(runtime, REGISTER_RECEIVER, &args[..3]),
    )
    .method(
        "unregisterReceiver",
        "(Landroid/content/BroadcastReceiver;)V",
        |runtime, args| {
            components(
                runtime,
                "unregisterReceiver(Landroid/content/Context;Landroid/content/BroadcastReceiver;)V",
                &args[..2],
            )
        },
    )
    .method(
        "sendBroadcast",
        "(Landroid/content/Intent;)V",
        |runtime, args| components(runtime, SEND_BROADCAST, &args[..2]),
    )
    .method(
        "sendBroadcast",
        "(Landroid/content/Intent;Ljava/lang/String;)V",
        |runtime, args| components(runtime, SEND_BROADCAST, &args[..2]),
    )
    .method(
        "sendOrderedBroadcast",
        "(Landroid/content/Intent;Ljava/lang/String;)V",
        |runtime, args| components(runtime, SEND_BROADCAST, &args[..2]),
    )
    // 다른 앱의 자료를 읽는 곳과 테마: 물으면 "없다"고 답하는 것들을 내준다.
    .method(
        "getContentResolver",
        "()Landroid/content/ContentResolver;",
        |runtime, _| super::new_plain(runtime, "Landroid/content/ContentResolver;"),
    )
    // 테마: Context마다 입혀진 스타일들은 자바 쪽(`Themes`)이 쥐고 있다.
    .method(
        "getTheme",
        "()Landroid/content/res/Resources$Theme;",
        |runtime, args| {
            let theme = theme_of(runtime, crate::native::this(args))?;
            Ok(Some(Value::Ref(theme)))
        },
    )
    .method("setTheme", "(I)V", |runtime, args| {
        runtime.call(
            "Ldev/meari/android/Themes;",
            "set(Landroid/content/Context;I)V",
            &[crate::native::this(args).into(), args[1]],
        )
    })
}

/// `Activity`에 더 다는 메서드들.
pub(crate) fn activity_methods(class: NativeClass) -> NativeClass {
    const MENU: &str = "Ldev/meari/android/MenuImpl;";
    let class = class
        .method(
            "getComponentName",
            "()Landroid/content/ComponentName;",
            |runtime, args| {
                let class = runtime.class_of(crate::native::this(args));
                let name = crate::runtime::binary_name(&runtime.class(class).descriptor);
                let package = runtime.package().unwrap_or_default().to_string();
                let (package, name) = (runtime.new_string(&package)?, runtime.new_string(&name)?);
                runtime.call(
                    "Landroid/content/ComponentName;",
                    "of(Ljava/lang/String;Ljava/lang/String;)Landroid/content/ComponentName;",
                    &[package.into(), name.into()],
                )
            },
        )
        .method(
            "getFragmentManager",
            "()Landroid/app/FragmentManager;",
            |runtime, args| {
                runtime.call(
                    "Landroid/app/FragmentManagerImpl;",
                    "of(Landroid/app/Activity;)Landroid/app/FragmentManagerImpl;",
                    &[args[0]],
                )
            },
        )
        .method(
            "getLayoutInflater",
            "()Landroid/view/LayoutInflater;",
            |runtime, args| {
                runtime.call(
                    "Landroid/view/LayoutInflater;",
                    "from(Landroid/content/Context;)Landroid/view/LayoutInflater;",
                    &[args[0]],
                )
            },
        )
        .method(
            "getMenuInflater",
            "()Landroid/view/MenuInflater;",
            |runtime, args| {
                let made = new_object(
                    runtime,
                    "Landroid/view/MenuInflater;",
                    "(Landroid/content/Context;)V",
                    &[args[0]],
                )?;
                Ok(Some(made.into()))
            },
        )
        .method(
            "getWindowManager",
            "()Landroid/view/WindowManager;",
            |runtime, _| {
                let made =
                    new_object(runtime, "Ldev/meari/android/WindowManagerImpl;", "()V", &[])?;
                Ok(Some(made.into()))
            },
        )
        .method(
            "getApplication",
            "()Landroid/app/Application;",
            |runtime, _| Ok(Some(application(runtime)?.into())),
        )
        // 옵션 메뉴: 메뉴 키(윈도우의 메뉴 키나 F10)를 누르면 항목들이 대화 상자로 뜬다.
        // 뷰를 길게 눌러 여는 메뉴는 없다: 앱이 `super`로 부르는 자리만 받는다.
        .method(
            "onCreateContextMenu",
            "(Landroid/view/ContextMenu;Landroid/view/View;Landroid/view/ContextMenu$ContextMenuInfo;)V",
            |_, _| Ok(None),
        )
        .method("onCreateOptionsMenu", "(Landroid/view/Menu;)Z", |_, _| {
            Ok(Some(Value::Int(1)))
        })
        .method("onPrepareOptionsMenu", "(Landroid/view/Menu;)Z", |_, _| {
            Ok(Some(Value::Int(1)))
        })
        .method(
            "onOptionsItemSelected",
            "(Landroid/view/MenuItem;)Z",
            |_, _| Ok(Some(Value::Int(0))),
        )
        .method(
            "onContextItemSelected",
            "(Landroid/view/MenuItem;)Z",
            |_, _| Ok(Some(Value::Int(0))),
        )
        .method("onOptionsMenuClosed", "(Landroid/view/Menu;)V", |_, _| {
            Ok(None)
        })
        .method("openOptionsMenu", "()V", |runtime, args| {
            runtime.call(MENU, "open(Landroid/app/Activity;)V", &[args[0]])
        })
        .method("closeOptionsMenu", "()V", |_, _| Ok(None))
        .method("invalidateOptionsMenu", "()V", |runtime, args| {
            runtime.call(MENU, "forget(Landroid/app/Activity;)V", &[args[0]])
        })
        // 쌓인 화면을 모두 닫는다.
        .method("finishAffinity", "()V", |runtime, _| {
            for screen in runtime.activities.clone() {
                runtime.call_virtual(screen, "finish()V", &[])?;
            }
            Ok(None)
        })
        .method(
            "onConfigurationChanged",
            "(Landroid/content/res/Configuration;)V",
            |_, _| Ok(None),
        )
        .method("onUserInteraction", "()V", |_, _| Ok(None))
        .method("onLowMemory", "()V", |_, _| Ok(None))
        .method("onAttachedToWindow", "()V", |_, _| Ok(None))
        .method("onDetachedFromWindow", "()V", |_, _| Ok(None))
        .method("onNewIntent", "(Landroid/content/Intent;)V", |_, _| {
            Ok(None)
        })
        .method(
            "onRetainNonConfigurationInstance",
            "()Ljava/lang/Object;",
            |_, _| Ok(Some(Value::NULL)),
        )
        .method(
            "getLastNonConfigurationInstance",
            "()Ljava/lang/Object;",
            |_, _| Ok(Some(Value::NULL)),
        )
        .method("hasWindowFocus", "()Z", |_, _| Ok(Some(Value::Int(1))))
        .method("isTaskRoot", "()Z", |runtime, args| {
            let first = runtime.activities.first().copied();
            Ok(Some(Value::Int((first == reference(args, 0)) as i32)))
        })
        .method("isDestroyed", "()Z", |runtime, args| {
            let alive = runtime.activities.contains(&super::this(args));
            Ok(Some(Value::Int(!alive as i32)))
        })
        .method("getCurrentFocus", "()Landroid/view/View;", |runtime, _| {
            Ok(Some(Value::Ref(runtime.focused_view())))
        })
        // 창 제목은 앱 이름으로 정해져 있다. 화면마다 바꾸는 것은 받아 주기만 한다.
        .method("setTitle", "(Ljava/lang/CharSequence;)V", |_, _| Ok(None))
        .method("setTitle", "(I)V", |_, _| Ok(None))
        .method("setTitleColor", "(I)V", |_, _| Ok(None))
        .method("getTitle", "()Ljava/lang/CharSequence;", |runtime, args| {
            // 화면의 제목은 앱의 이름이다.
            let info = runtime.call_virtual(
                super::this(args),
                "getApplicationInfo()Landroid/content/pm/ApplicationInfo;",
                &[],
            )?;
            let label = match info {
                Some(Value::Ref(Some(info))) => {
                    let manager = runtime.call_virtual(
                        super::this(args),
                        "getPackageManager()Landroid/content/pm/PackageManager;",
                        &[],
                    )?;
                    runtime.call_virtual(
                        info,
                        "loadLabel(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;",
                        &[manager.unwrap_or(Value::NULL)],
                    )?
                }
                _ => None,
            };
            match label {
                Some(Value::Ref(Some(label))) => Ok(Some(label.into())),
                _ => Ok(Some(runtime.new_string("")?.into())),
            }
        })
        // 화면 방향: 창은 돌아가지 않는다.
        .method("setRequestedOrientation", "(I)V", |_, _| Ok(None))
        .method("getRequestedOrientation", "()I", |_, _| {
            Ok(Some(Value::Int(-1)))
        })
        // 화면이 바뀔 때의 움직임 효과와 소리 크기 단추의 대상: 해당하는 것이 없다.
        .method("overridePendingTransition", "(II)V", |_, _| Ok(None))
        .method("setShowWhenLocked", "(Z)V", |_, _| Ok(None))
        .method("setTurnScreenOn", "(Z)V", |_, _| Ok(None))
        // 화면이 커서를 맡아 닫아 주는 옛 방식: 메아리의 화면은 맡지 않는다 (앱이 닫는다).
        .method(
            "startManagingCursor",
            "(Landroid/database/Cursor;)V",
            |_, _| Ok(None),
        )
        .method(
            "stopManagingCursor",
            "(Landroid/database/Cursor;)V",
            |_, _| Ok(None),
        )
        .method("setVolumeControlStream", "(I)V", |_, _| Ok(None))
        // 창에 일어난 일을 받는 것(Window.Callback)의 나머지: 메아리는 이 길로 일을 전하지
        // 않는다. 앱의 부품이 감싼 것에서 넘겨 부를 때를 위해 받아만 준다.
        .method("dispatchKeyEvent", "(Landroid/view/KeyEvent;)Z", no)
        .method("dispatchKeyShortcutEvent", "(Landroid/view/KeyEvent;)Z", no)
        .method("dispatchTrackballEvent", "(Landroid/view/MotionEvent;)Z", no)
        .method(
            "dispatchGenericMotionEvent",
            "(Landroid/view/MotionEvent;)Z",
            no,
        )
        .method(
            "dispatchPopulateAccessibilityEvent",
            "(Landroid/view/accessibility/AccessibilityEvent;)Z",
            no,
        )
        .method("onCreatePanelView", "(I)Landroid/view/View;", |_, _| {
            Ok(Some(Value::NULL))
        })
        .method("onCreatePanelMenu", "(ILandroid/view/Menu;)Z", no)
        .method(
            "onPreparePanel",
            "(ILandroid/view/View;Landroid/view/Menu;)Z",
            no,
        )
        .method("onMenuOpened", "(ILandroid/view/Menu;)Z", |_, _| {
            Ok(Some(Value::Int(1)))
        })
        .method("onMenuItemSelected", "(ILandroid/view/MenuItem;)Z", no)
        .method(
            "onWindowAttributesChanged",
            "(Landroid/view/WindowManager$LayoutParams;)V",
            |_, _| Ok(None),
        )
        .method("onContentChanged", "()V", |_, _| Ok(None))
        .method("onPanelClosed", "(ILandroid/view/Menu;)V", |_, _| Ok(None))
        .method("onSearchRequested", "()Z", no)
        .method(
            "onWindowStartingActionMode",
            "(Landroid/view/ActionMode$Callback;)Landroid/view/ActionMode;",
            |_, _| Ok(Some(Value::NULL)),
        )
        .method(
            "startActionMode",
            "(Landroid/view/ActionMode$Callback;)Landroid/view/ActionMode;",
            |_, _| Ok(Some(Value::NULL)),
        )
        .method(
            "onActionModeStarted",
            "(Landroid/view/ActionMode;)V",
            |_, _| Ok(None),
        )
        .method(
            "onActionModeFinished",
            "(Landroid/view/ActionMode;)V",
            |_, _| Ok(None),
        )
        // 설정(화면 방향 등)이 바뀌어 화면이 다시 만들어지는 일은 없다.
        .method("isChangingConfigurations", "()Z", no)
        // 화면 위쪽의 제목 띠: 메아리의 창에는 띠가 없지만, 앱이 띠에 하는 말을 받아 줄 것을 준다.
        .method("getLoaderManager", "()Landroid/app/LoaderManager;", |runtime, args| {
            runtime.call(
                "Landroid/app/LoaderManager;",
                "of(Ljava/lang/Object;)Landroid/app/LoaderManager;",
                &[args[0]],
            )
        })
        .method("getActionBar", "()Landroid/app/ActionBar;", |runtime, args| {
            runtime.call(
                "Landroid/app/ActionBar;",
                "of(Landroid/app/Activity;)Landroid/app/ActionBar;",
                &[args[0]],
            )
        });
    super::views::ignored(
        class,
        "Activity",
        &[
            ("registerForContextMenu", "(Landroid/view/View;)V"),
            ("unregisterForContextMenu", "(Landroid/view/View;)V"),
            ("openContextMenu", "(Landroid/view/View;)V"),
            ("moveTaskToBack", "(Z)Z"),
            ("setProgressBarVisibility", "(Z)V"),
            ("setProgressBarIndeterminateVisibility", "(Z)V"),
            ("recreate", "()V"),
        ],
    )
}

/// `Host`의 네이티브 메서드 가운데 앱 자체에 대해 묻는 것들.
pub(crate) fn register_app_info(runtime: &mut Runtime) {
    runtime.register_intrinsic(HOST, "packageName", "()Ljava/lang/String;", |runtime, _| {
        let package = runtime.package().unwrap_or_default().to_string();
        Ok(Some(runtime.new_string(&package)?.into()))
    });
    // 맨 위 화면, 없으면 앱 객체 (Context 없이 만들어진 것이 리소스를 찾을 때 쓴다).
    runtime.register_intrinsic(
        HOST,
        "anyContext",
        "()Landroid/content/Context;",
        |runtime, _| {
            let context = super::screens::top(runtime).or(runtime.application);
            Ok(Some(Value::Ref(context)))
        },
    );
    // 매니페스트의 자료 창구들: 창구마다 글 넷 (클래스 이름, 맡은 이름들, 열려 있는가, 잠깐
    // 허락하는가).
    runtime.register_intrinsic(HOST, "providers", "()[Ljava/lang/String;", |runtime, _| {
        let flat: Vec<String> = runtime
            .providers
            .iter()
            .flat_map(|provider| provider.iter().cloned())
            .collect();
        Ok(Some(super::string_array(runtime, &flat)?.into()))
    });
    runtime.register_intrinsic(HOST, "appLabel", "()Ljava/lang/String;", |runtime, _| {
        let label = match runtime.app_label.as_str() {
            "" => runtime.package().unwrap_or_default().to_string(),
            label => label.to_string(),
        };
        Ok(Some(runtime.new_string(&label)?.into()))
    });
    runtime.register_intrinsic(HOST, "versionName", "()Ljava/lang/String;", |runtime, _| {
        let name = runtime.app_version.1.clone();
        string_or_null(runtime, name)
    });
    // 매니페스트에 적힌 화면의 값들: 이름, 종류, 값이 차례로 든 글들. 그런 화면이 없으면 null.
    runtime.register_intrinsic(
        HOST,
        "activityMetaData",
        "(Ljava/lang/String;)[Ljava/lang/String;",
        |runtime, args| {
            let name = reference(args, 0)
                .and_then(|name| runtime.string_value(name))
                .unwrap_or_default();
            let found = runtime
                .activity_meta
                .iter()
                .find(|(class, _)| *class == name)
                .map(|(_, values)| values.clone());
            let Some(values) = found else {
                return Ok(Some(Value::NULL));
            };
            let texts: Vec<String> = values
                .into_iter()
                .flat_map(|(name, kind, text)| [name, kind.to_string(), text])
                .collect();
            Ok(Some(super::string_array(runtime, &texts)?.into()))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "launcherActivity",
        "()Ljava/lang/String;",
        |runtime, _| {
            let name = runtime.launcher_activity.clone();
            string_or_null(runtime, name)
        },
    );
    // 알림: 띄운 것을 적어 두고 창에 알린다. 같은 이름이면 내용을 바꾼다.
    runtime.register_intrinsic(
        HOST,
        "notifyPost",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V",
        |runtime, args| {
            let made = crate::AppNotification {
                key: text_argument(runtime, args, 0).unwrap_or_default(),
                title: text_argument(runtime, args, 1).unwrap_or_default(),
                text: text_argument(runtime, args, 2).unwrap_or_default(),
                ongoing: int(args, 3) != 0,
            };
            match runtime
                .notifications
                .iter_mut()
                .find(|existing| existing.key == made.key)
            {
                // 내용이 그대로면(진행 알림을 같은 글로 다시 띄우는 앱) 다시 알리지 않는다.
                Some(existing) if *existing == made => return Ok(None),
                Some(existing) => *existing = made.clone(),
                None => runtime.notifications.push(made.clone()),
            }
            runtime
                .notification_events
                .push(crate::NotificationEvent::Posted(made));
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "notifyCancel",
        "(Ljava/lang/String;)V",
        |runtime, args| {
            let key = text_argument(runtime, args, 0).unwrap_or_default();
            let before = runtime.notifications.len();
            runtime.notifications.retain(|existing| existing.key != key);
            if runtime.notifications.len() != before {
                runtime
                    .notification_events
                    .push(crate::NotificationEvent::Cancelled(key));
            }
            Ok(None)
        },
    );
    // 공유 저장소의 뿌리. 이어져 있으면 폴더를 만들어 두고 그 File을, 아니면 null을 준다.
    runtime.register_intrinsic(HOST, "sharedStorage", "()Ljava/io/File;", |runtime, _| {
        super::shared_dir(runtime, "", "Environment.getExternalStorageDirectory")
    });
    runtime.register_intrinsic(HOST, "versionCode", "()I", |runtime, _| {
        Ok(Some(Value::Int(runtime.app_version.0)))
    });
    runtime.register_intrinsic(
        HOST,
        "resourceColor",
        "(I)Ljava/lang/Integer;",
        |runtime, args| {
            let color = match runtime.resources().resolve(int(args, 0) as u32) {
                Some(ResValue::Color(color)) => *color,
                _ => return Ok(Some(Value::NULL)),
            };
            runtime.call(
                "Ljava/lang/Integer;",
                "valueOf(I)Ljava/lang/Integer;",
                &[Value::Int(color as i32)],
            )
        },
    );
}

/// 자바 쪽 창구(`Host`)의 네이티브 메서드들을 등록한다.
pub(crate) fn register_host(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        HOST,
        "manifestTheme",
        "(Landroid/content/Context;)I",
        |runtime, args| {
            // 화면의 클래스(또는 그 부모)가 매니페스트에 테마와 함께 적혀 있으면 그 테마.
            let mut style = runtime.app_theme();
            let mut at = reference(args, 0).map(|context| runtime.object(context).class);
            while let Some(id) = at {
                let name = crate::runtime::binary_name(&runtime.class(id).descriptor);
                if let Some(found) = runtime.activity_theme(&name) {
                    style = found;
                    break;
                }
                at = runtime.class(id).superclass;
            }
            Ok(Some(Value::Int(style as i32)))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "themeValue",
        "([IILandroid/util/TypedValue;Z)Z",
        theme_value,
    );
    // 테마 객체에 직접 묻는 `obtainStyledAttributes`.
    runtime.register_intrinsic(
        HOST,
        "styled",
        concat!(
            "(Landroid/content/Context;[ILandroid/util/AttributeSet;[III)",
            "Landroid/content/res/TypedArray;"
        ),
        |runtime, args| {
            let styles = ids_of(runtime, reference(args, 1));
            styled_attributes(
                runtime,
                reference(args, 0),
                &styles,
                reference(args, 2),
                int(args, 4) as u32,
                int(args, 5) as u32,
                reference(args, 3),
            )
        },
    );
    register_app_info(runtime);
    super::sound::register(runtime);
    super::db::register(runtime);
    super::html::register(runtime);
    runtime.register_intrinsic(
        HOST,
        "attrResource",
        "(Landroid/util/AttributeSet;Ljava/lang/String;)I",
        |runtime, args| {
            let (Some(attributes), Some(name)) =
                (reference(args, 0), text_argument(runtime, args, 1))
            else {
                return Ok(Some(Value::Int(0)));
            };
            let id = super::xml::attribute_list(runtime, attributes).and_then(|list| {
                list.iter()
                    .find(|attribute| attribute.name == name)
                    .and_then(|attribute| match attribute.value {
                        XmlValue::Reference(id) => Some(id),
                        _ => None,
                    })
            });
            Ok(Some(Value::Int(id.unwrap_or(0) as i32)))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "hasLayout",
        "(Landroid/view/View;)Z",
        |runtime, args| {
            let Some(object) = reference(args, 0) else {
                return Ok(Some(Value::Int(0)));
            };
            let data = super::view(runtime, object)?;
            let has = data.layout.is_some() || data.layout_object.is_some();
            Ok(Some(Value::Int(has as i32)))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "resourcePath",
        "(I)Ljava/lang/String;",
        |runtime, args| {
            let path = resource_file(runtime, int(args, 0) as u32).map(|(path, _)| path);
            string_or_null(runtime, path)
        },
    );
    runtime.register_intrinsic(HOST, "resourceDensity", "(I)I", |runtime, args| {
        let density = resource_file(runtime, int(args, 0) as u32).map_or(0, |(_, density)| density);
        Ok(Some(Value::Int(i32::from(density))))
    });
    runtime.register_intrinsic(
        HOST,
        "apkFile",
        "(Ljava/lang/String;)[B",
        |runtime, args| {
            let Some(path) = text_argument(runtime, args, 0) else {
                return Ok(Some(Value::NULL));
            };
            // 없는 파일은 오류가 아니라 null이다.
            let Ok(bytes) = runtime.read_app_file(&path) else {
                return Ok(Some(Value::NULL));
            };
            let class = runtime.find_class("[B")?;
            let array = runtime.new_array(class, bytes.len() as i32)?;
            if let Some(ArrayData::Byte(slots)) = runtime.array_mut(array) {
                for (slot, byte) in slots.iter_mut().zip(&bytes) {
                    *slot = *byte as i8;
                }
            }
            Ok(Some(array.into()))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "apkList",
        "(Ljava/lang/String;)[Ljava/lang/String;",
        |runtime, args| {
            let folder = text_argument(runtime, args, 0).unwrap_or_default();
            let prefix = format!("{}/", folder.trim_end_matches('/'));
            let mut names: Vec<String> = runtime
                .app_file_names()
                .iter()
                .filter_map(|name| name.strip_prefix(&prefix))
                .map(|rest| rest.split('/').next().unwrap_or(rest).to_string())
                .collect();
            names.sort();
            names.dedup();
            Ok(Some(super::string_array(runtime, &names)?.into()))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "decodeScaled",
        "([BI)Landroid/graphics/Bitmap;",
        |runtime, args| {
            let bytes: Vec<u8> = match reference(args, 0).and_then(|data| runtime.array(data)) {
                Some(ArrayData::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                _ => return Ok(Some(Value::NULL)),
            };
            match decode_image(&bytes, int(args, 1).clamp(0, 0xFFFF) as u16) {
                Some(pixmap) => Ok(Some(new_bitmap(runtime, pixmap)?.into())),
                None => {
                    if bytes.starts_with(&[0xFF, 0xD8]) {
                        runtime.notice("JPEG 그림 읽기");
                    }
                    Ok(Some(Value::NULL))
                }
            }
        },
    );
    runtime.register_intrinsic(HOST, "clipboard", "()Ljava/lang/String;", |runtime, _| {
        let text = runtime.clipboard.text();
        string_or_null(runtime, text)
    });
    runtime.register_intrinsic(
        HOST,
        "setClipboard",
        "(Ljava/lang/String;)V",
        |runtime, args| {
            let text = text_argument(runtime, args, 0).unwrap_or_default();
            runtime.clipboard.set_text(&text);
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "activityMenu",
        "(Landroid/app/Activity;)Ljava/lang/Object;",
        |runtime, args| {
            let Some(activity) = reference(args, 0) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "activity == null"));
            };
            Ok(Some(Value::Ref(super::activity(runtime, activity)?.menu)))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "setActivityMenu",
        "(Landroid/app/Activity;Ljava/lang/Object;)V",
        |runtime, args| {
            if let Some(activity) = reference(args, 0) {
                if let Native::Activity(data) = &mut runtime.object_mut(activity).native {
                    data.menu = reference(args, 1);
                }
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "inflateMenu",
        "(Landroid/content/Context;ILandroid/view/Menu;)V",
        |runtime, args| {
            let Some(menu) = reference(args, 2) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "menu == null"));
            };
            let document = read_xml(runtime, int(args, 1) as u32, "메뉴 파일")?;
            menu_items(runtime, &document.root, menu, 0, 0)?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "drawableXml",
        "(Landroid/content/Context;I)Landroid/graphics/drawable/Drawable;",
        |runtime, args| {
            let document = read_xml(runtime, int(args, 1) as u32, "그림 파일")?;
            let made = drawable_element(runtime, reference(args, 0), &document.root, 0)?;
            Ok(Some(Value::Ref(made)))
        },
    );
}

const REGISTER_RECEIVER: &str = "registerReceiver(Landroid/content/Context;Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;";
const SEND_BROADCAST: &str = "sendBroadcast(Landroid/content/Context;Landroid/content/Intent;)V";

/// 자바로 쓴 서비스·방송 관리(`dev.meari.android.Components`)의 메서드를 부른다.
fn components(runtime: &mut Runtime, key: &str, args: &[Value]) -> Result<Option<Value>> {
    runtime.call("Ldev/meari/android/Components;", key, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1x1짜리와 2x2짜리 PNG를 손으로 만든다 (압축하지 않은 덩어리).
    fn png(width: u32, height: u32, rgba: &[[u8; 4]]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            let data: Vec<u8> = rgba.iter().flatten().copied().collect();
            writer.write_image_data(&data).unwrap();
        }
        out
    }

    #[test]
    fn png_pixels_come_out_as_argb() {
        let data = png(2, 1, &[[255, 0, 0, 255], [0, 0, 255, 128]]);
        let pixmap = decode_image(&data, 0).unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (2, 1));
        assert_eq!(pixmap.pixel(0, 0), Some(0xFFFF_0000));
        // 비치는 점은 비치는 정도가 그대로이고 색도 (곱했다 나눈 오차 안에서) 그대로다.
        let blue = pixmap.pixel(1, 0).unwrap();
        assert_eq!(blue >> 24, 128);
        assert!((blue & 0xFF) >= 0xFD);
    }

    #[test]
    fn dense_pictures_are_averaged_down() {
        // 밀도 320의 2x2 그림은 1x1이 되고, 네 점의 평균 색이다.
        let data = png(
            2,
            2,
            &[
                [255, 255, 255, 255],
                [0, 0, 0, 255],
                [0, 0, 0, 255],
                [255, 255, 255, 255],
            ],
        );
        let pixmap = decode_image(&data, 320).unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (1, 1));
        assert_eq!(pixmap.pixel(0, 0), Some(0xFF80_8080));
    }

    #[test]
    fn broken_pictures_are_not_a_panic() {
        assert!(decode_image(b"not a png", 0).is_none());
        let mut data = png(2, 2, &[[1, 2, 3, 4]; 4]);
        data.truncate(data.len() / 2);
        assert!(decode_image(&data, 0).is_none());
        assert!(decode_image(&[], 0).is_none());
    }
}
