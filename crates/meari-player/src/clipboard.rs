//! 윈도우의 클립보드. 앱이 복사한 글자는 다른 윈도우 프로그램에 붙여 넣을 수 있고,
//! 다른 프로그램에서 복사한 글자는 앱이 꺼내 갈 수 있다.

use std::ptr::null_mut;

use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};

/// 클립보드의 글자 형식 (UTF-16).
const CF_UNICODETEXT: u32 = 13;
/// 한 번에 꺼내 갈 글자의 한도 (UTF-16 단위). 이보다 길면 앞부분만 준다.
const MAX_UNITS: usize = 1 << 20;

/// 앱에 이어 주는 윈도우 클립보드.
pub struct WindowsClipboard;

impl meari_runtime::Clipboard for WindowsClipboard {
    fn text(&mut self) -> Option<String> {
        // SAFETY: 클립보드를 연 동안에만 그 메모리를 읽고, 읽는 길이는 메모리의 크기와
        // 끝 표시(0) 가운데 먼저 오는 것까지다. 연 것은 반드시 닫는다.
        unsafe {
            if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 || OpenClipboard(null_mut()) == 0 {
                return None;
            }
            let mut text = None;
            let memory = GetClipboardData(CF_UNICODETEXT);
            if !memory.is_null() {
                let units = GlobalLock(memory as _) as *const u16;
                if !units.is_null() {
                    let limit = (GlobalSize(memory as _) / 2).min(MAX_UNITS);
                    let mut length = 0;
                    while length < limit && *units.add(length) != 0 {
                        length += 1;
                    }
                    let slice = std::slice::from_raw_parts(units, length);
                    text = Some(String::from_utf16_lossy(slice));
                    GlobalUnlock(memory as _);
                }
            }
            CloseClipboard();
            text
        }
    }

    fn set_text(&mut self, text: &str) {
        let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: 새로 받은 메모리에 그 크기만큼만 쓴다. 클립보드에 넘기는 데 성공하면
        // 메모리는 클립보드의 것이 된다. 연 것은 반드시 닫는다.
        unsafe {
            if OpenClipboard(null_mut()) == 0 {
                return;
            }
            EmptyClipboard();
            let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
            if !memory.is_null() {
                let target = GlobalLock(memory) as *mut u16;
                if !target.is_null() {
                    std::ptr::copy_nonoverlapping(units.as_ptr(), target, units.len());
                    GlobalUnlock(memory);
                    SetClipboardData(CF_UNICODETEXT, memory as _);
                }
            }
            CloseClipboard();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WindowsClipboard;
    use meari_runtime::Clipboard;

    /// 담은 글자가 그대로 나온다 (한글과, UTF-16 단위 둘로 적히는 글자 포함).
    #[test]
    fn text_round_trips_through_the_windows_clipboard() {
        let mut clipboard = WindowsClipboard;
        clipboard.set_text("메아리 abc 😀\n둘째 줄");
        assert_eq!(clipboard.text().as_deref(), Some("메아리 abc 😀\n둘째 줄"));
        clipboard.set_text("");
        assert_eq!(clipboard.text().as_deref(), Some(""));
    }
}
