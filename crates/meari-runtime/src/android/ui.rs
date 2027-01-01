//! 뷰 트리의 측정, 배치, 그리기, 클릭 전달.
//!
//! 안드로이드의 규칙을 줄인 것이다. 부모가 자식에게 쓸 수 있는 자리를 알려 주고
//! ([`Spec`]), 자식이 자기 크기를 정한 뒤(측정), 부모가 자식의 자리를 정한다(배치).
//! - LinearLayout: 자식을 한 줄로 놓고, 남는 자리를 `layout_weight`대로 나눈다.
//! - FrameLayout: 자식을 겹쳐 놓는다.
//! - 화면의 뿌리 뷰는 창 전체를 차지한다.

use super::views::default_layout;
use super::Dim;
use super::{view, view_mut, GroupKind, LayoutParams, Parent, Visibility, Widget};
use crate::canvas::{Canvas, Color, Rect, Size};
use crate::pixmap::TextAlign;
use crate::{ErrorKind, ObjRef, Result, Runtime, Value};

/// 글자 높이(픽셀)의 기본값.
const FONT_PX: i32 = 18;
/// TextView의 글자 둘레 여백.
const TEXT_PADDING: [i32; 4] = [4, 4, 4, 4];
/// Button의 글자 둘레 여백 (왼쪽, 위, 오른쪽, 아래).
const BUTTON_PADDING: [i32; 4] = [16, 10, 16, 10];
/// Button의 가장 작은 높이 (안드로이드의 버튼과 같은 48dp).
const BUTTON_MIN_HEIGHT: i32 = 48;
/// Button의 바탕이 자기 자리 안쪽으로 들어가는 정도.
const BUTTON_INSET: i32 = 2;
/// 뷰가 이보다 깊게 중첩되면 오류로 멈춘다 (Rust 스택 보호).
pub(crate) const MAX_DEPTH: usize = 256;

// `android.view.Gravity`의 값들.
const GRAVITY_HORIZONTAL_MASK: i32 = 0x07;
const GRAVITY_CENTER_HORIZONTAL: i32 = 0x01;
const GRAVITY_RIGHT: i32 = 0x05;
const GRAVITY_VERTICAL_MASK: i32 = 0x70;
const GRAVITY_CENTER_VERTICAL: i32 = 0x10;
const GRAVITY_BOTTOM: i32 = 0x50;
const GRAVITY_CENTER: i32 = 0x11;

/// 테마에 따른 기본 색.
struct Palette {
    window: Color,
    text: Color,
    disabled_text: Color,
    button: Color,
}

fn palette(runtime: &Runtime) -> Palette {
    if runtime.dark_theme() {
        Palette {
            window: Color(0x303030),
            text: Color(0xFFFFFF),
            disabled_text: Color(0x8A8A8A),
            button: Color(0x5A595B),
        }
    } else {
        Palette {
            window: Color::WHITE,
            text: Color::BLACK,
            disabled_text: Color(0x9E9E9E),
            button: Color(0xE0E0E0),
        }
    }
}

pub(crate) fn too_deep() -> crate::Error {
    ErrorKind::Unsupported("뷰가 너무 깊게 중첩되어 있습니다".into()).into()
}

/// 부모가 자식에게 주는 자리의 조건.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Spec {
    /// 정확히 이 크기여야 한다.
    Exactly(i32),
    /// 이 크기까지 쓸 수 있다.
    AtMost(i32),
}

impl Spec {
    /// 내용의 크기가 이만큼일 때 실제로 가질 크기.
    fn resolve(self, content: i32) -> i32 {
        match self {
            Spec::Exactly(size) => size,
            Spec::AtMost(limit) => content.min(limit),
        }
        .max(0)
    }

    /// 이미 `used`만큼 쓰인 자리에서, 이 크기를 바라는 자식에게 줄 조건.
    fn for_child(self, used: i32, wanted: Dim) -> Spec {
        let left = |size: i32| (size - used).max(0);
        match (wanted, self) {
            (Dim::Exact(size), _) => Spec::Exactly(size.max(0)),
            (Dim::Match, Spec::Exactly(size)) => Spec::Exactly(left(size)),
            (Dim::Match | Dim::Wrap, Spec::Exactly(size) | Spec::AtMost(size)) => {
                Spec::AtMost(left(size))
            }
        }
    }
}

/// 뷰 종류의 기본 안쪽 여백.
pub(crate) fn default_padding(widget: &Widget) -> [i32; 4] {
    match widget {
        Widget::Text { button: true, .. } => BUTTON_PADDING,
        Widget::Text { .. } => TEXT_PADDING,
        _ => [0; 4],
    }
}

fn padding_of(data: &super::ViewData) -> [i32; 4] {
    data.padding.unwrap_or(default_padding(&data.widget))
}

/// 자식이 부모에게 바라는 것. 정하지 않았으면 부모 종류의 기본값.
fn layout_of(runtime: &Runtime, child: ObjRef, kind: GroupKind) -> Result<LayoutParams> {
    Ok(view(runtime, child)?
        .layout
        .unwrap_or_else(|| default_layout(kind)))
}

/// 자리를 차지하는 자식들 (GONE이 아닌 것).
fn present(runtime: &Runtime, children: &[ObjRef]) -> Result<Vec<ObjRef>> {
    let mut present = Vec::with_capacity(children.len());
    for &child in children {
        if view(runtime, child)?.visibility != Visibility::Gone {
            present.push(child);
        }
    }
    Ok(present)
}

/// 뿌리 뷰를 창 크기에 맞춰 배치하고 그린다.
pub fn render(
    runtime: &mut Runtime,
    root: ObjRef,
    canvas: &mut dyn Canvas,
    width: i32,
    height: i32,
) -> Result<()> {
    let window = Rect::new(0, 0, width, height);
    canvas.fill_rect(window, palette(runtime).window);
    measure(
        runtime,
        canvas,
        root,
        Spec::Exactly(width),
        Spec::Exactly(height),
        0,
    )?;
    place(runtime, root, window, 0)?;
    super::graphics::prepare(runtime, root, 0)?;
    draw(runtime, canvas, root, 0)
}

/// 글자의 줄들과 한 줄의 높이. 줄바꿈 문자에서 나누고, `max_width`가 있으면 그보다 긴
/// 줄을 낱말 사이(빈칸)에서 접는다. 낱말 하나가 너비를 넘으면 글자 사이에서 자른다.
fn text_lines(
    canvas: &mut dyn Canvas,
    text: &str,
    font: i32,
    max_width: Option<i32>,
) -> (Vec<String>, i32) {
    let line_height = canvas
        .text_size(text.split('\n').next().unwrap_or(""), font)
        .height;
    let mut lines = Vec::new();
    for line in text.split('\n') {
        match max_width {
            Some(max) if max > 0 && canvas.text_size(line, font).width > max => {
                wrap_line(canvas, line, font, max, &mut lines)
            }
            _ => lines.push(line.to_string()),
        }
    }
    (lines, line_height)
}

/// 너비를 넘는 한 줄을 여러 줄로 접어 `lines`에 더한다.
fn wrap_line(canvas: &mut dyn Canvas, line: &str, font: i32, max: i32, lines: &mut Vec<String>) {
    let mut current = String::new();
    for word in line.split(' ') {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if canvas.text_size(&candidate, font).width <= max {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
        // 낱말 하나가 한 줄보다 길면 들어가는 만큼씩 자른다.
        for letter in word.chars() {
            let mut longer = current.clone();
            longer.push(letter);
            if !current.is_empty() && canvas.text_size(&longer, font).width > max {
                lines.push(std::mem::replace(&mut current, letter.to_string()));
            } else {
                current = longer;
            }
        }
    }
    lines.push(current);
}

/// 뷰의 크기를 정해 `measured`에 적고 돌려준다.
fn measure(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view(runtime, object)?;
    let padding = padding_of(data);
    let (pad_w, pad_h) = (padding[0] + padding[2], padding[1] + padding[3]);
    let size = match &data.widget {
        Widget::Plain => Size {
            width: width.resolve(pad_w),
            height: height.resolve(pad_h),
        },
        Widget::Text {
            text,
            size,
            lines,
            button,
            ..
        } => {
            let font = size.unwrap_or(FONT_PX);
            // 부모가 너비를 정해 주었으면 그 안에 들어가게 줄을 접는다.
            let (Spec::Exactly(limit) | Spec::AtMost(limit)) = width;
            let limit = Some(limit - pad_w);
            let (text_lines, line_height) = text_lines(canvas, text, font, limit);
            let text_width = text_lines
                .iter()
                .map(|line| canvas.text_size(line, font).width)
                .max()
                .unwrap_or(0);
            let count = lines.unwrap_or(text_lines.len() as i32);
            let minimum = if *button { BUTTON_MIN_HEIGHT } else { 0 };
            Size {
                width: width.resolve(text_width + pad_w),
                height: height.resolve((count * line_height + pad_h).max(minimum)),
            }
        }
        Widget::Group { kind, children, .. } => {
            let (kind, children) = (*kind, children.clone());
            let children = present(runtime, &children)?;
            let inner_w = shrink(width, pad_w);
            let inner_h = shrink(height, pad_h);
            let content = match kind {
                GroupKind::Linear { vertical } => measure_linear(
                    runtime, canvas, &children, vertical, inner_w, inner_h, depth,
                )?,
                GroupKind::Frame => {
                    measure_frame(runtime, canvas, &children, inner_w, inner_h, depth)?
                }
            };
            Size {
                width: width.resolve(content.width + pad_w),
                height: height.resolve(content.height + pad_h),
            }
        }
    };
    view_mut(runtime, object)?.measured = size;
    Ok(size)
}

/// 안쪽 여백만큼 줄인 조건.
fn shrink(spec: Spec, by: i32) -> Spec {
    match spec {
        Spec::Exactly(size) => Spec::Exactly((size - by).max(0)),
        Spec::AtMost(size) => Spec::AtMost((size - by).max(0)),
    }
}

/// 한 줄로 놓는 자식들을 측정하고 내용 전체의 크기를 돌려준다.
///
/// 아래에서 "길이"는 늘어놓는 방향(세로 배치면 높이), "폭"은 그 반대 방향이다.
fn measure_linear(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    vertical: bool,
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let kind = GroupKind::Linear { vertical };
    let (main, cross) = if vertical {
        (height, width)
    } else {
        (width, height)
    };
    // (길이, 폭)을 (너비, 높이)로, 또는 그 반대로.
    let size_of = |length: i32, breadth: i32| {
        if vertical {
            Size {
                width: breadth,
                height: length,
            }
        } else {
            Size {
                width: length,
                height: breadth,
            }
        }
    };
    let split = |size: Size| {
        if vertical {
            (size.height, size.width)
        } else {
            (size.width, size.height)
        }
    };
    let specs = |length: Spec, breadth: Spec| {
        if vertical {
            (breadth, length)
        } else {
            (length, breadth)
        }
    };
    // 자식의 (길이 쪽 바깥 여백, 폭 쪽 바깥 여백, 바라는 길이, 바라는 폭).
    let wants = |layout: &LayoutParams| {
        let [left, top, right, bottom] = layout.margin;
        if vertical {
            (top + bottom, left + right, layout.height, layout.width)
        } else {
            (left + right, top + bottom, layout.width, layout.height)
        }
    };

    let mut used = 0;
    let mut widest = 0;
    let mut total_weight = 0.0;
    let mut lengths = Vec::with_capacity(children.len());
    for &child in children {
        let layout = layout_of(runtime, child, kind)?;
        let (margin_main, margin_cross, want_main, want_cross) = wants(&layout);
        let (w, h) = specs(
            main.for_child(used + margin_main, want_main),
            cross.for_child(margin_cross, want_cross),
        );
        let (length, breadth) = split(measure(runtime, canvas, child, w, h, depth + 1)?);
        used += length + margin_main;
        widest = widest.max(breadth + margin_cross);
        total_weight += layout.weight.max(0.0);
        lengths.push(length);
    }

    // 자리가 남으면 weight가 있는 자식들이 비율대로 나눠 갖는다.
    if let Spec::Exactly(available) = main {
        let extra = available - used;
        if extra > 0 && total_weight > 0.0 {
            let mut left = extra;
            let mut weight_left = total_weight;
            for (index, &child) in children.iter().enumerate() {
                let layout = layout_of(runtime, child, kind)?;
                if layout.weight <= 0.0 {
                    continue;
                }
                let share = (left as f32 * layout.weight / weight_left) as i32;
                left -= share;
                weight_left -= layout.weight;
                let (_, margin_cross, _, want_cross) = wants(&layout);
                let length = lengths[index] + share;
                let (w, h) = specs(
                    Spec::Exactly(length),
                    cross.for_child(margin_cross, want_cross),
                );
                let (_, breadth) = split(measure(runtime, canvas, child, w, h, depth + 1)?);
                widest = widest.max(breadth + margin_cross);
                lengths[index] = length;
                used += share;
            }
        }
    }

    // 폭이 정해져 있지 않았다면, 부모만큼 넓어지려는 자식들은 가장 넓은 자식에 맞춘다.
    if !matches!(cross, Spec::Exactly(_)) {
        let breadth = cross.resolve(widest);
        for (index, &child) in children.iter().enumerate() {
            let layout = layout_of(runtime, child, kind)?;
            let (_, margin_cross, _, want_cross) = wants(&layout);
            if want_cross == Dim::Match {
                let (w, h) = specs(
                    Spec::Exactly(lengths[index]),
                    Spec::Exactly((breadth - margin_cross).max(0)),
                );
                measure(runtime, canvas, child, w, h, depth + 1)?;
            }
        }
    }
    Ok(size_of(used, widest))
}

/// 겹쳐 놓는 자식들을 측정하고 가장 큰 자식의 크기를 돌려준다.
fn measure_frame(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let mut content = Size::default();
    for &child in children {
        let layout = layout_of(runtime, child, GroupKind::Frame)?;
        let [left, top, right, bottom] = layout.margin;
        let size = measure(
            runtime,
            canvas,
            child,
            width.for_child(left + right, layout.width),
            height.for_child(top + bottom, layout.height),
            depth + 1,
        )?;
        content.width = content.width.max(size.width + left + right);
        content.height = content.height.max(size.height + top + bottom);
    }
    // 크기가 정해져 있지 않았다면, 부모만큼 커지려는 자식들을 정해진 크기에 맞춘다.
    if !matches!((width, height), (Spec::Exactly(_), Spec::Exactly(_))) {
        let (full_w, full_h) = (width.resolve(content.width), height.resolve(content.height));
        for &child in children {
            let layout = layout_of(runtime, child, GroupKind::Frame)?;
            if layout.width != Dim::Match && layout.height != Dim::Match {
                continue;
            }
            let [left, top, right, bottom] = layout.margin;
            let measured = view(runtime, child)?.measured;
            let w = match layout.width {
                Dim::Match => Spec::Exactly((full_w - left - right).max(0)),
                _ => Spec::Exactly(measured.width),
            };
            let h = match layout.height {
                Dim::Match => Spec::Exactly((full_h - top - bottom).max(0)),
                _ => Spec::Exactly(measured.height),
            };
            measure(runtime, canvas, child, w, h, depth + 1)?;
        }
    }
    Ok(content)
}

/// 정렬 값에 따라, `space` 안에서 크기 `size`인 것이 시작할 자리 (0, 가운데, 끝).
fn align(space: i32, size: i32, center: bool, end: bool) -> i32 {
    if center {
        (space - size) / 2
    } else if end {
        space - size
    } else {
        0
    }
}

fn align_horizontal(gravity: i32, space: i32, size: i32) -> i32 {
    let gravity = gravity & GRAVITY_HORIZONTAL_MASK;
    align(
        space,
        size,
        gravity == GRAVITY_CENTER_HORIZONTAL,
        gravity == GRAVITY_RIGHT,
    )
}

fn align_vertical(gravity: i32, space: i32, size: i32) -> i32 {
    let gravity = gravity & GRAVITY_VERTICAL_MASK;
    align(
        space,
        size,
        gravity == GRAVITY_CENTER_VERTICAL,
        gravity == GRAVITY_BOTTOM,
    )
}

/// 뷰에 자리를 주고, 측정해 둔 크기대로 그 안에 자식들의 자리를 정한다.
fn place(runtime: &mut Runtime, object: ObjRef, frame: Rect, depth: usize) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view_mut(runtime, object)?;
    data.frame = frame;
    let padding = padding_of(data);
    let Widget::Group {
        kind,
        gravity,
        children,
    } = &data.widget
    else {
        return Ok(());
    };
    let (kind, gravity, all) = (*kind, *gravity, children.clone());
    let children = present(runtime, &all)?;
    // 자리를 차지하지 않는 자식은 빈 자리에 둔다 (클릭이 닿지 않게).
    for &child in &all {
        if !children.contains(&child) {
            place(runtime, child, Rect::new(frame.x, frame.y, 0, 0), depth + 1)?;
        }
    }
    let inner = Rect::new(
        frame.x + padding[0],
        frame.y + padding[1],
        (frame.width - padding[0] - padding[2]).max(0),
        (frame.height - padding[1] - padding[3]).max(0),
    );

    match kind {
        GroupKind::Frame => {
            for child in children {
                let layout = layout_of(runtime, child, kind)?;
                let [left, top, right, bottom] = layout.margin;
                let size = view(runtime, child)?.measured;
                let x = align_horizontal(layout.gravity, inner.width - left - right, size.width);
                let y = align_vertical(layout.gravity, inner.height - top - bottom, size.height);
                let rect = Rect::new(
                    inner.x + left + x,
                    inner.y + top + y,
                    size.width,
                    size.height,
                );
                place(runtime, child, rect, depth + 1)?;
            }
        }
        GroupKind::Linear { vertical } => {
            let mut total = 0;
            for &child in &children {
                let layout = layout_of(runtime, child, kind)?;
                let [left, top, right, bottom] = layout.margin;
                let size = view(runtime, child)?.measured;
                total += if vertical {
                    size.height + top + bottom
                } else {
                    size.width + left + right
                };
            }
            // 늘어놓는 방향으로는 자식 전체를 한 덩어리로 정렬한다.
            let mut offset = if vertical {
                align_vertical(gravity, inner.height, total)
            } else {
                align_horizontal(gravity, inner.width, total)
            }
            .max(0);
            for child in children {
                let layout = layout_of(runtime, child, kind)?;
                let [left, top, right, bottom] = layout.margin;
                let size = view(runtime, child)?.measured;
                // 반대 방향으로는 자식마다 자기 정렬(없으면 부모의 정렬)을 따른다.
                let own = if layout.gravity != 0 {
                    layout.gravity
                } else {
                    gravity
                };
                let rect = if vertical {
                    let x = align_horizontal(own, inner.width - left - right, size.width);
                    let rect = Rect::new(
                        inner.x + left + x,
                        inner.y + offset + top,
                        size.width,
                        size.height,
                    );
                    offset += size.height + top + bottom;
                    rect
                } else {
                    let y = align_vertical(own, inner.height - top - bottom, size.height);
                    let rect = Rect::new(
                        inner.x + offset + left,
                        inner.y + top + y,
                        size.width,
                        size.height,
                    );
                    offset += size.width + left + right;
                    rect
                };
                place(runtime, child, rect, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn draw(runtime: &Runtime, canvas: &mut dyn Canvas, object: ObjRef, depth: usize) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view(runtime, object)?;
    if data.visibility != Visibility::Visible {
        return Ok(());
    }
    let frame = data.frame;
    let palette = palette(runtime);
    if let Some(argb) = data.background {
        let alpha = (argb >> 24) as u8;
        let color = Color(argb & 0xFF_FFFF);
        match alpha {
            0 => {}
            255 => canvas.fill_rect(frame, color),
            _ => canvas.blend_rect(frame, color, alpha),
        }
    }
    match &data.widget {
        Widget::Plain => {}
        Widget::Text {
            text,
            button,
            size,
            color,
            gravity,
            ..
        } => {
            if *button {
                let background = Rect::new(
                    frame.x + BUTTON_INSET,
                    frame.y + BUTTON_INSET,
                    frame.width - 2 * BUTTON_INSET,
                    frame.height - 2 * BUTTON_INSET,
                );
                canvas.fill_rect(background, palette.button);
            }
            let color = match color {
                Some(argb) => Color(argb & 0xFF_FFFF),
                None if data.enabled => palette.text,
                None => palette.disabled_text,
            };
            // 버튼의 글자는 따로 정하지 않으면 가운데에 놓는다.
            let gravity = match (*gravity, *button) {
                (0, true) => GRAVITY_CENTER,
                (gravity, _) => gravity,
            };
            let padding = padding_of(data);
            let inner = Rect::new(
                frame.x + padding[0],
                frame.y + padding[1],
                frame.width - padding[0] - padding[2],
                frame.height - padding[1] - padding[3],
            );
            let font = size.unwrap_or(FONT_PX);
            let (lines, line_height) = text_lines(canvas, text, font, Some(inner.width));
            let mut y =
                inner.y + align_vertical(gravity, inner.height, lines.len() as i32 * line_height);
            for line in lines {
                let width = canvas.text_size(&line, font).width;
                let x = inner.x + align_horizontal(gravity, inner.width, width);
                canvas.draw_text(&line, x, y, font, color);
                y += line_height;
            }
        }
        Widget::Group { children, .. } => {
            for &child in children {
                draw(runtime, canvas, child, depth + 1)?;
            }
        }
    }
    // 앱이 직접 그린 것: SurfaceView의 앞쪽 그림과 onDraw의 그림.
    let surface = data.surface.as_ref().and_then(|s| s.buffers.as_ref());
    for picture in surface
        .map(|(front, _)| front)
        .into_iter()
        .chain(&data.picture)
    {
        let picture = picture.borrow();
        canvas.draw_image(frame.x, frame.y, &picture);
        for item in &picture.texts {
            let width = canvas.text_size(&item.text, item.font_px).width;
            let x = match item.align {
                TextAlign::Left => item.x,
                TextAlign::Center => item.x - width / 2,
                TextAlign::Right => item.x - width,
            };
            let color = Color(item.color);
            canvas.draw_text(
                &item.text,
                frame.x + x,
                frame.y + item.y,
                item.font_px,
                color,
            );
        }
    }
    Ok(())
}

/// `(x, y)`에 있는 가장 안쪽 뷰. 나중에 그려진(위에 놓인) 것이 먼저다.
pub(crate) fn view_at(
    runtime: &Runtime,
    object: ObjRef,
    x: i32,
    y: i32,
    depth: usize,
) -> Result<Option<ObjRef>> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view(runtime, object)?;
    if data.visibility != Visibility::Visible || !data.frame.contains(x, y) {
        return Ok(None);
    }
    if let Widget::Group { children, .. } = &data.widget {
        for &child in children.iter().rev() {
            if let Some(found) = view_at(runtime, child, x, y, depth + 1)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(Some(object))
}

/// `(x, y)`를 클릭한다. 그 자리의 가장 안쪽 뷰부터 부모 쪽으로 올라가며 클릭
/// 처리기가 있는 첫 뷰의 `onClick`을 부른다. 처리한 뷰가 있었으면 `true`.
/// 꺼 둔(`setEnabled(false)`) 뷰는 클릭을 받지 않는다.
pub fn click(runtime: &mut Runtime, root: ObjRef, x: i32, y: i32) -> Result<bool> {
    let mut current = view_at(runtime, root, x, y, 0)?;
    while let Some(object) = current {
        let data = view(runtime, object)?;
        if !data.enabled {
            return Ok(false);
        }
        if let Some(listener) = data.on_click {
            let key = "onClick(Landroid/view/View;)V";
            runtime.call_virtual(listener, key, &[Value::from(object)])?;
            return Ok(true);
        }
        current = match data.parent {
            Parent::View(parent) => Some(parent),
            Parent::None | Parent::Window => None,
        };
    }
    Ok(false)
}

/// 키 입력을 받을 뷰. 앱이 초점을 준 뷰(`wanted`)가 화면에 보이면 그 뷰이고, 아니면
/// 폰에서 초점이 저절로 가듯이 화면에 보이는 뷰 가운데 초점을 받을 수 있는 첫 뷰다.
pub(crate) fn key_target(
    runtime: &Runtime,
    root: ObjRef,
    wanted: Option<ObjRef>,
) -> Result<Option<ObjRef>> {
    let mut first = None;
    let mut pending = vec![(root, 0usize)];
    while let Some((object, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        let data = view(runtime, object)?;
        // 보이지 않는 뷰와 그 아래는 초점을 받지 못한다.
        if data.visibility != Visibility::Visible {
            continue;
        }
        if Some(object) == wanted {
            return Ok(wanted);
        }
        if data.focusable && data.enabled && first.is_none() {
            first = Some(object);
        }
        if let Widget::Group { children, .. } = &data.widget {
            pending.extend(children.iter().rev().map(|&child| (child, depth + 1)));
        }
    }
    Ok(first)
}

/// `object`가 `root`이거나 그 아래에 붙어 있는가.
pub(crate) fn is_under(runtime: &Runtime, object: ObjRef, root: ObjRef) -> Result<bool> {
    let mut current = object;
    for _ in 0..=MAX_DEPTH {
        if current == root {
            return Ok(true);
        }
        current = match view(runtime, current)?.parent {
            Parent::View(parent) => parent,
            Parent::None | Parent::Window => return Ok(false),
        };
    }
    Err(too_deep())
}

/// 이 뷰와 그 아래에서 번호가 `id`인 첫 뷰.
pub fn find_by_id(runtime: &Runtime, root: ObjRef, id: i32) -> Result<Option<ObjRef>> {
    if id == -1 {
        return Ok(None);
    }
    let mut pending = vec![(root, 0usize)];
    while let Some((object, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        let data = view(runtime, object)?;
        if data.id == id {
            return Ok(Some(object));
        }
        if let Widget::Group { children, .. } = &data.widget {
            // 문서에 나온 순서대로 찾도록 거꾸로 쌓는다.
            pending.extend(children.iter().rev().map(|&child| (child, depth + 1)));
        }
    }
    Ok(None)
}
