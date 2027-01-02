//! 점으로 된 그림([`Pixmap`])과 그 위에 도형을 그리는 코드.
//!
//! 앱이 `android.graphics.Canvas`로 그리는 것은 모두 여기서 점 단위로 그려진다
//! (폰에서도 같은 일을 소프트웨어가 한다). 창을 가진 쪽은 완성된 그림을
//! [`crate::canvas::Canvas::draw_image`]로 받아 화면에 올리기만 한다. 그래서 윈도우가
//! 없어도 앱이 그린 점 하나하나를 테스트에서 확인할 수 있다.
//!
//! 글자만은 예외다. 런타임에는 글꼴이 없어서, 그림 위에 놓을 글자를 목록
//! ([`Pixmap::texts`])으로 적어 두었다가 창을 가진 쪽이 그림 위에 그린다.

/// 한 변의 최대 길이(픽셀). 이보다 큰 그림은 만들지 않는다.
const MAX_SIDE: i32 = 16_384;
/// 전체 점 수의 최대.
const MAX_PIXELS: i64 = 64 * 1024 * 1024;
/// 가장자리를 매끄럽게 할 때 점 하나를 세로로 나누는 수.
const SUBSAMPLES: i32 = 4;

/// 글자의 가로 기준 (`Paint.Align`과 같은 순서).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// 그림 위에 놓을 글자 한 줄.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextItem {
    pub text: String,
    /// 가로 기준점. `align`에 따라 글자의 왼쪽 끝, 가운데, 오른쪽 끝이다.
    pub x: i32,
    /// 글자의 위쪽 끝.
    pub y: i32,
    /// 글자 높이(픽셀).
    pub font_px: i32,
    /// `0xRRGGBB`.
    pub color: u32,
    pub align: TextAlign,
}

/// 그릴 수 있는 범위. 왼쪽·위는 포함하고 오른쪽·아래는 포함하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Clip {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Clip {
        Clip {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn intersect(self, other: Clip) -> Clip {
        Clip {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    pub fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
}

/// 이미 있던 점과 새 색을 섞는 방법.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    /// 위에 덧칠한다 (보통의 그리기).
    SrcOver,
    /// 있던 것을 새 색으로 바꾼다.
    Src,
    /// 완전히 비운다 (투명하게).
    Clear,
    /// 있던 것을 그대로 둔다.
    Dst,
    /// 있던 것의 뒤에 칠한다.
    DstOver,
    /// 있던 것이 있는 곳에만 새 색을 남긴다.
    SrcIn,
    /// 새 색이 있는 곳에만 있던 것을 남긴다.
    DstIn,
    /// 있던 것이 없는 곳에만 새 색을 남긴다.
    SrcOut,
    /// 새 색이 없는 곳에만 있던 것을 남긴다.
    DstOut,
    /// 있던 것이 있는 곳에만 덧칠한다 (있던 것의 모양은 그대로).
    SrcAtop,
    /// 새 색이 있는 곳에만, 있던 것을 위에 둔다.
    DstAtop,
    /// 둘 가운데 하나만 있는 곳을 남긴다.
    Xor,
    /// 두 색을 곱한다 (어두워진다).
    Multiply,
    /// 두 색을 밝은 쪽으로 곱한다 (밝아진다).
    Screen,
    /// 두 색을 더한다.
    Add,
    /// 둘 가운데 어두운 쪽.
    Darken,
    /// 둘 가운데 밝은 쪽.
    Lighten,
}

impl Blend {
    /// 안드로이드의 이름(`PorterDuff.Mode`)으로 찾는다. `OVERLAY`는 없다.
    pub fn named(name: &str) -> Option<Blend> {
        Some(match name {
            "SRC_OVER" => Blend::SrcOver,
            "SRC" => Blend::Src,
            "CLEAR" => Blend::Clear,
            "DST" => Blend::Dst,
            "DST_OVER" => Blend::DstOver,
            "SRC_IN" => Blend::SrcIn,
            "DST_IN" => Blend::DstIn,
            "SRC_OUT" => Blend::SrcOut,
            "DST_OUT" => Blend::DstOut,
            "SRC_ATOP" => Blend::SrcAtop,
            "DST_ATOP" => Blend::DstAtop,
            "XOR" => Blend::Xor,
            "MULTIPLY" => Blend::Multiply,
            "SCREEN" => Blend::Screen,
            "ADD" => Blend::Add,
            "DARKEN" => Blend::Darken,
            "LIGHTEN" => Blend::Lighten,
            _ => return None,
        })
    }

    /// 새 색과 있던 것에 곱할 몫 (0~255): 결과 = 새 색 × 첫째 + 있던 것 × 둘째.
    /// `sa`와 `da`는 새 색과 있던 것의 비치지 않는 정도.
    fn factors(self, sa: u32, da: u32) -> (u32, u32) {
        match self {
            Blend::SrcOver => (255, 255 - sa),
            Blend::Src => (255, 0),
            Blend::Clear => (0, 0),
            Blend::Dst => (0, 255),
            Blend::DstOver => (255 - da, 255),
            Blend::SrcIn => (da, 0),
            Blend::DstIn => (0, sa),
            Blend::SrcOut => (255 - da, 0),
            Blend::DstOut => (0, 255 - sa),
            Blend::SrcAtop => (da, 255 - sa),
            Blend::DstAtop => (255 - da, sa),
            Blend::Xor => (255 - da, 255 - sa),
            // 색끼리 셈하는 방식은 [`compose_pixel`]이 따로 셈한다.
            Blend::Multiply | Blend::Screen | Blend::Add | Blend::Darken | Blend::Lighten => {
                (255, 255 - sa)
            }
        }
    }
}

/// 점 하나에 새 색(미리 곱한 것)을 `blend` 방식으로 섞는다. `coverage`(0~255)는 이 점이
/// 덮인 정도: 덮이지 않은 만큼은 있던 것이 남는다.
fn compose_pixel(target: &mut u32, source: u32, coverage: u32, blend: Blend) {
    let old = *target;
    let (fa, fb) = blend.factors(source >> 24, old >> 24);
    let keep = 255 - coverage;
    let (sa, da) = (source >> 24, old >> 24);
    let mix = |shift: u32| {
        let (s, d) = ((source >> shift) & 0xFF, (old >> shift) & 0xFF);
        // 색 값은 비치는 정도가 미리 곱해져 있다.
        let full = match blend {
            Blend::Multiply => mul255(s, d) + mul255(s, 255 - da) + mul255(d, 255 - sa),
            Blend::Screen => s + d - mul255(s, d),
            Blend::Add => s + d,
            Blend::Darken if shift != 24 => {
                mul255(s, 255 - da) + mul255(d, 255 - sa) + mul255(s, da).min(mul255(d, sa))
            }
            Blend::Lighten if shift != 24 => {
                mul255(s, 255 - da) + mul255(d, 255 - sa) + mul255(s, da).max(mul255(d, sa))
            }
            // 어둡게·밝게의 비치는 정도는 덧칠과 같다.
            Blend::Darken | Blend::Lighten => s + mul255(d, 255 - s),
            _ => mul255(s, fa) + mul255(d, fb),
        }
        .min(255);
        (mul255(full, coverage) + mul255(d, keep)).min(255)
    };
    *target = (mix(24) << 24) | (mix(16) << 16) | (mix(8) << 8) | mix(0);
}

/// 점으로 된 그림. 점은 `0xAARRGGBB`이고, 색 값에 비치는 정도가 미리 곱해져 있다.
#[derive(Clone, PartialEq, Eq)]
pub struct Pixmap {
    width: i32,
    height: i32,
    pixels: Vec<u32>,
    /// 그림 위에 놓을 글자들.
    pub texts: Vec<TextItem>,
}

impl std::fmt::Debug for Pixmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 점들을 모두 찍으면 너무 길다.
        write!(f, "Pixmap({}x{})", self.width, self.height)
    }
}

/// 0~255 두 값을 곱해 다시 0~255로.
fn mul255(a: u32, b: u32) -> u32 {
    (a * b + 127) / 255
}

/// 보통의 색(`0xAARRGGBB`)에 비치는 정도를 미리 곱한다.
pub fn premultiply(argb: u32) -> u32 {
    let a = argb >> 24;
    if a == 255 {
        return argb;
    }
    let r = mul255((argb >> 16) & 0xFF, a);
    let g = mul255((argb >> 8) & 0xFF, a);
    let b = mul255(argb & 0xFF, a);
    (a << 24) | (r << 16) | (g << 8) | b
}

/// [`premultiply`]의 반대.
pub fn unpremultiply(pixel: u32) -> u32 {
    let a = pixel >> 24;
    if a == 255 || a == 0 {
        return if a == 0 { 0 } else { pixel };
    }
    let channel = |shift: u32| (((pixel >> shift) & 0xFF) * 255 + a / 2) / a;
    (a << 24) | (channel(16).min(255) << 16) | (channel(8).min(255) << 8) | channel(0).min(255)
}

/// `source`(미리 곱한 색)를 `coverage`(0~255)만큼 `target` 위에 덧칠한다.
fn blend_pixel(target: &mut u32, source: u32, coverage: u32) {
    if coverage == 255 && source >> 24 == 255 {
        *target = source;
        return;
    }
    let scale = |shift: u32| mul255((source >> shift) & 0xFF, coverage);
    let (a, r, g, b) = (scale(24), scale(16), scale(8), scale(0));
    let keep = 255 - a;
    let old = *target;
    let mix = |new: u32, shift: u32| (new + mul255((old >> shift) & 0xFF, keep)).min(255);
    *target = (mix(a, 24) << 24) | (mix(r, 16) << 16) | (mix(g, 8) << 8) | mix(b, 0);
}

/// 다각형의 변 하나. 위에서 아래로 가도록 정리해 두고 원래 방향을 `direction`에 적는다.
struct Edge {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    direction: i32,
}

impl Pixmap {
    /// `fill`(보통의 색 `0xAARRGGBB`)로 채운 그림을 만든다. 크기가 0 이하이거나 너무
    /// 크면 `None`.
    pub fn new(width: i32, height: i32, fill: u32) -> Option<Pixmap> {
        if width <= 0 || height <= 0 || width > MAX_SIDE || height > MAX_SIDE {
            return None;
        }
        if i64::from(width) * i64::from(height) > MAX_PIXELS {
            return None;
        }
        Some(Pixmap {
            width,
            height,
            pixels: vec![premultiply(fill); (width * height) as usize],
            texts: Vec::new(),
        })
    }

    /// 이미 만들어진 점들로 그림을 만든다. 점은 비치는 정도가 미리 곱해진 것이어야 한다.
    /// 크기와 점의 수가 맞지 않으면 `None`.
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<u32>) -> Option<Pixmap> {
        let count = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?;
        if width <= 0 || height <= 0 || pixels.len() != count {
            return None;
        }
        Some(Pixmap {
            width,
            height,
            pixels,
            texts: Vec::new(),
        })
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// 점들. 위에서 아래로, 줄마다 왼쪽에서 오른쪽으로. 색에 비치는 정도가 곱해져 있다.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn bounds(&self) -> Clip {
        Clip::new(0, 0, self.width, self.height)
    }

    /// 같은 모양에 색만 `argb` 하나로 바꾼 그림 (그림이 비치는 정도는 그대로 곱한다).
    pub fn tinted(&self, argb: u32) -> Pixmap {
        let pixels = self
            .pixels
            .iter()
            .map(|pixel| {
                let alpha = mul255(pixel >> 24, argb >> 24);
                premultiply((alpha << 24) | (argb & 0x00FF_FFFF))
            })
            .collect();
        Pixmap {
            width: self.width,
            height: self.height,
            pixels,
            texts: self.texts.clone(),
        }
    }

    /// `(x, y)`의 색을 보통의 색(`0xAARRGGBB`)으로. 그림 밖이면 `None`.
    pub fn pixel(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some(unpremultiply(self.pixels[(y * self.width + x) as usize]))
    }

    /// `(x, y)`의 색을 바꾼다. 그림 밖이면 `false`.
    pub fn set_pixel(&mut self, x: i32, y: i32, argb: u32) -> bool {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return false;
        }
        self.pixels[(y * self.width + x) as usize] = premultiply(argb);
        true
    }

    /// 그림 전체를 한 색으로 바꾸고 글자도 지운다.
    pub fn erase(&mut self, argb: u32) {
        self.pixels.fill(premultiply(argb));
        self.texts.clear();
    }

    /// 다른 그림의 내용을 그대로 옮겨 온다. 크기가 같아야 한다.
    pub fn copy_from(&mut self, other: &Pixmap) {
        if self.width == other.width && self.height == other.height {
            self.pixels.copy_from_slice(&other.pixels);
            self.texts.clone_from(&other.texts);
        }
    }

    /// 점 좌표에 딱 맞는 사각형을 칠한다.
    pub fn fill_area(&mut self, area: Clip, argb: u32, blend: Blend) {
        let area = area.intersect(self.bounds());
        if area.is_empty() {
            return;
        }
        let source = match blend {
            Blend::Clear => 0,
            _ => premultiply(argb),
        };
        let replace = matches!(blend, Blend::Src | Blend::Clear)
            || (blend == Blend::SrcOver && source >> 24 == 255);
        if blend == Blend::SrcOver && source >> 24 == 0 {
            return;
        }
        for y in area.top..area.bottom {
            let start = (y * self.width + area.left) as usize;
            let row = &mut self.pixels[start..start + (area.right - area.left) as usize];
            if replace {
                row.fill(source);
            } else if blend == Blend::SrcOver {
                for pixel in row {
                    blend_pixel(pixel, source, 255);
                }
            } else {
                for pixel in row {
                    compose_pixel(pixel, source, 255, blend);
                }
            }
        }
    }

    /// 사각형을 칠한다. 좌표가 점 사이에 걸치면 `smooth`일 때 가장자리를 흐리게 한다.
    pub fn fill_rect(
        &mut self,
        (left, top, right, bottom): (f32, f32, f32, f32),
        argb: u32,
        smooth: bool,
        clip: Clip,
    ) {
        if ![left, top, right, bottom].iter().all(|v| v.is_finite()) {
            return;
        }
        let whole = |v: f32| v == v.round();
        if !smooth || (whole(left) && whole(top) && whole(right) && whole(bottom)) {
            let to_int = |v: f32| v.round().clamp(-1e9, 1e9) as i32;
            let area = Clip::new(to_int(left), to_int(top), to_int(right), to_int(bottom));
            self.fill_area(area.intersect(clip), argb, Blend::SrcOver);
            return;
        }
        let corners = vec![(left, top), (right, top), (right, bottom), (left, bottom)];
        self.fill_polygons(&[corners], false, argb, true, clip);
    }

    /// 다각형들을 칠한다. 각 다각형은 마지막 점에서 첫 점으로 닫힌 것으로 본다.
    ///
    /// 겹친 곳을 어떻게 볼지는 `even_odd`가 정한다: 거짓이면 감긴 방향을 세어(서로 반대
    /// 방향으로 감긴 안쪽은 구멍이 된다), 참이면 겹친 횟수가 홀수인 곳만 칠한다.
    pub fn fill_polygons(
        &mut self,
        polygons: &[Vec<(f32, f32)>],
        even_odd: bool,
        argb: u32,
        smooth: bool,
        clip: Clip,
    ) {
        self.fill_polygons_with(polygons, even_odd, argb, smooth, clip, Blend::SrcOver);
    }

    /// [`fill_polygons`](Self::fill_polygons)와 같되 섞는 방법을 고른다: 지우기(`Clear`)는
    /// 덮인 만큼 있던 것을 비우고, 바꿔 칠하기(`Src`)는 덮인 만큼 새 색으로 바꾼다.
    pub fn fill_polygons_with(
        &mut self,
        polygons: &[Vec<(f32, f32)>],
        even_odd: bool,
        argb: u32,
        smooth: bool,
        clip: Clip,
        blend: Blend,
    ) {
        self.fill_polygons_by(polygons, even_odd, argb, None, smooth, clip, blend);
    }

    /// [`fill_polygons_with`](Self::fill_polygons_with)와 같되 색을 점마다 묻는다 (색의 흐름).
    /// `shade`는 점의 한가운데 좌표를 받아 그 점의 색(ARGB)을 준다.
    pub fn fill_polygons_shaded(
        &mut self,
        polygons: &[Vec<(f32, f32)>],
        even_odd: bool,
        shade: &dyn Fn(f32, f32) -> u32,
        smooth: bool,
        clip: Clip,
        blend: Blend,
    ) {
        self.fill_polygons_by(polygons, even_odd, 0, Some(shade), smooth, clip, blend);
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_polygons_by(
        &mut self,
        polygons: &[Vec<(f32, f32)>],
        even_odd: bool,
        argb: u32,
        shade: Option<&dyn Fn(f32, f32) -> u32>,
        smooth: bool,
        clip: Clip,
        blend: Blend,
    ) {
        let clip = clip.intersect(self.bounds());
        let source = match blend {
            Blend::Clear => 0,
            _ => premultiply(argb),
        };
        if clip.is_empty() || (shade.is_none() && blend == Blend::SrcOver && source >> 24 == 0) {
            return;
        }
        let mut edges = Vec::new();
        let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
        for polygon in polygons {
            for (index, &(x0, y0)) in polygon.iter().enumerate() {
                let (x1, y1) = polygon[(index + 1) % polygon.len()];
                if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
                    return;
                }
                min_y = min_y.min(y0);
                max_y = max_y.max(y0);
                if y0 < y1 {
                    edges.push(Edge {
                        x0,
                        y0,
                        x1,
                        y1,
                        direction: 1,
                    });
                } else if y1 < y0 {
                    edges.push(Edge {
                        x0: x1,
                        y0: y1,
                        x1: x0,
                        y1: y0,
                        direction: -1,
                    });
                }
            }
        }
        if edges.is_empty() {
            return;
        }
        let first_row = clip.top.max(min_y.floor().clamp(-1e9, 1e9) as i32);
        let last_row = clip.bottom.min(max_y.ceil().clamp(-1e9, 1e9) as i32);
        let width = (clip.right - clip.left) as usize;
        let samples = if smooth { SUBSAMPLES } else { 1 };
        let weight = 1.0 / samples as f32;
        // 이 줄의 점마다 덮인 정도 (0~1).
        let mut cover = vec![0f32; width];
        let mut crossings: Vec<(f32, i32)> = Vec::new();
        for row in first_row..last_row {
            // 이 줄에서 건드린 점의 범위.
            let (mut low, mut high) = (width, 0usize);
            for sample in 0..samples {
                let y = row as f32 + (sample as f32 + 0.5) * weight;
                crossings.clear();
                for edge in &edges {
                    if edge.y0 <= y && y < edge.y1 {
                        let along = (y - edge.y0) / (edge.y1 - edge.y0);
                        crossings.push((edge.x0 + along * (edge.x1 - edge.x0), edge.direction));
                    }
                }
                crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
                let inside = |winding: i32| {
                    if even_odd {
                        winding & 1 != 0
                    } else {
                        winding != 0
                    }
                };
                let mut winding = 0;
                let mut start = 0.0;
                for &(x, direction) in &crossings {
                    let before = inside(winding);
                    winding += direction;
                    let after = inside(winding);
                    if !before && after {
                        start = x;
                    } else if before && !after {
                        // [start, x) 구간을 이 줄에 더한다.
                        let a = (start - clip.left as f32).max(0.0);
                        let b = (x - clip.left as f32).min(width as f32);
                        if b <= a {
                            continue;
                        }
                        if smooth {
                            let (first, last) = (a.floor() as usize, b.floor() as usize);
                            if first == last {
                                cover[first] += (b - a) * weight;
                            } else {
                                cover[first] += (first as f32 + 1.0 - a) * weight;
                                for value in &mut cover[first + 1..last] {
                                    *value += weight;
                                }
                                if last < width {
                                    cover[last] += (b - last as f32) * weight;
                                }
                            }
                            low = low.min(first);
                            high = high.max((last + 1).min(width));
                        } else {
                            // 점의 한가운데가 구간 안에 있는 점만 칠한다.
                            let first = (a - 0.5).ceil().max(0.0) as usize;
                            let last = ((b - 0.5).ceil().max(0.0) as usize).min(width);
                            for value in cover.iter_mut().take(last).skip(first) {
                                *value = 1.0;
                            }
                            if first < last {
                                low = low.min(first);
                                high = high.max(last);
                            }
                        }
                    }
                }
            }
            if low >= high {
                continue;
            }
            let start = (row * self.width + clip.left) as usize;
            for index in low..high {
                let amount = cover[index];
                cover[index] = 0.0;
                if amount > 0.0 {
                    let coverage = (amount.min(1.0) * 255.0).round() as u32;
                    let source = match (shade, blend) {
                        (Some(shade), Blend::Clear) => {
                            let _ = shade;
                            0
                        }
                        (Some(shade), _) => premultiply(shade(
                            (clip.left + index as i32) as f32 + 0.5,
                            row as f32 + 0.5,
                        )),
                        (None, _) => source,
                    };
                    let target = &mut self.pixels[start + index];
                    match blend {
                        Blend::SrcOver => blend_pixel(target, source, coverage),
                        _ => compose_pixel(target, source, coverage, blend),
                    }
                }
            }
        }
    }

    /// 다른 그림의 한 부분(`from`)을 이 그림의 `to` 자리에 맞춰 늘이거나 줄여 그린다.
    /// `alpha`(0~255)만큼 비치게 한다. 늘일 때는 가장 가까운 점을 그대로 쓴다.
    pub fn draw_pixmap(
        &mut self,
        source: &Pixmap,
        from: Clip,
        (left, top, right, bottom): (f32, f32, f32, f32),
        alpha: u8,
        clip: Clip,
    ) {
        let from = from.intersect(source.bounds());
        if from.is_empty() || alpha == 0 {
            return;
        }
        if ![left, top, right, bottom].iter().all(|v| v.is_finite()) {
            return;
        }
        let (span_x, span_y) = (right - left, bottom - top);
        if span_x <= 0.0 || span_y <= 0.0 {
            return;
        }
        let to_int = |v: f32| v.round().clamp(-1e9, 1e9) as i32;
        let area = Clip::new(to_int(left), to_int(top), to_int(right), to_int(bottom))
            .intersect(clip)
            .intersect(self.bounds());
        if area.is_empty() {
            return;
        }
        let (from_w, from_h) = (from.right - from.left, from.bottom - from.top);
        // 이 그림의 가로 점마다 원본의 어느 점을 쓸지 미리 정한다.
        let columns: Vec<usize> = (area.left..area.right)
            .map(|x| {
                let along = (x as f32 + 0.5 - left) / span_x * from_w as f32;
                (from.left + (along.floor() as i32).clamp(0, from_w - 1)) as usize
            })
            .collect();
        let coverage = u32::from(alpha);
        for y in area.top..area.bottom {
            let along = (y as f32 + 0.5 - top) / span_y * from_h as f32;
            let source_y = from.top + (along.floor() as i32).clamp(0, from_h - 1);
            let source_row = (source_y * source.width) as usize;
            let target_row = (y * self.width + area.left) as usize;
            for (index, &column) in columns.iter().enumerate() {
                let pixel = source.pixels[source_row + column];
                if pixel >> 24 != 0 {
                    blend_pixel(&mut self.pixels[target_row + index], pixel, coverage);
                }
            }
        }
    }

    /// [`Pixmap::draw_pixmap`]과 같지만 돌리거나 뒤집어 그린다. `to`는 돌리기 전의 자리이고,
    /// `matrix`(a, b, c, d, e, f)는 그 자리의 점 (x, y)를 이 그림의 점
    /// (a·x + c·y + e, b·x + d·y + f)로 옮긴다. 이 그림의 점마다 거꾸로 옮겨 원본의 가장
    /// 가까운 점을 쓴다.
    pub fn draw_pixmap_turned(
        &mut self,
        source: &Pixmap,
        from: Clip,
        (left, top, right, bottom): (f32, f32, f32, f32),
        matrix: [f32; 6],
        alpha: u8,
        clip: Clip,
    ) {
        let from = from.intersect(source.bounds());
        let [a, b, c, d, e, f] = matrix;
        let determinant = a * d - b * c;
        let (span_x, span_y) = (right - left, bottom - top);
        let numbers = [left, top, right, bottom, a, b, c, d, e, f];
        if from.is_empty()
            || alpha == 0
            || !numbers.iter().all(|v| v.is_finite())
            || determinant.abs() < 1e-9
            || span_x <= 0.0
            || span_y <= 0.0
        {
            return;
        }
        let map = |(x, y): (f32, f32)| (a * x + c * y + e, b * x + d * y + f);
        let corners = [(left, top), (right, top), (right, bottom), (left, bottom)].map(map);
        let low = |v: [f32; 4]| v.into_iter().fold(f32::INFINITY, f32::min);
        let high = |v: [f32; 4]| v.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let to_int = |v: f32| v.clamp(-1e9, 1e9) as i32;
        let area = Clip::new(
            to_int(low(corners.map(|p| p.0)).floor()),
            to_int(low(corners.map(|p| p.1)).floor()),
            to_int(high(corners.map(|p| p.0)).ceil()),
            to_int(high(corners.map(|p| p.1)).ceil()),
        )
        .intersect(clip)
        .intersect(self.bounds());
        if area.is_empty() {
            return;
        }
        let (from_w, from_h) = (from.right - from.left, from.bottom - from.top);
        let coverage = u32::from(alpha);
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                // 이 점을 돌리기 전의 자리로 되돌린다.
                let (px, py) = (x as f32 + 0.5 - e, y as f32 + 0.5 - f);
                let back_x = (d * px - c * py) / determinant;
                let back_y = (a * py - b * px) / determinant;
                let along_x = ((back_x - left) / span_x * from_w as f32).floor();
                let along_y = ((back_y - top) / span_y * from_h as f32).floor();
                if along_x < 0.0
                    || along_y < 0.0
                    || along_x >= from_w as f32
                    || along_y >= from_h as f32
                {
                    continue;
                }
                let source_x = from.left + along_x as i32;
                let source_y = from.top + along_y as i32;
                let pixel = source.pixels[(source_y * source.width + source_x) as usize];
                if pixel >> 24 != 0 {
                    let target = (y * self.width + x) as usize;
                    blend_pixel(&mut self.pixels[target], pixel, coverage);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(width: i32, height: i32) -> Pixmap {
        Pixmap::new(width, height, 0).unwrap()
    }

    #[test]
    fn sizes_are_checked() {
        assert!(Pixmap::new(0, 5, 0).is_none());
        assert!(Pixmap::new(5, -1, 0).is_none());
        assert!(Pixmap::new(MAX_SIDE + 1, 1, 0).is_none());
        assert!(Pixmap::new(MAX_SIDE, MAX_SIDE, 0).is_none());
        assert_eq!(Pixmap::new(3, 2, 0xFF112233).unwrap().pixels().len(), 6);
    }

    #[test]
    fn colors_round_trip_through_premultiplication() {
        assert_eq!(premultiply(0xFF336699), 0xFF336699);
        assert_eq!(premultiply(0x80FF0000), 0x80800000);
        assert_eq!(premultiply(0x00FFFFFF), 0);
        assert_eq!(unpremultiply(0x80800000), 0x80FF0000);
        let mut map = blank(2, 2);
        assert!(map.set_pixel(1, 1, 0x80FF0000));
        assert_eq!(map.pixel(1, 1), Some(0x80FF0000));
        assert_eq!(map.pixel(2, 0), None);
        assert!(!map.set_pixel(-1, 0, 0));
    }

    #[test]
    fn whole_rectangles_are_filled_exactly() {
        let mut map = blank(6, 6);
        map.fill_rect((1.0, 2.0, 4.0, 5.0), 0xFF00FF00, true, map.bounds());
        for y in 0..6 {
            for x in 0..6 {
                let inside = (1..4).contains(&x) && (2..5).contains(&y);
                let expected = if inside { 0xFF00FF00 } else { 0 };
                assert_eq!(map.pixel(x, y), Some(expected), "({x}, {y})");
            }
        }
    }

    #[test]
    fn translucent_colors_mix_with_what_is_there() {
        let mut map = Pixmap::new(1, 1, 0xFF000000).unwrap();
        map.fill_area(map.bounds(), 0x80FF0000, Blend::SrcOver);
        // 검정 위에 절반 비치는 빨강: 절반 밝기의 빨강이 된다.
        assert_eq!(map.pixel(0, 0), Some(0xFF800000));
        map.fill_area(map.bounds(), 0x80FF0000, Blend::Src);
        assert_eq!(map.pixel(0, 0), Some(0x80FF0000));
        map.fill_area(map.bounds(), 0xFFFFFFFF, Blend::Clear);
        assert_eq!(map.pixel(0, 0), Some(0));
    }

    #[test]
    fn edges_between_pixels_are_smoothed() {
        let mut map = Pixmap::new(4, 1, 0xFF000000).unwrap();
        // 왼쪽 점의 절반만 덮는다.
        map.fill_rect((0.5, 0.0, 2.0, 1.0), 0xFFFFFFFF, true, map.bounds());
        assert_eq!(map.pixel(0, 0), Some(0xFF808080));
        assert_eq!(map.pixel(1, 0), Some(0xFFFFFFFF));
        assert_eq!(map.pixel(2, 0), Some(0xFF000000));
        // 매끄럽게 하지 않으면 가장 가까운 점 경계에 맞춘다.
        let mut hard = Pixmap::new(4, 1, 0xFF000000).unwrap();
        hard.fill_rect((0.6, 0.0, 2.4, 1.0), 0xFFFFFFFF, false, hard.bounds());
        assert_eq!(hard.pixel(0, 0), Some(0xFF000000));
        assert_eq!(hard.pixel(1, 0), Some(0xFFFFFFFF));
        assert_eq!(hard.pixel(2, 0), Some(0xFF000000));
    }

    #[test]
    fn half_covered_rows_get_half_the_color() {
        let mut map = Pixmap::new(2, 2, 0xFF000000).unwrap();
        let shape = vec![(0.0, 0.5), (2.0, 0.5), (2.0, 2.0), (0.0, 2.0)];
        map.fill_polygons(&[shape], false, 0xFFFFFFFF, true, map.bounds());
        assert_eq!(map.pixel(0, 0), Some(0xFF808080));
        assert_eq!(map.pixel(1, 1), Some(0xFFFFFFFF));
    }

    fn square(left: f32, top: f32, right: f32, bottom: f32, clockwise: bool) -> Vec<(f32, f32)> {
        let mut points = vec![(left, top), (right, top), (right, bottom), (left, bottom)];
        if !clockwise {
            points.reverse();
        }
        points
    }

    #[test]
    fn opposite_windings_make_a_hole() {
        let mut map = blank(9, 9);
        let ring = [
            square(0.0, 0.0, 9.0, 9.0, true),
            square(3.0, 3.0, 6.0, 6.0, false),
        ];
        map.fill_polygons(&ring, false, 0xFF0000FF, true, map.bounds());
        assert_eq!(map.pixel(1, 1), Some(0xFF0000FF));
        assert_eq!(map.pixel(4, 4), Some(0), "안쪽은 구멍");
        assert_eq!(map.pixel(7, 4), Some(0xFF0000FF));

        // 같은 방향으로 감기면 구멍이 아니다.
        let mut solid = blank(9, 9);
        let same = [
            square(0.0, 0.0, 9.0, 9.0, true),
            square(3.0, 3.0, 6.0, 6.0, true),
        ];
        solid.fill_polygons(&same, false, 0xFF0000FF, true, solid.bounds());
        assert_eq!(solid.pixel(4, 4), Some(0xFF0000FF));
        // 겹친 횟수로 보면 같은 방향이어도 구멍이다.
        let mut parity = blank(9, 9);
        parity.fill_polygons(&same, true, 0xFF0000FF, true, parity.bounds());
        assert_eq!(parity.pixel(4, 4), Some(0));
    }

    #[test]
    fn nothing_is_drawn_outside_the_clip() {
        let mut map = blank(8, 8);
        let clip = Clip::new(2, 2, 5, 5);
        map.fill_polygons(
            &[square(-10.0, -10.0, 20.0, 20.0, true)],
            false,
            0xFFFFFFFF,
            true,
            clip,
        );
        map.fill_rect((0.0, 0.0, 8.0, 8.0), 0xFFFFFFFF, false, clip);
        let painted = map.pixels().iter().filter(|&&p| p != 0).count();
        assert_eq!(painted, 9);
        assert_eq!(map.pixel(2, 2), Some(0xFFFFFFFF));
        assert_eq!(map.pixel(5, 5), Some(0));
    }

    #[test]
    fn odd_shapes_do_not_panic() {
        let mut map = blank(4, 4);
        let clip = map.bounds();
        map.fill_polygons(&[vec![]], false, 0xFFFFFFFF, true, clip);
        map.fill_polygons(&[vec![(1.0, 1.0)]], false, 0xFFFFFFFF, true, clip);
        map.fill_polygons(
            &[vec![(0.0, 0.0), (f32::NAN, 1.0), (2.0, 2.0)]],
            false,
            0xFFFFFFFF,
            true,
            clip,
        );
        map.fill_polygons(
            &[vec![(-1e30, -1e30), (1e30, -1e30), (1e30, 1e30)]],
            false,
            0xFFFFFFFF,
            true,
            clip,
        );
        map.fill_rect((f32::INFINITY, 0.0, 1.0, 1.0), 0xFFFFFFFF, true, clip);
        map.fill_rect((-1e30, -1e30, 1e30, 1e30), 0xFF000000, false, clip);
        assert_eq!(map.pixel(0, 0), Some(0xFF000000));
    }

    #[test]
    fn pictures_are_copied_scaled_and_blended() {
        let mut small = blank(2, 1);
        small.set_pixel(0, 0, 0xFFFF0000);
        small.set_pixel(1, 0, 0xFF0000FF);
        let mut map = Pixmap::new(6, 2, 0xFF000000).unwrap();
        let clip = map.bounds();
        // 두 배로 늘여 (1, 0)에.
        map.draw_pixmap(&small, small.bounds(), (1.0, 0.0, 5.0, 2.0), 255, clip);
        assert_eq!(map.pixel(0, 0), Some(0xFF000000));
        assert_eq!(map.pixel(1, 1), Some(0xFFFF0000));
        assert_eq!(map.pixel(2, 0), Some(0xFFFF0000));
        assert_eq!(map.pixel(3, 0), Some(0xFF0000FF));
        assert_eq!(map.pixel(5, 0), Some(0xFF000000));
        // 절반만 비치게.
        let mut faint = Pixmap::new(2, 1, 0xFF000000).unwrap();
        let clip = faint.bounds();
        faint.draw_pixmap(&small, small.bounds(), (0.0, 0.0, 2.0, 1.0), 128, clip);
        assert_eq!(faint.pixel(0, 0), Some(0xFF800000));
        // 투명한 점은 아래 것을 그대로 둔다.
        let hollow = blank(2, 1);
        faint.draw_pixmap(&hollow, hollow.bounds(), (0.0, 0.0, 2.0, 1.0), 255, clip);
        assert_eq!(faint.pixel(0, 0), Some(0xFF800000));
    }

    #[test]
    fn porter_duff_modes_keep_or_cut_what_was_there() {
        // 왼쪽 절반만 파랗게 칠해 둔 그림에 빨강을 여러 방식으로 덮는다.
        let after = |blend: Blend| {
            let mut map = Pixmap::new(4, 1, 0).unwrap();
            map.fill_area(Clip::new(0, 0, 2, 1), 0xFF0000FF, Blend::Src);
            map.fill_area(map.bounds(), 0xFFFF0000, blend);
            (map.pixel(0, 0).unwrap(), map.pixel(3, 0).unwrap())
        };
        assert_eq!(after(Blend::SrcAtop), (0xFFFF0000, 0), "있던 곳에만 덧칠");
        assert_eq!(after(Blend::SrcIn), (0xFFFF0000, 0));
        assert_eq!(after(Blend::SrcOut), (0, 0xFFFF0000), "없던 곳에만");
        assert_eq!(
            after(Blend::DstOver),
            (0xFF0000FF, 0xFFFF0000),
            "뒤에 칠하기"
        );
        assert_eq!(after(Blend::DstIn), (0xFF0000FF, 0));
        assert_eq!(after(Blend::DstOut), (0, 0), "새 색이 있는 곳을 지운다");
        assert_eq!(after(Blend::Xor), (0, 0xFFFF0000));
        assert_eq!(after(Blend::Dst), (0xFF0000FF, 0));
        assert_eq!(
            after(Blend::Multiply),
            (0xFF000000, 0xFFFF0000),
            "곱하면 검정"
        );
        assert_eq!(after(Blend::Screen), (0xFFFF00FF, 0xFFFF0000));
        assert_eq!(after(Blend::Add), (0xFFFF00FF, 0xFFFF0000));
        assert_eq!(after(Blend::Darken), (0xFF000000, 0xFFFF0000));
        assert_eq!(after(Blend::Lighten), (0xFFFF00FF, 0xFFFF0000));
    }

    #[test]
    fn erasing_a_polygon_leaves_a_hole() {
        let mut map = Pixmap::new(8, 8, 0xFF00FF00).unwrap();
        let square = vec![(2.0, 2.0), (6.0, 2.0), (6.0, 6.0), (2.0, 6.0)];
        let all = map.bounds();
        map.fill_polygons_with(&[square], false, 0xFFFFFFFF, true, all, Blend::Clear);
        assert_eq!(map.pixel(4, 4), Some(0), "안쪽은 비었다");
        assert_eq!(map.pixel(0, 0), Some(0xFF00FF00), "바깥은 그대로");
    }

    #[test]
    fn a_turned_picture_lands_upside_down() {
        // 2x1 그림(빨강, 파랑)을 반 바퀴 돌려 (2,1)~(4,2)에 그린다: 좌우가 바뀐다.
        let mut picture = Pixmap::new(2, 1, 0).unwrap();
        picture.pixels[0] = 0xffff0000;
        picture.pixels[1] = 0xff0000ff;
        let mut target = Pixmap::new(6, 4, 0).unwrap();
        let whole = target.bounds();
        // (x, y) → (6 - x, 4 - y): 가운데 (3, 2)를 중심으로 반 바퀴.
        let matrix = [-1.0, 0.0, 0.0, -1.0, 6.0, 4.0];
        target.draw_pixmap_turned(
            &picture,
            picture.bounds(),
            (2.0, 2.0, 4.0, 3.0),
            matrix,
            255,
            whole,
        );
        // 돌리기 전 자리 (2,2)~(4,3)은 (2,1)~(4,2)로 간다. 빨강은 오른쪽에.
        assert_eq!(target.pixels[6 + 2], 0xff0000ff);
        assert_eq!(target.pixels[6 + 3], 0xffff0000);
        assert_eq!(target.pixels.iter().filter(|p| **p != 0).count(), 2);
        // 넓이가 0이 되는 행렬에서는 아무것도 그리지 않는다.
        target.draw_pixmap_turned(
            &picture,
            picture.bounds(),
            (0.0, 0.0, 6.0, 4.0),
            [0.0; 6],
            255,
            whole,
        );
        assert_eq!(target.pixels.iter().filter(|p| **p != 0).count(), 2);
    }

    #[test]
    fn a_shaded_fill_asks_the_colour_of_each_pixel() {
        let mut map = blank(4, 2);
        let square = vec![vec![(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]];
        let bounds = map.bounds();
        map.fill_polygons_shaded(
            &square,
            false,
            &|x, _| if x < 2.0 { 0xFFFF_0000 } else { 0xFF00_00FF },
            false,
            bounds,
            Blend::SrcOver,
        );
        assert_eq!(map.pixel(0, 0), Some(0xFFFF_0000));
        assert_eq!(map.pixel(1, 1), Some(0xFFFF_0000));
        assert_eq!(map.pixel(2, 0), Some(0xFF00_00FF));
        assert_eq!(map.pixel(3, 1), Some(0xFF00_00FF));
    }

    #[test]
    fn tinting_keeps_the_shape_and_changes_the_colour() {
        let mut map = blank(2, 1);
        map.set_pixel(0, 0, 0xFF00_0000);
        map.set_pixel(1, 0, 0x8000_FF00);
        let red = map.tinted(0xFFFF_0000);
        assert_eq!(red.pixel(0, 0), Some(0xFFFF_0000));
        assert_eq!(red.pixel(1, 0).map(|p| p >> 24), Some(0x80));
        assert_eq!(red.pixel(1, 0).map(|p| (p >> 16) & 0xFF), Some(0xFF));
        assert_eq!(blank(2, 1).tinted(0xFFFF_0000).pixel(0, 0), Some(0));
    }
}
