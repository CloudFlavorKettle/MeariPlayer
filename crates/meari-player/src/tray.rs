//! 앱의 알림을 윈도우의 알림으로 보여 준다.
//!
//! 앱이 알림을 띄우면 작업 표시줄의 알림 영역에 앱의 아이콘을 놓고 말풍선(윈도우 10·11에서는
//! 화면 구석의 알림)으로 제목과 글을 보여 준다. 사용자가 그 알림이나 아이콘을 누르면 앱 창에
//! [`TRAY_MESSAGE`]가 오고, 창은 마지막으로 보여 준 알림을 눌렀다고 앱에 알린다. 앱의 알림이
//! 모두 거둬지면 아이콘도 치운다.

use std::ptr::null_mut;

use meari_runtime::{AppNotification, NotificationEvent};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_USER, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LoadIconW, SendMessageW, IDI_APPLICATION, WM_APP,
};

/// 알림 영역의 아이콘에 생긴 일을 창에 알리는 메시지. lParam이 무슨 일인지다.
pub const TRAY_MESSAGE: u32 = WM_APP + 1;
/// [`TRAY_MESSAGE`]의 lParam: 사용자가 말풍선(알림)을 눌렀다 (`NIN_BALLOONUSERCLICK`).
pub const BALLOON_CLICKED: u32 = 0x0405;

/// 이 창의 알림 영역 아이콘.
#[derive(Default)]
pub struct Tray {
    /// 아이콘을 놓았는가.
    shown: bool,
    /// 마지막으로 말풍선에 보여 준 알림의 이름. 누르면 이 알림을 눌렀다고 앱에 알린다.
    last: Option<String>,
}

/// 윈도우가 바라는 길이의 UTF-16 글자들에 `text`를 담는다 (넘치면 자르고, 끝은 0).
fn fill<const N: usize>(text: &str) -> [u16; N] {
    let mut out = [0u16; N];
    let mut at = 0;
    for ch in text.chars() {
        let mut units = [0u16; 2];
        let units = ch.encode_utf16(&mut units);
        // 짝을 이루는 글자(이모지 등)가 반만 들어가지 않게 한다.
        if at + units.len() >= N {
            break;
        }
        out[at..at + units.len()].copy_from_slice(units);
        at += units.len();
    }
    out
}

impl Tray {
    /// 알림 영역에 아이콘이 놓여 있는가.
    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// 사용자가 누르면 눌렀다고 알릴 알림의 이름.
    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    fn data(hwnd: HWND) -> NOTIFYICONDATAW {
        // SAFETY: NOTIFYICONDATAW는 숫자와 글자 배열, 핸들로만 된 구조체라 0으로 채워도 된다.
        let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data
    }

    /// 앱의 알림에 생긴 일들을 윈도우에 옮긴다. `title`은 앱 이름, `left`는 앱에 아직 떠 있는
    /// 알림의 수.
    pub fn update(&mut self, hwnd: HWND, title: &str, events: &[NotificationEvent], left: usize) {
        for event in events {
            match event {
                NotificationEvent::Posted(notification) => self.post(hwnd, title, notification),
                NotificationEvent::Cancelled(key) => {
                    if self.last.as_deref() == Some(key) {
                        self.last = None;
                    }
                }
            }
        }
        if left == 0 {
            self.remove(hwnd);
        }
    }

    fn post(&mut self, hwnd: HWND, title: &str, notification: &AppNotification) {
        // 알림 영역에 놓지 못해도(셸이 없는 환경) 무엇이 마지막 알림인지는 기억한다.
        self.last = Some(notification.key.clone());
        let mut data = Self::data(hwnd);
        // 말풍선은 글이 비어 있으면 뜨지 않는다: 글이 없는 알림은 제목을 글 자리에 둔다.
        let (heading, body) = match (notification.title.as_str(), notification.text.as_str()) {
            ("", "") => (title, title),
            (only, "") | ("", only) => (title, only),
            (heading, body) => (heading, body),
        };
        data.szTip = fill(title);
        data.szInfoTitle = fill(heading);
        data.szInfo = fill(body);
        data.dwInfoFlags = NIIF_USER;
        data.uCallbackMessage = TRAY_MESSAGE;
        // SAFETY: hwnd는 살아 있는 창이고 data는 호출 동안 살아 있다. 창에 붙은 작은 아이콘
        // (WM_GETICON 0x7F의 0)이 없으면 윈도우의 기본 아이콘을 쓴다.
        unsafe {
            let mut icon = SendMessageW(hwnd, 0x007F, 0, 0) as *mut core::ffi::c_void;
            if icon.is_null() {
                icon = LoadIconW(null_mut(), IDI_APPLICATION);
            }
            data.hIcon = icon;
            if !self.shown {
                data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                // 알림 영역이 없는 곳(셸이 없는 환경)에서는 실패한다: 그러면 알림 없이 간다.
                if Shell_NotifyIconW(NIM_ADD, &data) == 0 {
                    return;
                }
                self.shown = true;
            }
            data.uFlags = NIF_INFO | NIF_ICON | NIF_TIP;
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    /// 아이콘을 치운다 (말풍선도 함께 사라진다).
    pub fn remove(&mut self, hwnd: HWND) {
        if std::mem::take(&mut self.shown) {
            let data = Self::data(hwnd);
            // SAFETY: data는 호출 동안 살아 있다. 이미 없는 아이콘이면 실패할 뿐이다.
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
        }
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn fill_truncates_without_splitting_pairs() {
        let short: [u16; 8] = fill("알림");
        assert_eq!(&short[..3], &[0xC54C, 0xB9BC, 0]);
        // 일곱 칸(끝의 0 빼고)에 이모지 넷(여덟 칸)은 셋만 들어간다.
        let cut: [u16; 8] = fill("😀😀😀😀");
        assert_eq!(cut[5], 0xDE00);
        assert_eq!(&cut[6..], &[0, 0]);
    }
}
