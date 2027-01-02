//! 화면 그리기 인터페이스.
//!
//! 뷰는 윈도우의 기본 컨트롤을 쓰지 않고 [`Canvas`]에 직접 그린다. 실제 창에서는
//! 플레이어가 Win32로 구현하고, 테스트에서는 [`HeadlessCanvas`]가 그리기 명령을
//! 기록만 한다.

use crate::pixmap::Pixmap;

/// 왼쪽 위 모서리와 크기. 단위는 픽셀.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x - self.x < self.width && y - self.y < self.height
    }

    pub fn center(&self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    /// 두 사각형이 겹치는 곳. 겹치지 않으면 크기가 0이다.
    pub fn intersect(&self, other: Rect) -> Rect {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        Rect::new(x, y, (right - x).max(0), (bottom - y).max(0))
    }

    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

/// 색. `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const WHITE: Color = Color(0xFFFFFF);
    pub const BLACK: Color = Color(0x000000);
}

/// 그리지 않고 글자의 크기만 재는 것. 앱이 화면을 그리는 때가 아닌 자리에서 뷰의 크기를
/// 물을 때(`View.measure`) 런타임이 쓴다.
pub trait TextMeasure {
    /// 글자를 그렸을 때 차지할 크기. `font_px`는 글자 높이(픽셀).
    fn text_size(&self, text: &str, font_px: i32) -> Size;
}

/// 글꼴 없이 어림하는 잣대: 영문자는 글자 높이의 반, 그 밖의 글자는 글자 높이만큼 넓다.
pub struct RoughMeasure;

impl TextMeasure for RoughMeasure {
    fn text_size(&self, text: &str, font_px: i32) -> Size {
        let width = text
            .chars()
            .map(|c| if c.is_ascii() { font_px / 2 } else { font_px })
            .sum();
        Size {
            width,
            height: font_px,
        }
    }
}

pub trait Canvas {
    /// 글자를 그렸을 때 차지할 크기. `font_px`는 글자 높이(픽셀).
    fn text_size(&mut self, text: &str, font_px: i32) -> Size;

    /// 이 캔버스와 같은 값을 내는, 캔버스 없이도 쓸 수 있는 잣대. 없으면 런타임이 어림한다.
    fn measurer(&self) -> Option<std::rc::Rc<dyn TextMeasure>> {
        None
    }

    fn fill_rect(&mut self, rect: Rect, color: Color);

    /// 비치는 색으로 사각형을 덧칠한다. `alpha`가 255면 완전히 덮고 0이면 그대로다.
    fn blend_rect(&mut self, rect: Rect, color: Color, alpha: u8);

    /// 앱이 직접 그린 그림을 `(x, y)`를 왼쪽 위로 해서 올린다. 그림의 비치는 곳으로는
    /// 아래에 있던 것이 보인다. 그림에 딸린 글자는 부르는 쪽이 따로 그린다.
    fn draw_image(&mut self, x: i32, y: i32, image: &Pixmap);

    /// 그릴 수 있는 곳을 `rect` 안으로 좁힌다. `None`이면 다시 어디에나 그린다.
    /// 좁힌 것은 겹쳐 쌓이지 않는다: 부를 때마다 그 사각형 하나로 바뀐다.
    fn clip(&mut self, rect: Option<Rect>);

    /// `(x, y)`를 왼쪽 위로 해서 글자를 그린다.
    fn draw_text(&mut self, text: &str, x: i32, y: i32, font_px: i32, color: Color);

    /// 돌리거나 비치게 한 글자 (뷰의 모양 값이 걸린 글자). `(x, y)`는 글자의 왼쪽 위 귀퉁이가
    /// 놓일 곳이고, 글자는 그 점을 가운데로 시계 방향으로 `degrees`만큼 돈다. `alpha`가 255면
    /// 다 보인다. 따로 구현하지 않은 캔버스는 돌리지도 비치게도 하지 않고, 거의 다 비치면
    /// (4분의 1도 안 보이면) 그리지 않는다.
    #[allow(clippy::too_many_arguments)]
    fn draw_text_shaped(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        font_px: i32,
        color: Color,
        degrees: f32,
        alpha: u8,
    ) {
        let _ = degrees;
        if alpha >= 64 {
            self.draw_text(text, x, y, font_px, color);
        }
    }
}

/// [`HeadlessCanvas`]가 기록한 그리기 명령.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawCommand {
    FillRect {
        rect: Rect,
        color: Color,
    },
    BlendRect {
        rect: Rect,
        color: Color,
        alpha: u8,
    },
    /// 그릴 수 있는 곳을 좁히거나(`Some`) 풀었다(`None`).
    Clip {
        rect: Option<Rect>,
    },
    /// 앱이 직접 그린 그림.
    Image {
        x: i32,
        y: i32,
        image: Pixmap,
    },
    Text {
        text: String,
        x: i32,
        y: i32,
        font_px: i32,
        color: Color,
    },
}

/// 실제로 그리지 않고 명령을 기록하는 캔버스. 글자 크기는 글꼴 없이 정해진
/// 규칙으로 계산한다: 높이는 `font_px`, 너비는 ASCII 글자가 `font_px / 2`,
/// 그 밖의 글자(한글 등)가 `font_px`.
#[derive(Debug, Default)]
pub struct HeadlessCanvas {
    pub commands: Vec<DrawCommand>,
}

impl HeadlessCanvas {
    pub fn new() -> Self {
        Self::default()
    }

    /// 그려진 글자들만 순서대로.
    pub fn texts(&self) -> Vec<&str> {
        self.commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}

impl Canvas for HeadlessCanvas {
    fn text_size(&mut self, text: &str, font_px: i32) -> Size {
        RoughMeasure.text_size(text, font_px)
    }

    fn measurer(&self) -> Option<std::rc::Rc<dyn TextMeasure>> {
        Some(std::rc::Rc::new(RoughMeasure))
    }

    fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.commands.push(DrawCommand::FillRect { rect, color });
    }

    fn blend_rect(&mut self, rect: Rect, color: Color, alpha: u8) {
        self.commands
            .push(DrawCommand::BlendRect { rect, color, alpha });
    }

    fn clip(&mut self, rect: Option<Rect>) {
        self.commands.push(DrawCommand::Clip { rect });
    }

    fn draw_image(&mut self, x: i32, y: i32, image: &Pixmap) {
        self.commands.push(DrawCommand::Image {
            x,
            y,
            image: image.clone(),
        });
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, font_px: i32, color: Color) {
        self.commands.push(DrawCommand::Text {
            text: text.to_string(),
            x,
            y,
            font_px,
            color,
        });
    }
}
