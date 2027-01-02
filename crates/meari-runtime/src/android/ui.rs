//! 뷰 트리의 측정, 배치, 그리기, 클릭 전달.
//!
//! 안드로이드의 규칙을 줄인 것이다. 부모가 자식에게 쓸 수 있는 자리를 알려 주고
//! ([`Spec`]), 자식이 자기 크기를 정한 뒤(측정), 부모가 자식의 자리를 정한다(배치).
//! - LinearLayout: 자식을 한 줄로 놓고, 남는 자리를 `layout_weight`대로 나눈다.
//! - FrameLayout: 자식을 겹쳐 놓는다.
//! - RelativeLayout: 자식을 서로, 또는 부모의 가장자리에 맞춰 놓는다.
//! - ScrollView: 자식을 제 높이대로 두고, 밀어 올린 만큼 위로 옮겨 보여 준다.
//! - 대화 상자와 잠깐 뜨는 알림(Toast)은 화면 위에 덧그린다.
//! - 화면의 뿌리 뷰는 창 전체를 차지한다.

use super::shaped;
use super::views::default_layout;
use super::Dim;
use super::{view, view_mut, GroupKind, LayoutParams, Parent, Visibility, Widget};
use crate::canvas::{Canvas, Color, Rect, Size};
use crate::pixmap::TextAlign;
use crate::{ErrorKind, ObjRef, Result, Runtime, Value};

/// 글자 높이(픽셀)의 기본값.
pub(crate) const FONT_PX: i32 = 18;
/// TextView의 글자 둘레 여백.
const TEXT_PADDING: [i32; 4] = [4, 4, 4, 4];
/// Button의 글자 둘레 여백 (왼쪽, 위, 오른쪽, 아래).
const BUTTON_PADDING: [i32; 4] = [16, 10, 16, 10];
/// 입력창의 안쪽 여백. 아래쪽에 밑줄이 들어간다.
const EDIT_PADDING: [i32; 4] = [6, 8, 6, 12];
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
    /// 강조색 (초점을 가진 입력창의 밑줄).
    accent: Color,
}

fn palette(runtime: &Runtime) -> Palette {
    if runtime.dark_theme() {
        Palette {
            window: Color(0x303030),
            text: Color(0xFFFFFF),
            disabled_text: Color(0x8A8A8A),
            button: Color(0x5A595B),
            accent: Color(0x80CBC4),
        }
    } else {
        Palette {
            window: Color::WHITE,
            text: Color::BLACK,
            disabled_text: Color(0x9E9E9E),
            button: Color(0xE0E0E0),
            accent: Color(0x00796B),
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
        Widget::Text { edit: Some(_), .. } => EDIT_PADDING,
        Widget::Text { .. } => TEXT_PADDING,
        _ => [0; 4],
    }
}

pub(crate) fn padding_of(data: &super::ViewData) -> [i32; 4] {
    data.padding.unwrap_or(default_padding(&data.widget))
}

/// 자식이 부모에게 바라는 것. 정하지 않았으면 부모 종류의 기본값.
pub(crate) fn layout_of(runtime: &Runtime, child: ObjRef, kind: GroupKind) -> Result<LayoutParams> {
    let data = view(runtime, child)?;
    if let Some(object) = data.layout_object {
        return Ok(layout_from_object(runtime, object));
    }
    Ok(data.layout.unwrap_or_else(|| default_layout(kind)))
}

/// 앱이 코드로 준 `LayoutParams` 객체의 값을 읽는다. 앱이 객체의 필드를 바로 고치기도
/// 하므로 배치할 때마다 다시 읽는다. 그 종류에 없는 필드(여백, 몫 등)는 기본값이다.
pub(crate) fn layout_from_object(runtime: &Runtime, object: ObjRef) -> LayoutParams {
    let int = |key: &str| match runtime.get_field(object, key) {
        Ok(crate::Value::Int(value)) => Some(value),
        _ => None,
    };
    let dim = |value: Option<i32>| match value {
        Some(-1) => Dim::Match,
        Some(-2) | None => Dim::Wrap,
        Some(size) => Dim::Exact(size.max(0)),
    };
    let mut layout = LayoutParams::new(dim(int("width:I")), dim(int("height:I")));
    for (at, key) in [
        "leftMargin:I",
        "topMargin:I",
        "rightMargin:I",
        "bottomMargin:I",
    ]
    .into_iter()
    .enumerate()
    {
        layout.margin[at] = int(key).unwrap_or(0);
    }
    if let Ok(crate::Value::Float(weight)) = runtime.get_field(object, "weight:F") {
        layout.weight = weight;
    }
    // 정하지 않은 정렬은 -1로 적혀 있다.
    layout.gravity = int("gravity:I").unwrap_or(0).max(0);
    if let Ok(crate::Value::Ref(Some(rules))) = runtime.get_field(object, "rules:[I") {
        if let Some(crate::ArrayData::Int(values)) = runtime.array(rules) {
            for (at, value) in values.iter().take(super::RULE_COUNT).enumerate() {
                layout.rules[at] = *value;
            }
        }
    }
    layout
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
    adopt_measurer(runtime, canvas);
    canvas.fill_rect(window, palette(runtime).window);
    super::announce_attached(runtime, root)?;
    layout(runtime, root, canvas, window)?;
    // 화면이 자리를 잡은 뒤에야 앱에 "창이 초점을 얻었다"고 알린다 (폰에서도 그렇다: 앱이
    // 이때 뷰의 크기를 읽는다). 앱이 그 알림에서 화면을 고쳤을 수 있으니 다시 배치한다.
    if super::screens::settle_window_focus(runtime)? {
        layout(runtime, root, canvas, window)?;
    }
    // 자리를 잡았고 이제 그린다고, 알려 달라고 한 곳들(`ViewTreeObserver`)에 알린다. 앱이
    // 그 알림에서 화면을 고쳤을 수 있으니 다시 배치한다.
    if notify_observers(runtime, root)? {
        layout(runtime, root, canvas, window)?;
    }
    super::graphics::prepare(runtime, root, 0)?;
    settle_taps(runtime, canvas, root)?;
    // 고칠 때 쓰는 것: 환경 변수 MEARI_TREE가 있으면 뷰들의 클래스와 자리를 표준 오류에 적는다.
    if std::env::var_os("MEARI_TREE").is_some() {
        for &screen in &runtime.activities {
            let class = &runtime.class(runtime.class_of(screen)).descriptor;
            eprintln!("화면 {class}");
        }
        print_tree(runtime, root, 0);
    }
    draw(runtime, canvas, root, None, 0)
}

/// 뷰 트리를 표준 오류에 적는다 (클래스, 자리와 크기, 보이는지).
fn print_tree(runtime: &Runtime, object: ObjRef, depth: usize) {
    let Ok(data) = view(runtime, object) else {
        return;
    };
    if depth > MAX_DEPTH {
        return;
    }
    let class = &runtime.class(runtime.class_of(object)).descriptor;
    let frame = data.frame;
    let shown = match data.visibility {
        Visibility::Visible => "",
        Visibility::Invisible => " (숨김)",
        Visibility::Gone => " (없음)",
    };
    eprintln!(
        "{}{class} ({}, {}) {}x{}{shown}",
        "  ".repeat(depth),
        frame.x,
        frame.y,
        frame.width,
        frame.height
    );
    if let Widget::Group { children, .. } = &data.widget {
        for &child in children {
            print_tree(runtime, child, depth + 1);
        }
    }
}

/// 이 뷰 아래의 뷰들이 가진 `ViewTreeObserver`를 모두 부른다 (자리 잡음·그리기 직전 알림).
/// 알림을 받은 것이 하나라도 있으면 `true`.
fn notify_observers(runtime: &mut Runtime, root: ObjRef) -> Result<bool> {
    // 알림을 받은 앱이 뷰를 넣고 뺄 수 있으므로, 부를 것을 먼저 모두 모은다.
    let mut observers = Vec::new();
    let mut watches = Vec::new();
    let mut pending = vec![(root, 0usize)];
    while let Some((object, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        let data = view(runtime, object)?;
        observers.extend(data.observer);
        // 자리가 바뀌면 알려 달라고 한 것 (`addOnLayoutChangeListener`): 바뀌었는지는 그쪽이 본다.
        let watch = super::TAG_LAYOUT_WATCH;
        watches.extend(data.keyed_tags.iter().filter(|(key, _)| *key == watch));
        if let Widget::Group { children, .. } = &data.widget {
            pending.extend(children.iter().map(|&child| (child, depth + 1)));
        }
    }
    for (_, watch) in watches {
        runtime.call_virtual(watch, "check()V", &[])?;
    }
    let mut told = false;
    for observer in observers {
        let result = runtime.call_virtual(observer, "dispatch()Z", &[])?;
        told |= matches!(result, Some(Value::Int(flag)) if flag != 0);
    }
    Ok(told)
}

/// 창이 글자를 재는 잣대를 런타임에 적어 둔다 (처음 한 번). 앱이 그리는 때가 아닌 자리에서
/// 뷰의 크기를 물으면(`View.measure`) 이것으로 잰다.
pub(crate) fn adopt_measurer(runtime: &mut Runtime, canvas: &dyn Canvas) {
    if runtime.text_measure.is_none() {
        runtime.text_measure = canvas.measurer();
    }
}

/// 그리지 않고 재기만 하는 캔버스.
struct MeasureOnly(std::rc::Rc<dyn crate::canvas::TextMeasure>);

impl MeasureOnly {
    fn new(runtime: &Runtime) -> MeasureOnly {
        MeasureOnly(
            runtime
                .text_measure
                .clone()
                .unwrap_or_else(|| std::rc::Rc::new(crate::canvas::RoughMeasure)),
        )
    }
}

impl Canvas for MeasureOnly {
    fn text_size(&mut self, text: &str, font_px: i32) -> Size {
        self.0.text_size(text, font_px)
    }
    fn fill_rect(&mut self, _: Rect, _: crate::canvas::Color) {}
    fn blend_rect(&mut self, _: Rect, _: crate::canvas::Color, _: u8) {}
    fn draw_image(&mut self, _: i32, _: i32, _: &crate::pixmap::Pixmap) {}
    fn clip(&mut self, _: Option<Rect>) {}
    fn draw_text(&mut self, _: &str, _: i32, _: i32, _: i32, _: crate::canvas::Color) {}
}

/// `View.measure(w, h)`: 앱이 자식의 크기를 직접 잰다. 조건은 자바의 `MeasureSpec` 숫자다.
pub(crate) fn measure_now(runtime: &mut Runtime, object: ObjRef, w: i32, h: i32) -> Result<()> {
    let mut canvas = MeasureOnly::new(runtime);
    measure(
        runtime,
        &mut canvas,
        object,
        decode_spec(w),
        decode_spec(h),
        0,
    )?;
    Ok(())
}

/// 뷰 자체의 `onMeasure(w, h)` (앱이 `super.onMeasure`로 부른다): 그 자리에서 보통처럼 잰다.
pub(crate) fn measure_super(runtime: &mut Runtime, object: ObjRef, w: i32, h: i32) -> Result<()> {
    let mut canvas = MeasureOnly::new(runtime);
    measure_plain(
        runtime,
        &mut canvas,
        object,
        decode_spec(w),
        decode_spec(h),
        0,
    )?;
    view_mut(runtime, object)?.measure_ask = Some(super::MeasureAsk::Done);
    Ok(())
}

/// `View.layout(l, t, r, b)`: 앱이 자식의 자리를 직접 정한다. 좌표는 부모의 왼쪽 위에서 잰다.
pub(crate) fn place_at(runtime: &mut Runtime, object: ObjRef, edges: [i32; 4]) -> Result<()> {
    let origin = match view(runtime, object)?.parent {
        super::Parent::View(parent) => {
            // 부모가 내용을 밀어 두었으면(scrollTo) 그만큼 옮겨진 곳에 놓인다.
            let parent = view(runtime, parent)?;
            (
                parent.frame.x.saturating_sub(parent.pan.0),
                parent.frame.y.saturating_sub(parent.pan.1),
            )
        }
        _ => (0, 0),
    };
    let [left, top, right, bottom] = edges;
    let frame = Rect::new(
        origin.0.saturating_add(left),
        origin.1.saturating_add(top),
        right.saturating_sub(left).clamp(0, UNBOUNDED),
        bottom.saturating_sub(top).clamp(0, UNBOUNDED),
    );
    place(runtime, object, frame, 0)
}

/// 자바의 `ViewGroup.getChildMeasureSpec`: 부모의 조건과 자식이 바라는 크기(-1 부모만큼,
/// -2 내용만큼, 0 이상은 그 크기)로 자식의 조건을 만든다.
pub(crate) fn child_spec(spec: i32, padding: i32, wanted: i32) -> i32 {
    let mode = (spec as u32) >> 30;
    let size = ((spec & 0x3fff_ffff).saturating_sub(padding)).max(0);
    const EXACTLY: i32 = 1 << 30;
    const AT_MOST: i32 = 2 << 30;
    if wanted >= 0 {
        return EXACTLY | wanted.min(0x3fff_ffff);
    }
    match (mode, wanted) {
        (1, -1) => EXACTLY | size,
        (1, _) | (2, _) => AT_MOST | size,
        // 정하지 않은 조건에서는 자식도 바라는 만큼이다.
        _ => 0,
    }
}

/// 자바의 `ViewGroup.measureChild`·`measureChildWithMargins`: 자식이 바라는 크기와 부모의
/// 조건으로 자식을 잰다. `used`는 이미 쓴 자리(가로, 세로)이고, `margins`이면 자식의 바깥
/// 여백도 뺀다.
pub(crate) fn measure_child(
    runtime: &mut Runtime,
    parent: ObjRef,
    child: ObjRef,
    specs: (i32, i32),
    used: (i32, i32),
    margins: bool,
) -> Result<()> {
    let padding = padding_of(view(runtime, parent)?);
    let layout = layout_of(runtime, child, GroupKind::Custom)?;
    let margin = if margins { layout.margin } else { [0; 4] };
    let wanted = |dim: Dim| match dim {
        Dim::Match => -1,
        Dim::Wrap => -2,
        Dim::Exact(size) => size,
    };
    let w = child_spec(
        specs.0,
        padding[0] + padding[2] + margin[0] + margin[2] + used.0,
        wanted(layout.width),
    );
    let h = child_spec(
        specs.1,
        padding[1] + padding[3] + margin[1] + margin[3] + used.1,
        wanted(layout.height),
    );
    measure_now(runtime, child, w, h)
}

/// 뿌리 뷰부터 크기를 재고 자리를 정한다.
fn layout(
    runtime: &mut Runtime,
    root: ObjRef,
    canvas: &mut dyn Canvas,
    window: Rect,
) -> Result<()> {
    let (width, height) = (Spec::Exactly(window.width), Spec::Exactly(window.height));
    measure(runtime, canvas, root, width, height, 0)?;
    place(runtime, root, window, 0)
}

/// 눌린 입력창들의 커서를 누른 자리로 옮긴다 (글자 너비를 알아야 해서 그리기 직전에 한다).
fn settle_taps(runtime: &mut Runtime, canvas: &mut dyn Canvas, root: ObjRef) -> Result<()> {
    let mut tapped = Vec::new();
    let mut pending = vec![(root, 0usize)];
    while let Some((object, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        let data = view(runtime, object)?;
        match &data.widget {
            Widget::Group { children, .. } => {
                pending.extend(children.iter().map(|&child| (child, depth + 1)));
            }
            Widget::Text {
                size,
                edit: Some(edit),
                ..
            } if edit.pending_tap.is_some() => {
                let padding = padding_of(data);
                let inner = Rect::new(
                    data.frame.x + padding[0],
                    data.frame.y + padding[1],
                    data.frame.width - padding[0] - padding[2],
                    data.frame.height - padding[1] - padding[3],
                );
                tapped.push((object, inner, size.unwrap_or(FONT_PX)));
            }
            _ => {}
        }
    }
    for (object, inner, font) in tapped {
        super::edit::settle_tap(runtime, canvas, object, inner, font)?;
    }
    Ok(())
}

/// 대화 상자의 가장자리와 창 사이에 남기는 틈.
const DIALOG_MARGIN: i32 = 24;
/// 대화 상자의 가장 넓은 너비.
const DIALOG_MAX_WIDTH: i32 = 520;
const TOAST_FONT_PX: i32 = 16;

/// 화면 위에 덧그리는 것들: 맨 위 화면이 띄운 대화 상자들과 잠깐 뜨는 알림.
/// 대화 상자 아래는 어둡게 덮는다.
pub fn render_overlays(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    width: i32,
    height: i32,
) -> Result<()> {
    let window = Rect::new(0, 0, width, height);
    for root in super::screens::shown_dialogs(runtime) {
        canvas.blend_rect(window, Color::BLACK, 128);
        let dialog_width = (width - 2 * DIALOG_MARGIN).clamp(0, DIALOG_MAX_WIDTH);
        super::announce_attached(runtime, root)?;
        let size = measure(
            runtime,
            canvas,
            root,
            Spec::Exactly(dialog_width),
            Spec::AtMost((height - 2 * DIALOG_MARGIN).max(0)),
            0,
        )?;
        let frame = Rect::new(
            (width - size.width) / 2,
            (height - size.height) / 2,
            size.width,
            size.height,
        );
        place(runtime, root, frame, 0)?;
        notify_observers(runtime, root)?;
        super::graphics::prepare(runtime, root, 0)?;
        settle_taps(runtime, canvas, root)?;
        draw(runtime, canvas, root, None, 0)?;
    }
    if let Some(text) = runtime.toast.clone() {
        let limit = (width - 64).max(TOAST_FONT_PX);
        let (lines, line_height) = text_lines(canvas, &text, TOAST_FONT_PX, Some(limit));
        let text_width = lines
            .iter()
            .map(|line| canvas.text_size(line, TOAST_FONT_PX).width)
            .max()
            .unwrap_or(0);
        let text_height = lines.len() as i32 * line_height;
        let frame = Rect::new(
            (width - text_width) / 2 - 16,
            height - 48 - text_height - 20,
            text_width + 32,
            text_height + 20,
        );
        canvas.blend_rect(frame, Color(0x323232), 235);
        let mut y = frame.y + 10;
        for line in lines {
            let line_width = canvas.text_size(&line, TOAST_FONT_PX).width;
            let x = (width - line_width) / 2;
            canvas.draw_text(&line, x, y, TOAST_FONT_PX, Color::WHITE);
            y += line_height;
        }
    }
    Ok(())
}

/// 같은 꾸밈으로 이어지는 글 한 토막.
struct Piece {
    text: String,
    font: i32,
    color: Color,
    background: Option<u32>,
    underline: bool,
    strike: bool,
}

/// 접힌 줄 하나가 글의 어디서 시작하는지. 줄을 접으면서 빈칸과 줄바꿈이 빠지므로(빈 줄이
/// 이어지면 여러 개), `from`부터 그 줄의 글자들이 나오는 자리까지 건너뛴다.
fn line_start(letters: &[char], from: usize, line: &[char]) -> usize {
    let from = from.min(letters.len());
    if line.is_empty() {
        return from;
    }
    (from..letters.len())
        .find(|&at| !letters[at].is_whitespace() || letters[at..].starts_with(line))
        .filter(|&at| letters[at..].starts_with(line))
        .unwrap_or(from)
}

/// 한 줄(`line`. 글 전체에서 `at`번째 글자부터)을 꾸밈이 바뀌는 자리마다 토막 낸다.
fn styled_pieces(
    line: &[char],
    at: usize,
    spans: &[super::TextSpan],
    font: i32,
    color: Color,
) -> Vec<Piece> {
    use super::SpanStyle;
    let look = |index: usize| {
        let mut piece = Piece {
            text: String::new(),
            font,
            color,
            background: None,
            underline: false,
            strike: false,
        };
        for span in spans.iter().filter(|s| s.start <= index && index < s.end) {
            match span.style {
                SpanStyle::Color(argb) => piece.color = Color(argb & 0xFF_FFFF),
                SpanStyle::Background(argb) => piece.background = Some(argb),
                SpanStyle::RelativeSize(times) => {
                    piece.font = ((piece.font as f32 * times).round() as i32).clamp(1, 1000)
                }
                SpanStyle::AbsoluteSize(size) => piece.font = size.clamp(1, 1000),
                SpanStyle::Underline => piece.underline = true,
                SpanStyle::Strike => piece.strike = true,
            }
        }
        piece
    };
    let mut pieces: Vec<Piece> = Vec::new();
    for (offset, &letter) in line.iter().enumerate() {
        let mut next = look(at + offset);
        match pieces.last_mut() {
            Some(last)
                if last.font == next.font
                    && last.color == next.color
                    && last.background == next.background
                    && last.underline == next.underline
                    && last.strike == next.strike =>
            {
                last.text.push(letter)
            }
            _ => {
                next.text.push(letter);
                pieces.push(next);
            }
        }
    }
    pieces
}

/// 크기를 키우는 꾸밈이 있으면 줄 높이도 가장 큰 글자에 맞춘다 (모든 줄이 같은 높이다).
fn styled_line_height(
    canvas: &mut dyn Canvas,
    spans: &[super::TextSpan],
    font: i32,
    line_height: i32,
) -> i32 {
    use super::SpanStyle;
    let largest = spans
        .iter()
        .map(|span| match span.style {
            SpanStyle::RelativeSize(times) => (font as f32 * times).round() as i32,
            SpanStyle::AbsoluteSize(size) => size,
            _ => font,
        })
        .max()
        .unwrap_or(font)
        .clamp(1, 1000);
    if largest > font {
        line_height.max(canvas.text_size("", largest).height)
    } else {
        line_height
    }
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

/// 조건을 자바의 `MeasureSpec` 숫자로.
fn encode_spec(spec: Spec) -> i32 {
    match spec {
        Spec::Exactly(size) => (1 << 30) | size.clamp(0, UNBOUNDED),
        Spec::AtMost(size) if size >= UNBOUNDED => 0,
        Spec::AtMost(size) => (2 << 30) | size.max(0),
    }
}

/// 자바의 `MeasureSpec` 숫자를 조건으로. "정하지 않음"은 끝없이 쓸 수 있다는 뜻이다.
fn decode_spec(spec: i32) -> Spec {
    let size = spec & 0x3fff_ffff;
    match (spec as u32) >> 30 {
        1 => Spec::Exactly(size),
        2 => Spec::AtMost(size),
        _ => Spec::AtMost(UNBOUNDED),
    }
}

/// 뷰의 크기를 정해 `measured`에 적고 돌려준다.
///
/// 앱의 클래스가 `onMeasure`를 재정의했으면 그것을 부른다. 그 안에서 부른
/// `super.onMeasure(w, h)`는 조건만 적어 두었다가 앱의 메서드가 돌아온 뒤에 잰다 (재는
/// 데에 창의 글꼴이 필요해서다). 그래서 `onMeasure` 안에서 `super` 뒤에 읽은
/// `getMeasuredWidth()`는 지난번에 잰 값이다.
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
    if !view(runtime, object)?.measure_hook {
        return measure_plain(runtime, canvas, object, width, height, depth);
    }
    view_mut(runtime, object)?.measure_ask = None;
    let specs = [
        Value::Int(encode_spec(width)),
        Value::Int(encode_spec(height)),
    ];
    runtime.call_virtual(object, "onMeasure(II)V", &specs)?;
    let data = view_mut(runtime, object)?;
    let custom = matches!(
        data.widget,
        Widget::Group {
            kind: GroupKind::Custom,
            ..
        }
    );
    match data.measure_ask.take() {
        Some(super::MeasureAsk::Done) => Ok(data.measured),
        Some(super::MeasureAsk::Set {
            width: w,
            height: h,
            children,
        }) => {
            let size = Size {
                width: w.clamp(0, UNBOUNDED),
                height: h.clamp(0, UNBOUNDED),
            };
            // 앱이 자식들을 재지 않았으면(`super.onMeasure`도 부르지 않았으면), 자식들도 그 크기
            // 안에서 자리를 잡게 한 번 잰다. 앱이 직접 놓는 묶음은 앱이 잰 그대로 둔다.
            if !children && !custom {
                let (w, h) = (Spec::Exactly(size.width), Spec::Exactly(size.height));
                measure_plain(runtime, canvas, object, w, h, depth)?;
            }
            view_mut(runtime, object)?.measured = size;
            Ok(size)
        }
        None => measure_plain(runtime, canvas, object, width, height, depth),
    }
}

/// [`measure`]의 보통 길: 뷰의 종류에 따라 잰다.
fn measure_plain(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let data = view(runtime, object)?;
    let padding = padding_of(data);
    let (pad_w, pad_h) = (padding[0] + padding[2], padding[1] + padding[3]);
    let size = match &data.widget {
        // 내용이 없는 뷰(맨 `View`나 앱이 만든 뷰)는 폰에서처럼 쓸 수 있는 자리를 다
        // 차지한다 ("내용만큼"이어도). 자리에 끝이 없을 때만 가장 작은 크기가 된다.
        // 메아리의 부품(그림, 막대 등)은 가장 작은 크기로 자기 크기를 알리므로 그대로 둔다.
        Widget::Plain => {
            let least = (pad_w.max(data.min_size.0), pad_h.max(data.min_size.1));
            let descriptor = &runtime.class(runtime.class_of(object)).descriptor;
            let own_part = descriptor.as_str() != super::VIEW
                && (descriptor.starts_with("Landroid/")
                    || descriptor.starts_with("Ldev/meari/android/"));
            let bare = data.min_size == (0, 0) && !own_part;
            let fill = |spec: Spec, least: i32| match spec {
                Spec::AtMost(limit) if bare && limit < UNBOUNDED => limit.max(0),
                _ => spec.resolve(least),
            };
            Size {
                width: fill(width, least.0),
                height: fill(height, least.1),
            }
        }
        Widget::Text {
            text,
            size,
            lines,
            button,
            fixed,
            edit,
            spans,
            ..
        } => {
            let fixed = *fixed;
            let font = size.unwrap_or(FONT_PX);
            // 부모가 너비를 정해 주었으면 그 안에 들어가게 줄을 접는다.
            let (Spec::Exactly(limit) | Spec::AtMost(limit)) = width;
            let limit = Some(limit - pad_w);
            let (text_lines, line_height) = match edit {
                // 입력창은 비어 있으면 안내 글의 크기를 갖고, 한 줄짜리는 접지 않는다.
                Some(edit) => {
                    let shown = super::edit::shown(text, edit);
                    let placed = super::edit::lines(canvas, &shown, font, limit, edit.single_line);
                    let lines = placed.lines.into_iter().map(|(_, line)| line).collect();
                    (lines, placed.line_height)
                }
                None => {
                    let (lines, line_height) = text_lines(canvas, text, font, limit);
                    let line_height = styled_line_height(canvas, spans, font, line_height);
                    (lines, line_height)
                }
            };
            let text_width = text_lines
                .iter()
                .map(|line| canvas.text_size(line, font).width)
                .max()
                .unwrap_or(0);
            let count = lines.unwrap_or(text_lines.len() as i32);
            let minimum = if *button { BUTTON_MIN_HEIGHT } else { 0 };
            // 너비·높이를 정해 두었으면 내용 대신 그 크기다.
            let content_width = fixed.0.unwrap_or((text_width + pad_w).max(data.min_size.0));
            let content_height = fixed.1.unwrap_or(
                (count * line_height + pad_h)
                    .max(minimum)
                    .max(data.min_size.1),
            );
            Size {
                width: width.resolve(content_width),
                height: height.resolve(content_height),
            }
        }
        // 앱이 직접 놓는 묶음: 자식은 앱이 잰다. 스스로는 맨 뷰처럼 주어진 자리를 차지한다.
        Widget::Group {
            kind: GroupKind::Custom,
            ..
        } => {
            let fill = |spec: Spec, least: i32| match spec {
                Spec::AtMost(limit) if limit < UNBOUNDED => limit.max(0),
                _ => spec.resolve(least),
            };
            Size {
                width: fill(width, pad_w.max(data.min_size.0)),
                height: fill(height, pad_h.max(data.min_size.1)),
            }
        }
        Widget::Group { kind, children, .. } => {
            let (kind, children) = (*kind, children.clone());
            let children = present(runtime, &children)?;
            let inner_w = shrink(width, pad_w);
            let inner_h = shrink(height, pad_h);
            let content = match kind {
                GroupKind::Linear { vertical } => {
                    // 표는 줄들의 칸 너비를 먼저 맞추고, 줄은 표가 정해 준 너비대로 칸을 잰다.
                    let role = match view(runtime, object)?.table.as_deref() {
                        Some(table) if !table.row => {
                            table_columns(runtime, canvas, &children, inner_w, depth)?;
                            TableRole::Table
                        }
                        Some(table) if !table.widths.is_empty() && !vertical => {
                            TableRole::Row(table.widths.clone())
                        }
                        _ => TableRole::None,
                    };
                    measure_linear(
                        runtime, canvas, &children, vertical, inner_w, inner_h, &role, depth,
                    )?
                }
                GroupKind::Frame => {
                    measure_frame(runtime, canvas, &children, inner_w, inner_h, depth)?
                }
                GroupKind::Relative => {
                    measure_relative(runtime, canvas, &children, inner_w, inner_h, depth)?
                }
                GroupKind::Scroll { horizontal, .. } => {
                    // 자식은 미는 방향으로 바라는 만큼 커진다. 넘치는 만큼은 밀어서 본다.
                    let long = Spec::AtMost(UNBOUNDED);
                    let (w, h) = match horizontal {
                        true => (long, inner_h),
                        false => (inner_w, long),
                    };
                    measure_scrolled(runtime, canvas, &children, horizontal, w, h, depth)?
                }
                GroupKind::Grid {
                    columns,
                    rows,
                    vertical,
                } => measure_grid(
                    runtime,
                    canvas,
                    &children,
                    (columns, rows, vertical),
                    inner_w,
                    inner_h,
                    depth,
                )?,
                // 위에서 따로 다뤘다.
                GroupKind::Custom => Size {
                    width: 0,
                    height: 0,
                },
            };
            let min_size = view(runtime, object)?.min_size;
            let size = Size {
                width: width.resolve((content.width + pad_w).max(min_size.0)),
                height: height.resolve((content.height + pad_h).max(min_size.1)),
            };
            // 보이는 곳을 채우기로 한 밀어 보는 뷰: 내용이 작으면 보이는 곳만큼 늘인다.
            if let GroupKind::Scroll {
                horizontal,
                fill: true,
            } = kind
            {
                for &child in &children {
                    let layout = layout_of(runtime, child, kind)?;
                    let [left, top, right, bottom] = layout.margin;
                    let measured = view(runtime, child)?.measured;
                    let room = match horizontal {
                        true => size.width - pad_w - left - right,
                        false => size.height - pad_h - top - bottom,
                    };
                    let (w, h) = match horizontal {
                        true if measured.width < room => (room, measured.height),
                        false if measured.height < room => (measured.width, room),
                        _ => continue,
                    };
                    let (w, h) = (Spec::Exactly(w), Spec::Exactly(h));
                    measure(runtime, canvas, child, w, h, depth + 1)?;
                }
            }
            size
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
/// 한 줄로 늘어놓는 뷰가 표에서 맡은 일.
enum TableRole {
    None,
    /// 표: 줄들은 언제나 표만큼 넓다.
    Table,
    /// 표의 줄: 칸마다 표가 정해 준 너비 (바깥 여백 포함).
    Row(Vec<i32>),
}

/// 표의 줄들을 보고 칸마다의 너비를 정해 줄들에 적어 둔다. 칸의 너비는 그 칸에 든 것 가운데
/// 가장 넓은 것이고, 자리가 남으면 늘어나는 칸들(`stretchColumns`)이 똑같이 나눠 받고,
/// 모자라면 줄어드는 칸들(`shrinkColumns`)이 똑같이 줄어든다.
fn table_columns(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    rows: &[ObjRef],
    width: Spec,
    depth: usize,
) -> Result<()> {
    let kind = GroupKind::Linear { vertical: false };
    let mut columns: Vec<i32> = Vec::new();
    let mut table_rows = Vec::new();
    for &row in rows {
        let data = view(runtime, row)?;
        if !data.table.as_deref().is_some_and(|table| table.row) {
            continue;
        }
        let cells = match &data.widget {
            Widget::Group { children, .. } => present(runtime, children)?,
            _ => Vec::new(),
        };
        // 줄의 안쪽 여백은 모든 줄이 같다고 보고 첫 칸과 마지막 칸 밖에 둔다.
        for (index, &cell) in cells.iter().enumerate() {
            let layout = layout_of(runtime, cell, kind)?;
            let margin = layout.margin[0] + layout.margin[2];
            // 칸의 너비는 표가 정한다: 칸에 적힌 너비는 보지 않고 내용만큼으로 잰다.
            let size = measure(
                runtime,
                canvas,
                cell,
                Spec::AtMost(UNBOUNDED),
                Spec::AtMost(UNBOUNDED).for_child(0, layout.height),
                depth + 2,
            )?;
            if columns.len() <= index {
                columns.resize(index + 1, 0);
            }
            columns[index] = columns[index].max(size.width + margin);
        }
        table_rows.push(row);
    }
    let (stretch, shrink) = match table_rows.first() {
        Some(&row) => match view(runtime, row)?.parent {
            Parent::View(table) => match view(runtime, table)?.table.as_deref() {
                Some(table) => (table.stretch.clone(), table.shrink.clone()),
                None => Default::default(),
            },
            _ => Default::default(),
        },
        None => Default::default(),
    };
    let padding = |runtime: &Runtime, row: ObjRef| -> Result<i32> {
        let padding = padding_of(view(runtime, row)?);
        Ok(padding[0] + padding[2])
    };
    let row_padding = match table_rows.first() {
        Some(&row) => padding(runtime, row)?,
        None => 0,
    };
    let total: i32 = columns.iter().sum();
    let spread = |columns: &mut Vec<i32>, which: &super::Columns, mut amount: i32| {
        let chosen: Vec<usize> = (0..columns.len())
            .filter(|&column| which.contains(column))
            .collect();
        let mut left = chosen.len() as i32;
        for column in chosen {
            let share = amount / left;
            // 줄어들 때 칸이 0보다 좁아지지는 않는다.
            let share = share.max(-columns[column]);
            columns[column] += share;
            amount -= share;
            left -= 1;
        }
    };
    match width {
        Spec::Exactly(available) | Spec::AtMost(available) if total + row_padding > available => {
            spread(&mut columns, &shrink, available - row_padding - total);
        }
        Spec::Exactly(available) => spread(&mut columns, &stretch, available - row_padding - total),
        Spec::AtMost(_) => {}
    }
    for row in table_rows {
        if let Some(table) = &mut view_mut(runtime, row)?.table {
            table.widths = columns.clone();
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn measure_linear(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    vertical: bool,
    width: Spec,
    height: Spec,
    table: &TableRole,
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
    for (index, &child) in children.iter().enumerate() {
        let mut layout = layout_of(runtime, child, kind)?;
        match table {
            TableRole::None => {}
            // 표의 줄은 언제나 표만큼 넓다.
            TableRole::Table => {
                let is_row = view(runtime, child)?
                    .table
                    .as_deref()
                    .is_some_and(|table| table.row);
                if is_row {
                    layout.width = Dim::Match;
                }
            }
            // 칸은 표가 정해 준 너비를 갖는다 (몫은 보지 않는다).
            TableRole::Row(widths) => {
                if let Some(&width) = widths.get(index) {
                    let margin = layout.margin[0] + layout.margin[2];
                    layout.width = Dim::Exact((width - margin).max(0));
                    layout.weight = 0.0;
                }
            }
        }
        let (margin_main, margin_cross, want_main, want_cross) = wants(&layout);
        total_weight += layout.weight.max(0.0);
        // 몫(weight)을 가진 자식이 나온 뒤로는, 폰에서처럼 앞의 자식들이 쓴 자리를 빼지
        // 않고 잰다: 넘치는 만큼은 아래에서 몫을 가진 자식들이 줄어들어 메운다.
        let before = if total_weight > 0.0 { 0 } else { used };
        // 길이 0에 몫만 가진 자식: 부모의 길이가 정해져 있으면 남는 자리를 받지만, 아니면
        // 나눠 줄 자리가 없으므로 폰에서처럼 내용만큼으로 잰다.
        let want_main = match (want_main, main) {
            (Dim::Exact(0), Spec::AtMost(_)) if layout.weight > 0.0 => Dim::Wrap,
            _ => want_main,
        };
        let (w, h) = specs(
            main.for_child(before + margin_main, want_main),
            cross.for_child(margin_cross, want_cross),
        );
        let (length, breadth) = split(measure(runtime, canvas, child, w, h, depth + 1)?);
        used += length + margin_main;
        widest = widest.max(breadth + margin_cross);
        lengths.push(length);
    }

    // 자리가 남으면 weight가 있는 자식들이 비율대로 나눠 갖고, 모자라면 비율대로 줄어든다.
    let available = match main {
        Spec::Exactly(available) => Some(available),
        Spec::AtMost(available) if used > available => Some(available),
        Spec::AtMost(_) => None,
    };
    if let Some(available) = available {
        let extra = available - used;
        if extra != 0 && total_weight > 0.0 {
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
                let length = (lengths[index] + share).max(0);
                let share = length - lengths[index];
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

/// 높이에 끝이 없다는 뜻으로 쓰는 큰 값.
pub(crate) const UNBOUNDED: i32 = 1 << 24;

/// 밀어 보는 뷰의 자식들을 잰다. 미는 방향으로는 자식이 "부모만큼"을 바라도 내용만큼만
/// 커진다 (부모의 크기에 끝이 없으므로).
fn measure_scrolled(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    horizontal: bool,
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let kind = GroupKind::Scroll {
        horizontal,
        fill: false,
    };
    let mut content = Size::default();
    for &child in children {
        let layout = layout_of(runtime, child, kind)?;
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
    Ok(content)
}

/// 격자의 자식 하나가 놓일 칸: (줄, 칸, 줄 수, 칸 수).
type Cell = (usize, usize, usize, usize);

/// 격자의 자식들에게 칸을 나눠 준다. 번호를 정하지 않은 자식은 적힌 순서대로 빈칸을
/// 채운다: 가로로 먼저 채우는 격자는 한 줄이 `columns`칸이고, 세로로 먼저 채우는 격자는
/// 한 칸이 `rows`줄이다. 돌려주는 것은 자식마다의 칸과 격자의 (줄 수, 칸 수).
fn grid_cells(
    layouts: &[LayoutParams],
    (columns, rows, vertical): (i32, i32, bool),
) -> (Vec<Cell>, usize, usize) {
    // 아래에서 "줄"은 채워 나가는 방향과 엇갈린 쪽이다 (가로로 채우면 진짜 줄).
    const MOST: usize = 1024;
    let wrap = if vertical { rows } else { columns };
    let wrap = match wrap {
        count if count > 0 => (count as usize).min(MOST),
        _ => layouts.len().clamp(1, MOST),
    };
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut cursor = (0usize, 0usize);
    let mut cells = Vec::with_capacity(layouts.len());
    for layout in layouts {
        let [row, column, row_span, column_span] = layout.cell;
        let (line, at, line_span, span) = match vertical {
            true => (column, row, column_span, row_span),
            false => (row, column, row_span, column_span),
        };
        let span = (span.max(1) as usize).min(wrap);
        let line_span = (line_span.max(1) as usize).min(MOST);
        let fixed_at = (at != super::CELL_AUTO).then(|| (at.max(0) as usize).min(wrap - span));
        let fixed_line = (line != super::CELL_AUTO).then(|| (line.max(0) as usize).min(MOST));
        let free = |taken: &Vec<Vec<bool>>, line: usize, at: usize| {
            (line..line + line_span).all(|l| {
                (at..at + span).all(|a| {
                    !taken
                        .get(l)
                        .and_then(|t| t.get(a))
                        .copied()
                        .unwrap_or(false)
                })
            })
        };
        let mut place = match (fixed_line, fixed_at) {
            (Some(line), Some(at)) => (line, at),
            (Some(line), None) => (line, 0),
            (None, Some(at)) => (cursor.0 + usize::from(at < cursor.1), at),
            (None, None) => cursor,
        };
        // 번호를 모두 정한 자식은 겹쳐도 그 자리에 둔다. 나머지는 빈칸을 찾아 나아간다.
        if fixed_line.is_none() || fixed_at.is_none() {
            for _ in 0..MOST * 4 {
                if place.1 + span <= wrap && free(&taken, place.0, place.1) {
                    break;
                }
                match (fixed_line, fixed_at) {
                    (None, Some(_)) => place.0 += 1,
                    (Some(_), None) if place.1 + span >= wrap => break,
                    _ if place.1 + span >= wrap => place = (place.0 + 1, 0),
                    _ => place.1 += 1,
                }
            }
        }
        let place = (place.0.min(MOST), place.1.min(wrap - span));
        if taken.len() < place.0 + line_span {
            taken.resize(place.0 + line_span, vec![false; wrap]);
        }
        for line in &mut taken[place.0..place.0 + line_span] {
            line[place.1..place.1 + span].fill(true);
        }
        cursor = (place.0, place.1 + span);
        if cursor.1 >= wrap {
            cursor = (cursor.0 + 1, 0);
        }
        cells.push(match vertical {
            true => (place.1, place.0, span, line_span),
            false => (place.0, place.1, line_span, span),
        });
    }
    let lines = taken.len().max(1);
    let (row_count, column_count) = match vertical {
        true => (
            wrap.max(rows.max(0) as usize),
            lines.max(columns.max(0) as usize),
        ),
        false => (
            lines.max(rows.max(0) as usize),
            wrap.max(columns.max(0) as usize),
        ),
    };
    (cells, row_count.min(MOST * 2), column_count.min(MOST * 2))
}

/// 줄(또는 칸)들의 크기: 한 칸만 차지하는 자식 가운데 가장 큰 것에 맞추고, 여러 칸을
/// 차지하는 자식이 들어가지 않으면 그 마지막 칸을 늘인다. 돌려주는 것은 칸마다의 시작 자리
/// (마지막 원소는 전체 크기).
fn grid_tracks(count: usize, items: &[(usize, usize, i32)]) -> Vec<i32> {
    let mut sizes = vec![0; count];
    for &(at, span, size) in items {
        if span == 1 {
            sizes[at] = sizes[at].max(size);
        }
    }
    for &(at, span, size) in items {
        if span > 1 {
            let have: i32 = sizes[at..at + span].iter().sum();
            sizes[at + span - 1] += (size - have).max(0);
        }
    }
    let mut starts = Vec::with_capacity(count + 1);
    let mut total = 0;
    for size in sizes {
        starts.push(total);
        total += size;
    }
    starts.push(total);
    starts
}

/// 격자에 놓는 자식들을 재고 자리(`slot`)를 정한다. 내용 전체의 크기를 돌려준다.
///
/// 칸의 크기는 그 칸에 든 자식들의 크기로만 정해진다: 남는 자리를 칸들에 나눠 주는 일
/// (`layout_columnWeight` 등)은 하지 않는다.
fn measure_grid(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    shape: (i32, i32, bool),
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let kind = GroupKind::Grid {
        columns: shape.0,
        rows: shape.1,
        vertical: shape.2,
    };
    let mut layouts = Vec::with_capacity(children.len());
    let mut sizes = Vec::with_capacity(children.len());
    for &child in children {
        let layout = layout_of(runtime, child, kind)?;
        let [left, top, right, bottom] = layout.margin;
        // 격자 안에서 "부모만큼"은 칸이 정해지기 전이라 내용만큼으로 잰다.
        let wrap = |dim: Dim| if dim == Dim::Match { Dim::Wrap } else { dim };
        let size = measure(
            runtime,
            canvas,
            child,
            width.for_child(left + right, wrap(layout.width)),
            height.for_child(top + bottom, wrap(layout.height)),
            depth + 1,
        )?;
        layouts.push(layout);
        sizes.push(size);
    }
    let (cells, row_count, column_count) = grid_cells(&layouts, shape);
    let across: Vec<(usize, usize, i32)> = cells
        .iter()
        .zip(layouts.iter().zip(&sizes))
        .map(|(cell, (layout, size))| {
            (
                cell.1,
                cell.3,
                size.width + layout.margin[0] + layout.margin[2],
            )
        })
        .collect();
    let down: Vec<(usize, usize, i32)> = cells
        .iter()
        .zip(layouts.iter().zip(&sizes))
        .map(|(cell, (layout, size))| {
            (
                cell.0,
                cell.2,
                size.height + layout.margin[1] + layout.margin[3],
            )
        })
        .collect();
    let xs = grid_tracks(column_count, &across);
    let ys = grid_tracks(row_count, &down);
    for (at, &child) in children.iter().enumerate() {
        let (row, column, row_span, column_span) = cells[at];
        let layout = layouts[at];
        let [left, top, right, bottom] = layout.margin;
        let room_w = xs[column + column_span] - xs[column] - left - right;
        let room_h = ys[row + row_span] - ys[row] - top - bottom;
        let mut size = sizes[at];
        // 칸을 채우기로 한 자식(정렬이 "채우기"이거나 크기가 "부모만큼")은 칸만큼 늘인다.
        let fill_w = layout.gravity & 7 == 7 || layout.width == Dim::Match;
        let fill_h = layout.gravity & 112 == 112 || layout.height == Dim::Match;
        if (fill_w && size.width != room_w) || (fill_h && size.height != room_h) {
            let w = if fill_w { room_w.max(0) } else { size.width };
            let h = if fill_h { room_h.max(0) } else { size.height };
            let (w, h) = (Spec::Exactly(w), Spec::Exactly(h));
            size = measure(runtime, canvas, child, w, h, depth + 1)?;
        }
        let x = align_horizontal(layout.gravity, room_w, size.width).max(0);
        let y = align_vertical(layout.gravity, room_h, size.height).max(0);
        view_mut(runtime, child)?.slot = (xs[column] + left + x, ys[row] + top + y);
    }
    Ok(Size {
        width: xs[column_count],
        height: ys[row_count],
    })
}

/// 자식들을 규칙의 순서대로: 기준이 되는 자식이 먼저 오게 한다. 규칙이 서로 물고
/// 물리면 남은 것은 적힌 순서대로 둔다.
fn relative_order(layouts: &[LayoutParams], ids: &[i32], rules: &[usize]) -> Vec<usize> {
    let mut order = Vec::with_capacity(layouts.len());
    let mut placed = vec![false; layouts.len()];
    loop {
        let before = order.len();
        for index in 0..layouts.len() {
            if placed[index] {
                continue;
            }
            let ready = rules
                .iter()
                .all(|&rule| match anchor_of(&layouts[index], ids, rule) {
                    Some(anchor) => placed[anchor] || anchor == index,
                    None => true,
                });
            if ready {
                placed[index] = true;
                order.push(index);
            }
        }
        if order.len() == layouts.len() {
            return order;
        }
        if order.len() == before {
            order.extend((0..layouts.len()).filter(|&index| !placed[index]));
            return order;
        }
    }
}

/// 이 규칙이 가리키는 형제 뷰의 자리.
fn anchor_of(layout: &LayoutParams, ids: &[i32], rule: usize) -> Option<usize> {
    let id = layout.rules[rule];
    if id == 0 || id == -1 {
        return None;
    }
    ids.iter().position(|&other| other == id)
}

/// 한 방향(가로 또는 세로)에서 자식의 시작과 끝을 규칙으로 정한다. `start`·`end`는
/// 이미 자리가 정해진 형제들의 시작과 끝, `rules`는 이 방향의 규칙 번호
/// (앞에 놓기, 뒤에 놓기, 시작 맞추기, 끝 맞추기, 부모의 시작, 부모의 끝).
#[allow(clippy::too_many_arguments)]
fn relative_bounds(
    layouts: &[LayoutParams],
    ids: &[i32],
    index: usize,
    start: &[i32],
    end: &[i32],
    rules: [usize; 6],
    margins: (usize, usize),
    limit: i32,
) -> (Option<i32>, Option<i32>) {
    let layout = &layouts[index];
    let (before, after) = (layout.margin[margins.0], layout.margin[margins.1]);
    let anchor = |rule: usize| anchor_of(layout, ids, rule).filter(|&anchor| anchor != index);
    let (mut low, mut high) = (None, None);
    if let Some(other) = anchor(rules[0]) {
        high = Some(start[other] - layouts[other].margin[margins.0] - after);
    }
    if let Some(other) = anchor(rules[1]) {
        low = Some(end[other] + layouts[other].margin[margins.1] + before);
    }
    if let Some(other) = anchor(rules[2]) {
        low = Some(start[other] + before);
    }
    if let Some(other) = anchor(rules[3]) {
        high = Some(end[other] - after);
    }
    if layout.rules[rules[4]] != 0 {
        low = Some(before);
    }
    if layout.rules[rules[5]] != 0 {
        high = Some(limit - after);
    }
    (low, high)
}

/// 서로에게 맞춰 놓는 자식들을 측정하고, 자식마다 자리(`slot`)를 적어 둔다.
///
/// 크기가 정해져 있지 않은 방향에서는 두 번 잰다: 먼저 가운데 놓기와 부모의 끝에 맞추기를
/// 빼고 재서 내용의 크기를 알아낸 뒤, 그 크기 안에서 다시 잰다.
fn measure_relative(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    width: Spec,
    height: Spec,
    depth: usize,
) -> Result<Size> {
    let loose = (
        !matches!(width, Spec::Exactly(_)),
        !matches!(height, Spec::Exactly(_)),
    );
    if !loose.0 && !loose.1 {
        return relative_pass(runtime, canvas, children, width, height, loose, depth);
    }
    let content = relative_pass(runtime, canvas, children, width, height, loose, depth)?;
    let size = Size {
        width: width.resolve(content.width),
        height: height.resolve(content.height),
    };
    let (width, height) = (Spec::Exactly(size.width), Spec::Exactly(size.height));
    relative_pass(
        runtime,
        canvas,
        children,
        width,
        height,
        (false, false),
        depth,
    )?;
    Ok(size)
}

/// [`measure_relative`]의 한 바퀴. `loose`가 참인 방향(가로, 세로)에서는 부모의 크기에
/// 기대는 규칙 가운데 "가운데에 두기"를 보지 않는다.
fn relative_pass(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    children: &[ObjRef],
    width: Spec,
    height: Spec,
    loose: (bool, bool),
    depth: usize,
) -> Result<Size> {
    use super::{
        RULE_ABOVE, RULE_ALIGN_BOTTOM, RULE_ALIGN_LEFT, RULE_ALIGN_RIGHT, RULE_ALIGN_TOP,
        RULE_BELOW, RULE_CENTER, RULE_CENTER_HORIZONTAL, RULE_CENTER_VERTICAL, RULE_LEFT_OF,
        RULE_PARENT_BOTTOM, RULE_PARENT_LEFT, RULE_PARENT_RIGHT, RULE_PARENT_TOP, RULE_RIGHT_OF,
    };
    const HORIZONTAL: [usize; 6] = [
        RULE_LEFT_OF,
        RULE_RIGHT_OF,
        RULE_ALIGN_LEFT,
        RULE_ALIGN_RIGHT,
        RULE_PARENT_LEFT,
        RULE_PARENT_RIGHT,
    ];
    const VERTICAL: [usize; 6] = [
        RULE_ABOVE,
        RULE_BELOW,
        RULE_ALIGN_TOP,
        RULE_ALIGN_BOTTOM,
        RULE_PARENT_TOP,
        RULE_PARENT_BOTTOM,
    ];
    let (Spec::Exactly(limit_w) | Spec::AtMost(limit_w)) = width;
    let (Spec::Exactly(limit_h) | Spec::AtMost(limit_h)) = height;
    let mut layouts = Vec::with_capacity(children.len());
    let mut ids = Vec::with_capacity(children.len());
    for &child in children {
        let mut layout = layout_of(runtime, child, GroupKind::Relative)?;
        // 부모의 끝에 붙는 자식은 폰에서처럼 쓸 수 있는 자리의 끝에 붙는다 (그래서 부모가
        // 그만큼 커진다). 가운데에 두는 것만 부모의 크기가 정해진 뒤로 미룬다.
        if loose.0 {
            layout.rules[RULE_CENTER_HORIZONTAL] = 0;
        }
        if loose.1 {
            layout.rules[RULE_CENTER_VERTICAL] = 0;
        }
        layouts.push(layout);
        ids.push(view(runtime, child)?.id);
    }
    // 양쪽 끝이 정해지면 그 사이, 아니면 남는 자리 안에서 자식이 바라는 크기.
    // `margins`는 (앞쪽, 뒤쪽) 바깥 여백.
    let spec = |bounds: (Option<i32>, Option<i32>),
                wanted: Dim,
                parent: Spec,
                limit: i32,
                margins: (i32, i32)| {
        if let (Some(low), Some(high)) = bounds {
            return Spec::Exactly((high - low).max(0));
        }
        let low = bounds.0.unwrap_or(margins.0);
        let high = bounds.1.unwrap_or(limit - margins.1);
        let room = (high - low).max(0);
        match (wanted, parent) {
            (Dim::Exact(size), _) => Spec::Exactly(size.max(0)),
            (Dim::Match, Spec::Exactly(_)) => Spec::Exactly(room),
            _ => Spec::AtMost(room),
        }
    };
    let position =
        |bounds: (Option<i32>, Option<i32>), size: i32, center: bool, limit: i32, margin: i32| {
            match bounds {
                (Some(low), _) => low,
                (None, Some(high)) => high - size,
                (None, None) if center => (limit - size) / 2,
                (None, None) => margin,
            }
        };

    let count = children.len();
    let (mut left, mut right) = (vec![0; count], vec![0; count]);
    let (mut top, mut bottom) = (vec![0; count], vec![0; count]);
    for index in relative_order(&layouts, &ids, &HORIZONTAL[..4]) {
        let layout = layouts[index];
        let [margin_l, margin_t, margin_r, margin_b] = layout.margin;
        let bounds = relative_bounds(
            &layouts,
            &ids,
            index,
            &left,
            &right,
            HORIZONTAL,
            (0, 2),
            limit_w,
        );
        let w = spec(bounds, layout.width, width, limit_w, (margin_l, margin_r));
        let h = height.for_child(margin_t + margin_b, layout.height);
        let size = measure(runtime, canvas, children[index], w, h, depth + 1)?;
        let center = !loose.0
            && (layout.rules[RULE_CENTER] != 0 || layout.rules[RULE_CENTER_HORIZONTAL] != 0);
        left[index] = position(bounds, size.width, center, limit_w, margin_l);
        right[index] = left[index] + size.width;
    }
    for index in relative_order(&layouts, &ids, &VERTICAL[..4]) {
        let layout = layouts[index];
        let [_, margin_t, _, margin_b] = layout.margin;
        let bounds = relative_bounds(
            &layouts,
            &ids,
            index,
            &top,
            &bottom,
            VERTICAL,
            (1, 3),
            limit_h,
        );
        let h = spec(bounds, layout.height, height, limit_h, (margin_t, margin_b));
        let w = Spec::Exactly(right[index] - left[index]);
        let size = measure(runtime, canvas, children[index], w, h, depth + 1)?;
        let center =
            !loose.1 && (layout.rules[RULE_CENTER] != 0 || layout.rules[RULE_CENTER_VERTICAL] != 0);
        top[index] = position(bounds, size.height, center, limit_h, margin_t);
        bottom[index] = top[index] + size.height;
    }

    let mut content = Size::default();
    for (index, &child) in children.iter().enumerate() {
        view_mut(runtime, child)?.slot = (left[index], top[index]);
        content.width = content.width.max(right[index] + layouts[index].margin[2]);
        content.height = content.height.max(bottom[index] + layouts[index].margin[3]);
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
    if !data.layout_hook {
        return place_children(runtime, object, depth);
    }
    // 앱이 `onLayout`을 재정의했다: 자식들의 자리는 앱이 정한다 (`super.onLayout`을 부르면
    // 보통의 배치가 [`place_children`]으로 온다). 좌표는 폰에서처럼 부모의 왼쪽 위에서 잰다.
    let origin = match data.parent {
        super::Parent::View(parent) => {
            let outer = view(runtime, parent)?.frame;
            (frame.x - outer.x, frame.y - outer.y)
        }
        _ => (frame.x, frame.y),
    };
    let edges = [
        Value::Int(1),
        Value::Int(origin.0),
        Value::Int(origin.1),
        Value::Int(origin.0 + frame.width),
        Value::Int(origin.1 + frame.height),
    ];
    runtime.call_virtual(object, "onLayout(ZIIII)V", &edges)?;
    Ok(())
}

/// 자식들을 이 뷰의 자리 안에 놓는다 (뷰 자체의 `onLayout`).
pub(crate) fn place_children(runtime: &mut Runtime, object: ObjRef, depth: usize) -> Result<()> {
    let data = view(runtime, object)?;
    let frame = data.frame;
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
        // 앱이 `child.layout()`으로 놓는다.
        GroupKind::Custom => {}
        GroupKind::Relative | GroupKind::Grid { .. } => {
            for child in children {
                let data = view(runtime, child)?;
                let rect = Rect::new(
                    inner.x + data.slot.0,
                    inner.y + data.slot.1,
                    data.measured.width,
                    data.measured.height,
                );
                place(runtime, child, rect, depth + 1)?;
            }
        }
        GroupKind::Scroll { horizontal, .. } => {
            // 내용이 보이는 곳보다 길면 그 차이만큼만 밀 수 있다.
            let mut content = 0;
            for &child in &children {
                let layout = layout_of(runtime, child, kind)?;
                let size = view(runtime, child)?.measured;
                content = content.max(match horizontal {
                    true => size.width + layout.margin[0] + layout.margin[2],
                    false => size.height + layout.margin[1] + layout.margin[3],
                });
            }
            let room = if horizontal {
                inner.width
            } else {
                inner.height
            };
            let data = view_mut(runtime, object)?;
            data.scroll = data.scroll.clamp(0, (content - room).max(0));
            let scroll = data.scroll;
            let (dx, dy) = if horizontal { (scroll, 0) } else { (0, scroll) };
            for child in children {
                let layout = layout_of(runtime, child, kind)?;
                let size = view(runtime, child)?.measured;
                let rect = Rect::new(
                    inner.x + layout.margin[0] - dx,
                    inner.y + layout.margin[1] - dy,
                    size.width,
                    size.height,
                );
                place(runtime, child, rect, depth + 1)?;
            }
        }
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

/// 뷰의 모양 값과 걸려 있는 움직임을 합친 것: 화면의 자리에 걸 변환과 비침(1이 다 보임).
/// 아무것도 걸리지 않았으면 `None`.
pub(crate) fn shape_of(data: &super::ViewData) -> Option<(shaped::Matrix, f32)> {
    let [alpha, dx, dy, sx, sy, degrees] = data.shape;
    let plain = alpha == 1.0 && dx == 0.0 && dy == 0.0 && sx == 1.0 && sy == 1.0 && degrees == 0.0;
    if plain && data.motion.is_none() {
        return None;
    }
    let frame = data.frame;
    let (pivot_x, pivot_y) = data
        .pivot
        .unwrap_or((frame.width as f32 / 2.0, frame.height as f32 / 2.0));
    // 뷰의 왼쪽 위를 원점으로: 가운데를 잡고 늘이고 돌린 뒤 옮긴다.
    let mut local = shaped::concat(
        shaped::translation(dx, dy),
        shaped::turn_about(pivot_x, pivot_y, sx, sy, degrees),
    );
    let mut alpha = alpha;
    if let Some((fade, motion)) = data.motion {
        local = shaped::concat(motion, local);
        alpha *= fade;
    }
    let (x, y) = (frame.x as f32, frame.y as f32);
    let matrix = shaped::concat(
        shaped::translation(x, y),
        shaped::concat(local, shaped::translation(-x, -y)),
    );
    let sound = matrix.iter().all(|value| value.is_finite()) && alpha.is_finite();
    sound.then_some((matrix, alpha.clamp(0.0, 1.0)))
}

/// 눌린 자리 `(x, y)`를 이 뷰가 보는 자리로 바꾼다 (모양 값이 걸린 뷰는 보이는 곳이 자리와
/// 다르다). 넓이가 없게 찌그러진 뷰는 눌리지 않는다.
fn seen_from(data: &super::ViewData, (x, y): (i32, i32)) -> Option<(i32, i32)> {
    match shape_of(data) {
        None => Some((x, y)),
        Some((matrix, _)) => {
            let back = shaped::invert(matrix)?;
            let (x, y) = shaped::apply(back, (x as f32 + 0.5, y as f32 + 0.5));
            Some((x.floor() as i32, y.floor() as i32))
        }
    }
}

/// 화면의 점 `(x, y)`가 이 뷰의 자리로는 어디인가: 이 뷰와 그 위의 뷰들에 걸린 모양 값을
/// 바깥부터 차례로 되돌린다. 돌려준 것은 (늘 그렇듯) 화면 기준의 자리다.
pub(crate) fn point_seen_by(runtime: &Runtime, object: ObjRef, point: (i32, i32)) -> (i32, i32) {
    let mut chain = Vec::new();
    let mut at = Some(object);
    while let Some(current) = at {
        let Ok(data) = view(runtime, current) else {
            break;
        };
        chain.push(current);
        if chain.len() > MAX_DEPTH {
            break;
        }
        at = match data.parent {
            Parent::View(parent) => Some(parent),
            _ => None,
        };
    }
    let mut point = point;
    for &current in chain.iter().rev() {
        if let Ok(data) = view(runtime, current) {
            point = seen_from(data, point).unwrap_or(point);
        }
    }
    point
}

/// 뷰와 그 아래를 그린다. `clip`은 지금 그릴 수 있는 곳 (ScrollView 안에서만 있다).
fn draw(
    runtime: &Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    clip: Option<Rect>,
    depth: usize,
) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view(runtime, object)?;
    if data.visibility != Visibility::Visible {
        return Ok(());
    }
    match shape_of(data) {
        None => draw_plain(runtime, canvas, object, clip, depth),
        // 다 비치는 뷰는 보이지 않는다 (앱이 서서히 나타나게 하려고 0으로 둔 것).
        Some((_, alpha)) if alpha <= 0.0 => Ok(()),
        Some((matrix, alpha)) => {
            // 모양 값이 걸린 뷰: 제자리에 그리되 캔버스가 자리와 크기를 바꾼다. 안쪽에서는
            // "그릴 수 있는 곳"을 따지지 않는다 (밖으로 나간 것은 바깥 캔버스가 잘라 낸다).
            let mut shaped = shaped::Shaped::new(canvas, matrix, alpha, clip);
            draw_plain(runtime, &mut shaped, object, None, depth)
        }
    }
}

/// [`draw`]의 본체: 모양 값을 보지 않고 뷰의 자리에 그대로 그린다.
fn draw_plain(
    runtime: &Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    clip: Option<Rect>,
    depth: usize,
) -> Result<()> {
    let data = view(runtime, object)?;
    let frame = data.frame;
    // 보이는 곳 밖으로 완전히 나간 뷰는 그리지 않는다.
    if clip.is_some_and(|clip| clip.intersect(frame).is_empty()) {
        return Ok(());
    }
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
    // 바탕으로 그려 둔 그림 (Drawable).
    if let Some(backdrop) = &data.backdrop_picture {
        canvas.draw_image(frame.x, frame.y, &backdrop.borrow());
    }
    let plain_background = data.background.is_none() && data.backdrop.is_none();
    match &data.widget {
        Widget::Plain => {}
        Widget::Text {
            text,
            size,
            color,
            edit: Some(edit),
            ..
        } => {
            let padding = padding_of(data);
            let inner = Rect::new(
                frame.x + padding[0],
                frame.y + padding[1],
                frame.width - padding[0] - padding[2],
                frame.height - padding[1] - padding[3],
            );
            let look = super::edit::Look {
                text: match color {
                    Some(argb) => Color(argb & 0xFF_FFFF),
                    None if data.enabled => palette.text,
                    None => palette.disabled_text,
                },
                dim: palette.disabled_text,
                accent: palette.accent,
            };
            let focused = data.enabled && runtime.focused_view() == Some(object);
            let font = size.unwrap_or(FONT_PX);
            let underline = plain_background;
            super::edit::draw(
                canvas, text, edit, frame, inner, font, look, focused, underline, clip,
            );
        }
        Widget::Text {
            text,
            button,
            size,
            color,
            gravity,
            spans,
            ..
        } => {
            // 바탕을 따로 정한 버튼은 그 바탕만 갖는다.
            if *button && plain_background {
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
            let line_height = styled_line_height(canvas, spans, font, line_height);
            let mut y =
                inner.y + align_vertical(gravity, inner.height, lines.len() as i32 * line_height);
            // 꾸밈의 자리와 맞추려고 줄마다 글의 어디서 시작하는지 센다.
            let letters: Vec<char> = if spans.is_empty() {
                Vec::new()
            } else {
                text.chars().collect()
            };
            let mut at = 0;
            for line in lines {
                if spans.is_empty() {
                    let width = canvas.text_size(&line, font).width;
                    let x = inner.x + align_horizontal(gravity, inner.width, width);
                    canvas.draw_text(&line, x, y, font, color);
                } else {
                    let line_letters: Vec<char> = line.chars().collect();
                    at = line_start(&letters, at, &line_letters);
                    let pieces = styled_pieces(&line_letters, at, spans, font, color);
                    let width: i32 = pieces
                        .iter()
                        .map(|piece| canvas.text_size(&piece.text, piece.font).width)
                        .sum();
                    let mut x = inner.x + align_horizontal(gravity, inner.width, width);
                    for piece in pieces {
                        let size = canvas.text_size(&piece.text, piece.font);
                        // 크기가 다른 글자는 줄의 아래쪽에 맞춘다.
                        let top = y + (line_height - size.height).max(0);
                        if let Some(background) = piece.background {
                            let rect = Rect::new(x, y, size.width, line_height);
                            match (background >> 24) as u8 {
                                0 => {}
                                255 => canvas.fill_rect(rect, Color(background & 0xFF_FFFF)),
                                alpha => {
                                    canvas.blend_rect(rect, Color(background & 0xFF_FFFF), alpha)
                                }
                            }
                        }
                        canvas.draw_text(&piece.text, x, top, piece.font, piece.color);
                        let thick = (piece.font / 14).max(1);
                        if piece.underline {
                            let line_y = top + size.height - thick - 1;
                            canvas.fill_rect(Rect::new(x, line_y, size.width, thick), piece.color);
                        }
                        if piece.strike {
                            let line_y = top + size.height * 11 / 20;
                            canvas.fill_rect(Rect::new(x, line_y, size.width, thick), piece.color);
                        }
                        x += size.width;
                    }
                    at += line_letters.len();
                }
                y += line_height;
            }
        }
        Widget::Group {
            kind: GroupKind::Scroll { .. },
            children,
            ..
        } => {
            let inner = clip.map_or(frame, |clip| clip.intersect(frame));
            canvas.clip(Some(inner));
            for &child in children {
                draw(runtime, canvas, child, Some(inner), depth + 1)?;
            }
            canvas.clip(clip);
        }
        Widget::Group { children, .. } => {
            for &child in children {
                draw(runtime, canvas, child, clip, depth + 1)?;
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
    if data.visibility != Visibility::Visible {
        return Ok(None);
    }
    let Some((x, y)) = seen_from(data, (x, y)) else {
        return Ok(None);
    };
    if !data.frame.contains(x, y) {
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

/// `(x, y)`에 있는 뷰들을, 터치를 받아 볼 차례대로. 폰에서처럼 위에 놓인 뷰와 그 안쪽이
/// 먼저이고, 그 뷰가 받지 않으면 아래에 깔린 형제, 그다음이 부모다.
pub(crate) fn views_at(runtime: &Runtime, root: ObjRef, x: i32, y: i32) -> Result<Vec<ObjRef>> {
    fn collect(
        runtime: &Runtime,
        object: ObjRef,
        point: (i32, i32),
        depth: usize,
        found: &mut Vec<ObjRef>,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        let data = view(runtime, object)?;
        if data.visibility != Visibility::Visible {
            return Ok(());
        }
        let Some(point) = seen_from(data, point) else {
            return Ok(());
        };
        if !data.frame.contains(point.0, point.1) {
            return Ok(());
        }
        if let Widget::Group { children, .. } = &data.widget {
            for &child in children.iter().rev() {
                collect(runtime, child, point, depth + 1, found)?;
            }
        }
        found.push(object);
        Ok(())
    }
    let mut found = Vec::new();
    collect(runtime, root, (x, y), 0, &mut found)?;
    Ok(found)
}

/// `(x, y)`를 클릭한다. 그 자리의 뷰들을 차례로([`views_at`]) 보며 클릭 처리기가 있는 첫
/// 뷰의 `onClick`을 부른다. 처리한 뷰가 있었으면 `true`.
/// 꺼 둔(`setEnabled(false)`) 뷰는 클릭을 받지 않고, 그 아래로 넘기지도 않는다.
pub fn click(runtime: &mut Runtime, root: ObjRef, x: i32, y: i32) -> Result<bool> {
    for object in views_at(runtime, root, x, y)? {
        let data = view(runtime, object)?;
        let (listener, name) = (data.on_click, data.click_method.clone());
        if !data.takes_click() {
            continue;
        }
        if !data.enabled {
            return Ok(false);
        }
        // 클릭을 스스로 다루는 뷰(켜고 끄는 단추 등)는 자기 메서드가 처리기까지 부른다.
        if data.click_hook {
            runtime.call_virtual(object, super::views::PERFORM_CLICK, &[])?;
            return Ok(true);
        }
        if let Some(listener) = listener {
            let key = "onClick(Landroid/view/View;)V";
            runtime.call_virtual(listener, key, &[Value::from(object)])?;
            return Ok(true);
        }
        // XML에 적어 둔 메서드 이름: 뷰를 만든 화면(Activity)의 메서드를 부른다.
        if let (Some(name), Some(context)) = (name, data.context) {
            let key = format!("{name}(Landroid/view/View;)V");
            runtime.call_virtual(context, &key, &[Value::from(object)])?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// `(x, y)`를 길게 눌렀다. 그 자리의 뷰들을 차례로 보며 길게 누름 처리기가 있는 첫 뷰의
/// `onLongClick`을 부른다. 그 처리기가 처리했다고 하면 `true` (그러면 클릭은 없다).
pub fn long_click(runtime: &mut Runtime, root: ObjRef, x: i32, y: i32) -> Result<bool> {
    for object in views_at(runtime, root, x, y)? {
        let data = view(runtime, object)?;
        let Some(listener) = data.on_long_click else {
            continue;
        };
        if !data.enabled {
            return Ok(false);
        }
        let key = "onLongClick(Landroid/view/View;)Z";
        let handled = runtime.call_virtual(listener, key, &[Value::from(object)])?;
        return Ok(matches!(handled, Some(Value::Int(1))));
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

#[cfg(test)]
mod tests {
    use super::super::{SpanStyle, TextSpan};
    use super::*;

    fn span(start: usize, end: usize, style: SpanStyle) -> TextSpan {
        TextSpan { start, end, style }
    }

    #[test]
    fn a_line_is_cut_where_the_decoration_changes() {
        let spans = [
            span(2, 6, SpanStyle::Color(0xFFFF0000)),
            span(4, 8, SpanStyle::Underline),
            span(4, 6, SpanStyle::RelativeSize(2.0)),
            span(9, 10, SpanStyle::Background(0x8000FF00)),
        ];
        let line: Vec<char> = "0123456789".chars().collect();
        let pieces = styled_pieces(&line, 0, &spans, 10, Color(0x111111));
        let texts: Vec<&str> = pieces.iter().map(|piece| piece.text.as_str()).collect();
        assert_eq!(texts, ["01", "23", "45", "67", "8", "9"]);
        assert_eq!(pieces[0].color, Color(0x111111));
        assert_eq!(pieces[1].color, Color(0xFF0000));
        assert!(!pieces[1].underline);
        assert_eq!((pieces[2].font, pieces[2].underline), (20, true));
        assert_eq!((pieces[3].font, pieces[3].color), (10, Color(0x111111)));
        assert!(pieces[3].underline && !pieces[4].underline);
        assert_eq!(pieces[5].background, Some(0x8000FF00));
    }

    #[test]
    fn a_wrapped_line_is_found_after_blank_lines() {
        let letters: Vec<char> = "ab\n\n\ncd ef".chars().collect();
        let line: Vec<char> = "cd".chars().collect();
        assert_eq!(line_start(&letters, 2, &line), 5);
        let line: Vec<char> = "ef".chars().collect();
        assert_eq!(line_start(&letters, 7, &line), 8);
        // 빈 줄은 자리를 옮기지 않고, 찾지 못하면 그대로 둔다.
        assert_eq!(line_start(&letters, 2, &[]), 2);
        assert_eq!(line_start(&letters, 0, &['z']), 0);
    }

    #[test]
    fn a_later_line_reads_the_decorations_from_its_own_place() {
        // 둘째 줄은 글 전체에서 6번째 글자부터다.
        let spans = [
            span(7, 9, SpanStyle::Strike),
            span(0, 3, SpanStyle::AbsoluteSize(30)),
            span(7, 8, SpanStyle::Color(0xFF00FF00)),
            span(7, 9, SpanStyle::Color(0xFF0000FF)),
        ];
        let line: Vec<char> = "abcde".chars().collect();
        let pieces = styled_pieces(&line, 6, &spans, 12, Color(0));
        let texts: Vec<&str> = pieces.iter().map(|piece| piece.text.as_str()).collect();
        assert_eq!(texts, ["a", "bc", "de"]);
        // 뒤에 붙인 꾸밈이 앞의 것을 덮는다.
        assert_eq!((pieces[1].strike, pieces[1].color), (true, Color(0x0000FF)));
        assert_eq!(pieces[1].font, 12, "첫 줄에만 붙은 크기는 따라오지 않는다");
    }

    #[test]
    fn a_child_is_asked_within_what_the_parent_has() {
        const EXACTLY: i32 = 1 << 30;
        const AT_MOST: i32 = 2 << 30;
        // 부모의 크기가 정해져 있을 때: 부모만큼 → 꼭 그만큼, 내용만큼 → 그 안에서.
        assert_eq!(child_spec(EXACTLY | 300, 20, -1), EXACTLY | 280);
        assert_eq!(child_spec(EXACTLY | 300, 20, -2), AT_MOST | 280);
        // 부모가 "그 안에서"일 때는 부모만큼도 그 안에서다.
        assert_eq!(child_spec(AT_MOST | 300, 0, -1), AT_MOST | 300);
        // 크기를 적은 자식은 언제나 그 크기다.
        assert_eq!(child_spec(AT_MOST | 300, 0, 48), EXACTLY | 48);
        assert_eq!(child_spec(0, 0, 48), EXACTLY | 48);
        // 조건이 없으면 자식도 조건이 없다. 여백이 자리보다 커도 음수가 되지 않는다.
        assert_eq!(child_spec(0, 10, -2), 0);
        assert_eq!(child_spec(EXACTLY | 10, 50, -1), EXACTLY);
    }
}
