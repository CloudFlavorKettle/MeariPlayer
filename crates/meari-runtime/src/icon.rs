//! 앱 아이콘: 앱을 실행하지 않고 APK에서 아이콘 그림을 꺼낸다.
//!
//! 읽는 것: PNG 아이콘(화면 밀도별로 여러 장이면 가장 큰 것)과, 바탕·앞 그림 두 장으로 된
//! 아이콘(`<adaptive-icon>`. 장마다 PNG이거나 색 하나). 선으로 적힌 그림(`<vector>`)으로 된
//! 아이콘은 그리려면 앱의 부품을 돌려야 해서 읽지 못한다: 그런 앱은 아이콘이 없는 것으로 본다.

use std::path::Path;

use meari_apk::axml::{self, Value as XmlValue};
use meari_apk::{Apk, ResValue, Resources};

use crate::pixmap::{unpremultiply, Pixmap};

/// 아이콘을 `size`×`size` 그림으로. 아이콘이 없거나 읽을 수 없으면 `None`.
pub fn load(path: &Path, size: i32) -> Option<Pixmap> {
    if !(1..=1024).contains(&size) {
        return None;
    }
    let mut apk = Apk::open(path).ok()?;
    let manifest = apk.manifest().ok()?;
    let resources = apk.resources().ok()?;
    let XmlValue::Reference(id) = manifest.application_icon? else {
        return None;
    };
    match best_file(&resources, id)? {
        Layer::File(name) if name.ends_with(".xml") => {
            let document = axml::parse(&apk.read_file(&name).ok()?).ok()?;
            if document.root.name != "adaptive-icon" {
                return None;
            }
            let mut icon = Pixmap::new(size, size, 0)?;
            let mut drawn = false;
            for part in ["background", "foreground"] {
                let Some(element) = document.root.children_named(part).next() else {
                    continue;
                };
                let layer = match element.android_attr(0x0101_0199, "drawable")? {
                    XmlValue::Reference(id) => best_file(&resources, *id)?,
                    // 색을 바로 적은 것 (#AARRGGBB 등).
                    XmlValue::Other { data_type, data } if (0x1c..=0x1f).contains(data_type) => {
                        Layer::Color(*data)
                    }
                    _ => return None,
                };
                match layer {
                    Layer::Color(color) => icon = over(&icon, &Pixmap::new(size, size, color)?)?,
                    Layer::File(name) => {
                        let picture = decode(&mut apk, &name)?;
                        // 두 장짜리 아이콘의 그림은 가장자리가 넉넉하다: 가운데 2/3만 보인다.
                        let (w, h) = (picture.width(), picture.height());
                        let inner = crop(&picture, w / 6, h / 6, w - w / 3, h - h / 3)?;
                        icon = over(&icon, &resize(&inner, size)?)?;
                    }
                }
                drawn = true;
            }
            drawn.then(|| round_corners(icon))
        }
        Layer::File(name) => resize(&decode(&mut apk, &name)?, size),
        Layer::Color(_) => None,
    }
}

/// 아이콘의 한 장: APK 안의 파일이거나 색 하나.
enum Layer {
    File(String),
    Color(u32),
}

/// 리소스의 값들 가운데 쓸 것: 파일이면 화면 밀도가 가장 높은 것.
fn best_file(resources: &Resources, id: u32) -> Option<Layer> {
    let mut best: Option<(u16, &str)> = None;
    let mut id = id;
    // 다른 리소스를 가리키는 것은 몇 번까지만 따라간다.
    for _ in 0..8 {
        let mut next = None;
        for (config, value) in resources.variants(id) {
            match value {
                // 밀도 0은 "상관없음", 0xffff은 "어느 밀도든"(XML 등)이다.
                ResValue::String(name)
                    if best.is_none_or(|(density, _)| config.density > density) =>
                {
                    best = Some((config.density, name));
                }
                ResValue::Color(color) if best.is_none() => return Some(Layer::Color(*color)),
                ResValue::Reference(target) => next = Some(*target),
                _ => {}
            }
        }
        match (best, next) {
            (Some((_, name)), _) => return Some(Layer::File(name.to_string())),
            (None, Some(target)) => id = target,
            (None, None) => return None,
        }
    }
    None
}

fn decode<R: std::io::Read + std::io::Seek>(apk: &mut Apk<R>, name: &str) -> Option<Pixmap> {
    if !name.ends_with(".png") {
        return None;
    }
    // 밀도 0: 줄이지 않고 그대로 읽는다.
    crate::android::parts::decode_image(&apk.read_file(name).ok()?, 0)
}

fn crop(picture: &Pixmap, left: i32, top: i32, width: i32, height: i32) -> Option<Pixmap> {
    if left < 0 || top < 0 || width <= 0 || height <= 0 {
        return None;
    }
    let stride = picture.width() as usize;
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in top..top + height {
        let start = y as usize * stride + left as usize;
        pixels.extend_from_slice(picture.pixels().get(start..start + width as usize)?);
    }
    Pixmap::from_pixels(width, height, pixels)
}

/// 그림을 `size`×`size`로 늘이거나 줄인다. 줄일 때는 점 하나가 원래 그림에서 그 자리에
/// 해당하는 점들의 평균이고, 늘일 때는 가장 가까운 점이다.
pub fn resize(picture: &Pixmap, size: i32) -> Option<Pixmap> {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let target = size as usize;
    if width == 0 || height == 0 || target == 0 {
        return None;
    }
    let source = picture.pixels();
    let mut pixels = Vec::with_capacity(target * target);
    for y in 0..target {
        let (top, bottom) = (y * height / target, ((y + 1) * height).div_ceil(target));
        for x in 0..target {
            let (left, right) = (x * width / target, ((x + 1) * width).div_ceil(target));
            let mut sums = [0u32; 4];
            let mut count = 0;
            for row in top..bottom.max(top + 1).min(height) {
                for column in left..right.max(left + 1).min(width) {
                    let pixel = source[row * width + column];
                    for (at, sum) in sums.iter_mut().enumerate() {
                        *sum += (pixel >> (at * 8)) & 0xff;
                    }
                    count += 1;
                }
            }
            let count = count.max(1);
            let mut pixel = 0;
            for (at, sum) in sums.iter().enumerate() {
                pixel |= ((sum + count / 2) / count) << (at * 8);
            }
            pixels.push(pixel);
        }
    }
    Pixmap::from_pixels(size, size, pixels)
}

/// 같은 크기의 그림 `top`을 `bottom` 위에 올린다.
fn over(bottom: &Pixmap, top: &Pixmap) -> Option<Pixmap> {
    let pixels = bottom
        .pixels()
        .iter()
        .zip(top.pixels())
        .map(|(under, upper)| {
            let keep = 255 - (upper >> 24);
            let mut pixel = 0;
            for shift in [0, 8, 16, 24] {
                let (a, b) = ((under >> shift) & 0xff, (upper >> shift) & 0xff);
                pixel |= (b + (a * keep + 127) / 255).min(255) << shift;
            }
            pixel
        })
        .collect();
    Pixmap::from_pixels(bottom.width(), bottom.height(), pixels)
}

/// 네 모서리를 둥글게 깎는다 (두 장짜리 아이콘은 폰에서도 모양을 깎아 보여 준다).
fn round_corners(icon: Pixmap) -> Pixmap {
    let size = icon.width();
    let radius = size as f32 * 0.22;
    // 모서리의 둥근 부분 밖으로 나간 거리.
    let near = |v: i32| {
        let v = v as f32 + 0.5;
        (radius - v).max(v - (size as f32 - radius)).max(0.0)
    };
    let pixels = icon
        .pixels()
        .iter()
        .enumerate()
        .map(|(at, pixel)| {
            let (x, y) = (at as i32 % size, at as i32 / size);
            let distance = (near(x).powi(2) + near(y).powi(2)).sqrt();
            let cover = (radius + 0.5 - distance).clamp(0.0, 1.0);
            let mut faded = 0;
            for shift in [0, 8, 16, 24] {
                let part = ((pixel >> shift) & 0xff) as f32 * cover;
                faded |= (part.round() as u32).min(255) << shift;
            }
            faded
        })
        .collect();
    Pixmap::from_pixels(size, size, pixels).unwrap_or(icon)
}

/// 그림의 점들을 비치는 정도를 곱하지 않은 `0xAARRGGBB`로 (아이콘 파일을 쓸 때 쓴다).
pub fn straight_pixels(icon: &Pixmap) -> Vec<u32> {
    icon.pixels()
        .iter()
        .map(|pixel| unpremultiply(*pixel))
        .collect()
}

/// 그림을 PNG 파일의 내용으로.
pub fn png_bytes(icon: &Pixmap) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, icon.width() as u32, icon.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    let data: Vec<u8> = straight_pixels(icon)
        .iter()
        .flat_map(|pixel| {
            [
                (pixel >> 16) as u8,
                (pixel >> 8) as u8,
                *pixel as u8,
                (pixel >> 24) as u8,
            ]
        })
        .collect();
    writer.write_image_data(&data).ok()?;
    drop(writer);
    Some(out)
}
