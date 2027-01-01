//! 관리 창의 화면: 지금 상태([`Model`])를 받아 그릴 도형과 누를 수 있는 자리를 만든다.
//!
//! 여기에는 윈도우 코드가 없다. 도형 목록([`Scene`])을 윈도우 쪽이 받아 그리고,
//! 테스트는 도형과 누를 자리를 직접 살펴본다.

use crate::journal::{Kind, Line};
use std::rc::Rc;

/// 색. `0xAARRGGBB`.
pub type Argb = u32;

const SKY: Argb = 0xFF1B2450;
const MOON_ON: Argb = 0xFFFFD98A;
const MOON_OFF: Argb = 0xFF8E9AC9;
const WHITE: Argb = 0xFFFFFFFF;
const INK: Argb = 0xFF141A38;
const SOFT: Argb = 0xFFD5DCF7;
const WARN: Argb = 0xFFFFB27A;
const DIM: Argb = 0xFF98A4D3;
const PANEL: Argb = 0xFF0D1230;
const RULE: Argb = 0xFF2B3568;
const DASH: Argb = 0xFF8D9BD1;

/// 작은 창의 너비가 이보다 좁으면 작은 창 배치를 쓴다.
pub const LARGE_SIZE: (i32, i32) = (1120, 700);
pub const SMALL_SIZE: (i32, i32) = (420, 700);
const PANEL_WIDTH: f32 = 388.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Log,
    Missing,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Off,
    Running,
    /// 켜지지 않았거나 오류로 멈췄다. 값은 없어서 멈춘 기능의 이름(있다면).
    Failed(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub package: String,
    pub status: Status,
    /// 앱 아이콘. 없으면 이름의 첫 글자를 보여 준다.
    pub icon: Option<Rc<Picture>>,
}

/// 네모난 그림 (앱 아이콘). 점은 `0xAARRGGBB`이고 색에 비치는 정도가 곱해져 있다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub size: usize,
    pub pixels: Vec<u32>,
}

/// 화면에 보일 모든 것.
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub apps: Vec<Card>,
    pub selected: usize,
    pub panel: Option<Panel>,
    pub small: bool,
    /// 고른 앱의 마지막 실행 기록.
    pub log: Vec<Line>,
    /// 고른 앱이 불렀는데 없던 기능: (이름, 속한 클래스, 횟수).
    pub missing: Vec<(String, String, usize)>,
    pub size_label: String,
    /// `.apk` 더블클릭이 메아리에 연결되어 있는가. 알 수 없으면 `None`.
    pub associated: Option<bool>,
    /// 고른 앱이 저장한 파일이 있는가.
    pub has_data: bool,
    /// 고른 앱이 윈도우의 시작 메뉴에 들어 있는가. 알 수 없으면 `None`.
    pub pinned: Option<bool>,
    /// "목록 복사" 자리에 잠깐 보일 글.
    pub copy_label: Option<String>,
}

/// 누르면 일어나는 일.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Select(usize),
    /// 고른 앱을 시작하거나 끈다.
    Toggle,
    AddApp,
    Open(Panel),
    ClosePanel,
    Small,
    Large,
    CopyMissing,
    CycleSize,
    ToggleAssociation,
    /// 고른 앱을 시작 메뉴에 넣거나 뺀다.
    TogglePin,
    OpenFolder,
    Remove,
    /// 아무 일도 없다 (뒤에 있는 것이 눌리지 않게 막는 자리).
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn center(&self) -> (i32, i32) {
        (
            (self.x + self.w / 2.0) as i32,
            (self.y + self.h / 2.0) as i32,
        )
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub color: Argb,
    pub width: f32,
    pub dashed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Polygon {
        points: Vec<(f32, f32)>,
        color: Argb,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        fill: Option<Argb>,
        stroke: Option<Stroke>,
    },
    /// 모서리가 둥근 사각형. `radii`는 왼쪽 위부터 시계 방향.
    RoundRect {
        rect: Rect,
        radii: [f32; 4],
        fill: Option<Argb>,
        stroke: Option<Stroke>,
    },
    Line {
        from: (f32, f32),
        to: (f32, f32),
        color: Argb,
        width: f32,
    },
    /// 그림을 `rect`에 맞춰 늘이거나 줄여 그린다.
    Picture { rect: Rect, picture: Rc<Picture> },
    /// 글자 한 줄. `(x, y)`는 글자 칸의 왼쪽 위.
    Text {
        text: String,
        x: f32,
        y: f32,
        font: Font,
        color: Argb,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Font {
    /// 글자 크기(픽셀).
    pub px: i32,
    pub bold: bool,
    /// 폭이 일정한 글꼴 (기록과 기능 이름용).
    pub mono: bool,
}

const fn font(px: i32, bold: bool) -> Font {
    Font {
        px,
        bold,
        mono: false,
    }
}

const fn mono(px: i32) -> Font {
    Font {
        px,
        bold: false,
        mono: true,
    }
}

/// 글자의 너비를 재는 것. 윈도우에서는 진짜 글꼴로, 테스트에서는 어림으로 잰다.
pub trait Measure {
    fn width(&mut self, text: &str, font: Font) -> f32;
}

/// 글꼴 없이 어림으로 재는 것 (한글은 글자 크기만큼, 나머지는 그 절반 남짓).
pub struct RoughMeasure;

impl Measure for RoughMeasure {
    fn width(&mut self, text: &str, font: Font) -> f32 {
        text.chars()
            .map(|c| if c.is_ascii() { 0.58 } else { 1.0 })
            .sum::<f32>()
            * font.px as f32
    }
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub shapes: Vec<Shape>,
    /// 누를 수 있는 자리. 앞에 있는 것이 먼저다.
    pub hits: Vec<(Rect, Action)>,
}

impl Scene {
    /// `(x, y)`를 누르면 일어날 일.
    pub fn action_at(&self, x: i32, y: i32) -> Option<Action> {
        self.hits
            .iter()
            .find(|(area, _)| area.contains(x as f32, y as f32))
            .map(|&(_, action)| action)
            .filter(|&action| action != Action::Nothing)
    }

    /// 그 일을 하는 자리 (테스트용).
    pub fn area_of(&self, action: Action) -> Option<Rect> {
        self.hits
            .iter()
            .find(|&&(_, a)| a == action)
            .map(|&(area, _)| area)
    }

    /// 화면의 글자들 (테스트용).
    pub fn texts(&self) -> Vec<&str> {
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}

/// 앱마다 다른 색: (바탕, 어두운 띠, 밝은 글자).
const TINTS: [(Argb, Argb, Argb); 5] = [
    (0xFFE4603F, 0xFF8A2C17, 0xFFFFD0AD),
    (0xFF2C8C86, 0xFF14544F, 0xFFBDF0E3),
    (0xFF7C6BD6, 0xFF3E3190, 0xFFE3DEFF),
    (0xFF3E7FD0, 0xFF1F4A86, 0xFFD3E5FF),
    (0xFFC08A24, 0xFF75520C, 0xFFFFEDBF),
];

/// 패키지 이름으로 색을 고른다. 같은 앱은 늘 같은 색이다.
fn tint(package: &str) -> (Argb, Argb, Argb) {
    let hash = package.bytes().fold(0x811C_9DC5u32, |h, b| {
        (h ^ b as u32).wrapping_mul(0x0100_0193)
    });
    TINTS[(hash % TINTS.len() as u32) as usize]
}

fn initial(name: &str) -> String {
    name.chars()
        .find(|c| !c.is_whitespace())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// 폭이 일정한 글꼴에는 한글이 없다. 한글이 섞인 글은 보통 글꼴로 쓴다.
fn plain_if_needed(text: &str, font: Font) -> Font {
    Font {
        mono: font.mono && text.is_ascii(),
        ..font
    }
}

/// 그리는 동안 들고 다니는 것.
struct Painter<'a> {
    scene: Scene,
    measure: &'a mut dyn Measure,
}

impl Painter<'_> {
    fn width(&mut self, text: &str, font: Font) -> f32 {
        self.measure.width(text, plain_if_needed(text, font))
    }

    fn text(&mut self, text: &str, x: f32, y: f32, font: Font, color: Argb) {
        let font = plain_if_needed(text, font);
        self.scene.shapes.push(Shape::Text {
            text: text.to_string(),
            x,
            y,
            font,
            color,
        });
    }

    /// 높이 `h`인 줄의 가운데에 글자를 놓는다. 글자 칸의 높이는 크기의 1.33배쯤이다.
    fn text_in(&mut self, text: &str, x: f32, y: f32, h: f32, font: Font, color: Argb) {
        self.text(text, x, y + (h - font.px as f32 * 1.33) / 2.0, font, color);
    }

    fn round(&mut self, area: Rect, radius: f32, fill: Option<Argb>, stroke: Option<Stroke>) {
        self.scene.shapes.push(Shape::RoundRect {
            rect: area,
            radii: [radius; 4],
            fill,
            stroke,
        });
    }

    fn line(&mut self, from: (f32, f32), to: (f32, f32), color: Argb, width: f32) {
        self.scene.shapes.push(Shape::Line {
            from,
            to,
            color,
            width,
        });
    }

    fn hit(&mut self, area: Rect, action: Action) {
        self.scene.hits.push((area, action));
    }

    /// 글자만 있는 버튼. 차지한 너비를 돌려준다.
    fn text_button(&mut self, label: &str, x: f32, y: f32, pad: f32, action: Action) -> f32 {
        let f = font(16, true);
        let w = self.width(label, f) + pad * 2.0;
        self.text_in(label, x + pad, y, 44.0, f, WHITE);
        self.hit(rect(x, y, w, 44.0), action);
        w
    }

    /// 너비 `max`에 맞게 글을 여러 줄로 나눈다 (낱말이 길면 글자 사이에서도 끊는다).
    fn wrap(&mut self, text: &str, f: Font, max: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_inclusive(' ') {
            let candidate = format!("{line}{word}");
            if self.width(candidate.trim_end(), f) <= max {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line).trim_end().to_string());
            }
            for c in word.chars() {
                let candidate = format!("{line}{c}");
                if !line.is_empty() && self.width(&candidate, f) > max {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(c);
            }
        }
        if !line.trim_end().is_empty() {
            lines.push(line.trim_end().to_string());
        }
        lines
    }

    /// 여러 줄 글을 그리고 차지한 높이를 돌려준다.
    fn paragraph(&mut self, text: &str, x: f32, y: f32, max: f32, f: Font, color: Argb) -> f32 {
        let line_height = (f.px as f32 * 1.5).round();
        let lines = self.wrap(text, f, max);
        for (i, line) in lines.iter().enumerate() {
            self.text_in(line, x, y + i as f32 * line_height, line_height, f, color);
        }
        lines.len() as f32 * line_height
    }

    /// 시작(세모)·끄기(네모) 그림.
    fn run_icon(&mut self, running: bool, cx: f32, cy: f32) {
        if running {
            self.round(rect(cx - 7.0, cy - 7.0, 14.0, 14.0), 2.0, Some(INK), None);
        } else {
            self.scene.shapes.push(Shape::Polygon {
                points: vec![(cx - 6.0, cy - 8.0), (cx + 7.0, cy), (cx - 6.0, cy + 8.0)],
                color: INK,
            });
        }
    }

    fn plus(&mut self, cx: f32, cy: f32, arm: f32, width: f32) {
        self.line((cx - arm, cy), (cx + arm, cy), WHITE, width);
        self.line((cx, cy - arm), (cx, cy + arm), WHITE, width);
    }
}

/// 3차 곡선을 짧은 선분들로 바꾼다.
fn curve(points: &mut Vec<(f32, f32)>, c1: (f32, f32), c2: (f32, f32), end: (f32, f32)) {
    let start = *points.last().expect("곡선은 시작점 뒤에 온다");
    for step in 1..=16 {
        let t = step as f32 / 16.0;
        let u = 1.0 - t;
        let at = |a: f32, b: f32, c: f32, d: f32| {
            u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
        };
        points.push((
            at(start.0, c1.0, c2.0, end.0),
            at(start.1, c1.1, c2.1, end.1),
        ));
    }
}

/// 밤하늘과 산. 그림은 1120×700 기준으로 그려져 있고, 창을 덮도록 늘려 가운데에 맞춘다.
fn night(p: &mut Painter, w: f32, h: f32, running: bool) {
    let scale = (w / 1120.0).max(h / 700.0);
    let (ox, oy) = ((w - 1120.0 * scale) / 2.0, (h - 700.0 * scale) / 2.0);
    let at = |x: f32, y: f32| (ox + x * scale, oy + y * scale);

    p.round(rect(0.0, 0.0, w, h), 0.0, Some(SKY), None);
    let (cx, cy) = at(800.0, 210.0);
    if running {
        // 메아리가 퍼지는 고리. 멀수록 옅다.
        for (radius, alpha) in [(112.0, 0.6), (164.0, 0.4), (228.0, 0.26), (306.0, 0.16)] {
            let alpha = ((alpha * 255.0) as u32) << 24;
            p.scene.shapes.push(Shape::Circle {
                cx,
                cy,
                r: radius * scale,
                fill: None,
                stroke: Some(Stroke {
                    color: alpha | (MOON_ON & 0x00FF_FFFF),
                    width: 2.0 * scale,
                    dashed: false,
                }),
            });
        }
    }
    p.scene.shapes.push(Shape::Circle {
        cx,
        cy,
        r: 68.0 * scale,
        fill: Some(if running { MOON_ON } else { MOON_OFF }),
        stroke: None,
    });
    for (x, y, r) in [
        (380.0, 220.0, 2.0),
        (300.0, 80.0, 1.6),
        (470.0, 150.0, 2.0),
        (610.0, 90.0, 1.5),
        (1030.0, 110.0, 2.0),
        (230.0, 200.0, 1.5),
    ] {
        let (cx, cy) = at(x, y);
        p.scene.shapes.push(Shape::Circle {
            cx,
            cy,
            r: r * scale,
            fill: Some(WHITE),
            stroke: None,
        });
    }
    let ridges: [(&[(f32, f32)], Argb); 3] = [
        (
            &[
                (0.0, 400.0),
                (110.0, 320.0),
                (190.0, 372.0),
                (330.0, 250.0),
                (440.0, 350.0),
                (540.0, 296.0),
                (660.0, 390.0),
                (790.0, 300.0),
                (900.0, 372.0),
                (1010.0, 286.0),
                (1120.0, 360.0),
            ],
            0xFF33447F,
        ),
        (
            &[
                (0.0, 470.0),
                (140.0, 390.0),
                (260.0, 450.0),
                (400.0, 366.0),
                (560.0, 464.0),
                (700.0, 392.0),
                (850.0, 462.0),
                (980.0, 388.0),
                (1120.0, 450.0),
            ],
            0xFF26346A,
        ),
        (
            &[
                (0.0, 540.0),
                (180.0, 462.0),
                (340.0, 520.0),
                (520.0, 452.0),
                (700.0, 530.0),
                (880.0, 466.0),
                (1120.0, 540.0),
            ],
            0xFF1B2652,
        ),
    ];
    for (ridge, color) in ridges {
        let mut points: Vec<(f32, f32)> = ridge.iter().map(|&(x, y)| at(x, y)).collect();
        points.push(at(1120.0, 700.0));
        points.push(at(0.0, 700.0));
        p.scene.shapes.push(Shape::Polygon { points, color });
    }
    // 맨 앞의 둥근 언덕.
    let mut hill = vec![at(0.0, 600.0)];
    curve(
        &mut hill,
        at(200.0, 540.0),
        at(380.0, 590.0),
        at(560.0, 566.0),
    );
    curve(
        &mut hill,
        at(740.0, 542.0),
        at(900.0, 540.0),
        at(1120.0, 590.0),
    );
    hill.push(at(1120.0, 700.0));
    hill.push(at(0.0, 700.0));
    p.scene.shapes.push(Shape::Polygon {
        points: hill,
        color: 0xFF111735,
    });
}

/// 작은 창의 산. 420×340 그림을 창 아래쪽에 붙인다.
fn small_hills(p: &mut Painter, w: f32, h: f32) {
    let scale = (w / 420.0).max(1.0);
    let (ox, oy) = ((w - 420.0 * scale) / 2.0, h - 340.0 * scale);
    let at = |x: f32, y: f32| (ox + x * scale, oy + y * scale);
    p.round(rect(0.0, 0.0, w, h), 0.0, Some(SKY), None);
    let ridges: [(&[(f32, f32)], Argb); 2] = [
        (
            &[
                (0.0, 130.0),
                (70.0, 76.0),
                (130.0, 118.0),
                (220.0, 30.0),
                (300.0, 104.0),
                (360.0, 62.0),
                (420.0, 110.0),
            ],
            0xFF33447F,
        ),
        (
            &[
                (0.0, 200.0),
                (100.0, 132.0),
                (190.0, 190.0),
                (290.0, 120.0),
                (420.0, 196.0),
            ],
            0xFF26346A,
        ),
    ];
    for (ridge, color) in ridges {
        let mut points: Vec<(f32, f32)> = ridge.iter().map(|&(x, y)| at(x, y)).collect();
        points.push(at(420.0, 340.0));
        points.push(at(0.0, 340.0));
        p.scene.shapes.push(Shape::Polygon { points, color });
    }
    let mut hill = vec![at(0.0, 262.0)];
    curve(
        &mut hill,
        at(90.0, 220.0),
        at(180.0, 250.0),
        at(260.0, 232.0),
    );
    curve(
        &mut hill,
        at(340.0, 214.0),
        at(380.0, 220.0),
        at(420.0, 240.0),
    );
    hill.push(at(420.0, 340.0));
    hill.push(at(0.0, 340.0));
    p.scene.shapes.push(Shape::Polygon {
        points: hill,
        color: 0xFF111735,
    });
}

/// 고른 앱의 상태를 말로: (글, 색).
fn status_text(card: Option<&Card>, small: bool) -> (String, Argb) {
    match card.map(|card| &card.status) {
        None => ("APK 파일을 끌어다 놓거나 앱 넣기를 누르세요".into(), SOFT),
        Some(Status::Running) => ("실행 중".into(), MOON_ON),
        Some(Status::Off) => ("꺼져 있음".into(), SOFT),
        Some(Status::Failed(Some(what))) if small => {
            (format!("{what} 기능이 없어서 켜지지 않아요"), WARN)
        }
        Some(Status::Failed(_)) => ("켜지지 않음".into(), WARN),
    }
}

/// 지금 상태를 화면으로 만든다. `w`×`h`는 창 안쪽 크기.
pub fn build(model: &Model, w: i32, h: i32, measure: &mut dyn Measure) -> Scene {
    let mut p = Painter {
        scene: Scene::default(),
        measure,
    };
    let (w, h) = (w as f32, h as f32);
    if model.small {
        small(&mut p, model, w, h);
    } else {
        // 옆 칸이 열려 있으면 그 자리가 먼저 눌리도록 먼저 만든다. 그리기는 나중에 한다.
        let side = model.panel.map(|panel| {
            let mut side = Painter {
                scene: Scene::default(),
                measure: &mut *p.measure,
            };
            side_panel(&mut side, model, panel, w, h);
            side.scene
        });
        if let Some(side) = &side {
            p.scene.hits.extend(side.hits.iter().copied());
        }
        large(&mut p, model, w, h);
        if let Some(side) = side {
            p.scene.shapes.extend(side.shapes);
        }
    }
    p.scene
}

fn large(p: &mut Painter, model: &Model, w: f32, h: f32) {
    let current = model.apps.get(model.selected);
    let running = matches!(current.map(|c| &c.status), Some(Status::Running));
    night(p, w, h, running);

    // 머리줄.
    p.text_in("메아리 플레이어", 40.0, 20.0, 44.0, font(18, true), WHITE);
    let labels = [
        ("기록", Action::Open(Panel::Log)),
        ("설정", Action::Open(Panel::Settings)),
        ("작은 창으로", Action::Small),
    ];
    let mut x = w - 40.0;
    for (label, action) in labels.iter().rev() {
        let width = p.width(label, font(16, true)) + 28.0;
        x -= width;
        p.text_button(label, x, 20.0, 14.0, *action);
        x -= 4.0;
    }

    // 아래에서부터 쌓는다: 앱 타일 → 시작 버튼 줄 → 앱 이름 → 상태.
    let (tile_w, tile_h, gap) = (158.0, 104.0, 14.0);
    let per_row = (((w - 80.0 + gap) / (tile_w + gap)).floor() as usize).max(1);
    let title_px = (w * 0.09).clamp(56.0, 104.0).round();
    // 제목과 버튼이 들어갈 자리를 남기고 타일 줄 수를 정한다.
    let above = 64.0 + 26.0 + title_px * 1.15 + 14.0 + 60.0 + 40.0;
    let max_rows = (((h - 32.0 - above + gap) / (tile_h + gap)).floor() as usize).max(1);
    let shown = model.apps.len().min(per_row * max_rows - 1);
    let rows = (shown + 1).div_ceil(per_row);
    let tiles_top = h - 32.0 - rows as f32 * tile_h - (rows - 1) as f32 * gap;
    for slot in 0..=shown {
        let area = rect(
            40.0 + (slot % per_row) as f32 * (tile_w + gap),
            tiles_top + (slot / per_row) as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        if slot == shown {
            add_tile(p, area);
        } else {
            tile(p, &model.apps[slot], area, slot == model.selected);
            p.hit(area, Action::Select(slot));
        }
    }

    let row_top = tiles_top - 40.0 - 60.0;
    if let Some(card) = current {
        let label = match card.status {
            Status::Running => "끄기",
            Status::Off => "시작",
            Status::Failed(_) => "다시 시작",
        };
        let f = font(20, true);
        let button_w = 28.0 + 20.0 + 12.0 + p.width(label, f) + 34.0;
        let button = rect(40.0, row_top, button_w, 60.0);
        p.round(
            button,
            30.0,
            Some(if running { WHITE } else { MOON_ON }),
            None,
        );
        p.run_icon(running, 40.0 + 28.0 + 10.0, row_top + 30.0);
        p.text_in(label, 40.0 + 28.0 + 20.0 + 12.0, row_top, 60.0, f, INK);
        p.hit(button, Action::Toggle);

        let line = if !model.missing.is_empty() {
            format!("아직 대답 못 하는 기능 {}개", model.missing.len())
        } else if model.log.is_empty() {
            "아직 실행해 보지 않았어요".to_string()
        } else {
            "모든 기능에 대답했어요".to_string()
        };
        let f = font(16, false);
        let (x, width) = (40.0 + button_w + 24.0, p.width(&line, f));
        p.text_in(&line, x, row_top + 8.0, 44.0, f, WHITE);
        p.line(
            (x, row_top + 8.0 + 37.0),
            (x + width, row_top + 8.0 + 37.0),
            WHITE,
            1.0,
        );
        p.hit(
            rect(x, row_top + 8.0, width, 44.0),
            Action::Open(Panel::Missing),
        );
    }

    let name_top = row_top - 14.0 - title_px * 1.15;
    let name = current.map_or("앱을 넣어 보세요", |card| card.name.as_str());
    // 이름이 길면 창에 들어가게 줄인다.
    let mut f = font(title_px as i32, true);
    while f.px > 28 && p.width(name, f) > w - 80.0 {
        f.px -= 4;
    }
    p.text_in(name, 40.0, name_top, title_px * 1.15, f, WHITE);
    let (text, color) = status_text(current, false);
    p.text_in(&text, 40.0, name_top - 26.0, 26.0, font(17, true), color);
}

/// 큰 창의 앱 타일.
fn tile(p: &mut Painter, card: &Card, area: Rect, selected: bool) {
    let (base, band, light) = tint(&card.package);
    p.round(area, 16.0, Some(base), None);
    p.scene.shapes.push(Shape::RoundRect {
        rect: rect(area.x, area.y + 65.0, area.w, area.h - 65.0),
        radii: [0.0, 0.0, 16.0, 16.0],
        fill: Some(band),
        stroke: None,
    });
    match &card.icon {
        Some(picture) => p.scene.shapes.push(Shape::Picture {
            rect: rect(area.x + (area.w - 48.0) / 2.0, area.y + 9.0, 48.0, 48.0),
            picture: picture.clone(),
        }),
        None => {
            let letter = initial(&card.name);
            let f = font(36, true);
            let width = p.width(&letter, f);
            p.text_in(
                &letter,
                area.x + (area.w - width) / 2.0,
                area.y + 6.0,
                56.0,
                f,
                light,
            );
        }
    }
    let f = font(15, true);
    let mut name = card.name.clone();
    while name.chars().count() > 1 && p.width(&name, f) > area.w - 24.0 {
        name.pop();
    }
    p.text_in(&name, area.x + 12.0, area.y + 68.0, 34.0, f, WHITE);
    if matches!(card.status, Status::Running) {
        p.scene.shapes.push(Shape::Circle {
            cx: area.x + area.w - 18.0,
            cy: area.y + 18.0,
            r: 5.0,
            fill: Some(MOON_ON),
            stroke: None,
        });
    }
    if selected {
        p.round(
            rect(area.x + 1.5, area.y + 1.5, area.w - 3.0, area.h - 3.0),
            14.5,
            None,
            Some(Stroke {
                color: MOON_ON,
                width: 3.0,
                dashed: false,
            }),
        );
    }
}

fn add_tile(p: &mut Painter, area: Rect) {
    p.round(
        rect(area.x + 1.0, area.y + 1.0, area.w - 2.0, area.h - 2.0),
        15.0,
        None,
        Some(Stroke {
            color: DASH,
            width: 2.0,
            dashed: true,
        }),
    );
    let f = font(16, true);
    let width = 18.0 + 8.0 + p.width("앱 넣기", f);
    let x = area.x + (area.w - width) / 2.0;
    p.plus(x + 9.0, area.y + area.h / 2.0, 6.0, 2.4);
    p.text_in("앱 넣기", x + 26.0, area.y, area.h, f, WHITE);
    p.hit(area, Action::AddApp);
}

/// 큰 창 오른쪽의 자세히 보기 칸.
fn side_panel(p: &mut Painter, model: &Model, open: Panel, w: f32, h: f32) {
    let width = PANEL_WIDTH.min(w);
    let left = w - width;
    let (x, inner) = (left + 28.0, width - 56.0);
    p.round(rect(left, 0.0, width, h), 0.0, Some(PANEL), None);

    let mut tab_x = x;
    for (label, panel) in [
        ("기록", Panel::Log),
        ("빠진 기능", Panel::Missing),
        ("설정", Panel::Settings),
    ] {
        let f = font(16, true);
        let tab_w = p.width(label, f);
        let on = panel == open;
        p.text_in(label, tab_x, 20.0, 44.0, f, if on { WHITE } else { DIM });
        if on {
            p.line((tab_x, 62.5), (tab_x + tab_w, 62.5), MOON_ON, 3.0);
        }
        p.hit(rect(tab_x, 20.0, tab_w, 44.0), Action::Open(panel));
        tab_x += tab_w + 20.0;
    }
    let close = rect(w - 28.0 - 32.0, 20.0, 44.0, 44.0);
    let (cx, cy) = (close.x + 22.0, close.y + 22.0);
    p.line((cx - 6.0, cy - 6.0), (cx + 6.0, cy + 6.0), WHITE, 2.4);
    p.line((cx + 6.0, cy - 6.0), (cx - 6.0, cy + 6.0), WHITE, 2.4);
    p.hit(close, Action::ClosePanel);

    let top = 80.0;
    match open {
        Panel::Log => log_panel(p, model, x, top, inner, h),
        Panel::Missing => missing_panel(p, model, x, top, inner),
        Panel::Settings => settings_panel(p, model, x, top, inner),
    }
    // 칸의 빈 곳을 눌러도 뒤의 타일이 눌리지 않게 한다.
    p.hit(rect(left, 0.0, width, h), Action::Nothing);
}

fn log_panel(p: &mut Painter, model: &Model, x: f32, top: f32, inner: f32, h: f32) {
    if model.log.is_empty() {
        let text = "아직 기록이 없어요. 앱을 시작하면 여기에 쌓여요.";
        p.paragraph(text, x, top, inner, font(16, false), 0xFFC3CCEF);
        return;
    }
    let f = mono(13);
    let time_w = model
        .log
        .iter()
        .map(|line| p.width(&line.time, f))
        .fold(0.0, f32::max);
    // 줄마다 높이를 잰 뒤, 칸에 들어가는 만큼 마지막 것부터 보여 준다.
    let wrapped: Vec<Vec<String>> = model
        .log
        .iter()
        .map(|line| p.wrap(&line.text, f, inner - time_w - 14.0))
        .collect();
    let height = |lines: &Vec<String>| lines.len() as f32 * 20.0 + 14.0;
    let mut first = wrapped.len();
    let mut used = 0.0;
    while first > 0 && used + height(&wrapped[first - 1]) <= h - top - 28.0 {
        first -= 1;
        used += height(&wrapped[first]);
    }
    let mut y = top;
    for (line, rows) in model.log.iter().zip(&wrapped).skip(first) {
        let color = if line.kind == Kind::Info { WHITE } else { WARN };
        p.text_in(&line.time, x, y + 7.0, 20.0, f, DIM);
        for (i, row) in rows.iter().enumerate() {
            let row_y = y + 7.0 + i as f32 * 20.0;
            p.text_in(row, x + time_w + 14.0, row_y, 20.0, f, color);
        }
        y += height(rows);
    }
}

fn missing_panel(p: &mut Painter, model: &Model, x: f32, top: f32, inner: f32) {
    if model.missing.is_empty() {
        let text = if model.log.is_empty() {
            "앱을 실행해 보면 메아리가 대답하지 못한 기능이 여기에 나와요."
        } else {
            "이 앱이 부른 기능에는 모두 대답했어요."
        };
        p.paragraph(text, x, top, inner, font(17, false), WHITE);
        return;
    }
    let text = "앱이 불렀는데 메아리가 아직 대답하지 못해요.";
    let mut y = top + p.paragraph(text, x, top, inner, font(16, false), 0xFFC3CCEF) + 12.0;
    for (function, owner, count) in &model.missing {
        p.line((x, y), (x + inner, y), RULE, 1.0);
        let count = format!("{count}번");
        let count_w = p.width(&count, font(16, true));
        let names = inner - count_w - 16.0;
        let mut row = y + 12.0;
        row += p.paragraph(function, x, row, names, mono(15), WHITE);
        if !owner.is_empty() {
            row += p.paragraph(owner, x, row, names, font(13, false), DIM);
        }
        let height = row + 12.0 - y;
        p.text_in(&count, x + inner - count_w, y, height, font(16, true), WARN);
        y += height;
    }
    let button = rect(x, y + 20.0, inner, 48.0);
    p.round(button, 24.0, Some(MOON_ON), None);
    let label = model.copy_label.as_deref().unwrap_or("목록 복사");
    let f = font(16, true);
    let label_w = p.width(label, f);
    p.text_in(label, x + (inner - label_w) / 2.0, button.y, 48.0, f, INK);
    p.hit(button, Action::CopyMissing);
}

fn settings_panel(p: &mut Painter, model: &Model, x: f32, top: f32, inner: f32) {
    let label = font(16, true);
    let outline = Some(Stroke {
        color: 0xFF6B79B5,
        width: 1.5,
        dashed: false,
    });
    let mut y = top;

    // 창 크기: 누를 때마다 다음 것으로 바뀐다.
    p.text_in("앱 창 크기", x, y, 24.0, label, WHITE);
    let choice = rect(x, y + 32.0, inner, 48.0);
    p.round(choice, 12.0, Some(SKY), outline);
    p.text_in(
        &model.size_label,
        x + 12.0,
        choice.y,
        48.0,
        font(16, false),
        WHITE,
    );
    let (ax, ay) = (x + inner - 22.0, choice.y + 24.0);
    p.line((ax - 5.0, ay - 2.5), (ax, ay + 2.5), WHITE, 2.0);
    p.line((ax, ay + 2.5), (ax + 5.0, ay - 2.5), WHITE, 2.0);
    p.hit(choice, Action::CycleSize);
    y += 32.0 + 48.0 + 6.0;
    y += p.paragraph(
        "다음에 시작하는 앱부터 이 크기로 떠요",
        x,
        y,
        inner,
        font(14, false),
        DIM,
    ) + 20.0;

    // .apk 더블클릭.
    if let Some(on) = model.associated {
        let row = rect(x, y, inner, 52.0);
        let check = rect(x, y + 4.0, 22.0, 22.0);
        if on {
            p.round(check, 5.0, Some(MOON_ON), None);
            p.line((x + 5.5, y + 15.5), (x + 9.5, y + 19.5), INK, 2.4);
            p.line((x + 9.5, y + 19.5), (x + 16.5, y + 10.5), INK, 2.4);
        } else {
            p.round(
                rect(check.x + 0.75, check.y + 0.75, 20.5, 20.5),
                4.5,
                None,
                outline,
            );
        }
        p.text_in(
            ".apk 파일을 더블클릭하면 열기",
            x + 34.0,
            y,
            30.0,
            font(16, false),
            WHITE,
        );
        let note = if on {
            "메아리로 열려요"
        } else {
            "지금은 연결되어 있지 않아요"
        };
        p.text_in(note, x + 34.0, y + 28.0, 22.0, font(14, false), DIM);
        p.hit(row, Action::ToggleAssociation);
        y += 52.0 + 24.0;
    }

    // 고른 앱에 대한 것.
    let Some(card) = model.apps.get(model.selected) else {
        return;
    };
    p.line((x, y), (x + inner, y), RULE, 1.0);
    y += 20.0;
    y += p.paragraph(&card.name, x, y, inner, label, WHITE);
    y += p.paragraph(&card.package, x, y, inner, mono(13), DIM) + 14.0;
    // 시작 메뉴에 넣기.
    if let Some(on) = model.pinned {
        let row = rect(x, y, inner, 30.0);
        let check = rect(x, y + 4.0, 22.0, 22.0);
        if on {
            p.round(check, 5.0, Some(MOON_ON), None);
            p.line((x + 5.5, y + 15.5), (x + 9.5, y + 19.5), INK, 2.4);
            p.line((x + 9.5, y + 19.5), (x + 16.5, y + 10.5), INK, 2.4);
        } else {
            p.round(
                rect(check.x + 0.75, check.y + 0.75, 20.5, 20.5),
                4.5,
                None,
                outline,
            );
        }
        p.text_in(
            "시작 메뉴에 넣기",
            x + 34.0,
            y,
            30.0,
            font(16, false),
            WHITE,
        );
        p.hit(row, Action::TogglePin);
        y += 30.0 + 14.0;
    }
    let f = font(16, true);
    if model.has_data {
        let button = rect(x, y, inner, 48.0);
        p.round(button, 24.0, None, outline);
        let width = p.width("저장 폴더 열기", f);
        p.text_in(
            "저장 폴더 열기",
            x + (inner - width) / 2.0,
            y,
            48.0,
            f,
            WHITE,
        );
        p.hit(button, Action::OpenFolder);
    } else {
        p.text_in(
            "이 앱이 저장한 파일은 아직 없어요",
            x,
            y,
            48.0,
            font(14, false),
            DIM,
        );
    }
    y += 48.0 + 12.0;
    let button = rect(x, y, inner, 48.0);
    p.round(
        button,
        24.0,
        None,
        Some(Stroke {
            color: WARN,
            width: 1.5,
            dashed: false,
        }),
    );
    let width = p.width("목록에서 빼기", f);
    p.text_in("목록에서 빼기", x + (inner - width) / 2.0, y, 48.0, f, WARN);
    p.hit(button, Action::Remove);
}

fn small(p: &mut Painter, model: &Model, w: f32, h: f32) {
    small_hills(p, w, h);
    p.text_in("메아리", 24.0, 16.0, 44.0, font(17, true), WHITE);
    let width = p.width("크게 보기", font(16, true));
    p.text_button("크게 보기", w - 24.0 - width, 16.0, 0.0, Action::Large);

    // 앱을 세 줄로 나란히.
    let columns = 3;
    let cell_w = (w - 48.0 - 24.0) / columns as f32;
    let (icon, cell_h) = (84.0, 84.0 + 12.0 + 22.0);
    let max_rows = (((h - 84.0 - 104.0 + 28.0) / (cell_h + 28.0)).floor() as usize).max(1);
    let shown = model.apps.len().min(columns * max_rows - 1);
    for slot in 0..=shown {
        let cell_x = 24.0 + (slot % columns) as f32 * (cell_w + 12.0);
        let cell_y = 84.0 + (slot / columns) as f32 * (cell_h + 28.0);
        let area = rect(cell_x + (cell_w - icon) / 2.0, cell_y, icon, icon);
        let f = font(15, true);
        let name = if slot == shown {
            p.round(
                rect(area.x + 1.5, area.y + 1.5, 81.0, 81.0),
                23.0,
                None,
                Some(Stroke {
                    color: DASH,
                    width: 2.5,
                    dashed: true,
                }),
            );
            p.plus(area.x + 42.0, area.y + 42.0, 12.0, 4.0);
            p.hit(rect(cell_x, cell_y, cell_w, cell_h), Action::AddApp);
            "앱 넣기".to_string()
        } else {
            let card = &model.apps[slot];
            let (base, _, light) = tint(&card.package);
            if slot == model.selected {
                p.round(
                    rect(area.x - 5.5, area.y - 5.5, 95.0, 95.0),
                    29.5,
                    None,
                    Some(Stroke {
                        color: MOON_ON,
                        width: 3.0,
                        dashed: false,
                    }),
                );
            }
            p.round(area, 24.0, Some(base), None);
            match &card.icon {
                Some(picture) => {
                    let inset = (icon * 0.16).round();
                    p.scene.shapes.push(Shape::Picture {
                        rect: rect(
                            area.x + inset,
                            area.y + inset,
                            icon - 2.0 * inset,
                            icon - 2.0 * inset,
                        ),
                        picture: picture.clone(),
                    });
                }
                None => {
                    let letter = initial(&card.name);
                    let big = font(40, true);
                    let letter_w = p.width(&letter, big);
                    p.text_in(
                        &letter,
                        area.x + (icon - letter_w) / 2.0,
                        area.y,
                        icon,
                        big,
                        light,
                    );
                }
            }
            p.hit(rect(cell_x, cell_y, cell_w, cell_h), Action::Select(slot));
            let mut name = card.name.clone();
            while name.chars().count() > 1 && p.width(&name, f) > cell_w {
                name.pop();
            }
            name
        };
        let name_w = p.width(&name, f);
        p.text_in(
            &name,
            cell_x + (cell_w - name_w) / 2.0,
            cell_y + 96.0,
            22.0,
            f,
            WHITE,
        );
    }

    // 아래: 고른 앱과 시작 버튼.
    let current = model.apps.get(model.selected);
    let (text, color) = status_text(current, true);
    let name = current.map_or("앱을 넣어 보세요", |card| card.name.as_str());
    let text_w = w - 48.0 - if current.is_some() { 76.0 } else { 0.0 };
    let lines = p.wrap(&text, font(15, false), text_w);
    let block = 29.0 + lines.len() as f32 * 22.0;
    let top = h - 24.0 - block.max(60.0) + (block.max(60.0) - block) / 2.0;
    let mut title = name.to_string();
    while title.chars().count() > 1 && p.width(&title, font(22, true)) > text_w {
        title.pop();
    }
    p.text_in(&title, 24.0, top, 29.0, font(22, true), WHITE);
    for (i, line) in lines.iter().enumerate() {
        p.text_in(
            line,
            24.0,
            top + 29.0 + i as f32 * 22.0,
            22.0,
            font(15, false),
            color,
        );
    }
    if let Some(card) = current {
        let running = card.status == Status::Running;
        let (cx, cy) = (w - 24.0 - 30.0, h - 24.0 - 30.0);
        p.scene.shapes.push(Shape::Circle {
            cx,
            cy,
            r: 30.0,
            fill: Some(if running { WHITE } else { MOON_ON }),
            stroke: None,
        });
        p.run_icon(running, cx + if running { 0.0 } else { 1.0 }, cy);
        p.hit(rect(cx - 30.0, cy - 30.0, 60.0, 60.0), Action::Toggle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, package: &str, status: Status) -> Card {
        Card {
            name: name.into(),
            package: package.into(),
            status,
            icon: None,
        }
    }

    fn model() -> Model {
        Model {
            apps: vec![
                card("벽돌깨기", "dev.meari.brick", Status::Running),
                card("안녕", "dev.meari.hello", Status::Off),
                card(
                    "메모장",
                    "dev.meari.memo",
                    Status::Failed(Some("EditText".into())),
                ),
            ],
            size_label: "기본 480 × 360".into(),
            associated: Some(false),
            ..Model::default()
        }
    }

    fn scene(model: &Model) -> Scene {
        let (w, h) = if model.small { SMALL_SIZE } else { LARGE_SIZE };
        build(model, w, h, &mut RoughMeasure)
    }

    /// 누를 자리의 가운데를 누르면 그 일이 일어나는가.
    fn press(scene: &Scene, action: Action) -> Option<Action> {
        let (x, y) = scene.area_of(action)?.center();
        scene.action_at(x, y)
    }

    #[test]
    fn large_window_shows_the_selected_app() {
        let scene = scene(&model());
        let texts = scene.texts();
        for expected in [
            "메아리 플레이어",
            "실행 중",
            "벽돌깨기",
            "끄기",
            "앱 넣기",
            "작은 창으로",
        ] {
            assert!(texts.contains(&expected), "{expected} 없음: {texts:?}");
        }
        for action in [
            Action::Toggle,
            Action::Select(1),
            Action::Select(2),
            Action::AddApp,
            Action::Open(Panel::Log),
            Action::Open(Panel::Missing),
            Action::Open(Panel::Settings),
            Action::Small,
        ] {
            assert_eq!(press(&scene, action), Some(action));
        }
        assert_eq!(scene.action_at(600, 150), None);
    }

    #[test]
    fn the_moon_rings_only_while_the_app_runs() {
        let rings = |scene: &Scene| {
            scene
                .shapes
                .iter()
                .filter(|s| matches!(s, Shape::Circle { fill: None, .. }))
                .count()
        };
        let mut model = model();
        assert_eq!(rings(&scene(&model)), 4);
        model.selected = 1;
        let off = scene(&model);
        assert_eq!(rings(&off), 0);
        assert!(off.texts().contains(&"꺼져 있음"));
        assert!(off.texts().contains(&"시작"));
        model.selected = 2;
        let failed = scene(&model);
        assert!(failed.texts().contains(&"켜지지 않음"));
        assert!(failed.texts().contains(&"다시 시작"));
    }

    #[test]
    fn the_side_panel_covers_what_is_behind_it() {
        let mut model = model();
        model.selected = 2;
        model.panel = Some(Panel::Missing);
        model.missing = vec![(
            "EditText.<init>".into(),
            "android.widget.EditText".into(),
            1,
        )];
        let scene = scene(&model);
        let texts = scene.texts();
        assert!(texts.contains(&"EditText.<init>"), "{texts:?}");
        assert!(texts.contains(&"1번"));
        assert_eq!(
            press(&scene, Action::CopyMissing),
            Some(Action::CopyMissing)
        );
        assert_eq!(press(&scene, Action::ClosePanel), Some(Action::ClosePanel));
        // 칸의 빈 곳은 아무 일도 하지 않는다.
        assert_eq!(scene.action_at(LARGE_SIZE.0 - 100, LARGE_SIZE.1 - 30), None);

        model.panel = Some(Panel::Settings);
        let scene = self::scene(&model);
        for action in [Action::CycleSize, Action::ToggleAssociation, Action::Remove] {
            assert_eq!(press(&scene, action), Some(action));
        }
        // 저장한 파일이 없으면 폴더 열기 버튼이 없다.
        assert_eq!(scene.area_of(Action::OpenFolder), None);
    }

    #[test]
    fn small_window_says_why_an_app_did_not_start() {
        let mut model = model();
        model.small = true;
        model.selected = 2;
        let scene = scene(&model);
        let texts = scene.texts().join(" ");
        assert!(texts.contains("EditText 기능이 없어서"), "{texts}");
        for action in [
            Action::Toggle,
            Action::Select(0),
            Action::AddApp,
            Action::Large,
        ] {
            assert_eq!(press(&scene, action), Some(action));
        }
    }

    #[test]
    fn an_empty_list_invites_adding_an_app() {
        for small in [false, true] {
            let model = Model {
                small,
                ..Model::default()
            };
            let scene = scene(&model);
            assert!(scene.texts().contains(&"앱을 넣어 보세요"));
            assert_eq!(scene.area_of(Action::Toggle), None);
            assert_eq!(press(&scene, Action::AddApp), Some(Action::AddApp));
        }
    }

    #[test]
    fn many_apps_and_tiny_windows_do_not_break_the_layout() {
        let mut model = model();
        for i in 0..40 {
            model
                .apps
                .push(card(&format!("앱 {i}"), &format!("a.b{i}"), Status::Off));
        }
        model.panel = Some(Panel::Log);
        for (w, h) in [(1120, 700), (300, 200), (1, 1), (3000, 2000)] {
            for small in [false, true] {
                model.small = small;
                let scene = build(&model, w, h, &mut RoughMeasure);
                assert!(!scene.shapes.is_empty());
            }
        }
    }
}
