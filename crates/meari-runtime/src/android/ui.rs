//! 뷰 트리의 배치, 그리기, 클릭 전달.
//!
//! 안드로이드의 측정·배치 규칙을 아주 단순하게 줄인 것이다:
//! - 화면의 뿌리 뷰는 창 전체를 차지한다.
//! - 세로 LinearLayout의 자식은 너비가 부모만큼, 높이는 내용만큼.
//! - 가로 LinearLayout의 자식은 너비와 높이 모두 내용만큼.

use super::{view, view_mut, Parent, Widget};
use crate::canvas::{Canvas, Color, Rect, Size};
use crate::{ErrorKind, ObjRef, Result, Runtime, Value};

/// 글자 높이(픽셀).
const FONT_PX: i32 = 18;
/// TextView의 글자 둘레 여백.
const TEXT_PADDING: (i32, i32) = (4, 4);
/// Button의 글자 둘레 여백 (가로, 세로).
const BUTTON_PADDING: (i32, i32) = (16, 10);
/// Button의 바탕이 자기 자리 안쪽으로 들어가는 정도.
const BUTTON_INSET: i32 = 2;
const BUTTON_COLOR: Color = Color(0xE0E0E0);
/// 뷰가 이보다 깊게 중첩되면 오류로 멈춘다 (Rust 스택 보호).
const MAX_DEPTH: usize = 256;

fn too_deep() -> crate::Error {
    ErrorKind::Unsupported("뷰가 너무 깊게 중첩되어 있습니다".into()).into()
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
    canvas.fill_rect(window, Color::WHITE);
    place(runtime, canvas, root, window, 0)?;
    draw(runtime, canvas, root, 0)
}

/// 뷰가 내용을 담는 데 필요한 크기.
fn measure(
    runtime: &Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    depth: usize,
) -> Result<Size> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    Ok(match &view(runtime, object)?.widget {
        Widget::Plain => Size::default(),
        Widget::Text { text, button } => {
            let text_size = canvas.text_size(text, FONT_PX);
            let (pad_x, pad_y) = if *button {
                BUTTON_PADDING
            } else {
                TEXT_PADDING
            };
            Size {
                width: text_size.width + 2 * pad_x,
                height: text_size.height + 2 * pad_y,
            }
        }
        Widget::Linear { vertical, children } => {
            let mut total = Size::default();
            for &child in children {
                let size = measure(runtime, canvas, child, depth + 1)?;
                if *vertical {
                    total.width = total.width.max(size.width);
                    total.height += size.height;
                } else {
                    total.width += size.width;
                    total.height = total.height.max(size.height);
                }
            }
            total
        }
    })
}

/// 뷰에 자리를 주고, 그 안에 자식들의 자리를 정한다.
fn place(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    frame: Rect,
    depth: usize,
) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view_mut(runtime, object)?;
    data.frame = frame;
    let Widget::Linear { vertical, children } = &data.widget else {
        return Ok(());
    };
    let (vertical, children) = (*vertical, children.clone());
    let (mut x, mut y) = (frame.x, frame.y);
    for child in children {
        let size = measure(runtime, canvas, child, depth + 1)?;
        if vertical {
            place(
                runtime,
                canvas,
                child,
                Rect::new(x, y, frame.width, size.height),
                depth + 1,
            )?;
            y += size.height;
        } else {
            place(
                runtime,
                canvas,
                child,
                Rect::new(x, y, size.width, size.height),
                depth + 1,
            )?;
            x += size.width;
        }
    }
    Ok(())
}

fn draw(runtime: &Runtime, canvas: &mut dyn Canvas, object: ObjRef, depth: usize) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(too_deep());
    }
    let data = view(runtime, object)?;
    let frame = data.frame;
    match &data.widget {
        Widget::Plain => {}
        Widget::Text {
            text,
            button: false,
        } => {
            let (pad_x, pad_y) = TEXT_PADDING;
            canvas.draw_text(
                text,
                frame.x + pad_x,
                frame.y + pad_y,
                FONT_PX,
                Color::BLACK,
            );
        }
        Widget::Text { text, button: true } => {
            let background = Rect::new(
                frame.x + BUTTON_INSET,
                frame.y + BUTTON_INSET,
                frame.width - 2 * BUTTON_INSET,
                frame.height - 2 * BUTTON_INSET,
            );
            canvas.fill_rect(background, BUTTON_COLOR);
            // 버튼의 글자는 가운데에 놓는다.
            let size = canvas.text_size(text, FONT_PX);
            let x = frame.x + (frame.width - size.width) / 2;
            let y = frame.y + (frame.height - size.height) / 2;
            canvas.draw_text(text, x, y, FONT_PX, Color::BLACK);
        }
        Widget::Linear { children, .. } => {
            for &child in children {
                draw(runtime, canvas, child, depth + 1)?;
            }
        }
    }
    Ok(())
}

/// `(x, y)`에 있는 가장 안쪽 뷰.
fn view_at(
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
    if !data.frame.contains(x, y) {
        return Ok(None);
    }
    if let Widget::Linear { children, .. } = &data.widget {
        for &child in children {
            if let Some(found) = view_at(runtime, child, x, y, depth + 1)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(Some(object))
}

/// `(x, y)`를 클릭한다. 그 자리의 가장 안쪽 뷰부터 부모 쪽으로 올라가며 클릭
/// 처리기가 있는 첫 뷰의 `onClick`을 부른다. 처리한 뷰가 있었으면 `true`.
pub fn click(runtime: &mut Runtime, root: ObjRef, x: i32, y: i32) -> Result<bool> {
    let mut current = view_at(runtime, root, x, y, 0)?;
    while let Some(object) = current {
        let data = view(runtime, object)?;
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
