//! 입력창(EditText): 글자를 넣고 지우기, 커서, 바뀐 것 알리기, 그리기.
//!
//! 입력창은 글자를 보여 주는 뷰(`Widget::Text`)에 [`Edit`]가 붙은 것이다. 글자는 두 길로
//! 들어온다: 창이 알려 주는 "친 글자"([`type_text`]. 한글처럼 조합해서 만든 글자도 이 길로
//! 온다)와, 지우기·방향키 같은 키([`key`]). 앱이 자바 쪽에서 바꾸는 것(`setText`,
//! `getText()`로 받은 `Editable`)도 모두 [`replace`] 하나를 거치므로, 지켜보는 쪽
//! (`TextWatcher`)은 어느 길로 바뀌든 같은 알림을 받는다.
//!
//! 자리는 모두 글자(유니코드 문자) 수로 센다. 자바의 자리는 UTF-16 단위이므로 BMP 밖의
//! 글자(이모지 등)가 든 글에서는 자바 쪽에서 본 자리와 어긋난다.

use super::ui;
use super::{view, view_mut, Edit, Widget};
use crate::canvas::{Canvas, Color, Rect};
use crate::{ObjRef, Result, Runtime, Value};

pub(crate) const EDITABLE_IMPL: &str = "Ldev/meari/android/EditableText;";
pub(crate) const ON_EDITOR_ACTION_LISTENER: &str =
    "Landroid/widget/TextView$OnEditorActionListener;";

const KEYCODE_DPAD_LEFT: i32 = 21;
const KEYCODE_DPAD_RIGHT: i32 = 22;
const KEYCODE_ENTER: i32 = 66;
const KEYCODE_DEL: i32 = 67;
const KEYCODE_FORWARD_DEL: i32 = 112;
const KEYCODE_MOVE_HOME: i32 = 122;
const KEYCODE_MOVE_END: i32 = 123;

/// `InputType`: 아래 네 비트가 종류, 그 위가 세부.
const TYPE_MASK_CLASS: i32 = 0x0f;
const TYPE_CLASS_TEXT: i32 = 1;
const TYPE_CLASS_NUMBER: i32 = 2;
const TYPE_CLASS_PHONE: i32 = 3;
const TYPE_MASK_VARIATION: i32 = 0xff0;
const TYPE_NUMBER_FLAG_SIGNED: i32 = 0x1000;
const TYPE_NUMBER_FLAG_DECIMAL: i32 = 0x2000;
pub(crate) const TYPE_TEXT_FLAG_MULTI_LINE: i32 = 0x2_0000;
const TYPE_TEXT_VARIATION_PASSWORD: i32 = 0x80;
const TYPE_TEXT_VARIATION_WEB_PASSWORD: i32 = 0xe0;
const TYPE_NUMBER_VARIATION_PASSWORD: i32 = 0x10;

/// 커서의 너비와, 커서가 글자 옆에 붙지 않게 두는 틈.
const CARET_WIDTH: i32 = 2;

/// 입력창의 글자와 상태. 입력창이 아니면 `None`.
fn state(runtime: &Runtime, object: ObjRef) -> Result<Option<(&str, &Edit)>> {
    Ok(match &view(runtime, object)?.widget {
        Widget::Text {
            text,
            edit: Some(edit),
            ..
        } => Some((text, edit)),
        _ => None,
    })
}

pub(crate) fn is_edit(runtime: &Runtime, object: ObjRef) -> bool {
    matches!(state(runtime, object), Ok(Some(_)))
}

fn edit_mut(runtime: &mut Runtime, object: ObjRef) -> Result<Option<&mut Edit>> {
    Ok(match &mut view_mut(runtime, object)?.widget {
        Widget::Text {
            edit: Some(edit), ..
        } => Some(edit),
        _ => None,
    })
}

/// 글자 수.
pub(crate) fn length(runtime: &Runtime, object: ObjRef) -> Result<usize> {
    Ok(match &view(runtime, object)?.widget {
        Widget::Text { text, .. } => text.chars().count(),
        _ => 0,
    })
}

/// 커서를 옮긴다 (글자 수를 넘으면 끝에 둔다).
pub(crate) fn set_cursor(runtime: &mut Runtime, object: ObjRef, cursor: usize) -> Result<()> {
    let end = length(runtime, object)?;
    if let Some(edit) = edit_mut(runtime, object)? {
        edit.cursor = cursor.min(end);
        edit.pending_tap = None;
        runtime.request_redraw();
    }
    Ok(())
}

/// 자바가 세는 자리(UTF-16 단위)를 글자 수로 센 자리로. 글의 범위 밖이면 `None`.
/// 글자 하나를 이루는 두 단위의 가운데를 가리키면 그 글자의 앞이다.
pub(crate) fn char_index(text: &str, index: i32) -> Option<usize> {
    let wanted = usize::try_from(index).ok()?;
    let mut units = 0;
    for (count, letter) in text.chars().enumerate() {
        if wanted < units + letter.len_utf16() {
            return Some(count);
        }
        units += letter.len_utf16();
    }
    (wanted == units).then(|| text.chars().count())
}

/// 비밀번호처럼 가려서 보여 주는 입력창인가.
fn is_password(input_type: i32) -> bool {
    let variation = input_type & TYPE_MASK_VARIATION;
    match input_type & TYPE_MASK_CLASS {
        TYPE_CLASS_TEXT => {
            variation == TYPE_TEXT_VARIATION_PASSWORD
                || variation == TYPE_TEXT_VARIATION_WEB_PASSWORD
        }
        TYPE_CLASS_NUMBER => variation == TYPE_NUMBER_VARIATION_PASSWORD,
        _ => false,
    }
}

/// 이 입력창에 넣을 수 있는 글자인가 (숫자만 받는 입력창 등).
fn accepts(input_type: i32, letter: char) -> bool {
    match input_type & TYPE_MASK_CLASS {
        TYPE_CLASS_NUMBER => {
            letter.is_ascii_digit()
                || (letter == '-' && input_type & TYPE_NUMBER_FLAG_SIGNED != 0)
                || (letter == '.' && input_type & TYPE_NUMBER_FLAG_DECIMAL != 0)
        }
        TYPE_CLASS_PHONE => letter.is_ascii_digit() || "+-()*#,;. /N".contains(letter),
        _ => true,
    }
}

/// `getText()`가 돌려주는 것: 이 입력창의 글자를 보고 고치는 `Editable`.
pub(crate) fn editable(runtime: &mut Runtime, object: ObjRef) -> Result<ObjRef> {
    let class = runtime.find_class(EDITABLE_IMPL)?;
    let editable = runtime.new_object(class)?;
    runtime.call(
        EDITABLE_IMPL,
        "<init>(Landroid/widget/TextView;)V",
        &[editable.into(), object.into()],
    )?;
    Ok(editable)
}

/// 글자의 `start..end`(글자 수로 센 자리)를 `new`로 바꾼다. 입력창의 글자가 바뀌는 길은
/// 모두 여기를 거친다. 커서는 넣은 글자 뒤에 놓이고, `home`이면 맨 앞에 놓인다
/// (`setText`가 그렇다). 지켜보는 쪽(`TextWatcher`)에게 바뀌기 전과 뒤에 알린다.
pub(crate) fn replace(
    runtime: &mut Runtime,
    object: ObjRef,
    start: usize,
    end: usize,
    new: &str,
    home: bool,
) -> Result<()> {
    let Some((text, edit)) = state(runtime, object)? else {
        return Ok(());
    };
    let letters: Vec<char> = text.chars().collect();
    let end = end.min(letters.len());
    let start = start.min(end);
    let mut added: Vec<char> = new.chars().collect();
    if edit.single_line {
        // 한 줄짜리에는 줄바꿈이 들어가지 않는다.
        for letter in &mut added {
            if *letter == '\n' || *letter == '\r' {
                *letter = ' ';
            }
        }
    }
    if let Some(max) = edit.max_length {
        let kept = letters.len() - (end - start);
        added.truncate(max.saturating_sub(kept));
    }
    if start == end && added.is_empty() {
        return Ok(());
    }
    let watchers = edit.watchers.clone();
    let old = text.to_string();
    let mut result: String = letters[..start].iter().collect();
    result.extend(&added);
    result.extend(&letters[end..]);
    let numbers = [
        Value::Int(start as i32),
        Value::Int((end - start) as i32),
        Value::Int(added.len() as i32),
    ];

    if !watchers.is_empty() {
        let old = runtime.new_string(&old)?;
        for &watcher in &watchers {
            let key = "beforeTextChanged(Ljava/lang/CharSequence;III)V";
            let args = [old.into(), numbers[0], numbers[1], numbers[2]];
            runtime.call_virtual(watcher, key, &args)?;
        }
    }
    if let Widget::Text {
        text,
        edit: Some(edit),
        ..
    } = &mut view_mut(runtime, object)?.widget
    {
        *text = result.clone();
        edit.cursor = if home { 0 } else { start + added.len() };
        // 글자가 바뀌었으니, 아직 옮기지 못한 "누른 자리"는 옛 글의 것이다.
        edit.pending_tap = None;
    }
    runtime.request_redraw();
    if !watchers.is_empty() {
        let new = runtime.new_string(&result)?;
        for &watcher in &watchers {
            let key = "onTextChanged(Ljava/lang/CharSequence;III)V";
            let args = [new.into(), numbers[0], numbers[1], numbers[2]];
            runtime.call_virtual(watcher, key, &args)?;
        }
        let editable = editable(runtime, object)?;
        for &watcher in &watchers {
            let key = "afterTextChanged(Landroid/text/Editable;)V";
            runtime.call_virtual(watcher, key, &[editable.into()])?;
        }
    }
    Ok(())
}

/// 친 글자를 커서 자리에 넣는다. 이 입력창이 받지 않는 글자(숫자 입력창의 문자 등)와
/// 제어 문자는 버린다. 받은 것이 있으면 `true`.
pub(crate) fn type_text(runtime: &mut Runtime, object: ObjRef, typed: &str) -> Result<bool> {
    let Some((_, edit)) = state(runtime, object)? else {
        return Ok(false);
    };
    if !view(runtime, object)?.enabled {
        return Ok(false);
    }
    let (input_type, cursor) = (edit.input_type, edit.cursor);
    let accepted: String = typed
        .chars()
        .filter(|&letter| !letter.is_control() && accepts(input_type, letter))
        .collect();
    if accepted.is_empty() {
        return Ok(false);
    }
    replace(runtime, object, cursor, cursor, &accepted, false)?;
    Ok(true)
}

/// 클립보드의 글자를 커서 자리에 붙여 넣는다 (Ctrl+V). 여러 줄 입력창은 줄 바꿈을 그대로
/// 두고, 한 줄짜리는 빈칸으로 바꾼다. 넣은 것이 있으면 `true`.
pub(crate) fn paste(runtime: &mut Runtime, object: ObjRef) -> Result<bool> {
    let Some((_, edit)) = state(runtime, object)? else {
        return Ok(false);
    };
    if !view(runtime, object)?.enabled {
        return Ok(false);
    }
    let (input_type, cursor, single_line) = (edit.input_type, edit.cursor, edit.single_line);
    let Some(text) = runtime.clipboard.text() else {
        return Ok(false);
    };
    let accepted: String = text
        .replace("\r\n", "\n")
        .chars()
        .map(|letter| match letter {
            '\n' | '\r' | '\t' if single_line => ' ',
            '\r' => '\n',
            other => other,
        })
        .filter(|&letter| (letter == '\n' || !letter.is_control()) && accepts(input_type, letter))
        .collect();
    if accepted.is_empty() {
        return Ok(false);
    }
    replace(runtime, object, cursor, cursor, &accepted, false)?;
    Ok(true)
}

/// 입력창의 글자를 클립보드에 담는다 (Ctrl+C). 글자를 골라 두는 기능이 없어서 입력창의
/// 글 전체다. 비밀번호 입력창과 빈 입력창은 담지 않는다. 담았으면 `true`.
pub(crate) fn copy(runtime: &mut Runtime, object: ObjRef) -> Result<bool> {
    let Some((text, edit)) = state(runtime, object)? else {
        return Ok(false);
    };
    if text.is_empty() || is_password(edit.input_type) {
        return Ok(false);
    }
    let text = text.to_string();
    runtime.clipboard.set_text(&text);
    Ok(true)
}

/// 입력창이 스스로 처리하는 키: 지우기, 커서 옮기기, Enter. 처리했으면 `true`.
pub(crate) fn key(runtime: &mut Runtime, object: ObjRef, code: i32, event: Value) -> Result<bool> {
    let Some((text, edit)) = state(runtime, object)? else {
        return Ok(false);
    };
    if !view(runtime, object)?.enabled {
        return Ok(false);
    }
    let (cursor, end) = (edit.cursor, text.chars().count());
    match code {
        KEYCODE_DEL if cursor > 0 => replace(runtime, object, cursor - 1, cursor, "", false)?,
        KEYCODE_FORWARD_DEL if cursor < end => {
            replace(runtime, object, cursor, cursor + 1, "", false)?
        }
        KEYCODE_DEL | KEYCODE_FORWARD_DEL => {}
        KEYCODE_DPAD_LEFT => set_cursor(runtime, object, cursor.saturating_sub(1))?,
        KEYCODE_DPAD_RIGHT => set_cursor(runtime, object, cursor + 1)?,
        KEYCODE_MOVE_HOME => set_cursor(runtime, object, 0)?,
        KEYCODE_MOVE_END => set_cursor(runtime, object, end)?,
        KEYCODE_ENTER => {
            let (listener, action, single_line) =
                (edit.on_action, edit.ime_action, edit.single_line);
            // 앱이 Enter를 기다리고 있으면 먼저 알린다 (검색, 보내기 등).
            if let Some(listener) = listener {
                let key = "onEditorAction(Landroid/widget/TextView;ILandroid/view/KeyEvent;)Z";
                let args = [object.into(), Value::Int(action), event];
                let handled = runtime.call_virtual(listener, key, &args)?;
                if matches!(handled, Some(Value::Int(flag)) if flag != 0) {
                    return Ok(true);
                }
            }
            if !single_line {
                replace(runtime, object, cursor, cursor, "\n", false)?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// `(x, y)`를 눌렀다 뗐다: 그 자리의 맨 위가 입력창이면 초점을 주고, 다음에 그릴 때 누른
/// 자리로 커서를 옮긴다. 입력창이 받았으면 `true`.
pub(crate) fn tap(runtime: &mut Runtime, root: ObjRef, x: i32, y: i32) -> Result<bool> {
    for object in ui::views_at(runtime, root, x, y)? {
        let data = view(runtime, object)?;
        if is_edit(runtime, object) {
            if !data.enabled {
                return Ok(false);
            }
            runtime.set_focused_view(Some(object));
            if let Some(edit) = edit_mut(runtime, object)? {
                edit.pending_tap = Some((x, y));
            }
            runtime.request_redraw();
            return Ok(true);
        }
        // 위에 놓인 누를 수 있는 뷰가 먼저다.
        if data.takes_click() {
            return Ok(false);
        }
    }
    Ok(false)
}

/// 화면에 보여 줄 글자: 비밀번호는 가리고, 비어 있으면 안내 글(hint)이다.
pub(crate) fn shown(text: &str, edit: &Edit) -> String {
    if text.is_empty() {
        edit.hint.clone()
    } else if is_password(edit.input_type) {
        "•".repeat(text.chars().count())
    } else {
        text.to_string()
    }
}

/// 줄로 나눈 글. 줄마다 (그 줄의 첫 글자가 전체에서 몇 번째인지, 줄의 글자들).
pub(crate) struct Lines {
    pub lines: Vec<(usize, String)>,
    pub line_height: i32,
}

/// 글을 줄로 나눈다. 줄바꿈 문자에서 나누고, 여러 줄짜리는 너비를 넘으면 접는다 (빈칸
/// 뒤에서, 빈칸이 없으면 들어가는 데까지). 글자를 빼거나 더하지 않으므로 줄의 첫 자리에
/// 줄 안의 자리를 더하면 전체에서의 자리다.
pub(crate) fn lines(
    canvas: &mut dyn Canvas,
    text: &str,
    font: i32,
    max_width: Option<i32>,
    single_line: bool,
) -> Lines {
    let line_height = canvas.text_size("", font).height;
    let mut lines = Vec::new();
    let mut start = 0;
    for paragraph in text.split('\n') {
        let count = paragraph.chars().count();
        match max_width {
            Some(max)
                if !single_line && max > 0 && canvas.text_size(paragraph, font).width > max =>
            {
                let letters: Vec<char> = paragraph.chars().collect();
                let mut from = 0;
                while from < letters.len() {
                    let mut line = String::new();
                    let mut taken = 0;
                    let mut last_space = None;
                    for (index, &letter) in letters[from..].iter().enumerate() {
                        line.push(letter);
                        if taken > 0 && canvas.text_size(&line, font).width > max {
                            line.pop();
                            break;
                        }
                        taken = index + 1;
                        if letter == ' ' {
                            last_space = Some(taken);
                        }
                    }
                    // 줄 끝이 낱말 가운데면 마지막 빈칸 뒤에서 끊는다.
                    if from + taken < letters.len() {
                        if let Some(space) = last_space {
                            taken = space;
                        }
                    }
                    let line: String = letters[from..from + taken].iter().collect();
                    lines.push((start + from, line));
                    from += taken;
                }
            }
            _ => lines.push((start, paragraph.to_string())),
        }
        start += count + 1;
    }
    Lines { lines, line_height }
}

/// 입력창 안의 글자 배치: 줄들과, 커서가 있는 줄과 그 줄 안의 가로 자리, 한 줄짜리에서
/// 커서가 보이도록 글을 왼쪽으로 민 만큼.
struct Placement {
    lines: Lines,
    caret_line: usize,
    caret_x: i32,
    shift: i32,
}

fn placement(canvas: &mut dyn Canvas, text: &str, edit: &Edit, font: i32, width: i32) -> Placement {
    let showing = shown(text, edit);
    let lines = lines(canvas, &showing, font, Some(width), edit.single_line);
    // 안내 글이 보이는 동안 커서는 맨 앞이다.
    let cursor = if text.is_empty() { 0 } else { edit.cursor };
    let caret_line = lines
        .lines
        .iter()
        .rposition(|(start, _)| *start <= cursor)
        .unwrap_or(0);
    let caret_x = match lines.lines.get(caret_line) {
        Some((start, line)) => {
            let before: String = line.chars().take(cursor - start).collect();
            canvas.text_size(&before, font).width
        }
        None => 0,
    };
    let shift = match edit.single_line {
        true => (caret_x + CARET_WIDTH - width).max(0),
        false => 0,
    };
    Placement {
        lines,
        caret_line,
        caret_x,
        shift,
    }
}

/// 누른 자리가 기다리고 있으면 그 자리에서 가장 가까운 글자 사이로 커서를 옮긴다. 글자의
/// 너비는 그릴 때만 알 수 있어서, 누른 때가 아니라 다음에 그릴 때 한다.
pub(crate) fn settle_tap(
    runtime: &mut Runtime,
    canvas: &mut dyn Canvas,
    object: ObjRef,
    inner: Rect,
    font: i32,
) -> Result<()> {
    let Some((text, edit)) = state(runtime, object)? else {
        return Ok(());
    };
    let Some((x, y)) = edit.pending_tap else {
        return Ok(());
    };
    let mut cursor = 0;
    if !text.is_empty() {
        let placed = placement(canvas, text, edit, font, inner.width);
        let count = placed.lines.lines.len() as i32;
        let row = ((y - inner.y) / placed.lines.line_height.max(1)).clamp(0, count - 1);
        if let Some((start, line)) = placed.lines.lines.get(row as usize) {
            let wanted = x - inner.x + placed.shift;
            let mut best = i32::MAX;
            let mut before = String::new();
            let letters: Vec<char> = line.chars().collect();
            for index in 0..=letters.len() {
                let distance = (canvas.text_size(&before, font).width - wanted).abs();
                if distance < best {
                    best = distance;
                    cursor = start + index;
                }
                if let Some(&letter) = letters.get(index) {
                    before.push(letter);
                }
            }
        }
    }
    if let Some(edit) = edit_mut(runtime, object)? {
        edit.pending_tap = None;
        edit.cursor = cursor;
    }
    Ok(())
}

/// 입력창의 색들.
pub(crate) struct Look {
    pub text: Color,
    /// 안내 글과, 초점이 없을 때의 밑줄.
    pub dim: Color,
    /// 초점이 있을 때의 밑줄.
    pub accent: Color,
}

/// 입력창을 그린다: 글자(비어 있으면 안내 글), 커서(키 입력을 받는 동안), 밑줄(바탕을
/// 따로 정하지 않았을 때).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    canvas: &mut dyn Canvas,
    text: &str,
    edit: &Edit,
    frame: Rect,
    inner: Rect,
    font: i32,
    look: Look,
    focused: bool,
    underline: bool,
    clip: Option<Rect>,
) {
    let placed = placement(canvas, text, edit, font, inner.width);
    let line_height = placed.lines.line_height;
    let color = if text.is_empty() { look.dim } else { look.text };
    // 한 줄짜리의 글이 자리보다 길면 넘치는 쪽을 잘라 낸다.
    let too_long = edit.single_line
        && placed
            .lines
            .lines
            .first()
            .is_some_and(|(_, line)| canvas.text_size(line, font).width > inner.width);
    if too_long {
        let area = Rect::new(inner.x, frame.y, inner.width, frame.height);
        canvas.clip(Some(clip.map_or(area, |clip| clip.intersect(area))));
    }
    let mut y = inner.y;
    for (index, (_, line)) in placed.lines.lines.iter().enumerate() {
        if !line.is_empty() {
            canvas.draw_text(line, inner.x - placed.shift, y, font, color);
        }
        if focused && index == placed.caret_line {
            let x = inner.x + placed.caret_x - placed.shift;
            canvas.fill_rect(Rect::new(x, y, CARET_WIDTH, line_height), look.text);
        }
        y += line_height;
    }
    if too_long {
        canvas.clip(clip);
    }
    if underline {
        let (height, color) = match focused {
            true => (2, look.accent),
            false => (1, look.dim),
        };
        let line = Rect::new(
            frame.x + 4,
            frame.y + frame.height - 5,
            frame.width - 8,
            height,
        );
        canvas.fill_rect(line, color);
    }
}
