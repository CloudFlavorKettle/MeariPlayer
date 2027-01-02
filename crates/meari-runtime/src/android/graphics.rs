//! 앱이 직접 그리는 길: `android.graphics`의 Canvas·Bitmap·Path와 SurfaceView의 그릴 곳.
//!
//! 자바 쪽 클래스(`core/java/android/graphics/`)는 모양만 있고, 하는 일은 여기서
//! Rust로 끼운다. 도형은 모두 다각형으로 바꾼 뒤 [`Pixmap`]에 점 단위로 그린다.

use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;

use super::{view, view_mut};
use crate::java::{
    ILLEGAL_ARGUMENT_EXCEPTION, ILLEGAL_STATE_EXCEPTION, NULL_POINTER_EXCEPTION,
    OUT_OF_MEMORY_ERROR,
};
use crate::native::{float, int, reference, this};
use crate::pixmap::{Blend, Clip, Pixmap, TextAlign, TextItem};
use crate::{ArrayData, ErrorKind, Native, ObjRef, Result, Runtime, Value};

pub const CANVAS: &str = "Landroid/graphics/Canvas;";
pub const BITMAP: &str = "Landroid/graphics/Bitmap;";
pub const PATH: &str = "Landroid/graphics/Path;";
const HOST: &str = "Ldev/meari/android/Host;";

/// 여러 곳에서 함께 쥐는 그림 (Bitmap 객체, 그 위에 그리는 Canvas, 화면에 올리는 뷰).
pub type SharedPixmap = Rc<RefCell<Pixmap>>;

/// `Paint.Style`의 순서.
const STYLE_FILL: i32 = 0;
const STYLE_STROKE: i32 = 1;

/// 굽은 선 하나를 나누는 직선의 수.
const CURVE_STEPS: usize = 16;
/// 그림 하나에 적어 둘 수 있는 글자의 수. 넘으면 오래된 것부터 버린다.
const MAX_TEXTS: usize = 4096;

/// `android.graphics.Canvas`의 상태: 어디에 그리는지, 좌표를 어떻게 옮기는지, 어디까지
/// 그릴 수 있는지.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasState {
    pub target: SharedPixmap,
    /// 앱의 좌표를 그림의 점 좌표로 바꾸는 식: `x' = a·x + c·y + e`, `y' = b·x + d·y + f`
    /// (`[a, b, c, d, e, f]`).
    matrix: [f32; 6],
    clip: Clip,
    /// `save()`로 쌓아 둔 것들.
    saved: Vec<([f32; 6], Clip)>,
}

/// `android.graphics.Path`의 내용.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PathData {
    verbs: Vec<Verb>,
    /// 겹친 곳을 겹친 횟수(홀짝)로 볼 것인가 (`FillType.EVEN_ODD`).
    even_odd: bool,
    /// 마지막으로 찍은 점과, 지금 그리는 선이 시작한 점.
    last: (f32, f32),
    start: (f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Verb {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
    /// 따로 닫힌 타원 하나.
    Oval {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        clockwise: bool,
    },
}

/// SurfaceView가 쥔 그릴 곳. 앱은 뒤쪽 그림에 그리고, 다 그렸다고 알리면
/// (`unlockCanvasAndPost`) 그 내용이 화면에 보이는 앞쪽 그림으로 넘어간다.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Surface {
    /// (앞쪽, 뒤쪽). 뷰의 자리가 정해지기 전에는 없다.
    pub buffers: Option<(SharedPixmap, SharedPixmap)>,
    /// 앱이 Canvas를 받아 가서 그리는 중인가.
    pub locked: bool,
}

/// 그리기에 쓰는 Paint의 값들.
#[derive(Debug, Clone)]
struct PaintInfo {
    color: u32,
    smooth: bool,
    style: i32,
    stroke: f32,
    text_size: f32,
    align: TextAlign,
    /// 섞는 방법 (`Paint.setXfermode`).
    blend: Blend,
    /// 색의 흐름 (`Paint.setShader`). 있으면 도형을 이것으로 칠한다.
    shader: Option<Rc<Gradient>>,
}

/// 색의 흐름 (`LinearGradient`·`RadialGradient`·`SweepGradient`).
#[derive(Debug, Clone, PartialEq)]
struct Gradient {
    shape: GradientShape,
    /// 색들과 그 자리(0~1, 커지는 차례).
    colors: Vec<(f32, u32)>,
    /// 끝을 넘은 곳: 0 끝 색 그대로, 1 되풀이, 2 뒤집어 되풀이.
    tile: i32,
    /// 앱이 흐름에 건 변환 (`Shader.setLocalMatrix`).
    local: Option<[f32; 6]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum GradientShape {
    /// 한 점에서 다른 점으로.
    Linear { from: (f32, f32), to: (f32, f32) },
    /// 가운데에서 반지름만큼 바깥으로.
    Radial { center: (f32, f32), radius: f32 },
    /// 가운데를 돌며 (오른쪽에서 시작해 시계 방향).
    Sweep { center: (f32, f32) },
}

impl Gradient {
    /// 흐름의 좌표 `(x, y)`에서의 색.
    fn color_at(&self, x: f32, y: f32) -> u32 {
        let t = match self.shape {
            GradientShape::Linear { from, to } => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let length = dx * dx + dy * dy;
                if length <= 0.0 {
                    0.0
                } else {
                    ((x - from.0) * dx + (y - from.1) * dy) / length
                }
            }
            GradientShape::Radial { center, radius } => (x - center.0).hypot(y - center.1) / radius,
            GradientShape::Sweep { center } => {
                let turn = (y - center.1).atan2(x - center.0) / std::f32::consts::TAU;
                turn.rem_euclid(1.0)
            }
        };
        let t = if !t.is_finite() {
            0.0
        } else {
            match self.tile {
                1 => t.rem_euclid(1.0),
                2 => {
                    let folded = t.rem_euclid(2.0);
                    if folded > 1.0 {
                        2.0 - folded
                    } else {
                        folded
                    }
                }
                _ => t.clamp(0.0, 1.0),
            }
        };
        let (Some(first), Some(last)) = (self.colors.first(), self.colors.last()) else {
            return 0;
        };
        if t <= first.0 {
            return first.1;
        }
        if t >= last.0 {
            return last.1;
        }
        for pair in self.colors.windows(2) {
            let ((t0, c0), (t1, c1)) = (pair[0], pair[1]);
            if t <= t1 {
                let along = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1.0 };
                let channel = |shift: u32| {
                    let (a, b) = ((c0 >> shift) & 0xFF, (c1 >> shift) & 0xFF);
                    (a as f32 + along * (b as f32 - a as f32)).round() as u32 & 0xFF
                };
                return (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0);
            }
        }
        last.1
    }
}

/// 변환 `[a, b, c, d, e, f]`의 거꾸로. 거꾸로가 없으면(넓이가 0이 되는 변환) `None`.
fn invert(matrix: [f32; 6]) -> Option<[f32; 6]> {
    let [a, b, c, d, e, f] = matrix;
    let det = a * d - b * c;
    if !det.is_finite() || det.abs() < 1e-12 {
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

/// `Paint`에 걸린 색의 흐름을 읽는다. 그리지 못하는 것(그림으로 칠하기 등)이면 `None`.
fn read_shader(runtime: &Runtime, paint: ObjRef) -> Option<Rc<Gradient>> {
    let Ok(Value::Ref(Some(shader))) = runtime.get_field(paint, "shader:Landroid/graphics/Shader;")
    else {
        return None;
    };
    let int = |key: &str| match runtime.get_field(shader, key) {
        Ok(Value::Int(value)) => value,
        _ => 0,
    };
    let floats = |key: &str| -> Option<Vec<f32>> {
        match runtime.get_field(shader, key) {
            Ok(Value::Ref(Some(array))) => match runtime.array(array) {
                Some(crate::ArrayData::Float(values)) => Some(values.clone()),
                _ => None,
            },
            _ => None,
        }
    };
    let coords = floats("coords:[F")?;
    let shape = match (int("kind:I"), coords.as_slice()) {
        (1, [x0, y0, x1, y1]) => GradientShape::Linear {
            from: (*x0, *y0),
            to: (*x1, *y1),
        },
        (2, [x, y, radius]) if *radius > 0.0 => GradientShape::Radial {
            center: (*x, *y),
            radius: *radius,
        },
        (3, [x, y]) => GradientShape::Sweep { center: (*x, *y) },
        _ => return None,
    };
    let colors: Vec<u32> = match runtime.get_field(shader, "colors:[I") {
        Ok(Value::Ref(Some(array))) => match runtime.array(array) {
            Some(crate::ArrayData::Int(values)) => values.iter().map(|c| *c as u32).collect(),
            _ => return None,
        },
        _ => return None,
    };
    if colors.len() < 2 || colors.len() > 4096 {
        return None;
    }
    let count = colors.len();
    let stops = floats("stops:[F").filter(|stops| stops.len() == count);
    let mut last = 0.0f32;
    let colors = colors
        .into_iter()
        .enumerate()
        .map(|(at, color)| {
            let stop = match &stops {
                Some(stops) if stops[at].is_finite() => stops[at].clamp(0.0, 1.0),
                _ => at as f32 / (count - 1) as f32,
            };
            // 자리는 커지는 차례여야 한다.
            last = last.max(stop);
            (last, color)
        })
        .collect();
    let local = floats("local:[F").and_then(|values| <[f32; 6]>::try_from(values).ok());
    Some(Rc::new(Gradient {
        shape,
        colors,
        tile: int("tile:I"),
        local,
    }))
}

/// `PorterDuff.Mode`의 이름들, 자바에 적힌 차례대로 (`Paint`가 차례 + 1을 적어 둔다).
const PORTER_DUFF_MODES: &[&str] = &[
    "CLEAR", "SRC", "DST", "SRC_OVER", "DST_OVER", "SRC_IN", "DST_IN", "SRC_OUT", "DST_OUT",
    "SRC_ATOP", "DST_ATOP", "XOR", "DARKEN", "LIGHTEN", "MULTIPLY", "SCREEN", "ADD", "OVERLAY",
];

/// 이어진 선 하나.
struct Contour {
    points: Vec<(f32, f32)>,
    closed: bool,
}

/// 반지름(점 단위)에 맞춰 원을 몇 조각으로 나눌지.
fn circle_steps(device_radius: f32) -> usize {
    (8.0 + device_radius.abs() * 1.5).clamp(12.0, 256.0) as usize
}

/// 타원의 둘레를 따라 점을 찍는다. `clockwise`는 화면에서 보는 방향이다.
fn oval_points(
    (cx, cy): (f32, f32),
    (rx, ry): (f32, f32),
    steps: usize,
    clockwise: bool,
) -> Vec<(f32, f32)> {
    // 둘레 안쪽에 점을 찍어 이으면 넓이가 조금 모자란다. 다각형의 넓이가 타원의
    // 넓이와 같아지도록 반지름을 아주 조금 키운다.
    let step = TAU / steps as f32;
    let grow = (step / step.sin()).sqrt();
    let (rx, ry) = (rx * grow, ry * grow);
    (0..steps)
        .map(|index| {
            let turn = index as f32 / steps as f32 * TAU;
            let angle = if clockwise { turn } else { -turn };
            (cx + rx * angle.cos(), cy + ry * angle.sin())
        })
        .collect()
}

fn rect_points(left: f32, top: f32, right: f32, bottom: f32, clockwise: bool) -> Vec<(f32, f32)> {
    let mut points = vec![(left, top), (right, top), (right, bottom), (left, bottom)];
    if !clockwise {
        points[1..].reverse();
    }
    points
}

/// 선들을 굵기 `width`의 띠로 바꾼다. 조각마다 네모 하나, 꺾이는 곳마다 동그라미 하나를
/// 만들고, 모두 같은 방향으로 감기게 해서 겹친 곳이 한 번만 칠해지게 한다.
fn stroke_outline(contours: &[Contour], width: f32, scale: f32) -> Vec<Vec<(f32, f32)>> {
    let half = width / 2.0;
    // 가는 선은 꺾이는 곳을 메우지 않아도 티가 나지 않는다.
    let joints = width * scale > 1.5;
    let joint_steps = circle_steps(half * scale).min(24);
    let mut shapes = Vec::new();
    for contour in contours {
        let points = &contour.points;
        let count = points.len();
        if count < 2 {
            continue;
        }
        let segments = if contour.closed { count } else { count - 1 };
        for index in 0..segments {
            let (px, py) = points[index];
            let (qx, qy) = points[(index + 1) % count];
            let (dx, dy) = (qx - px, qy - py);
            let length = (dx * dx + dy * dy).sqrt();
            if length <= 0.0 || !length.is_finite() {
                continue;
            }
            let (nx, ny) = (-dy / length * half, dx / length * half);
            shapes.push(vec![
                (px + nx, py + ny),
                (qx + nx, qy + ny),
                (qx - nx, qy - ny),
                (px - nx, py - ny),
            ]);
        }
        if joints {
            let range = if contour.closed {
                0..count
            } else {
                1..count - 1
            };
            for &point in &points[range] {
                // 네모들과 같은 방향으로 감기게 반대로 돈다.
                shapes.push(oval_points(point, (half, half), joint_steps, false));
            }
        }
    }
    shapes
}

impl PathData {
    /// 모든 점을 옮긴다: `x' = a·x + c·y + e`, `y' = b·x + d·y + f` (`m`은 a, b, c, d, e, f).
    fn transform(&mut self, m: [f32; 6]) {
        let map = |(x, y): (f32, f32)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        // 돌리거나 기울이면 타원은 타원으로 남지 않으므로(축이 기운다) 선들로 바꿔 둔다.
        let straight = m[1] == 0.0 && m[2] == 0.0;
        let mut verbs = Vec::with_capacity(self.verbs.len());
        for verb in std::mem::take(&mut self.verbs) {
            match verb {
                Verb::Move(x, y) => {
                    let (x, y) = map((x, y));
                    verbs.push(Verb::Move(x, y));
                }
                Verb::Line(x, y) => {
                    let (x, y) = map((x, y));
                    verbs.push(Verb::Line(x, y));
                }
                Verb::Quad(x1, y1, x2, y2) => {
                    let ((x1, y1), (x2, y2)) = (map((x1, y1)), map((x2, y2)));
                    verbs.push(Verb::Quad(x1, y1, x2, y2));
                }
                Verb::Cubic(x1, y1, x2, y2, x3, y3) => {
                    let ((x1, y1), (x2, y2), (x3, y3)) =
                        (map((x1, y1)), map((x2, y2)), map((x3, y3)));
                    verbs.push(Verb::Cubic(x1, y1, x2, y2, x3, y3));
                }
                Verb::Close => verbs.push(Verb::Close),
                Verb::Oval {
                    cx,
                    cy,
                    rx,
                    ry,
                    clockwise,
                } if straight => {
                    let (cx, cy) = map((cx, cy));
                    // 뒤집으면(음수로 늘이면) 도는 방향이 바뀐다.
                    let flipped = (m[0] < 0.0) != (m[3] < 0.0);
                    verbs.push(Verb::Oval {
                        cx,
                        cy,
                        rx: rx * m[0].abs(),
                        ry: ry * m[3].abs(),
                        clockwise: clockwise != flipped,
                    });
                }
                Verb::Oval {
                    cx,
                    cy,
                    rx,
                    ry,
                    clockwise,
                } => {
                    let points = oval_points((cx, cy), (rx, ry), 96, clockwise);
                    for (index, &point) in points.iter().enumerate() {
                        let (x, y) = map(point);
                        verbs.push(if index == 0 {
                            Verb::Move(x, y)
                        } else {
                            Verb::Line(x, y)
                        });
                    }
                    verbs.push(Verb::Close);
                }
            }
        }
        self.verbs = verbs;
        self.last = map(self.last);
        self.start = map(self.start);
    }

    /// 점들을 에워싸는 네모 (왼쪽, 위, 오른쪽, 아래). 굽은 선은 조절점까지 넣는다. 비었으면 0.
    fn bounds(&self) -> [f32; 4] {
        let mut points: Vec<(f32, f32)> = Vec::new();
        for verb in &self.verbs {
            match *verb {
                Verb::Move(x, y) | Verb::Line(x, y) => points.push((x, y)),
                Verb::Quad(x1, y1, x2, y2) => points.extend([(x1, y1), (x2, y2)]),
                Verb::Cubic(x1, y1, x2, y2, x3, y3) => {
                    points.extend([(x1, y1), (x2, y2), (x3, y3)])
                }
                Verb::Close => {}
                Verb::Oval { cx, cy, rx, ry, .. } => {
                    points.extend([(cx - rx, cy - ry), (cx + rx, cy + ry)])
                }
            }
        }
        let finite = points
            .iter()
            .filter(|(x, y)| x.is_finite() && y.is_finite());
        let mut bounds: Option<[f32; 4]> = None;
        for &(x, y) in finite {
            bounds = Some(match bounds {
                None => [x, y, x, y],
                Some([l, t, r, b]) => [l.min(x), t.min(y), r.max(x), b.max(y)],
            });
        }
        bounds.unwrap_or([0.0; 4])
    }

    /// 굽은 선을 직선들로 바꿔, 이어진 선들의 목록으로 만든다.
    fn flatten(&self, scale: f32) -> Vec<Contour> {
        let mut contours = Vec::new();
        let mut current: Vec<(f32, f32)> = Vec::new();
        let finish = |current: &mut Vec<(f32, f32)>, contours: &mut Vec<Contour>, closed| {
            if current.len() > 1 {
                contours.push(Contour {
                    points: std::mem::take(current),
                    closed,
                });
            } else {
                current.clear();
            }
        };
        // 시작점 없이 선을 그으면 (0, 0)에서 시작한다.
        let begin = |current: &mut Vec<(f32, f32)>| {
            if current.is_empty() {
                current.push((0.0, 0.0));
            }
        };
        for verb in &self.verbs {
            match *verb {
                Verb::Move(x, y) => {
                    finish(&mut current, &mut contours, false);
                    current.push((x, y));
                }
                Verb::Line(x, y) => {
                    begin(&mut current);
                    current.push((x, y));
                }
                Verb::Quad(x1, y1, x2, y2) => {
                    begin(&mut current);
                    let (x0, y0) = *current.last().unwrap_or(&(0.0, 0.0));
                    for step in 1..=CURVE_STEPS {
                        let t = step as f32 / CURVE_STEPS as f32;
                        let u = 1.0 - t;
                        current.push((
                            u * u * x0 + 2.0 * u * t * x1 + t * t * x2,
                            u * u * y0 + 2.0 * u * t * y1 + t * t * y2,
                        ));
                    }
                }
                Verb::Cubic(x1, y1, x2, y2, x3, y3) => {
                    begin(&mut current);
                    let (x0, y0) = *current.last().unwrap_or(&(0.0, 0.0));
                    for step in 1..=CURVE_STEPS {
                        let t = step as f32 / CURVE_STEPS as f32;
                        let u = 1.0 - t;
                        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        current.push((
                            a * x0 + b * x1 + c * x2 + d * x3,
                            a * y0 + b * y1 + c * y2 + d * y3,
                        ));
                    }
                }
                Verb::Close => {
                    let first = current.first().copied();
                    finish(&mut current, &mut contours, true);
                    // 닫은 뒤에 이어 그리면 닫힌 선의 시작점에서 이어진다.
                    if let Some(first) = first {
                        current.push(first);
                    }
                }
                Verb::Oval {
                    cx,
                    cy,
                    rx,
                    ry,
                    clockwise,
                } => {
                    finish(&mut current, &mut contours, false);
                    let steps = circle_steps(rx.abs().max(ry.abs()) * scale);
                    contours.push(Contour {
                        points: oval_points((cx, cy), (rx, ry), steps, clockwise),
                        closed: true,
                    });
                }
            }
        }
        finish(&mut current, &mut contours, false);
        contours
    }
}

impl CanvasState {
    pub fn new(target: SharedPixmap) -> CanvasState {
        let clip = target.borrow().bounds();
        CanvasState {
            target,
            matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            clip,
            saved: Vec::new(),
        }
    }

    fn map(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.matrix;
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// 길이가 몇 배로 늘어나는가.
    fn scale(&self) -> f32 {
        let [a, b, c, d, ..] = self.matrix;
        let scale = (a * d - b * c).abs().sqrt();
        if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        }
    }

    /// 돌리거나 기울이지 않았는가 (사각형이 사각형으로 남는가).
    /// 돌리지도 뒤집지도 않았는가 (옮기고 늘이기만 했는가).
    fn straight(&self) -> bool {
        let [a, b, c, d, ..] = self.matrix;
        b.abs() < 1e-6 && c.abs() < 1e-6 && a > 0.0 && d > 0.0
    }

    fn upright(&self) -> bool {
        self.matrix[1] == 0.0 && self.matrix[2] == 0.0
    }

    fn translate(&mut self, dx: f32, dy: f32) {
        let [a, b, c, d, e, f] = self.matrix;
        self.matrix[4] = a * dx + c * dy + e;
        self.matrix[5] = b * dx + d * dy + f;
    }

    fn scale_by(&mut self, sx: f32, sy: f32) {
        self.matrix[0] *= sx;
        self.matrix[1] *= sx;
        self.matrix[2] *= sy;
        self.matrix[3] *= sy;
    }

    fn rotate(&mut self, degrees: f32) {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let [a, b, c, d, ..] = self.matrix;
        self.matrix[0] = a * cos + c * sin;
        self.matrix[1] = b * cos + d * sin;
        self.matrix[2] = c * cos - a * sin;
        self.matrix[3] = d * cos - b * sin;
    }

    /// 앱 좌표의 사각형이 그림에서 차지하는 범위 (왼쪽, 위, 오른쪽, 아래).
    fn map_bounds(&self, left: f32, top: f32, right: f32, bottom: f32) -> (f32, f32, f32, f32) {
        let corners = [(left, top), (right, top), (right, bottom), (left, bottom)]
            .map(|point| self.map(point));
        let xs = corners.map(|p| p.0);
        let ys = corners.map(|p| p.1);
        let min = |v: [f32; 4]| v.into_iter().fold(f32::INFINITY, f32::min);
        let max = |v: [f32; 4]| v.into_iter().fold(f32::NEG_INFINITY, f32::max);
        (min(xs), min(ys), max(xs), max(ys))
    }

    /// 그릴 수 있는 범위를 이 사각형 안으로 좁힌다. 남은 범위가 있으면 `true`.
    fn clip_rect(&mut self, left: f32, top: f32, right: f32, bottom: f32) -> bool {
        let (left, top, right, bottom) = self.map_bounds(left, top, right, bottom);
        let to_int = |v: f32| {
            if v.is_nan() {
                0
            } else {
                v.round().clamp(-1e9, 1e9) as i32
            }
        };
        let area = Clip::new(to_int(left), to_int(top), to_int(right), to_int(bottom));
        self.clip = self.clip.intersect(area);
        !self.clip.is_empty()
    }

    fn fill(&self, shapes: Vec<Vec<(f32, f32)>>, even_odd: bool, paint: &PaintInfo) {
        let mapped: Vec<Vec<(f32, f32)>> = shapes
            .into_iter()
            .map(|shape| shape.into_iter().map(|point| self.map(point)).collect())
            .collect();
        // 색의 흐름: 그림의 점을 흐름의 좌표로 되돌려(캔버스의 변환과 흐름의 변환을 거꾸로)
        // 그 자리의 색을 묻는다. 비침은 Paint의 것을 곱한다.
        let shade = paint.shader.as_ref().and_then(|gradient| {
            let [a, b, c, d, e, f] = self.matrix;
            let whole = match gradient.local {
                Some([la, lb, lc, ld, le, lf]) => [
                    a * la + c * lb,
                    b * la + d * lb,
                    a * lc + c * ld,
                    b * lc + d * ld,
                    a * le + c * lf + e,
                    b * le + d * lf + f,
                ],
                None => self.matrix,
            };
            Some((gradient.clone(), invert(whole)?))
        });
        let mut target = self.target.borrow_mut();
        match shade {
            Some((gradient, [a, b, c, d, e, f])) => {
                let alpha = paint.color >> 24;
                let shade = move |x: f32, y: f32| {
                    let color = gradient.color_at(a * x + c * y + e, b * x + d * y + f);
                    if alpha == 255 {
                        color
                    } else {
                        ((color >> 24) * alpha / 255) << 24 | (color & 0x00FF_FFFF)
                    }
                };
                target.fill_polygons_shaded(
                    &mapped,
                    even_odd,
                    &shade,
                    paint.smooth,
                    self.clip,
                    paint.blend,
                );
            }
            None => target.fill_polygons_with(
                &mapped,
                even_odd,
                paint.color,
                paint.smooth,
                self.clip,
                paint.blend,
            ),
        }
    }

    /// 선의 굵기(앱 좌표). 0이면 화면의 점 하나 굵기다.
    fn stroke_width(&self, paint: &PaintInfo) -> f32 {
        let hairline = 1.0 / self.scale();
        if paint.stroke > 0.0 {
            paint.stroke
        } else {
            hairline
        }
    }

    /// 이어진 선들을 Paint의 방식(채우기, 테두리, 둘 다)대로 그린다.
    fn draw_contours(&self, contours: Vec<Contour>, even_odd: bool, paint: &PaintInfo) {
        if paint.style != STYLE_FILL {
            let outline = stroke_outline(&contours, self.stroke_width(paint), self.scale());
            if paint.style != STYLE_STROKE {
                let shapes = contours.into_iter().map(|c| c.points).collect();
                self.fill(shapes, even_odd, paint);
            }
            self.fill(outline, false, paint);
        } else {
            let shapes = contours.into_iter().map(|c| c.points).collect();
            self.fill(shapes, even_odd, paint);
        }
    }

    fn draw_rect(&self, left: f32, top: f32, right: f32, bottom: f32, paint: &PaintInfo) {
        if paint.style == STYLE_FILL && self.upright() {
            if right <= left || bottom <= top {
                return;
            }
            let area = self.map_bounds(left, top, right, bottom);
            self.target
                .borrow_mut()
                .fill_rect(area, paint.color, paint.smooth, self.clip);
            return;
        }
        let contour = Contour {
            points: rect_points(left, top, right, bottom, true),
            closed: true,
        };
        self.draw_contours(vec![contour], false, paint);
    }

    fn draw_oval(&self, center: (f32, f32), radii: (f32, f32), paint: &PaintInfo) {
        if radii.0 <= 0.0 || radii.1 <= 0.0 {
            return;
        }
        let steps = circle_steps(radii.0.max(radii.1) * self.scale());
        let contour = Contour {
            points: oval_points(center, radii, steps, true),
            closed: true,
        };
        self.draw_contours(vec![contour], false, paint);
    }

    fn draw_round_rect(
        &self,
        (left, top, right, bottom): (f32, f32, f32, f32),
        (rx, ry): (f32, f32),
        paint: &PaintInfo,
    ) {
        let rx = rx.clamp(0.0, ((right - left) / 2.0).max(0.0));
        let ry = ry.clamp(0.0, ((bottom - top) / 2.0).max(0.0));
        if rx <= 0.0 || ry <= 0.0 {
            return self.draw_rect(left, top, right, bottom, paint);
        }
        let steps = (circle_steps(rx.max(ry) * self.scale()) / 4).max(3);
        // 모서리 넷의 중심과, 그 모서리가 시작하는 각도(90도 단위).
        let corners = [
            (right - rx, top + ry, 3),
            (right - rx, bottom - ry, 0),
            (left + rx, bottom - ry, 1),
            (left + rx, top + ry, 2),
        ];
        let mut points = Vec::new();
        for (cx, cy, quarter) in corners {
            for step in 0..=steps {
                let angle = (quarter as f32 + step as f32 / steps as f32) * TAU / 4.0;
                points.push((cx + rx * angle.cos(), cy + ry * angle.sin()));
            }
        }
        let contour = Contour {
            points,
            closed: true,
        };
        self.draw_contours(vec![contour], false, paint);
    }

    fn draw_line(&self, from: (f32, f32), to: (f32, f32), paint: &PaintInfo) {
        let contour = Contour {
            points: vec![from, to],
            closed: false,
        };
        let outline = stroke_outline(&[contour], self.stroke_width(paint), self.scale());
        self.fill(outline, false, paint);
    }

    fn draw_text(&self, text: String, x: f32, y: f32, paint: &PaintInfo) {
        let (x, y) = self.map((x, y));
        let font = (paint.text_size * self.scale()).round().clamp(1.0, 4096.0);
        if !(x.is_finite() && y.is_finite()) || paint.color >> 24 == 0 {
            return;
        }
        let texts = &mut self.target.borrow_mut().texts;
        if texts.len() >= MAX_TEXTS {
            texts.remove(0);
        }
        texts.push(TextItem {
            text,
            x: x.round().clamp(-1e9, 1e9) as i32,
            // 앱이 준 y는 글자의 밑줄 자리다. 글자의 위쪽 끝은 그보다 글자 높이의
            // 0.8배쯤 위다.
            y: (y - 0.8 * font).round().clamp(-1e9, 1e9) as i32,
            font_px: font as i32,
            color: paint.color & 0xFF_FFFF,
            align: paint.align,
        });
    }
}

/// 이 객체가 그릴 곳이 있는 Canvas이면 그 상태로 `action`을 한다.
fn with_canvas<T>(
    runtime: &mut Runtime,
    canvas: ObjRef,
    action: impl FnOnce(&mut CanvasState) -> T,
) -> Result<T> {
    match &mut runtime.object_mut(canvas).native {
        Native::Canvas(state) => Ok(action(state)),
        _ => Err(runtime.throw(
            ILLEGAL_STATE_EXCEPTION,
            "Canvas에 그릴 곳(Bitmap)이 없습니다",
        )),
    }
}

fn with_path<T>(
    runtime: &mut Runtime,
    path: ObjRef,
    action: impl FnOnce(&mut PathData) -> T,
) -> Result<T> {
    match &mut runtime.object_mut(path).native {
        Native::Path(data) => Ok(action(data)),
        _ => Err(runtime.throw(ILLEGAL_STATE_EXCEPTION, "Path가 준비되지 않았습니다")),
    }
}

/// Bitmap 객체가 쥔 그림.
fn pixmap_of(runtime: &mut Runtime, bitmap: Option<ObjRef>) -> Result<SharedPixmap> {
    let Some(bitmap) = bitmap else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "bitmap"));
    };
    match &runtime.object(bitmap).native {
        Native::Pixmap(pixmap) => Ok(pixmap.clone()),
        _ => Err(runtime.throw(ILLEGAL_STATE_EXCEPTION, "Bitmap이 준비되지 않았습니다")),
    }
}

/// Paint 객체에서 그리기에 쓰는 값들을 읽는다.
fn paint_info(runtime: &mut Runtime, paint: Option<ObjRef>) -> Result<PaintInfo> {
    let Some(paint) = paint else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "paint"));
    };
    let int = |key: &str| -> Result<i32> {
        match runtime.get_field(paint, key)? {
            Value::Int(value) => Ok(value),
            _ => Ok(0),
        }
    };
    let float = |key: &str| -> Result<f32> {
        match runtime.get_field(paint, key)? {
            Value::Float(value) if value.is_finite() => Ok(value),
            _ => Ok(0.0),
        }
    };
    Ok(PaintInfo {
        color: int("color:I")? as u32,
        smooth: int("antiAlias:Z")? != 0,
        style: int("styleCode:I")?,
        stroke: float("strokeWidth:F")?,
        text_size: float("textSize:F")?,
        align: match int("alignCode:I")? {
            1 => TextAlign::Center,
            2 => TextAlign::Right,
            _ => TextAlign::Left,
        },
        blend: match int("xferCode:I")? {
            0 => Blend::SrcOver,
            code => PORTER_DUFF_MODES
                .get(code as usize - 1)
                .and_then(|name| Blend::named(name))
                .unwrap_or(Blend::SrcOver),
        },
        shader: read_shader(runtime, paint),
    })
}

/// `target`에 그리는 Canvas 객체를 만든다.
pub(crate) fn new_canvas(runtime: &mut Runtime, target: SharedPixmap) -> Result<ObjRef> {
    let class = runtime.find_class(CANVAS)?;
    let canvas = runtime.new_object(class)?;
    runtime.object_mut(canvas).native = Native::Canvas(Box::new(CanvasState::new(target)));
    Ok(canvas)
}

/// 도형 하나를 그리는 메서드: Paint를 읽고, Canvas의 상태로 `draw`를 부른다.
/// `paint_index`는 Paint 인자의 자리다.
fn shape(
    paint_index: usize,
    draw: impl Fn(&CanvasState, &[Value], &PaintInfo) + 'static,
) -> impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> {
    move |runtime, args| {
        let paint = paint_info(runtime, reference(args, paint_index))?;
        with_canvas(runtime, this(args), |state| draw(state, args, &paint))?;
        Ok(None)
    }
}

/// Canvas의 상태만 바꾸는 메서드.
fn adjust(
    action: impl Fn(&mut CanvasState, &[Value]) + 'static,
) -> impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> {
    move |runtime, args| {
        with_canvas(runtime, this(args), |state| action(state, args))?;
        Ok(None)
    }
}

/// Path에 조각을 더하는 메서드.
fn path_op(
    action: impl Fn(&mut PathData, &[Value]) + 'static,
) -> impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> {
    move |runtime, args| {
        with_path(runtime, this(args), |path| action(path, args))?;
        Ok(None)
    }
}

fn register_canvas(runtime: &mut Runtime) {
    const PAINT: &str = "Landroid/graphics/Paint;";
    runtime.register_intrinsic(
        CANVAS,
        "setBitmap",
        "(Landroid/graphics/Bitmap;)V",
        |runtime, args| {
            let native = match reference(args, 1) {
                Some(bitmap) => {
                    let pixmap = pixmap_of(runtime, Some(bitmap))?;
                    Native::Canvas(Box::new(CanvasState::new(pixmap)))
                }
                None => Native::None,
            };
            runtime.object_mut(this(args)).native = native;
            Ok(None)
        },
    );
    runtime.register_intrinsic(CANVAS, "getWidth", "()I", |runtime, args| {
        let width = with_canvas(runtime, this(args), |state| state.target.borrow().width())?;
        Ok(Some(Value::Int(width)))
    });
    runtime.register_intrinsic(CANVAS, "getHeight", "()I", |runtime, args| {
        let height = with_canvas(runtime, this(args), |state| state.target.borrow().height())?;
        Ok(Some(Value::Int(height)))
    });

    runtime.register_intrinsic(CANVAS, "save", "()I", |runtime, args| {
        let count = with_canvas(runtime, this(args), |state| {
            state.saved.push((state.matrix, state.clip));
            state.saved.len() as i32
        })?;
        // 폰에서처럼, 쌓기 전의 수를 돌려준다 (처음 상태가 1).
        Ok(Some(Value::Int(count)))
    });
    runtime.register_intrinsic(CANVAS, "restore", "()V", |runtime, args| {
        let restored = with_canvas(runtime, this(args), |state| match state.saved.pop() {
            Some((matrix, clip)) => {
                state.matrix = matrix;
                state.clip = clip;
                true
            }
            None => false,
        })?;
        if !restored {
            return Err(runtime.throw(ILLEGAL_STATE_EXCEPTION, "Underflow in restore"));
        }
        Ok(None)
    });
    runtime.register_intrinsic(CANVAS, "getSaveCount", "()I", |runtime, args| {
        let count = with_canvas(runtime, this(args), |state| state.saved.len() as i32 + 1)?;
        Ok(Some(Value::Int(count)))
    });
    runtime.register_intrinsic(CANVAS, "restoreToCount", "(I)V", |runtime, args| {
        let count = int(args, 1);
        if count < 1 {
            return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "Underflow in restoreToCount"));
        }
        with_canvas(runtime, this(args), |state| {
            while state.saved.len() as i32 + 1 > count {
                if let Some((matrix, clip)) = state.saved.pop() {
                    state.matrix = matrix;
                    state.clip = clip;
                }
            }
        })?;
        Ok(None)
    });
    runtime.register_intrinsic(
        CANVAS,
        "translate",
        "(FF)V",
        adjust(|state, args| state.translate(float(args, 1), float(args, 2))),
    );
    runtime.register_intrinsic(
        CANVAS,
        "scale",
        "(FF)V",
        adjust(|state, args| state.scale_by(float(args, 1), float(args, 2))),
    );
    runtime.register_intrinsic(
        CANVAS,
        "rotate",
        "(F)V",
        adjust(|state, args| state.rotate(float(args, 1))),
    );
    // 지금 걸린 변환을 통째로 읽고 쓴다 (getMatrix·setMatrix·concat의 밑).
    runtime.register_intrinsic(CANVAS, "nGetMatrix", "([F)V", |runtime, args| {
        let matrix = with_canvas(runtime, this(args), |state| state.matrix)?;
        if let Some(out) = reference(args, 1) {
            if let Some(crate::ArrayData::Float(slots)) = runtime.array_mut(out) {
                for (slot, value) in slots.iter_mut().zip(matrix) {
                    *slot = value;
                }
            }
        }
        Ok(None)
    });
    runtime.register_intrinsic(
        CANVAS,
        "nSetMatrix",
        "(FFFFFF)V",
        adjust(|state, args| {
            let wanted: [f32; 6] = std::array::from_fn(|index| float(args, index + 1));
            if wanted.iter().all(|value| value.is_finite()) {
                state.matrix = wanted;
            }
        }),
    );
    runtime.register_intrinsic(CANVAS, "clipRect", "(FFFF)Z", |runtime, args| {
        let left = with_canvas(runtime, this(args), |state| {
            state.clip_rect(
                float(args, 1),
                float(args, 2),
                float(args, 3),
                float(args, 4),
            )
        })?;
        Ok(Some(Value::Int(left as i32)))
    });

    runtime.register_intrinsic(
        CANVAS,
        "nDrawColor",
        "(ILjava/lang/String;)V",
        |runtime, args| {
            let mode = reference(args, 2)
                .and_then(|name| runtime.string_value(name))
                .unwrap_or_default();
            let blend = match Blend::named(&mode) {
                Some(blend) => blend,
                // 모르는 방식(OVERLAY)은 덧칠로 그리고 알린다.
                None => {
                    runtime.notice(format!(
                        "Canvas.drawColor의 섞는 방식 PorterDuff.Mode.{mode} (덧칠로 그린다)"
                    ));
                    Blend::SrcOver
                }
            };
            let color = int(args, 1) as u32;
            with_canvas(runtime, this(args), |state| {
                let mut target = state.target.borrow_mut();
                // 그림 전체를 덮으면 그 위에 적어 둔 글자도 사라진다.
                let covers = matches!(blend, Blend::Src | Blend::Clear)
                    || (blend == Blend::SrcOver && color >> 24 == 255);
                if covers && state.clip == target.bounds() {
                    target.texts.clear();
                }
                target.fill_area(state.clip, color, blend);
            })?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        CANVAS,
        "drawRect",
        &format!("(FFFF{PAINT})V"),
        shape(5, |state, args, paint| {
            state.draw_rect(
                float(args, 1),
                float(args, 2),
                float(args, 3),
                float(args, 4),
                paint,
            )
        }),
    );
    runtime.register_intrinsic(
        CANVAS,
        "drawCircle",
        &format!("(FFF{PAINT})V"),
        shape(4, |state, args, paint| {
            let radius = float(args, 3);
            state.draw_oval((float(args, 1), float(args, 2)), (radius, radius), paint)
        }),
    );
    runtime.register_intrinsic(
        CANVAS,
        "nDrawOval",
        &format!("(FFFF{PAINT})V"),
        shape(5, |state, args, paint| {
            let (left, top) = (float(args, 1), float(args, 2));
            let (right, bottom) = (float(args, 3), float(args, 4));
            state.draw_oval(
                ((left + right) / 2.0, (top + bottom) / 2.0),
                ((right - left) / 2.0, (bottom - top) / 2.0),
                paint,
            )
        }),
    );
    runtime.register_intrinsic(
        CANVAS,
        "nDrawRoundRect",
        &format!("(FFFFFF{PAINT})V"),
        shape(7, |state, args, paint| {
            state.draw_round_rect(
                (
                    float(args, 1),
                    float(args, 2),
                    float(args, 3),
                    float(args, 4),
                ),
                (float(args, 5), float(args, 6)),
                paint,
            )
        }),
    );
    runtime.register_intrinsic(
        CANVAS,
        "drawLine",
        &format!("(FFFF{PAINT})V"),
        shape(5, |state, args, paint| {
            state.draw_line(
                (float(args, 1), float(args, 2)),
                (float(args, 3), float(args, 4)),
                paint,
            )
        }),
    );
    runtime.register_intrinsic(
        CANVAS,
        "drawPath",
        &format!("(Landroid/graphics/Path;{PAINT})V"),
        |runtime, args| {
            let Some(path) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "path"));
            };
            let path = with_path(runtime, path, |data| data.clone())?;
            let paint = paint_info(runtime, reference(args, 2))?;
            with_canvas(runtime, this(args), |state| {
                state.draw_contours(path.flatten(state.scale()), path.even_odd, &paint)
            })?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        CANVAS,
        "nDrawBitmap",
        &format!("(Landroid/graphics/Bitmap;IIIIFFFF{PAINT})V"),
        |runtime, args| {
            let source = pixmap_of(runtime, reference(args, 1))?;
            // Paint가 없으면 그대로, 있으면 그 비치는 정도만 쓴다.
            let (alpha, tint) = match reference(args, 10) {
                Some(paint) => {
                    let alpha = (paint_info(runtime, Some(paint))?.color >> 24) as u8;
                    // 색 거르개: 그림이 있는 곳을 그 색으로 칠한다.
                    let tinted = matches!(runtime.get_field(paint, "tinted:Z")?, Value::Int(1));
                    let tint = match runtime.get_field(paint, "tint:I")? {
                        Value::Int(color) if tinted => Some(color as u32),
                        _ => None,
                    };
                    (alpha, tint)
                }
                None => (255, None),
            };
            let from = Clip::new(int(args, 2), int(args, 3), int(args, 4), int(args, 5));
            let has_texts = with_canvas(runtime, this(args), |state| {
                let place = (
                    float(args, 6),
                    float(args, 7),
                    float(args, 8),
                    float(args, 9),
                );
                let to = state.map_bounds(place.0, place.1, place.2, place.3);
                // 자기 자신을 자기에게 그리는 경우에는 먼저 베껴 둔다.
                let copy;
                let borrowed;
                let picture: &Pixmap = if let Some(color) = tint {
                    copy = source.borrow().tinted(color);
                    &copy
                } else if Rc::ptr_eq(&source, &state.target) {
                    copy = source.borrow().clone();
                    &copy
                } else {
                    borrowed = source.borrow();
                    &borrowed
                };
                let mut target = state.target.borrow_mut();
                if state.straight() {
                    target.draw_pixmap(picture, from, to, alpha, state.clip);
                } else {
                    // 돌렸거나 뒤집은 상태: 점마다 거꾸로 옮겨 그린다.
                    target.draw_pixmap_turned(
                        picture,
                        from,
                        place,
                        state.matrix,
                        alpha,
                        state.clip,
                    );
                }
                !picture.texts.is_empty()
            })?;
            if has_texts {
                runtime.notice("글자가 그려진 Bitmap을 다른 곳에 그리기 (글자는 옮겨지지 않는다)");
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        CANVAS,
        "drawText",
        &format!("(Ljava/lang/String;FF{PAINT})V"),
        |runtime, args| {
            let Some(text) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "text"));
            };
            let text = runtime.string_value(text).unwrap_or_default();
            let paint = paint_info(runtime, reference(args, 4))?;
            with_canvas(runtime, this(args), |state| {
                state.draw_text(text, float(args, 2), float(args, 3), &paint)
            })?;
            Ok(None)
        },
    );
}

fn register_bitmap(runtime: &mut Runtime) {
    runtime.register_intrinsic(BITMAP, "nInit", "(III)V", |runtime, args| {
        let Some(pixmap) = Pixmap::new(int(args, 1), int(args, 2), int(args, 3) as u32) else {
            return Err(runtime.throw(OUT_OF_MEMORY_ERROR, "Bitmap이 너무 큽니다"));
        };
        runtime.object_mut(this(args)).native = Native::Pixmap(Rc::new(RefCell::new(pixmap)));
        Ok(None)
    });
    runtime.register_intrinsic(
        BITMAP,
        "nCopyScaled",
        "(Landroid/graphics/Bitmap;II)V",
        |runtime, args| {
            let source = pixmap_of(runtime, reference(args, 1))?;
            let (width, height) = (int(args, 2), int(args, 3));
            let Some(mut pixmap) = Pixmap::new(width, height, 0) else {
                return Err(runtime.throw(OUT_OF_MEMORY_ERROR, "Bitmap이 너무 큽니다"));
            };
            {
                let source = source.borrow();
                let clip = pixmap.bounds();
                pixmap.draw_pixmap(
                    &source,
                    source.bounds(),
                    (0.0, 0.0, width as f32, height as f32),
                    255,
                    clip,
                );
            }
            runtime.object_mut(this(args)).native = Native::Pixmap(Rc::new(RefCell::new(pixmap)));
            Ok(None)
        },
    );
    runtime.register_intrinsic(BITMAP, "getWidth", "()I", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        let width = pixmap.borrow().width();
        Ok(Some(Value::Int(width)))
    });
    runtime.register_intrinsic(BITMAP, "getHeight", "()I", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        let height = pixmap.borrow().height();
        Ok(Some(Value::Int(height)))
    });
    // 그림을 PNG 파일의 내용으로 (`Bitmap.compress`의 밑).
    runtime.register_intrinsic(BITMAP, "nPng", "()[B", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        let Some(bytes) = crate::icon::png_bytes(&pixmap.borrow()) else {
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
    });
    runtime.register_intrinsic(BITMAP, "getPixel", "(II)I", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        let pixel = pixmap.borrow().pixel(int(args, 1), int(args, 2));
        match pixel {
            Some(color) => Ok(Some(Value::Int(color as i32))),
            None => Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "x, y가 그림 밖입니다")),
        }
    });
    runtime.register_intrinsic(BITMAP, "setPixel", "(III)V", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        let inside = pixmap
            .borrow_mut()
            .set_pixel(int(args, 1), int(args, 2), int(args, 3) as u32);
        if !inside {
            return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "x, y가 그림 밖입니다"));
        }
        Ok(None)
    });
    runtime.register_intrinsic(BITMAP, "eraseColor", "(I)V", |runtime, args| {
        let pixmap = pixmap_of(runtime, Some(this(args)))?;
        pixmap.borrow_mut().erase(int(args, 1) as u32);
        Ok(None)
    });
}

fn register_path(runtime: &mut Runtime) {
    runtime.register_intrinsic(PATH, "nInit", "()V", |runtime, args| {
        runtime.object_mut(this(args)).native = Native::Path(Box::default());
        Ok(None)
    });
    runtime.register_intrinsic(
        PATH,
        "nSet",
        "(Landroid/graphics/Path;)V",
        |runtime, args| {
            let Some(other) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "path"));
            };
            let copy = with_path(runtime, other, |data| data.clone())?;
            with_path(runtime, this(args), |data| *data = copy)?;
            Ok(None)
        },
    );
    // 다른 경로의 선들을 이 경로 뒤에 덧붙인다.
    runtime.register_intrinsic(
        PATH,
        "nAppend",
        "(Landroid/graphics/Path;)V",
        |runtime, args| {
            let Some(other) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "path"));
            };
            let copy = with_path(runtime, other, |data| data.clone())?;
            with_path(runtime, this(args), |data| {
                data.verbs.extend(copy.verbs.iter().copied());
                data.last = copy.last;
                data.start = copy.start;
            })?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        PATH,
        "nSetFillType",
        "(Ljava/lang/String;)V",
        |runtime, args| {
            let name = reference(args, 1)
                .and_then(|name| runtime.string_value(name))
                .unwrap_or_default();
            let even_odd = match name.as_str() {
                "WINDING" => false,
                "EVEN_ODD" => true,
                other => {
                    return Err(ErrorKind::Unsupported(format!(
                        "Path.FillType.{other} (뒤집어 칠하기)"
                    ))
                    .into())
                }
            };
            with_path(runtime, this(args), |data| data.even_odd = even_odd)?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        PATH,
        "reset",
        "()V",
        path_op(|path, _| *path = PathData::default()),
    );
    runtime.register_intrinsic(PATH, "isEmpty", "()Z", |runtime, args| {
        let empty = with_path(runtime, this(args), |path| path.verbs.is_empty())?;
        Ok(Some(Value::Int(empty as i32)))
    });
    runtime.register_intrinsic(
        PATH,
        "moveTo",
        "(FF)V",
        path_op(|path, args| {
            let point = (float(args, 1), float(args, 2));
            path.verbs.push(Verb::Move(point.0, point.1));
            path.last = point;
            path.start = point;
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "rMoveTo",
        "(FF)V",
        path_op(|path, args| {
            let point = (path.last.0 + float(args, 1), path.last.1 + float(args, 2));
            path.verbs.push(Verb::Move(point.0, point.1));
            path.last = point;
            path.start = point;
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "lineTo",
        "(FF)V",
        path_op(|path, args| {
            path.last = (float(args, 1), float(args, 2));
            path.verbs.push(Verb::Line(path.last.0, path.last.1));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "rLineTo",
        "(FF)V",
        path_op(|path, args| {
            path.last = (path.last.0 + float(args, 1), path.last.1 + float(args, 2));
            path.verbs.push(Verb::Line(path.last.0, path.last.1));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "quadTo",
        "(FFFF)V",
        path_op(|path, args| {
            path.last = (float(args, 3), float(args, 4));
            path.verbs.push(Verb::Quad(
                float(args, 1),
                float(args, 2),
                path.last.0,
                path.last.1,
            ));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "rQuadTo",
        "(FFFF)V",
        path_op(|path, args| {
            let (x, y) = path.last;
            path.last = (x + float(args, 3), y + float(args, 4));
            path.verbs.push(Verb::Quad(
                x + float(args, 1),
                y + float(args, 2),
                path.last.0,
                path.last.1,
            ));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "rCubicTo",
        "(FFFFFF)V",
        path_op(|path, args| {
            let (x, y) = path.last;
            path.last = (x + float(args, 5), y + float(args, 6));
            path.verbs.push(Verb::Cubic(
                x + float(args, 1),
                y + float(args, 2),
                x + float(args, 3),
                y + float(args, 4),
                path.last.0,
                path.last.1,
            ));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "cubicTo",
        "(FFFFFF)V",
        path_op(|path, args| {
            path.last = (float(args, 5), float(args, 6));
            path.verbs.push(Verb::Cubic(
                float(args, 1),
                float(args, 2),
                float(args, 3),
                float(args, 4),
                path.last.0,
                path.last.1,
            ));
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "nTransform",
        "(FFFFFF)V",
        path_op(|path, args| {
            let m: [f32; 6] = std::array::from_fn(|i| float(args, i + 1));
            path.transform(m);
        }),
    );
    // 경로를 곧은 선들로 편 것 (PathMeasure의 밑): 선마다 [점의 수, 닫혔으면 1, x, y, x, y, …].
    runtime.register_intrinsic(PATH, "nFlatten", "()[F", |runtime, args| {
        let contours = with_path(runtime, this(args), |path| path.flatten(1.0))?;
        let mut flat = Vec::new();
        for contour in contours {
            flat.push(contour.points.len() as f32);
            flat.push(if contour.closed { 1.0 } else { 0.0 });
            for (x, y) in contour.points {
                flat.push(x);
                flat.push(y);
            }
        }
        let class = runtime.find_class("[F")?;
        let array = runtime.new_array(class, flat.len() as i32)?;
        if let Some(ArrayData::Float(slots)) = runtime.array_mut(array) {
            slots.copy_from_slice(&flat);
        }
        Ok(Some(array.into()))
    });
    runtime.register_intrinsic(PATH, "nBounds", "([F)V", |runtime, args| {
        let bounds = with_path(runtime, this(args), |path| path.bounds())?;
        if let Some(ArrayData::Float(out)) = reference(args, 1).and_then(|a| runtime.array_mut(a)) {
            for (slot, value) in out.iter_mut().zip(bounds) {
                *slot = value;
            }
        }
        Ok(None)
    });
    runtime.register_intrinsic(
        PATH,
        "close",
        "()V",
        path_op(|path, _| {
            path.verbs.push(Verb::Close);
            path.last = path.start;
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "nAddOval",
        "(FFFFZ)V",
        path_op(|path, args| {
            let (left, top) = (float(args, 1), float(args, 2));
            let (right, bottom) = (float(args, 3), float(args, 4));
            path.verbs.push(Verb::Oval {
                cx: (left + right) / 2.0,
                cy: (top + bottom) / 2.0,
                rx: (right - left) / 2.0,
                ry: (bottom - top) / 2.0,
                clockwise: int(args, 5) != 0,
            });
        }),
    );
    runtime.register_intrinsic(
        PATH,
        "nAddRect",
        "(FFFFZ)V",
        path_op(|path, args| {
            let points = rect_points(
                float(args, 1),
                float(args, 2),
                float(args, 3),
                float(args, 4),
                int(args, 5) != 0,
            );
            path.verbs.push(Verb::Move(points[0].0, points[0].1));
            for &(x, y) in &points[1..] {
                path.verbs.push(Verb::Line(x, y));
            }
            path.verbs.push(Verb::Close);
            path.last = points[0];
            path.start = points[0];
        }),
    );
}

/// SurfaceView가 런타임에 묻는 것들.
fn register_surface(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        HOST,
        "makeSurface",
        "(Landroid/view/View;)V",
        |runtime, args| {
            if let Some(object) = reference(args, 0) {
                view_mut(runtime, object)?.surface = Some(Surface::default());
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "lockCanvas",
        "(Landroid/view/View;)Landroid/graphics/Canvas;",
        |runtime, args| {
            let Some(object) = reference(args, 0) else {
                return Ok(Some(Value::NULL));
            };
            // 그릴 곳이 아직 없거나 이미 그리는 중이면 폰에서처럼 null을 준다.
            let back = match &mut view_mut(runtime, object)?.surface {
                Some(surface) if !surface.locked => match &surface.buffers {
                    Some((_, back)) => {
                        surface.locked = true;
                        Some(back.clone())
                    }
                    None => None,
                },
                _ => None,
            };
            let Some(back) = back else {
                return Ok(Some(Value::NULL));
            };
            back.borrow_mut().texts.clear();
            Ok(Some(new_canvas(runtime, back)?.into()))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "unlockCanvasAndPost",
        "(Landroid/view/View;)V",
        |runtime, args| {
            let Some(object) = reference(args, 0) else {
                return Ok(None);
            };
            let posted = match &mut view_mut(runtime, object)?.surface {
                Some(surface) if surface.locked => {
                    surface.locked = false;
                    if let Some((front, back)) = &surface.buffers {
                        front.borrow_mut().copy_from(&back.borrow());
                    }
                    true
                }
                _ => false,
            };
            if !posted {
                return Err(runtime.throw(
                    ILLEGAL_STATE_EXCEPTION,
                    "lockCanvas로 받지 않은 Canvas입니다",
                ));
            }
            runtime.request_redraw();
            Ok(None)
        },
    );
}

pub(crate) fn register(runtime: &mut Runtime) {
    register_canvas(runtime);
    register_bitmap(runtime);
    register_path(runtime);
    register_surface(runtime);
}

/// 뷰의 자리가 정해진 뒤, 그리기 전에 할 일: SurfaceView에 그릴 곳을 마련해 알리고,
/// 크기가 바뀐 뷰에 알리고, `onDraw`를 재정의한 뷰에게 자기 그림을 그리게 한다.
pub(crate) fn prepare(runtime: &mut Runtime, object: ObjRef, depth: usize) -> Result<()> {
    if depth > super::ui::MAX_DEPTH {
        return Err(super::ui::too_deep());
    }
    let data = view(runtime, object)?;
    if data.visibility != super::Visibility::Visible {
        return Ok(());
    }
    let size = (data.frame.width, data.frame.height);
    let (custom_draw, size_hook) = (data.custom_draw, data.size_hook);
    let scroll_hook = data.scroll_hook;
    let children = match &data.widget {
        super::Widget::Group { children, .. } => children.clone(),
        _ => Vec::new(),
    };
    let old = data.known_size;
    if size != old {
        view_mut(runtime, object)?.known_size = size;
        if let Some(surface) = &mut view_mut(runtime, object)?.surface {
            // SurfaceView의 바탕은 검정이다.
            let pair = Pixmap::new(size.0, size.1, 0xFF00_0000).zip(Pixmap::new(
                size.0,
                size.1,
                0xFF00_0000,
            ));
            let first = surface.buffers.is_none();
            surface.locked = false;
            surface.buffers = pair
                .map(|(front, back)| (Rc::new(RefCell::new(front)), Rc::new(RefCell::new(back))));
            if surface.buffers.is_some() {
                runtime.call_virtual(
                    object,
                    "dispatchSurfaceReady(ZII)V",
                    &[
                        Value::Int(first as i32),
                        Value::Int(size.0),
                        Value::Int(size.1),
                    ],
                )?;
            }
        }
        if size_hook {
            runtime.call_virtual(
                object,
                "onSizeChanged(IIII)V",
                &[
                    Value::Int(size.0),
                    Value::Int(size.1),
                    Value::Int(old.0),
                    Value::Int(old.1),
                ],
            )?;
        }
    }
    // 폰에서처럼 그릴 때마다 묻는다: 미는 움직임이 남았으면 앱이 여기서 한 걸음 더 민다.
    if scroll_hook {
        runtime.call_virtual(object, "computeScroll()V", &[])?;
    }
    // 바탕(Drawable)은 뷰 크기의 그림에 그려 두었다가, 뷰의 내용보다 먼저 올린다.
    if let Some(backdrop) = view(runtime, object)?.backdrop {
        let picture = Pixmap::new(size.0, size.1, 0).map(|pixmap| Rc::new(RefCell::new(pixmap)));
        if let Some(picture) = &picture {
            let canvas = new_canvas(runtime, picture.clone())?;
            runtime.call(
                "Ldev/meari/android/Host;",
                "drawBackdrop(Landroid/graphics/drawable/Drawable;Landroid/graphics/Canvas;II)V",
                &[
                    backdrop.into(),
                    canvas.into(),
                    Value::Int(size.0),
                    Value::Int(size.1),
                ],
            )?;
        }
        view_mut(runtime, object)?.backdrop_picture = picture;
    }
    if custom_draw {
        let picture = Pixmap::new(size.0, size.1, 0).map(|pixmap| Rc::new(RefCell::new(pixmap)));
        if let Some(picture) = &picture {
            let canvas = new_canvas(runtime, picture.clone())?;
            runtime.call_virtual(
                object,
                "onDraw(Landroid/graphics/Canvas;)V",
                &[canvas.into()],
            )?;
        }
        view_mut(runtime, object)?.picture = picture;
    }
    for child in children {
        prepare(runtime, child, depth + 1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas(width: i32, height: i32) -> CanvasState {
        let pixmap = Pixmap::new(width, height, 0xFF00_0000).unwrap();
        CanvasState::new(Rc::new(RefCell::new(pixmap)))
    }

    fn paint(color: u32) -> PaintInfo {
        PaintInfo {
            color,
            smooth: true,
            style: STYLE_FILL,
            stroke: 0.0,
            text_size: 12.0,
            align: TextAlign::Left,
            blend: Blend::SrcOver,
            shader: None,
        }
    }

    fn pixel(state: &CanvasState, x: i32, y: i32) -> u32 {
        state.target.borrow().pixel(x, y).unwrap()
    }

    const WHITE: u32 = 0xFFFF_FFFF;
    const BLACK: u32 = 0xFF00_0000;

    #[test]
    fn circles_are_round_and_smooth() {
        let state = canvas(40, 40);
        state.draw_oval((20.0, 20.0), (10.0, 10.0), &paint(WHITE));
        assert_eq!(pixel(&state, 20, 20), WHITE);
        assert_eq!(pixel(&state, 12, 20), WHITE);
        assert_eq!(pixel(&state, 20, 28), WHITE);
        // 모서리 쪽은 원 밖이다.
        assert_eq!(pixel(&state, 12, 12), BLACK);
        assert_eq!(pixel(&state, 31, 20), BLACK);
        // 둘레에 걸친 점은 중간 밝기다.
        let edge = pixel(&state, 27, 26) & 0xFF;
        assert!(edge > 0 && edge < 255, "가장자리 {edge}");
        // 칠한 넓이가 원의 넓이(314)에 가깝다.
        let lit: u32 = state
            .target
            .borrow()
            .pixels()
            .iter()
            .map(|p| p & 0xFF)
            .sum();
        let area = lit as f32 / 255.0;
        assert!((area - 314.16).abs() < 3.0, "넓이 {area}");
    }

    #[test]
    fn strokes_leave_the_middle_empty() {
        let state = canvas(40, 40);
        let mut ring = paint(WHITE);
        ring.style = STYLE_STROKE;
        ring.stroke = 4.0;
        state.draw_oval((20.0, 20.0), (10.0, 10.0), &ring);
        assert_eq!(pixel(&state, 20, 20), BLACK);
        assert_eq!(pixel(&state, 30, 20), WHITE);
        assert_eq!(pixel(&state, 20, 9), WHITE);
        assert_eq!(pixel(&state, 34, 20), BLACK);
        // 비치는 색으로 그려도 조각들이 겹친 곳이 두 번 칠해지지 않는다.
        let state = canvas(40, 40);
        let mut faint = paint(0x80FF_FFFF);
        faint.style = STYLE_STROKE;
        faint.stroke = 6.0;
        state.draw_rect(10.0, 10.0, 30.0, 30.0, &faint);
        assert_eq!(pixel(&state, 10, 10), 0xFF80_8080);
        assert_eq!(pixel(&state, 20, 10), 0xFF80_8080);
        assert_eq!(pixel(&state, 20, 20), BLACK);
    }

    #[test]
    fn lines_have_the_asked_width() {
        let state = canvas(20, 20);
        let mut pen = paint(WHITE);
        pen.stroke = 4.0;
        state.draw_line((2.0, 10.0), (18.0, 10.0), &pen);
        assert_eq!(pixel(&state, 10, 8), WHITE);
        assert_eq!(pixel(&state, 10, 11), WHITE);
        assert_eq!(pixel(&state, 10, 7), BLACK);
        assert_eq!(pixel(&state, 10, 12), BLACK);
        assert_eq!(pixel(&state, 1, 10), BLACK);
        // 굵기 0은 점 하나 굵기다.
        let state = canvas(20, 20);
        state.draw_line((0.0, 5.5), (20.0, 5.5), &paint(WHITE));
        assert_eq!(pixel(&state, 10, 5), WHITE);
        assert_eq!(pixel(&state, 10, 4), BLACK);
        assert_eq!(pixel(&state, 10, 6), BLACK);
    }

    #[test]
    fn moving_and_scaling_change_where_things_land() {
        let mut state = canvas(40, 40);
        state.translate(10.0, 20.0);
        state.scale_by(2.0, 2.0);
        state.draw_rect(1.0, 1.0, 3.0, 3.0, &paint(WHITE));
        assert_eq!(pixel(&state, 12, 22), WHITE);
        assert_eq!(pixel(&state, 15, 25), WHITE);
        assert_eq!(pixel(&state, 11, 22), BLACK);
        assert_eq!(pixel(&state, 16, 25), BLACK);
    }

    #[test]
    fn rotation_turns_shapes() {
        let mut state = canvas(40, 40);
        state.translate(20.0, 20.0);
        state.rotate(90.0);
        // 오른쪽으로 뻗은 막대가 아래로 뻗는다.
        state.draw_rect(0.0, -2.0, 15.0, 2.0, &paint(WHITE));
        assert_eq!(pixel(&state, 20, 30), WHITE);
        assert_eq!(pixel(&state, 30, 20), BLACK);
        assert!(!state.upright());
    }

    #[test]
    fn clips_are_saved_and_narrowed() {
        let mut state = canvas(20, 20);
        assert!(state.clip_rect(5.0, 5.0, 10.0, 10.0));
        state.draw_rect(0.0, 0.0, 20.0, 20.0, &paint(WHITE));
        assert_eq!(pixel(&state, 5, 5), WHITE);
        assert_eq!(pixel(&state, 9, 9), WHITE);
        assert_eq!(pixel(&state, 4, 5), BLACK);
        assert_eq!(pixel(&state, 10, 10), BLACK);
        assert!(!state.clip_rect(12.0, 12.0, 15.0, 15.0), "겹치는 곳이 없다");
    }

    #[test]
    fn rounded_corners_are_cut_off() {
        let state = canvas(40, 40);
        state.draw_round_rect((0.0, 0.0, 40.0, 40.0), (10.0, 10.0), &paint(WHITE));
        assert_eq!(pixel(&state, 0, 0), BLACK);
        assert_eq!(pixel(&state, 39, 39), BLACK);
        assert_eq!(pixel(&state, 20, 0), WHITE);
        assert_eq!(pixel(&state, 0, 20), WHITE);
        assert_eq!(pixel(&state, 5, 5), WHITE);
    }

    #[test]
    fn paths_with_opposite_circles_make_a_ring() {
        let state = canvas(40, 40);
        let path = PathData {
            verbs: vec![
                Verb::Oval {
                    cx: 20.0,
                    cy: 20.0,
                    rx: 15.0,
                    ry: 15.0,
                    clockwise: true,
                },
                Verb::Oval {
                    cx: 20.0,
                    cy: 20.0,
                    rx: 8.0,
                    ry: 8.0,
                    clockwise: false,
                },
            ],
            ..PathData::default()
        };
        state.draw_contours(path.flatten(1.0), false, &paint(WHITE));
        assert_eq!(pixel(&state, 20, 20), BLACK, "가운데는 구멍");
        assert_eq!(pixel(&state, 9, 20), WHITE);
        assert_eq!(pixel(&state, 20, 31), WHITE);
        assert_eq!(pixel(&state, 2, 2), BLACK);
    }

    #[test]
    fn paths_follow_lines_and_curves() {
        let state = canvas(40, 40);
        let path = PathData {
            verbs: vec![
                Verb::Move(5.0, 35.0),
                Verb::Line(35.0, 35.0),
                Verb::Quad(35.0, 5.0, 20.0, 5.0),
                Verb::Cubic(10.0, 5.0, 5.0, 10.0, 5.0, 20.0),
                Verb::Close,
            ],
            ..PathData::default()
        };
        let contours = path.flatten(1.0);
        assert_eq!(contours.len(), 1);
        assert!(contours[0].closed);
        assert_eq!(contours[0].points.len(), 2 + 2 * CURVE_STEPS);
        state.draw_contours(contours, false, &paint(WHITE));
        assert_eq!(pixel(&state, 20, 25), WHITE);
        // 굽은 모서리 바깥은 비어 있다.
        assert_eq!(pixel(&state, 34, 6), BLACK);
        assert_eq!(pixel(&state, 6, 6), BLACK);
    }

    #[test]
    fn text_is_noted_with_its_place_and_size() {
        let mut state = canvas(100, 100);
        state.scale_by(2.0, 2.0);
        let mut label = paint(0xFF11_2233);
        label.text_size = 10.0;
        label.align = TextAlign::Center;
        state.draw_text("점수".into(), 25.0, 30.0, &label);
        let target = state.target.borrow();
        assert_eq!(
            target.texts,
            [TextItem {
                text: "점수".into(),
                x: 50,
                y: 60 - 16,
                font_px: 20,
                color: 0x11_2233,
                align: TextAlign::Center,
            }]
        );
    }

    #[test]
    fn moving_a_path_moves_its_bounds() {
        let mut path = PathData::default();
        path.verbs.push(Verb::Move(10.0, 20.0));
        path.verbs.push(Verb::Line(30.0, 20.0));
        path.verbs.push(Verb::Quad(40.0, 50.0, 30.0, 60.0));
        path.verbs.push(Verb::Oval {
            cx: 0.0,
            cy: 0.0,
            rx: 5.0,
            ry: 3.0,
            clockwise: true,
        });
        assert_eq!(path.bounds(), [-5.0, -3.0, 40.0, 60.0]);
        // 두 배로 늘이고 (100, 0)만큼 옮긴다.
        path.transform([2.0, 0.0, 0.0, 2.0, 100.0, 0.0]);
        assert_eq!(path.bounds(), [90.0, -6.0, 180.0, 120.0]);
        assert!(matches!(path.verbs[3], Verb::Oval { rx, ry, .. } if rx == 10.0 && ry == 6.0));
        // 90도 돌리면 타원은 선들로 바뀌고, 가로세로가 바뀐다.
        path.transform([0.0, 1.0, -1.0, 0.0, 0.0, 0.0]);
        assert!(!path
            .verbs
            .iter()
            .any(|verb| matches!(verb, Verb::Oval { .. })));
        let [left, top, right, bottom] = path.bounds();
        assert!(
            (left + 120.0).abs() < 0.01 && (right - 6.1).abs() < 0.2,
            "{left} {right}"
        );
        assert!(
            (top - 90.0).abs() < 0.2 && (bottom - 180.0).abs() < 0.01,
            "{top} {bottom}"
        );
        assert_eq!(PathData::default().bounds(), [0.0; 4]);
    }

    #[test]
    fn a_gradient_gives_the_colour_between_its_stops() {
        let mut flow = Gradient {
            shape: GradientShape::Linear {
                from: (0.0, 0.0),
                to: (100.0, 0.0),
            },
            colors: vec![(0.0, 0xFF00_0000), (1.0, 0xFFFF_FFFF)],
            tile: 0,
            local: None,
        };
        assert_eq!(flow.color_at(0.0, 7.0), 0xFF00_0000);
        assert_eq!(flow.color_at(50.0, 0.0), 0xFF80_8080);
        assert_eq!(flow.color_at(250.0, 0.0), 0xFFFF_FFFF, "끝을 넘으면 끝 색");
        flow.tile = 1;
        assert_eq!(flow.color_at(150.0, 0.0), 0xFF80_8080, "되풀이");
        flow.tile = 2;
        assert_eq!(flow.color_at(175.0, 0.0), 0xFF40_4040, "뒤집어 되풀이");

        let round = Gradient {
            shape: GradientShape::Radial {
                center: (10.0, 10.0),
                radius: 10.0,
            },
            colors: vec![(0.0, 0xFFFF_0000), (0.5, 0xFF00_FF00), (1.0, 0xFF00_00FF)],
            tile: 0,
            local: None,
        };
        assert_eq!(round.color_at(10.0, 10.0), 0xFFFF_0000);
        assert_eq!(round.color_at(15.0, 10.0), 0xFF00_FF00);
        assert_eq!(round.color_at(10.0, 30.0), 0xFF00_00FF);

        // 길이가 0인 흐름, 색이 없는 흐름에서도 멈추지 않는다.
        let flat = Gradient {
            shape: GradientShape::Linear {
                from: (3.0, 3.0),
                to: (3.0, 3.0),
            },
            colors: vec![],
            tile: 0,
            local: None,
        };
        assert_eq!(flat.color_at(1.0, 1.0), 0);
    }

    #[test]
    fn a_transform_times_its_inverse_is_nothing() {
        let matrix = [2.0, 0.5, -1.0, 3.0, 40.0, -7.0];
        let back = invert(matrix).unwrap();
        let apply = |m: [f32; 6], (x, y): (f32, f32)| {
            (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
        };
        for point in [(0.0, 0.0), (5.0, -3.0), (120.0, 64.0)] {
            let (x, y) = apply(back, apply(matrix, point));
            assert!((x - point.0).abs() < 1e-3 && (y - point.1).abs() < 1e-3);
        }
        assert_eq!(invert([1.0, 2.0, 2.0, 4.0, 0.0, 0.0]), None);
        assert_eq!(invert([f32::NAN, 0.0, 0.0, 1.0, 0.0, 0.0]), None);
    }
}
