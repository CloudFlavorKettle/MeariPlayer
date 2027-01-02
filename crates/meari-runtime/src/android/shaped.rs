//! 뷰의 모양 값(옮기기, 늘이기, 돌리기, 비침)을 그리기에 입히는 캔버스.
//!
//! 뷰들은 화면의 자리 그대로 그린다. 모양 값을 가진 뷰는 자기와 그 아래를 이 캔버스에
//! 그리고, 이 캔버스가 자리와 크기를 바꿔 안쪽 캔버스에 넘긴다. 그래서 진짜 창이든 기록용
//! 캔버스든 똑같이 동작한다. 겹쳐 쓸 수 있다 (모양 값을 가진 뷰 안의 모양 값을 가진 뷰).
//!
//! 비스듬히 돌린 네모와 그림은 그림(Pixmap)으로 바꿔 넘기고, 글자는 안쪽 캔버스에 각도를
//! 알려 준다 ([`Canvas::draw_text_shaped`]).

use crate::canvas::{Canvas, Color, Rect, Size, TextMeasure};
use crate::pixmap::{Clip, Pixmap};

/// 점 (x, y)를 (a·x + c·y + e, b·x + d·y + f)로 옮기는 변환 `[a, b, c, d, e, f]`.
pub(crate) type Matrix = [f32; 6];

#[cfg(test)]
pub(crate) const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `outer`∘`inner`: 먼저 `inner`로 옮기고 그 결과를 `outer`로 옮긴다.
pub(crate) fn concat(outer: Matrix, inner: Matrix) -> Matrix {
    let [a, b, c, d, e, f] = outer;
    let [p, q, r, s, t, u] = inner;
    [
        a * p + c * q,
        b * p + d * q,
        a * r + c * s,
        b * r + d * s,
        a * t + c * u + e,
        b * t + d * u + f,
    ]
}

pub(crate) fn translation(dx: f32, dy: f32) -> Matrix {
    [1.0, 0.0, 0.0, 1.0, dx, dy]
}

/// (px, py)를 가운데로 늘이고 시계 방향으로 돌린다.
pub(crate) fn turn_about(px: f32, py: f32, sx: f32, sy: f32, degrees: f32) -> Matrix {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let spin = [cos * sx, sin * sx, -sin * sy, cos * sy, 0.0, 0.0];
    concat(translation(px, py), concat(spin, translation(-px, -py)))
}

pub(crate) fn apply(matrix: Matrix, (x, y): (f32, f32)) -> (f32, f32) {
    let [a, b, c, d, e, f] = matrix;
    (a * x + c * y + e, b * x + d * y + f)
}

/// 변환의 거꾸로. 넓이가 0이 되는 변환이면 `None`.
pub(crate) fn invert(matrix: Matrix) -> Option<Matrix> {
    let [a, b, c, d, e, f] = matrix;
    let det = a * d - b * c;
    if !matrix.iter().all(|value| value.is_finite()) || det.abs() < 1e-9 {
        return None;
    }
    Some([
        d / det,
        -b / det,
        -c / det,
        a / det,
        (c * f - d * e) / det,
        (b * e - a * f) / det,
    ])
}

/// 옮기기만 하는가 (늘이지도 돌리지도 않는다).
fn only_moves(matrix: Matrix) -> bool {
    let [a, b, c, d, ..] = matrix;
    (a - 1.0).abs() < 1e-4 && b.abs() < 1e-4 && c.abs() < 1e-4 && (d - 1.0).abs() < 1e-4
}

/// 네모가 네모로 옮겨지는가 (돌리거나 기울이지 않는다).
fn keeps_rectangles(matrix: Matrix) -> bool {
    matrix[1].abs() < 1e-4 && matrix[2].abs() < 1e-4
}

/// 시계 방향으로 돌린 각도와, 글자 크기에 곱할 배수.
fn turn_and_scale(matrix: Matrix) -> (f32, f32) {
    let [a, b, c, d, ..] = matrix;
    (b.atan2(a).to_degrees(), c.hypot(d))
}

/// 옮긴 네모를 에워싸는 네모.
fn bounds(matrix: Matrix, rect: Rect) -> Rect {
    let (left, top) = (rect.x as f32, rect.y as f32);
    let (right, bottom) = (left + rect.width as f32, top + rect.height as f32);
    let corners = [(left, top), (right, top), (right, bottom), (left, bottom)]
        .map(|point| apply(matrix, point));
    let low = |values: [f32; 4]| values.into_iter().fold(f32::INFINITY, f32::min);
    let high = |values: [f32; 4]| values.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let whole = |value: f32| value.clamp(-1e7, 1e7).round() as i32;
    let (x, y) = (
        whole(low(corners.map(|p| p.0))),
        whole(low(corners.map(|p| p.1))),
    );
    let (right, bottom) = (
        whole(high(corners.map(|p| p.0))),
        whole(high(corners.map(|p| p.1))),
    );
    Rect::new(x, y, (right - x).max(0), (bottom - y).max(0))
}

/// 모양 값을 입히는 캔버스.
pub(crate) struct Shaped<'a> {
    inner: &'a mut dyn Canvas,
    matrix: Matrix,
    /// 비침: 255가 다 보임.
    alpha: u8,
    /// 이 캔버스를 쓰기 전에 안쪽에 걸려 있던 "그릴 수 있는 곳" (안쪽 캔버스의 자리로).
    outer_clip: Option<Rect>,
}

impl<'a> Shaped<'a> {
    pub(crate) fn new(
        inner: &'a mut dyn Canvas,
        matrix: Matrix,
        alpha: f32,
        outer_clip: Option<Rect>,
    ) -> Shaped<'a> {
        let alpha = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        Shaped {
            inner,
            matrix,
            alpha,
            outer_clip,
        }
    }

    fn fade(&self, alpha: u8) -> u8 {
        ((u32::from(alpha) * u32::from(self.alpha) + 127) / 255) as u8
    }

    /// 그림을 변환해 새 그림으로 만들고, 그것을 놓을 자리와 함께 돌려준다.
    fn turned(&self, x: i32, y: i32, image: &Pixmap, alpha: u8) -> Option<(i32, i32, Pixmap)> {
        let place = Rect::new(x, y, image.width(), image.height());
        let area = bounds(self.matrix, place);
        let mut made = Pixmap::new(area.width, area.height, 0)?;
        let matrix = concat(translation(-(area.x as f32), -(area.y as f32)), self.matrix);
        let clip = made.bounds();
        made.draw_pixmap_turned(
            image,
            image.bounds(),
            (
                x as f32,
                y as f32,
                (x + image.width()) as f32,
                (y + image.height()) as f32,
            ),
            matrix,
            alpha,
            clip,
        );
        Some((area.x, area.y, made))
    }

    /// 비스듬한 네모를 그림으로 만들어 넘긴다.
    fn slanted_rect(&mut self, rect: Rect, color: Color, alpha: u8) {
        let area = bounds(self.matrix, rect);
        let Some(mut made) = Pixmap::new(area.width + 2, area.height + 2, 0) else {
            return;
        };
        let (left, top) = (rect.x as f32, rect.y as f32);
        let (right, bottom) = (left + rect.width as f32, top + rect.height as f32);
        let origin = ((area.x - 1) as f32, (area.y - 1) as f32);
        let corners: Vec<(f32, f32)> = [(left, top), (right, top), (right, bottom), (left, bottom)]
            .into_iter()
            .map(|point| {
                let (x, y) = apply(self.matrix, point);
                (x - origin.0, y - origin.1)
            })
            .collect();
        let argb = (u32::from(alpha) << 24) | (color.0 & 0xFF_FFFF);
        let clip: Clip = made.bounds();
        made.fill_polygons(&[corners], false, argb, true, clip);
        self.inner.draw_image(area.x - 1, area.y - 1, &made);
    }
}

impl Canvas for Shaped<'_> {
    // 뷰는 자기 자리에서 배치한다: 글자의 크기는 늘이기 전의 것이다.
    fn text_size(&mut self, text: &str, font_px: i32) -> Size {
        self.inner.text_size(text, font_px)
    }

    fn measurer(&self) -> Option<std::rc::Rc<dyn TextMeasure>> {
        self.inner.measurer()
    }

    fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.blend_rect(rect, color, 255);
    }

    fn blend_rect(&mut self, rect: Rect, color: Color, alpha: u8) {
        let alpha = self.fade(alpha);
        if alpha == 0 || rect.is_empty() {
            return;
        }
        if !keeps_rectangles(self.matrix) {
            self.slanted_rect(rect, color, alpha);
            return;
        }
        let mapped = bounds(self.matrix, rect);
        match alpha {
            255 => self.inner.fill_rect(mapped, color),
            alpha => self.inner.blend_rect(mapped, color, alpha),
        }
    }

    fn draw_image(&mut self, x: i32, y: i32, image: &Pixmap) {
        if self.alpha == 0 {
            return;
        }
        if self.alpha == 255 && only_moves(self.matrix) {
            let (x, y) = apply(self.matrix, (x as f32, y as f32));
            self.inner
                .draw_image(x.round() as i32, y.round() as i32, image);
            return;
        }
        if let Some((x, y, made)) = self.turned(x, y, image, self.alpha) {
            self.inner.draw_image(x, y, &made);
        }
    }

    fn clip(&mut self, rect: Option<Rect>) {
        let mapped = match (rect, self.outer_clip) {
            (Some(rect), Some(outer)) => Some(outer.intersect(bounds(self.matrix, rect))),
            (Some(rect), None) => Some(bounds(self.matrix, rect)),
            (None, outer) => outer,
        };
        self.inner.clip(mapped);
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, font_px: i32, color: Color) {
        self.draw_text_shaped(text, x, y, font_px, color, 0.0, 255);
    }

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
        let alpha = self.fade(alpha);
        if alpha == 0 {
            return;
        }
        let (x, y) = apply(self.matrix, (x as f32, y as f32));
        let (turn, scale) = turn_and_scale(self.matrix);
        let font = ((font_px as f32 * scale).round() as i32).max(1);
        let (x, y) = (x.round() as i32, y.round() as i32);
        let degrees = degrees + turn;
        if alpha == 255 && degrees.abs() < 0.05 {
            self.inner.draw_text(text, x, y, font, color);
        } else {
            self.inner
                .draw_text_shaped(text, x, y, font, color, degrees, alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{DrawCommand, HeadlessCanvas};

    #[test]
    fn moving_and_scaling_change_where_things_are_drawn() {
        let mut canvas = HeadlessCanvas::new();
        {
            // (10, 10)을 가운데로 두 배 늘이고 오른쪽으로 100 옮긴다.
            let matrix = concat(
                translation(100.0, 0.0),
                turn_about(10.0, 10.0, 2.0, 2.0, 0.0),
            );
            let mut shaped = Shaped::new(&mut canvas, matrix, 1.0, None);
            shaped.fill_rect(Rect::new(0, 0, 20, 20), Color(0x112233));
            shaped.draw_text("가", 5, 5, 12, Color::BLACK);
        }
        assert_eq!(
            canvas.commands[0],
            DrawCommand::FillRect {
                rect: Rect::new(90, -10, 40, 40),
                color: Color(0x112233)
            }
        );
        assert_eq!(
            canvas.commands[1],
            DrawCommand::Text {
                text: "가".into(),
                x: 100,
                y: 0,
                font_px: 24,
                color: Color::BLACK
            }
        );
    }

    #[test]
    fn fading_turns_fills_into_blends_and_hides_at_zero() {
        let mut canvas = HeadlessCanvas::new();
        {
            let mut shaped = Shaped::new(&mut canvas, IDENTITY, 0.5, None);
            shaped.fill_rect(Rect::new(1, 2, 3, 4), Color::WHITE);
        }
        {
            let mut hidden = Shaped::new(&mut canvas, IDENTITY, 0.0, None);
            hidden.fill_rect(Rect::new(1, 2, 3, 4), Color::WHITE);
            hidden.draw_text("x", 0, 0, 12, Color::BLACK);
        }
        assert_eq!(
            canvas.commands,
            vec![DrawCommand::BlendRect {
                rect: Rect::new(1, 2, 3, 4),
                color: Color::WHITE,
                alpha: 128
            }]
        );
    }

    #[test]
    fn a_turned_rectangle_becomes_a_picture() {
        let mut canvas = HeadlessCanvas::new();
        {
            let matrix = turn_about(10.0, 10.0, 1.0, 1.0, 45.0);
            let mut shaped = Shaped::new(&mut canvas, matrix, 1.0, None);
            shaped.fill_rect(Rect::new(0, 0, 20, 20), Color(0xFF0000));
        }
        let [DrawCommand::Image { x, y, image }] = canvas.commands.as_slice() else {
            panic!("그림 하나가 아니다: {:?}", canvas.commands);
        };
        // 마름모: 한가운데는 칠해지고 귀퉁이는 비어 있다.
        assert_eq!(image.pixel(10 - x, 10 - y), Some(0xFFFF_0000));
        assert_eq!(image.pixel(0, 0), Some(0));
        assert!(image.width() >= 28 && image.height() >= 28);
    }

    #[test]
    fn the_inverse_undoes_a_transform_and_the_clip_is_kept() {
        let matrix = concat(
            translation(30.0, -4.0),
            turn_about(5.0, 7.0, 2.0, 0.5, 30.0),
        );
        let back = invert(matrix).unwrap();
        let (x, y) = apply(back, apply(matrix, (12.0, 34.0)));
        assert!((x - 12.0).abs() < 1e-3 && (y - 34.0).abs() < 1e-3);
        assert_eq!(invert([0.0; 6]), None);

        let mut canvas = HeadlessCanvas::new();
        let outer = Rect::new(0, 0, 50, 50);
        {
            let mut shaped = Shaped::new(&mut canvas, translation(40.0, 0.0), 1.0, Some(outer));
            shaped.clip(Some(Rect::new(0, 0, 30, 30)));
            shaped.clip(None);
        }
        assert_eq!(
            canvas.commands,
            vec![
                DrawCommand::Clip {
                    rect: Some(Rect::new(40, 0, 10, 30))
                },
                DrawCommand::Clip { rect: Some(outer) }
            ]
        );
    }
}
