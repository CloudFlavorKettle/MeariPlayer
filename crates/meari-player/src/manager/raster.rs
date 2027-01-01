//! 도형을 점들에 직접 그린다. 가장자리는 점이 덮인 넓이만큼 섞어서 매끄럽게 한다.
//!
//! 윈도우의 그리기 기능에 기대지 않으므로 어디서나 똑같이 나온다. 글자는 여기서
//! 그리지 않는다 (윈도우 쪽이 같은 점들 위에 얹는다).

use super::view::{Argb, Rect, Shape, Stroke};

/// 그릴 곳: 위에서 아래로, 점 하나에 4바이트(파랑, 초록, 빨강, 안 씀).
pub struct Surface<'a> {
    pub pixels: &'a mut [u8],
    pub width: usize,
    pub height: usize,
}

type Point = (f32, f32);

/// 닫힌 윤곽선들의 안쪽을 칠한다. 윤곽선이 도는 방향이 반대면 구멍이 된다.
fn fill(surface: &mut Surface, contours: &[Vec<Point>], color: Argb) {
    let alpha = (color >> 24) as f32 / 255.0;
    if alpha <= 0.0 || surface.width == 0 || surface.height == 0 {
        return;
    }
    // 도형이 차지하는 줄과 칸만 다룬다.
    let points = || contours.iter().flatten();
    if points().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    let bound = |low: f32, high: f32, limit: usize| {
        (
            low.floor().clamp(0.0, limit as f32) as usize,
            high.ceil().clamp(0.0, limit as f32) as usize,
        )
    };
    let (left, right) = bound(
        points().map(|p| p.0).fold(f32::INFINITY, f32::min),
        points().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max),
        surface.width,
    );
    let (top, bottom) = bound(
        points().map(|p| p.1).fold(f32::INFINITY, f32::min),
        points().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max),
        surface.height,
    );
    if left >= right || top >= bottom {
        return;
    }
    let (columns, rows) = (right - left, bottom - top);
    // 칸마다 "이 칸부터 오른쪽으로 덮인 넓이가 얼마나 달라지는가"를 모은다.
    // 줄 끝의 두 칸은 넘치는 값을 받는 자리다.
    let stride = columns + 2;
    let mut cover = vec![0.0f32; stride * rows];
    let (fx, fy) = (left as f32, top as f32);
    for contour in contours {
        for (i, &from) in contour.iter().enumerate() {
            let to = contour[(i + 1) % contour.len()];
            edge(
                &mut cover,
                stride,
                (columns, rows),
                (from.0 - fx, from.1 - fy),
                (to.0 - fx, to.1 - fy),
            );
        }
    }
    let (r, g, b) = (
        ((color >> 16) & 0xFF) as f32,
        ((color >> 8) & 0xFF) as f32,
        (color & 0xFF) as f32,
    );
    for row in 0..rows {
        let mut sum = 0.0;
        let line = (top + row) * surface.width;
        for column in 0..columns {
            sum += cover[row * stride + column];
            let amount = sum.abs().min(1.0) * alpha;
            if amount <= 0.002 {
                continue;
            }
            let pixel = &mut surface.pixels[(line + left + column) * 4..][..3];
            for (channel, value) in pixel.iter_mut().zip([b, g, r]) {
                *channel = (*channel as f32 + (value - *channel as f32) * amount).round() as u8;
            }
        }
    }
}

/// 선분 하나가 각 칸을 덮는 넓이를 더한다.
fn edge(cover: &mut [f32], stride: usize, size: (usize, usize), from: Point, to: Point) {
    if from.1 == to.1 {
        return;
    }
    let (direction, from, to) = if from.1 < to.1 {
        (1.0, from, to)
    } else {
        (-1.0, to, from)
    };
    let slope = (to.0 - from.0) / (to.1 - from.1);
    let limit = size.0 as f32;
    let mut x = from.0;
    if from.1 < 0.0 {
        x -= from.1 * slope;
    }
    let first = from.1.max(0.0) as usize;
    let last = (to.1.ceil().max(0.0) as usize).min(size.1);
    for row in first..last {
        let height = (row as f32 + 1.0).min(to.1) - (row as f32).max(from.1);
        let next = x + slope * height;
        let amount = height * direction;
        // 그리는 곳 밖으로 나간 부분은 가장자리 칸에 몰아 준다.
        let (x0, x1) = if x < next { (x, next) } else { (next, x) };
        let (x0, x1) = (x0.clamp(0.0, limit), x1.clamp(0.0, limit));
        let line = &mut cover[row * stride..][..stride];
        let x0_floor = x0.floor();
        let x0_index = x0_floor as usize;
        let x1_ceil = x1.ceil();
        let x1_index = x1_ceil as usize;
        if x1_index <= x0_index + 1 {
            let middle = 0.5 * (x0 + x1) - x0_floor;
            line[x0_index] += amount - amount * middle;
            line[x0_index + 1] += amount * middle;
        } else {
            let scale = 1.0 / (x1 - x0);
            let x0_part = x0 - x0_floor;
            let first_area = 0.5 * scale * (1.0 - x0_part) * (1.0 - x0_part);
            let x1_part = x1 - x1_ceil + 1.0;
            let last_area = 0.5 * scale * x1_part * x1_part;
            line[x0_index] += amount * first_area;
            if x1_index == x0_index + 2 {
                line[x0_index + 1] += amount * (1.0 - first_area - last_area);
            } else {
                let second = scale * (1.5 - x0_part);
                line[x0_index + 1] += amount * (second - first_area);
                for cell in &mut line[x0_index + 2..x1_index - 1] {
                    *cell += amount * scale;
                }
                let before_last = second + (x1_index - x0_index - 3) as f32 * scale;
                line[x1_index - 1] += amount * (1.0 - before_last - last_area);
            }
            line[x1_index] += amount * last_area;
        }
        x = next;
    }
}

/// 호를 선분들로. `from`·`sweep`은 각도(도)이고 시계 방향이 양수다.
fn arc(points: &mut Vec<Point>, center: Point, radius: f32, from: f32, sweep: f32) {
    let steps = ((radius * sweep.abs() / 90.0).sqrt() * 3.0).clamp(4.0, 64.0) as usize;
    for step in 0..=steps {
        let angle = (from + sweep * step as f32 / steps as f32).to_radians();
        points.push((
            center.0 + radius * angle.cos(),
            center.1 + radius * angle.sin(),
        ));
    }
}

fn circle(center: Point, radius: f32, clockwise: bool) -> Vec<Point> {
    let mut points = Vec::new();
    arc(&mut points, center, radius.max(0.0), 0.0, 360.0);
    points.pop();
    if !clockwise {
        points.reverse();
    }
    points
}

/// 모서리가 둥근 사각형의 윤곽선. `radii`는 왼쪽 위부터 시계 방향.
fn round_rect(area: Rect, radii: [f32; 4], clockwise: bool) -> Vec<Point> {
    let (x, y, w, h) = (area.x, area.y, area.w.max(0.0), area.h.max(0.0));
    let limit = w.min(h) / 2.0;
    let corners = [
        ((x, y), (1.0, 1.0), 180.0),
        ((x + w, y), (-1.0, 1.0), 270.0),
        ((x + w, y + h), (-1.0, -1.0), 0.0),
        ((x, y + h), (1.0, -1.0), 90.0),
    ];
    let mut points = Vec::new();
    for (i, &(corner, inward, start)) in corners.iter().enumerate() {
        let radius = radii[i].clamp(0.0, limit);
        if radius <= 0.0 {
            points.push(corner);
        } else {
            let center = (corner.0 + inward.0 * radius, corner.1 + inward.1 * radius);
            arc(&mut points, center, radius, start, 90.0);
        }
    }
    if !clockwise {
        points.reverse();
    }
    points
}

/// 끝이 둥근 굵은 선.
fn capsule(from: Point, to: Point, width: f32) -> Vec<Point> {
    let radius = width / 2.0;
    let angle = (to.1 - from.1).atan2(to.0 - from.0).to_degrees();
    let mut points = Vec::new();
    arc(&mut points, to, radius, angle - 90.0, 180.0);
    arc(&mut points, from, radius, angle + 90.0, 180.0);
    points
}

/// 윤곽선을 따라 끊어진 선(점선)을 그린다.
fn dashes(surface: &mut Surface, outline: &[Point], stroke: Stroke) {
    let (on, off) = (stroke.width * 3.0, stroke.width * 2.6);
    let mut pieces = Vec::new();
    // 지금 조각에서 남은 길이와, 그리는 중인지.
    let (mut left, mut drawing) = (on, true);
    for (i, &start) in outline.iter().enumerate() {
        let end = outline[(i + 1) % outline.len()];
        let length = ((end.0 - start.0).powi(2) + (end.1 - start.1).powi(2)).sqrt();
        let mut done = 0.0;
        while done < length {
            let step = left.min(length - done);
            let at = |d: f32| {
                (
                    start.0 + (end.0 - start.0) * d / length,
                    start.1 + (end.1 - start.1) * d / length,
                )
            };
            if drawing {
                pieces.push(capsule(at(done), at(done + step), stroke.width));
            }
            done += step;
            left -= step;
            if left <= 0.0 {
                drawing = !drawing;
                left = if drawing { on } else { off };
            }
        }
    }
    // 조각끼리 겹치는 곳이 진해지지 않게 하나씩 칠한다 (불투명한 색에서만 쓴다).
    for piece in pieces {
        fill(surface, &[piece], stroke.color);
    }
}

/// 그림을 `rect`에 맞춰 그린다. 화면의 점마다 그림에서 그 점이 덮는 곳의 평균을 낸다
/// (줄일 때 거칠어지지 않게).
fn draw_picture(surface: &mut Surface, rect: super::view::Rect, picture: &super::view::Picture) {
    let size = picture.size;
    if size == 0 || picture.pixels.len() != size * size || rect.w < 1.0 || rect.h < 1.0 {
        return;
    }
    let (left, top) = (rect.x.round() as i64, rect.y.round() as i64);
    let (width, height) = (rect.w.round() as i64, rect.h.round() as i64);
    for row in 0..height {
        let y = top + row;
        if y < 0 || y >= surface.height as i64 {
            continue;
        }
        let (from_y, to_y) = (
            row as usize * size / height as usize,
            ((row as usize + 1) * size).div_ceil(height as usize),
        );
        for column in 0..width {
            let x = left + column;
            if x < 0 || x >= surface.width as i64 {
                continue;
            }
            let (from_x, to_x) = (
                column as usize * size / width as usize,
                ((column as usize + 1) * size).div_ceil(width as usize),
            );
            let mut sums = [0u32; 4];
            let mut count = 0u32;
            for source_y in from_y..to_y.max(from_y + 1).min(size) {
                for source_x in from_x..to_x.max(from_x + 1).min(size) {
                    let pixel = picture.pixels[source_y * size + source_x];
                    for (at, sum) in sums.iter_mut().enumerate() {
                        *sum += (pixel >> (at * 8)) & 0xFF;
                    }
                    count += 1;
                }
            }
            let count = count.max(1);
            let [b, g, r, a] = sums.map(|sum| sum as f32 / count as f32);
            // 그림의 색에는 비치는 정도가 이미 곱해져 있다.
            let keep = 1.0 - a / 255.0;
            let at = (y as usize * surface.width + x as usize) * 4;
            let pixel = &mut surface.pixels[at..][..3];
            for (channel, value) in pixel.iter_mut().zip([b, g, r]) {
                *channel = (value + *channel as f32 * keep).round().min(255.0) as u8;
            }
        }
    }
}

/// 도형 하나를 그린다. 글자는 건너뛴다.
pub fn draw(surface: &mut Surface, shape: &Shape) {
    match shape {
        Shape::Polygon { points, color } => fill(surface, std::slice::from_ref(points), *color),
        Shape::Circle {
            cx,
            cy,
            r,
            fill: inside,
            stroke,
        } => {
            let center = (*cx, *cy);
            if let Some(color) = inside {
                fill(surface, &[circle(center, *r, true)], *color);
            }
            if let Some(stroke) = stroke {
                let half = stroke.width / 2.0;
                let ring = [
                    circle(center, r + half, true),
                    circle(center, r - half, false),
                ];
                fill(surface, &ring, stroke.color);
            }
        }
        Shape::RoundRect {
            rect,
            radii,
            fill: inside,
            stroke,
        } => {
            if let Some(color) = inside {
                fill(surface, &[round_rect(*rect, *radii, true)], *color);
            }
            match stroke {
                Some(stroke) if stroke.dashed => {
                    dashes(surface, &round_rect(*rect, *radii, true), *stroke);
                }
                Some(stroke) => {
                    let half = stroke.width / 2.0;
                    let grow = |by: f32| {
                        let area = Rect {
                            x: rect.x - by,
                            y: rect.y - by,
                            w: rect.w + by * 2.0,
                            h: rect.h + by * 2.0,
                        };
                        (
                            area,
                            radii.map(|r| if r > 0.0 { (r + by).max(0.0) } else { 0.0 }),
                        )
                    };
                    let (outer, outer_radii) = grow(half);
                    let (inner, inner_radii) = grow(-half);
                    let ring = [
                        round_rect(outer, outer_radii, true),
                        round_rect(inner, inner_radii, false),
                    ];
                    fill(surface, &ring, stroke.color);
                }
                None => {}
            }
        }
        Shape::Line {
            from,
            to,
            color,
            width,
        } => fill(surface, &[capsule(*from, *to, *width)], *color),
        Shape::Picture { rect, picture } => draw_picture(surface, *rect, picture),
        Shape::Text { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas(size: usize) -> Vec<u8> {
        vec![0; size * size * 4]
    }

    /// 빨강 채널의 합을 255로 나눈 것 = 칠해진 넓이(점 개수).
    fn painted(pixels: &[u8]) -> f32 {
        pixels.chunks(4).map(|p| p[2] as f32).sum::<f32>() / 255.0
    }

    fn render(size: usize, shape: &Shape) -> Vec<u8> {
        let mut pixels = canvas(size);
        let mut surface = Surface {
            pixels: &mut pixels,
            width: size,
            height: size,
        };
        draw(&mut surface, shape);
        pixels
    }

    #[test]
    fn a_square_covers_exactly_its_area() {
        let pixels = render(
            20,
            &Shape::Polygon {
                points: vec![(2.5, 3.0), (12.5, 3.0), (12.5, 9.0), (2.5, 9.0)],
                color: 0xFFFF0000,
            },
        );
        assert!(
            (painted(&pixels) - 60.0).abs() < 0.5,
            "{}",
            painted(&pixels)
        );
        // 반만 덮인 가장자리 점은 반만 칠해진다.
        let at = |x: usize, y: usize| pixels[(y * 20 + x) * 4 + 2];
        assert_eq!(at(5, 5), 255);
        assert!((120..=135).contains(&at(2, 5)), "{}", at(2, 5));
        assert_eq!(at(1, 5), 0);
        assert_eq!(at(5, 10), 0);
    }

    #[test]
    fn circles_and_rings_have_the_right_area() {
        let disc = render(
            100,
            &Shape::Circle {
                cx: 50.0,
                cy: 50.0,
                r: 30.0,
                fill: Some(0xFFFF0000),
                stroke: None,
            },
        );
        let expected = std::f32::consts::PI * 900.0;
        assert!((painted(&disc) - expected).abs() < expected * 0.01);

        let ring = render(
            100,
            &Shape::Circle {
                cx: 50.0,
                cy: 50.0,
                r: 30.0,
                fill: None,
                stroke: Some(Stroke {
                    color: 0xFFFF0000,
                    width: 4.0,
                    dashed: false,
                }),
            },
        );
        let expected = std::f32::consts::PI * (32.0 * 32.0 - 28.0 * 28.0);
        assert!((painted(&ring) - expected).abs() < expected * 0.02);
        // 고리의 가운데는 비어 있다.
        assert_eq!(ring[(50 * 100 + 50) * 4 + 2], 0);
    }

    #[test]
    fn shapes_outside_the_surface_are_clipped() {
        let shapes = [
            Shape::Circle {
                cx: -20.0,
                cy: 5.0,
                r: 40.0,
                fill: Some(0x80FF0000),
                stroke: Some(Stroke {
                    color: 0xFFFF0000,
                    width: 3.0,
                    dashed: false,
                }),
            },
            Shape::RoundRect {
                rect: Rect {
                    x: -50.0,
                    y: -50.0,
                    w: 500.0,
                    h: 500.0,
                },
                radii: [16.0, 0.0, 16.0, 0.0],
                fill: Some(0xFFFF0000),
                stroke: Some(Stroke {
                    color: 0xFFFF0000,
                    width: 2.0,
                    dashed: true,
                }),
            },
            Shape::Line {
                from: (-10.0, -10.0),
                to: (100.0, 100.0),
                color: 0xFFFF0000,
                width: 3.0,
            },
            Shape::Polygon {
                points: vec![(f32::NAN, 0.0), (1.0, 1.0), (0.0, 1.0)],
                color: 0xFFFF0000,
            },
            Shape::Polygon {
                points: Vec::new(),
                color: 0xFFFF0000,
            },
        ];
        for shape in &shapes {
            render(30, shape);
        }
        // 그리는 곳을 다 덮는 사각형은 모든 점을 칠한다.
        assert_eq!(painted(&render(30, &shapes[1])), 900.0);
    }
}
