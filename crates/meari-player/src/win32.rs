//! 윈도우 창. 앱의 화면을 GDI로 그리고 마우스와 키보드를 앱에 전달한다.
//! 앱의 스레드와 예약된 일이 돌도록 틈틈이 앱에게 차례를 준다.
//!
//! 윈도우의 기본 컨트롤(버튼 등)은 쓰지 않는다. 창 하나에 앱이 [`Canvas`]를 통해
//! 직접 그린다.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use meari_runtime::canvas::{Canvas, Color, DrawCommand, Rect, Size, TextMeasure};
use meari_runtime::pixmap::Pixmap;
use meari_runtime::{App, Touch};

use crate::input::android_key;
use crate::journal::Journal;
use crate::manager::library::Library;
use windows_sys::Win32::Foundation::{
    GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    AlphaBlend, BeginPaint, BitBlt, ClientToScreen, CreateBitmap, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, CreateSolidBrush, DeleteDC, DeleteObject,
    EndPaint, FillRect, GetTextExtentPoint32W, IntersectClipRect, InvalidateRect, RedrawWindow,
    ScreenToClient, SelectClipRgn, SelectObject, SetBkMode, SetPixel, SetTextColor, TextOutW,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS,
    FW_NORMAL, HDC, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS, PAINTSTRUCT, RDW_INVALIDATE, RDW_UPDATENOW,
    SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateIconIndirect, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, GetClientRect, GetWindowLongPtrW, IsWindow, LoadCursorW, MessageBoxW,
    MsgWaitForMultipleObjects, PeekMessageW, PostQuitMessage, RegisterClassW, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, TranslateMessage, CREATESTRUCTW,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_USERDATA, ICONINFO, IDC_ARROW, MB_ICONERROR, MB_OK,
    MSG, PM_REMOVE, QS_ALLINPUT, SW_SHOW, WHEEL_DELTA, WM_CHAR, WM_DESTROY, WM_ERASEBKGND,
    WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE,
    WM_PAINT, WM_QUIT, WM_RBUTTONUP, WM_SETICON, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};

/// 한글이 들어 있는 윈도우 기본 글꼴. 없으면 윈도우가 다른 글꼴로 대신한다.
const FONT_FACE: &str = "Malgun Gothic";
/// `WM_LBUTTONDOWN`의 wParam: 왼쪽 버튼이 눌려 있음.
const MK_LBUTTON: WPARAM = 0x0001;
/// `MsgWaitForMultipleObjects`의 기다릴 시간: 끝없이.
const WAIT_FOREVER: u32 = u32::MAX;
/// 앱에게 한 번에 주는 차례의 길이. 이보다 길면 창이 굳은 것처럼 느껴진다.
const TURN: Duration = Duration::from_millis(8);

/// 널로 끝나는 UTF-16 문자열.
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// APK를 열어 창에 띄우고, 사용자가 창을 닫을 때까지 돈다. `size`는 창 안쪽 크기.
///
/// 한 일을 이 앱의 실행 기록에 적고(관리 창이 읽는다), 앱을 관리 창의 목록에 넣는다.
pub fn open_app_window(path: &Path, size: (i32, i32)) -> Result<(), String> {
    let root = meari_runtime::default_data_root();
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    // 앱을 실행하기 전에 패키지 이름부터 알아내 기록을 시작한다. 실행하다 멈춰도
    // 그 까닭이 기록에 남는다.
    let package = meari_apk::Apk::open(path)
        .and_then(|mut apk| apk.manifest())
        .map(|manifest| manifest.package);
    let mut journal = match &package {
        Ok(package) => Journal::start(root.as_deref(), package),
        Err(_) => Journal::none(),
    };
    journal.info(&format!("{file_name} 열기"));
    // 관리 창의 목록에 넣는다. 켜지지 않는 앱도 목록에 있어야 그 까닭을 볼 수 있다.
    // 넣지 못해도 앱 실행은 계속한다.
    let _ = Library::load(root.as_deref()).add(path);
    // 가로로만 보이려는 앱에 세로로 긴 창을 주면(또는 그 반대면) 창을 돌려 준다.
    let size = meari_runtime::window_size_for(path, size);
    meari_runtime::set_first_window_size(size.0, size.1);
    let mut app = App::open(path).map_err(|error| {
        journal.failure(&error);
        error.to_string()
    })?;
    journal.info(&format!("앱 시작: {} ({})", app.title(), app.package()));
    note_unfinished(&mut journal, &mut app);

    // 작업 표시줄에서 안드로이드 앱마다 따로 묶이도록, 앱별로 다른 ID를 붙인다.
    let id: String = format!("MeariPlayer.App.{}", app.package())
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .take(120)
        .collect();
    let id = wide(&id);
    // SAFETY: id는 이 호출 동안 살아 있는 널 종료 문자열이다.
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()) };
    let window = Window::open_with(app, size, journal)?;
    window.set_icon(path);
    window.run()
}

/// 오류를 알림 상자로 보여 준다 (콘솔이 없는 프로그램용).
pub fn show_error(message: &str) {
    let (text, title) = (wide(message), wide("메아리 플레이어"));
    // SAFETY: 두 문자열은 이 호출 동안 살아 있는 널 종료 문자열이다.
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}

/// 앱이 부른 것 가운데 받아 주기만 하고 하는 일이 없는 기능을 기록에 남긴다.
fn note_unfinished(journal: &mut Journal, app: &mut App) {
    for notice in app.take_notices() {
        journal.info(&format!("받기만 하고 아직 하는 일이 없는 기능: {notice}"));
    }
}

/// 창 프로시저와 나누어 쓰는 상태.
struct State {
    app: App,
    /// 마지막으로 그릴 때 앱이 내린 그리기 명령.
    commands: Vec<DrawCommand>,
    /// 마지막 클릭을 앱이 처리했는가.
    last_click: Option<bool>,
    /// 마지막 휠 굴림으로 밀린 것이 있었는가.
    last_wheel: Option<bool>,
    /// 마지막으로 친 글자를 입력창이 받았는가.
    last_text: Option<bool>,
    /// 글자 하나가 두 메시지로 나뉘어 올 때(이모지 등) 먼저 온 앞쪽 절반.
    pending_surrogate: Option<u16>,
    /// 지금 누르고 있는 마우스를 누를 때 앱이 처리했는가.
    press_handled: bool,
    /// 마지막 키 입력을 앱이 처리했는가.
    last_key: Option<bool>,
    /// 앱 실행 중에 난 오류. 나면 창을 닫는다.
    error: Option<String>,
    /// 실행 기록.
    journal: Journal,
    /// 소리 장치. 앱이 처음 소리를 낼 때 연다.
    speaker: Option<crate::speaker::Speaker>,
    /// 소리 장치를 열어 봤는가 (못 열었으면 다시 해 보지 않는다).
    speaker_tried: bool,
    /// 앱의 알림을 보여 주는 알림 영역 아이콘.
    tray: crate::tray::Tray,
}

/// 앱 하나를 보여 주는 창.
pub struct Window {
    hwnd: HWND,
    // 창 프로시저가 이 주소를 들고 있으므로 Box로 자리를 고정한다.
    state: Box<RefCell<State>>,
}

impl Window {
    /// 창을 만들어 보여 주고 첫 화면을 그린다. `size`는 창 안쪽(그리는 영역) 크기.
    pub fn open(app: App, size: (i32, i32)) -> Result<Window, String> {
        Window::open_with(app, size, Journal::none())
    }

    /// [`Window::open`]과 같지만, 창에서 일어난 일을 `journal`에 적는다.
    pub fn open_with(mut app: App, size: (i32, i32), journal: Journal) -> Result<Window, String> {
        // 앱의 클립보드는 윈도우의 클립보드다.
        app.set_clipboard(Box::new(crate::clipboard::WindowsClipboard));
        let title = wide(app.title());
        let state = Box::new(RefCell::new(State {
            app,
            commands: Vec::new(),
            last_click: None,
            last_wheel: None,
            last_text: None,
            pending_surrogate: None,
            press_handled: false,
            last_key: None,
            error: None,
            journal,
            speaker: None,
            speaker_tried: false,
            tray: crate::tray::Tray::default(),
        }));
        let class_name = wide("MeariPlayerWindow");

        // SAFETY: 넘기는 포인터들(클래스 이름, 제목, 상태)은 이 호출들이 끝날 때까지
        // 살아 있고, 상태는 Window가 살아 있는 동안 같은 주소에 있다.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            // 이미 등록되어 있으면 실패하지만, 그때는 아래 창 만들기가 그대로 된다.
            RegisterClassW(&class);

            // 그리는 영역이 원하는 크기가 되도록 테두리와 제목줄만큼 키운다.
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: size.0,
                bottom: size.1,
            };
            AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, 0, 0);
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                rect.right - rect.left,
                rect.bottom - rect.top,
                null_mut(),
                null_mut(),
                instance,
                &*state as *const RefCell<State> as *const c_void,
            )
        };
        if hwnd.is_null() {
            // SAFETY: 인자 없는 단순 조회다.
            let code = unsafe { GetLastError() };
            let message = format!("창을 만들지 못했습니다 (윈도우 오류 코드 {code})");
            state.borrow_mut().journal.stopped(&message);
            return Err(message);
        }
        state
            .borrow_mut()
            .journal
            .info(&format!("창 띄움 {} × {}", size.0, size.1));
        let mut window = Window { hwnd, state };
        // SAFETY: 방금 만든 유효한 창 핸들이다.
        unsafe { ShowWindow(hwnd, SW_SHOW) };
        window.paint_now()?;
        Ok(window)
    }

    /// 지금 바로 다시 그린다.
    fn paint_now(&mut self) -> Result<(), String> {
        // SAFETY: IsWindow는 어떤 핸들 값에도 안전하고, RedrawWindow는 창이 살아
        // 있을 때만 부른다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                RedrawWindow(
                    self.hwnd,
                    null(),
                    null_mut(),
                    RDW_INVALIDATE | RDW_UPDATENOW,
                );
            }
        }
        self.check_error()
    }

    fn check_error(&mut self) -> Result<(), String> {
        match self.state.borrow_mut().error.take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// 창(과 작업 표시줄 단추)의 아이콘을 앱의 아이콘으로 바꾼다. APK에 읽을 수 있는
    /// 아이콘이 없으면 윈도우의 기본 아이콘 그대로다.
    pub fn set_icon(&self, apk: &Path) {
        // 큰 것(작업 표시줄, Alt+Tab)과 작은 것(창 제목 줄).
        for (size, which) in [(32i32, 1usize), (16, 0)] {
            let Some(picture) = meari_runtime::icon::load(apk, size) else {
                return;
            };
            // 점은 0xAARRGGBB이고, 메모리에는 윈도우가 바라는 B, G, R, A 순서로 놓인다.
            let pixels = meari_runtime::icon::straight_pixels(&picture);
            // 가림판: 한 점에 한 비트, 줄마다 16비트 단위로 맞춘다. 비치는 정도는 색 쪽에
            // 있으므로 모두 0이다.
            let mask = vec![0u8; (size as usize).div_ceil(16) * 2 * size as usize];
            // SAFETY: 두 버퍼는 넘긴 크기만큼 잡혀 있고 호출 동안 살아 있다. 만든 비트맵은
            // 아이콘을 만든 뒤 바로 지운다 (아이콘이 자기 것으로 베껴 간다). hwnd는 살아 있는 창이다.
            unsafe {
                let color = CreateBitmap(size, size, 1, 32, pixels.as_ptr() as *const c_void);
                let shape = CreateBitmap(size, size, 1, 1, mask.as_ptr() as *const c_void);
                let info = ICONINFO {
                    fIcon: 1,
                    xHotspot: 0,
                    yHotspot: 0,
                    hbmMask: shape,
                    hbmColor: color,
                };
                let icon = CreateIconIndirect(&info);
                DeleteObject(color as HGDIOBJ);
                DeleteObject(shape as HGDIOBJ);
                if !icon.is_null() {
                    SendMessageW(self.hwnd, WM_SETICON, which, icon as LPARAM);
                }
            }
        }
    }

    /// 창에 아이콘(큰 것)이 붙어 있는가.
    pub fn has_icon(&self) -> bool {
        // SAFETY: hwnd는 살아 있는 창이다. WM_GETICON(0x7F)의 1은 큰 아이콘이다.
        unsafe { SendMessageW(self.hwnd, 0x007F, 1, 0) != 0 }
    }

    /// 마지막으로 그릴 때 앱이 내린 그리기 명령.
    /// 앱이 지금 띄워 둔 알림들.
    pub fn notifications(&self) -> Vec<meari_runtime::AppNotification> {
        self.state.borrow().app.notifications().to_vec()
    }

    /// 알림 영역에 이 앱의 아이콘이 놓여 있는가 (알림을 윈도우에 보여 주고 있는가).
    pub fn tray_shown(&self) -> bool {
        self.state.borrow().tray.is_shown()
    }

    /// 사용자가 윈도우의 알림을 누른 것처럼 창에 알린다.
    pub fn click_notification(&mut self) -> Result<(), String> {
        // SAFETY: hwnd는 살아 있는 창이다.
        unsafe {
            SendMessageW(
                self.hwnd,
                crate::tray::TRAY_MESSAGE,
                0,
                crate::tray::BALLOON_CLICKED as LPARAM,
            );
        }
        let error = self.state.borrow().error.clone();
        match error {
            Some(error) => Err(error),
            None => self.paint_now(),
        }
    }

    /// [`App::take_notices`]와 같다.
    pub fn take_notices(&mut self) -> Vec<String> {
        self.state.borrow_mut().app.take_notices()
    }

    /// 앱의 객체들이 차지하는 메모리의 형편.
    pub fn memory(&self) -> meari_runtime::Memory {
        self.state.borrow().app.memory()
    }

    pub fn commands(&self) -> Vec<DrawCommand> {
        self.state.borrow().commands.clone()
    }

    /// 창의 `(x, y)`를 마우스로 누른 것과 같은 메시지를 보내고 화면을 다시 그린다.
    /// 앱이 클릭을 처리했으면 `true`.
    pub fn click(&mut self, x: i32, y: i32) -> Result<bool, String> {
        let position = ((y as u16 as LPARAM) << 16) | (x as u16 as LPARAM);
        self.state.borrow_mut().last_click = None;
        // SAFETY: 창이 살아 있을 때만 메시지를 보낸다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                SendMessageW(self.hwnd, WM_LBUTTONDOWN, MK_LBUTTON, position);
                SendMessageW(self.hwnd, WM_LBUTTONUP, 0, position);
            }
        }
        self.check_error()?;
        let handled = self.state.borrow_mut().last_click.take().unwrap_or(false);
        self.paint_now()?;
        Ok(handled)
    }

    /// 창의 `from`을 누른 채 `to`까지 끌고 가서 뗀 것과 같은 메시지를 보내고 화면을 다시
    /// 그린다. 앱이 처리했으면 `true`.
    pub fn drag(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<bool, String> {
        let position = |(x, y): (i32, i32)| ((y as u16 as LPARAM) << 16) | (x as u16 as LPARAM);
        let middle = ((from.0 + to.0) / 2, (from.1 + to.1) / 2);
        self.state.borrow_mut().last_click = None;
        // SAFETY: 창이 살아 있을 때만 메시지를 보낸다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                SendMessageW(self.hwnd, WM_LBUTTONDOWN, MK_LBUTTON, position(from));
                SendMessageW(self.hwnd, WM_MOUSEMOVE, MK_LBUTTON, position(middle));
                SendMessageW(self.hwnd, WM_MOUSEMOVE, MK_LBUTTON, position(to));
                SendMessageW(self.hwnd, WM_LBUTTONUP, 0, position(to));
            }
        }
        self.check_error()?;
        let handled = self.state.borrow_mut().last_click.take().unwrap_or(false);
        self.paint_now()?;
        Ok(handled)
    }

    /// 창의 `(x, y)`에서 마우스 휠을 `notches`칸 굴린 것과 같은 메시지를 보내고 화면을 다시
    /// 그린다 (양수면 아래로). 밀린 것이 있으면 `true`.
    pub fn wheel(&mut self, x: i32, y: i32, notches: i32) -> Result<bool, String> {
        self.state.borrow_mut().last_wheel = None;
        // SAFETY: 창이 살아 있을 때만 메시지를 보낸다. 휠 메시지의 좌표는 화면 기준이다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                let mut point = POINT { x, y };
                ClientToScreen(self.hwnd, &mut point);
                let position = ((point.y as u16 as LPARAM) << 16) | (point.x as u16 as LPARAM);
                // 윈도우의 휠 값은 위로 굴릴 때 양수이고, 한 칸이 120이다.
                let delta = (-notches * WHEEL_DELTA as i32) as i16 as u16 as WPARAM;
                SendMessageW(self.hwnd, WM_MOUSEWHEEL, delta << 16, position);
            }
        }
        self.check_error()?;
        let handled = self.state.borrow_mut().last_wheel.take().unwrap_or(false);
        self.paint_now()?;
        Ok(handled)
    }

    /// 창에 글자를 친 메시지(`WM_CHAR`)를 글자마다 보내고 화면을 다시 그린다.
    /// 입력창이 하나라도 받았으면 `true`.
    pub fn type_text(&mut self, typed: &str) -> Result<bool, String> {
        let mut handled = false;
        for unit in typed.encode_utf16() {
            self.state.borrow_mut().last_text = None;
            // SAFETY: 창이 살아 있을 때만 메시지를 보낸다.
            unsafe {
                if IsWindow(self.hwnd) != 0 {
                    SendMessageW(self.hwnd, WM_CHAR, unit as WPARAM, 0);
                }
            }
            self.check_error()?;
            handled |= self.state.borrow_mut().last_text.take().unwrap_or(false);
        }
        self.paint_now()?;
        Ok(handled)
    }

    /// 창에 키 하나를 누르거나(`down`) 뗀 메시지를 보내고 화면을 다시 그린다.
    /// `virtual_key`는 윈도우의 가상 키 번호. 앱이 처리했으면 `true`.
    pub fn key(&mut self, down: bool, virtual_key: u32) -> Result<bool, String> {
        self.state.borrow_mut().last_key = None;
        let message = if down { WM_KEYDOWN } else { WM_KEYUP };
        // SAFETY: 창이 살아 있을 때만 메시지를 보낸다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                SendMessageW(self.hwnd, message, virtual_key as WPARAM, 0);
            }
        }
        self.check_error()?;
        let handled = self.state.borrow_mut().last_key.take().unwrap_or(false);
        self.paint_now()?;
        Ok(handled)
    }

    /// 앱의 시계를 `millis`만큼 돌리며 그동안 앱이 할 일을 하게 하고, 화면을 다시 그린다.
    /// (진짜로 기다리지 않는다. [`App::advance`] 참고.)
    pub fn advance(&mut self, millis: u64) -> Result<(), String> {
        let result = {
            let mut state = self.state.borrow_mut();
            let state = &mut *state;
            let result = state.app.advance(millis);
            if let Err(error) = &result {
                state.journal.failure(error);
            }
            after_turn(self.hwnd, state);
            result
        };
        result.map_err(|error| error.to_string())?;
        self.paint_now()
    }

    /// 사용자가 창을 닫을 때까지 메시지를 처리하고, 틈틈이 앱에게 차례를 준다
    /// (앱의 스레드와 예약된 일이 이때 돈다).
    pub fn run(mut self) -> Result<(), String> {
        // SAFETY: MSG는 0으로 채워도 유효한 단순 구조체이고, PeekMessageW가 채운 것을
        // 그대로 넘긴다. 창 핸들은 살아 있을 때만 쓴다.
        unsafe {
            // 잠든 스레드를 제때 깨우도록 윈도우의 시간 눈금을 1밀리초로 한다.
            timeBeginPeriod(1);
            let mut message: MSG = std::mem::zeroed();
            'running: loop {
                while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if message.message == WM_QUIT {
                        break 'running;
                    }
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                if !give_turn(self.hwnd, &self.state) && IsWindow(self.hwnd) != 0 {
                    DestroyWindow(self.hwnd);
                    continue;
                }
                // 다음 할 일이 생길 때까지, 또는 창에 메시지가 올 때까지 쉰다.
                let wait = {
                    let state = self.state.borrow();
                    let wait = match state.app.next_tick_in() {
                        Some(millis) => millis.min(1000) as u32,
                        None => WAIT_FOREVER,
                    };
                    // 소리가 나가는 동안에는 자주 깨어 다음 토막을 채운다.
                    match &state.speaker {
                        Some(speaker) if speaker.busy() || state.app.audio_active() => wait.min(5),
                        _ => wait,
                    }
                };
                if wait > 0 {
                    MsgWaitForMultipleObjects(0, null(), 0, wait, QS_ALLINPUT);
                }
            }
            timeEndPeriod(1);
        }
        self.check_error()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: 창이 아직 살아 있을 때만 없앤다. 없애는 동안 창 프로시저가 상태를
        // 볼 수 있으므로, 상태(self.state)보다 먼저 없앤다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

/// 앱이 내는 소리를 스피커로 보낸다. 소리 장치는 앱이 처음 소리를 낼 때 연다. 열지
/// 못하면(장치가 없는 컴퓨터) 소리 없이 간다: 소리는 제 길이만큼 흐른 것으로 친다.
fn play_sound(state: &mut State) {
    if state.speaker.is_none() && !state.speaker_tried && state.app.audio_active() {
        state.speaker_tried = true;
        state.speaker = crate::speaker::Speaker::open();
        match state.speaker {
            Some(_) => state.app.set_audio_output(true),
            None => state
                .journal
                .info("소리 장치를 열지 못해 소리 없이 실행합니다"),
        }
    }
    if let Some(speaker) = &mut state.speaker {
        speaker.pump(&mut state.app);
    }
}

/// 앱에게 차례를 준다: 때가 된 일과 앱의 스레드를 잠깐(길어야 [`TURN`]) 돌리고, 화면이
/// 바뀌었으면 다시 그리게 한다. 창을 닫아야 하면(오류가 났거나 앱이 스스로 끝났으면) `false`.
unsafe fn give_turn(hwnd: HWND, state: &RefCell<State>) -> bool {
    let Ok(mut state) = state.try_borrow_mut() else {
        return true;
    };
    let state = &mut *state;
    let started = Instant::now();
    loop {
        match state.app.tick() {
            Ok(true) => {}
            Ok(false) => break,
            Err(error) => {
                state.journal.failure(&error);
                state.error = Some(error.to_string());
                return false;
            }
        }
        // 창이 굳지 않게, 할 일이 남아 있어도 메시지를 보러 돌아간다.
        if started.elapsed() >= TURN || state.app.next_tick_in() != Some(0) {
            break;
        }
    }
    play_sound(state);
    after_turn(hwnd, state);
    if state.app.needs_redraw() {
        InvalidateRect(hwnd, null(), 0);
    }
    if state.app.wants_to_close() {
        state.journal.info("앱이 스스로 끝남");
        return false;
    }
    true
}

/// 앱에게 차례를 준 뒤의 정리: 하는 일이 없는 기능을 기록에 적고, 앱이 띄우거나 거둔 알림을
/// 윈도우의 알림으로 옮긴다.
fn after_turn(hwnd: HWND, state: &mut State) {
    note_unfinished(&mut state.journal, &mut state.app);
    let events = state.app.take_notification_events();
    if events.is_empty() {
        return;
    }
    for event in &events {
        match event {
            meari_runtime::NotificationEvent::Posted(notification) => state.journal.info(&format!(
                "앱 알림: {} — {}",
                notification.title, notification.text
            )),
            meari_runtime::NotificationEvent::Cancelled(_) => state.journal.info("앱 알림 거둠"),
        }
    }
    let title = state.app.title().to_string();
    let left = state.app.notifications().len();
    state.tray.update(hwnd, &title, &events, left);
}

/// 입력을 앱에 전한 결과를 정리한다. 창을 닫아야 하면(오류) `false`.
unsafe fn after_input(
    hwnd: HWND,
    state: &mut State,
    result: meari_runtime::Result<bool>,
) -> Option<bool> {
    match result {
        Ok(handled) => {
            after_turn(hwnd, state);
            if state.app.needs_redraw() {
                InvalidateRect(hwnd, null(), 0);
            }
            Some(handled)
        }
        Err(error) => {
            state.journal.failure(&error);
            state.error = Some(error.to_string());
            None
        }
    }
}

/// 창 프로시저. 윈도우가 이 창에 보내는 모든 메시지가 여기로 온다.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        // CreateWindowExW에 넘긴 상태의 주소를 창에 적어 둔다.
        let create = lparam as *const CREATESTRUCTW;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize);
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<State>;
    if state.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    // 상태는 Window가 살아 있는 동안 유효하고, Window는 창을 먼저 없앤 뒤 상태를 버린다.
    let state = &*state;

    match message {
        // 화면 전체를 우리가 그리므로 배경을 지울 필요가 없다 (깜빡임 방지).
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            if !paint(hwnd, state) {
                DestroyWindow(hwnd);
            }
            0
        }
        // 마우스는 터치로 전한다: 누르고, (누른 채) 움직이고, 뗀다.
        WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
            if message == WM_MOUSEMOVE && wparam & MK_LBUTTON == 0 {
                return DefWindowProcW(hwnd, message, wparam, lparam);
            }
            // 좌표는 lParam의 아래 16비트(x)와 위 16비트(y)에 부호 있는 값으로 온다.
            let x = (lparam & 0xFFFF) as u16 as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
            let mut failed = false;
            // 다른 메시지를 처리하는 도중에 들어온 것이면 건너뛴다.
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                let action = match message {
                    WM_LBUTTONDOWN => Touch::Down,
                    WM_LBUTTONUP => Touch::Up,
                    _ => Touch::Move,
                };
                let result = state.app.touch(action, x, y);
                match (after_input(hwnd, state, result), action) {
                    (Some(handled), Touch::Down) => {
                        // 창 밖으로 끌고 나가도 뗄 때까지 마우스를 받는다.
                        SetCapture(hwnd);
                        state.press_handled = handled;
                    }
                    (Some(handled), Touch::Up) => {
                        ReleaseCapture();
                        let handled = handled || std::mem::take(&mut state.press_handled);
                        let result = if handled {
                            "앱이 처리함"
                        } else {
                            "누를 것이 없음"
                        };
                        state.journal.info(&format!("({x}, {y}) 누름 → {result}"));
                        state.last_click = Some(handled);
                    }
                    (Some(_), Touch::Move) => {}
                    (None, _) => failed = true,
                }
            }
            // 창을 없애면 이 프로시저가 다시 불리므로, 상태를 놓은 뒤에 없앤다.
            if failed {
                DestroyWindow(hwnd);
            }
            0
        }
        // 마우스 휠: 그 자리의 밀 수 있는 것(ScrollView)을 민다.
        WM_MOUSEWHEEL => {
            // wParam의 위 16비트가 굴린 양(위로 굴리면 양수), lParam이 화면 기준 좌표다.
            let delta = ((wparam >> 16) & 0xFFFF) as u16 as i16 as i32;
            let mut point = POINT {
                x: (lparam & 0xFFFF) as u16 as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32,
            };
            ScreenToClient(hwnd, &mut point);
            let mut failed = false;
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                let amount = -delta * crate::input::WHEEL_STEP / WHEEL_DELTA as i32;
                let result = state.app.wheel(point.x, point.y, amount);
                match after_input(hwnd, state, result) {
                    Some(handled) => state.last_wheel = Some(handled),
                    None => failed = true,
                }
            }
            if failed {
                DestroyWindow(hwnd);
            }
            0
        }
        // 친 글자. 한글처럼 조합해서 만드는 글자는 조합이 끝났을 때 온다. 지우기·Enter 같은
        // 제어 문자도 오지만 그것들은 키 메시지로 이미 처리했다 (런타임이 버린다).
        WM_CHAR => {
            let unit = wparam as u16;
            let mut failed = false;
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                let typed = match (state.pending_surrogate.take(), unit) {
                    (_, 0xD800..=0xDBFF) => {
                        state.pending_surrogate = Some(unit);
                        None
                    }
                    (Some(high), 0xDC00..=0xDFFF) => String::from_utf16(&[high, unit]).ok(),
                    _ => String::from_utf16(&[unit]).ok(),
                };
                if let Some(typed) = typed {
                    let result = state.app.text(&typed);
                    match after_input(hwnd, state, result) {
                        Some(handled) => state.last_text = Some(handled),
                        None => failed = true,
                    }
                }
            }
            if failed {
                DestroyWindow(hwnd);
            }
            0
        }
        // 마우스 오른쪽 단추는 폰에서 길게 누르는 것이다.
        WM_RBUTTONUP => {
            let (x, y) = (lparam as i16 as i32, (lparam >> 16) as i16 as i32);
            let mut failed = false;
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                let result = state.app.long_click(x, y);
                failed = after_input(hwnd, state, result).is_none();
            }
            if failed {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_KEYDOWN | WM_KEYUP => {
            let Some(code) = android_key(wparam as u32) else {
                return DefWindowProcW(hwnd, message, wparam, lparam);
            };
            let down = message == WM_KEYDOWN;
            // lParam의 30번 비트: 이 메시지 전에도 키가 눌려 있었다 (누르고 있어서 되풀이됨).
            let repeat = (down && lparam & (1 << 30) != 0) as i32;
            let mut failed = false;
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                let result = state.app.key(down, code, repeat);
                match after_input(hwnd, state, result) {
                    Some(handled) => state.last_key = Some(handled),
                    None => failed = true,
                }
            }
            if failed {
                DestroyWindow(hwnd);
            }
            0
        }
        // 알림 영역의 아이콘: 사용자가 알림(말풍선)이나 아이콘을 누르면 창을 앞으로 가져오고,
        // 마지막으로 보여 준 알림을 눌렀다고 앱에 알린다.
        crate::tray::TRAY_MESSAGE => {
            let what = lparam as u32 & 0xFFFF;
            if what == crate::tray::BALLOON_CLICKED || what == WM_LBUTTONUP {
                let mut failed = false;
                if let Ok(mut state) = state.try_borrow_mut() {
                    let state = &mut *state;
                    ShowWindow(hwnd, SW_SHOW);
                    SetForegroundWindow(hwnd);
                    if let Some(key) = state.tray.last().map(str::to_string) {
                        state.journal.info("앱 알림 누름");
                        let result = state.app.notification_clicked(&key).map(|()| true);
                        failed = after_input(hwnd, state, result).is_none();
                    }
                }
                if failed {
                    DestroyWindow(hwnd);
                }
            }
            0
        }
        WM_DESTROY => {
            if let Ok(mut state) = state.try_borrow_mut() {
                let state = &mut *state;
                state.tray.remove(hwnd);
                if state.error.is_none() {
                    // 폰에서 앱을 닫을 때처럼 앱에게 알린다 (onPause → onStop → onDestroy).
                    if let Err(error) = state.app.close() {
                        state.journal.failure(&error);
                    }
                    state.journal.info("창 닫음");
                }
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

/// 앱의 화면을 그린다. 앱이 오류를 내면 `false`.
///
/// 화면 밖의 비트맵에 다 그린 뒤 한 번에 창으로 옮긴다 (그리는 도중이 보이지 않게).
unsafe fn paint(hwnd: HWND, state: &RefCell<State>) -> bool {
    let mut paint_info: PAINTSTRUCT = std::mem::zeroed();
    let window_dc = BeginPaint(hwnd, &mut paint_info);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let (width, height) = (client.right - client.left, client.bottom - client.top);

    let mut ok = true;
    if width > 0 && height > 0 {
        if let Ok(mut state) = state.try_borrow_mut() {
            let buffer_dc = CreateCompatibleDC(window_dc);
            let bitmap = CreateCompatibleBitmap(window_dc, width, height);
            let old_bitmap = SelectObject(buffer_dc, bitmap);

            let mut canvas = GdiCanvas::new(buffer_dc);
            let result = state.app.render(&mut canvas, width, height);
            let commands = canvas.finish();
            match result {
                Ok(()) => {
                    BitBlt(window_dc, 0, 0, width, height, buffer_dc, 0, 0, SRCCOPY);
                    state.commands = commands;
                }
                Err(error) => {
                    state.journal.failure(&error);
                    state.error = Some(error.to_string());
                    ok = false;
                }
            }

            SelectObject(buffer_dc, old_bitmap);
            DeleteObject(bitmap);
            DeleteDC(buffer_dc);
        }
    }
    EndPaint(hwnd, &paint_info);
    ok
}

/// GDI로 그리는 캔버스. 테스트와 진단을 위해 받은 명령도 기록한다.
struct GdiCanvas {
    dc: HDC,
    /// 글자 높이와 돌린 각도(0.1도 단위, 시계 반대 방향)별로 만들어 둔 글꼴.
    fonts: HashMap<(i32, i32), HFONT>,
    /// 우리 글꼴을 고르기 전에 DC에 있던 글꼴. 끝날 때 되돌린다.
    original_font: Option<HGDIOBJ>,
    commands: Vec<DrawCommand>,
}

/// `0xRRGGBB`를 GDI의 `0x00BBGGRR`로.
fn colorref(color: Color) -> u32 {
    let (r, g, b) = (
        (color.0 >> 16) & 0xFF,
        (color.0 >> 8) & 0xFF,
        color.0 & 0xFF,
    );
    (b << 16) | (g << 8) | r
}

impl GdiCanvas {
    fn new(dc: HDC) -> GdiCanvas {
        GdiCanvas {
            dc,
            fonts: HashMap::new(),
            original_font: None,
            commands: Vec::new(),
        }
    }

    /// 그리기를 마치고 기록된 명령을 돌려준다. 만든 글꼴은 Drop이 정리한다.
    fn finish(mut self) -> Vec<DrawCommand> {
        std::mem::take(&mut self.commands)
    }

    /// 비치는 글자. 글자가 놓일 자리의 화면을 베끼고, 그 위에 글자를 쓴 다음, 그것을 제자리에
    /// `alpha`만큼 덧칠한다 (글자 없는 곳은 같은 것을 덧칠하니 그대로다).
    fn draw_faint_text(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        font_px: i32,
        color: Color,
        alpha: u8,
    ) {
        let size = self.text_size(text, font_px);
        let (width, height) = (size.width, size.height);
        if width > 0 && height > 0 {
            let font = self.fonts.get(&(font_px, 0)).copied();
            let units: Vec<u16> = text.encode_utf16().collect();
            // SAFETY: 글자 크기의 그림을 만들어 쓰고, 만든 것은 모두 지운다. units는 이 호출
            // 동안 살아 있다.
            unsafe {
                let copy = CreateCompatibleDC(self.dc);
                let bitmap = CreateCompatibleBitmap(self.dc, width, height);
                let old = SelectObject(copy, bitmap);
                BitBlt(copy, 0, 0, width, height, self.dc, x, y, SRCCOPY);
                let old_font = font.map(|font| SelectObject(copy, font));
                SetBkMode(copy, TRANSPARENT as _);
                SetTextColor(copy, colorref(color));
                TextOutW(copy, 0, 0, units.as_ptr(), units.len() as i32);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: alpha,
                    AlphaFormat: 0,
                };
                AlphaBlend(
                    self.dc, x, y, width, height, copy, 0, 0, width, height, blend,
                );
                if let Some(old_font) = old_font {
                    SelectObject(copy, old_font);
                }
                SelectObject(copy, old);
                DeleteObject(bitmap);
                DeleteDC(copy);
            }
        }
        self.commands.push(DrawCommand::Text {
            text: text.to_string(),
            x,
            y,
            font_px,
            color,
        });
    }

    /// 주어진 높이의 글꼴을 DC에 고른다.
    fn select_font(&mut self, font_px: i32) {
        self.select_turned_font(font_px, 0);
    }

    /// 주어진 높이의, `tenths`(0.1도 단위, 시계 반대 방향)만큼 돌린 글꼴을 DC에 고른다.
    fn select_turned_font(&mut self, font_px: i32, tenths: i32) {
        let font = *self
            .fonts
            .entry((font_px, tenths))
            .or_insert_with(|| make_font(font_px, tenths));
        // SAFETY: dc는 이 캔버스가 쓰이는 동안 유효하고, font는 위에서 만든 것이다.
        let previous = unsafe { SelectObject(self.dc, font) };
        self.original_font.get_or_insert(previous);
    }
}

/// 주어진 높이의 화면 글꼴을 만든다.
fn make_font(font_px: i32, tenths: i32) -> HFONT {
    let face = wide(FONT_FACE);
    // SAFETY: face는 이 호출 동안 살아 있는 널 종료 문자열이다.
    unsafe {
        CreateFontW(
            font_px,
            0,
            tenths,
            tenths,
            FW_NORMAL as _,
            0,
            0,
            0,
            DEFAULT_CHARSET as _,
            OUT_DEFAULT_PRECIS as _,
            CLIP_DEFAULT_PRECIS as _,
            CLEARTYPE_QUALITY as _,
            DEFAULT_PITCH as _,
            face.as_ptr(),
        )
    }
}

impl Drop for GdiCanvas {
    fn drop(&mut self) {
        // SAFETY: 글꼴을 지우기 전에 DC에서 빼고(원래 글꼴로 되돌리고), 우리가 만든
        // 글꼴만 지운다.
        unsafe {
            if let Some(original) = self.original_font {
                SelectObject(self.dc, original);
            }
            for &font in self.fonts.values() {
                DeleteObject(font);
            }
        }
    }
}

/// 창 없이 글자의 크기만 재는 잣대. 화면과 같은 글꼴을 메모리 DC에 골라 잰다. 앱이 그리는
/// 때가 아닌 자리에서 뷰의 크기를 물을 때 런타임이 쓴다.
struct GdiMeasure {
    dc: HDC,
    /// 글자 높이별로 만들어 둔 글꼴.
    fonts: RefCell<HashMap<i32, HFONT>>,
    /// 우리 글꼴을 고르기 전에 DC에 있던 글꼴. 끝날 때 되돌린다.
    original_font: RefCell<Option<HGDIOBJ>>,
}

impl GdiMeasure {
    fn new() -> GdiMeasure {
        GdiMeasure {
            // SAFETY: 화면과 맞는 메모리 DC를 만든다. 실패하면 널이고, 그러면 잴 때 0이 나온다.
            dc: unsafe { CreateCompatibleDC(null_mut()) },
            fonts: RefCell::new(HashMap::new()),
            original_font: RefCell::new(None),
        }
    }
}

impl TextMeasure for GdiMeasure {
    fn text_size(&self, text: &str, font_px: i32) -> Size {
        let font = *self
            .fonts
            .borrow_mut()
            .entry(font_px)
            .or_insert_with(|| make_font(font_px, 0));
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        // SAFETY: dc와 font는 이 잣대가 사는 동안 유효하고, units와 size는 이 호출 동안 살아 있다.
        unsafe {
            let previous = SelectObject(self.dc, font);
            self.original_font.borrow_mut().get_or_insert(previous);
            GetTextExtentPoint32W(self.dc, units.as_ptr(), units.len() as i32, &mut size);
        }
        Size {
            width: size.cx,
            // 빈 글자여도 한 줄 높이는 차지한다 (그리는 쪽과 같다).
            height: size.cy.max(font_px),
        }
    }
}

impl Drop for GdiMeasure {
    fn drop(&mut self) {
        // SAFETY: 글꼴을 지우기 전에 DC에서 빼고, 우리가 만든 것만 지운다.
        unsafe {
            if let Some(original) = *self.original_font.borrow() {
                SelectObject(self.dc, original);
            }
            for &font in self.fonts.borrow().values() {
                DeleteObject(font);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
    }
}

impl Canvas for GdiCanvas {
    fn measurer(&self) -> Option<std::rc::Rc<dyn TextMeasure>> {
        Some(std::rc::Rc::new(GdiMeasure::new()))
    }

    fn text_size(&mut self, text: &str, font_px: i32) -> Size {
        self.select_font(font_px);
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        // SAFETY: units와 size는 이 호출 동안 살아 있다.
        unsafe { GetTextExtentPoint32W(self.dc, units.as_ptr(), units.len() as i32, &mut size) };
        Size {
            width: size.cx,
            // 빈 글자여도 한 줄 높이는 차지한다.
            height: size.cy.max(font_px),
        }
    }

    fn fill_rect(&mut self, rect: Rect, color: Color) {
        let area = RECT {
            left: rect.x,
            top: rect.y,
            right: rect.x + rect.width,
            bottom: rect.y + rect.height,
        };
        // SAFETY: 붓은 쓰고 바로 지운다.
        unsafe {
            let brush = CreateSolidBrush(colorref(color));
            FillRect(self.dc, &area, brush);
            DeleteObject(brush);
        }
        self.commands.push(DrawCommand::FillRect { rect, color });
    }

    fn blend_rect(&mut self, rect: Rect, color: Color, alpha: u8) {
        if rect.width > 0 && rect.height > 0 {
            // SAFETY: 한 점짜리 그림을 만들어 그 색을 늘여 덧칠하고, 만든 것은 모두 지운다.
            unsafe {
                let source = CreateCompatibleDC(self.dc);
                let dot = CreateCompatibleBitmap(self.dc, 1, 1);
                let old = SelectObject(source, dot);
                SetPixel(source, 0, 0, colorref(color));
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: alpha,
                    AlphaFormat: 0,
                };
                AlphaBlend(
                    self.dc,
                    rect.x,
                    rect.y,
                    rect.width,
                    rect.height,
                    source,
                    0,
                    0,
                    1,
                    1,
                    blend,
                );
                SelectObject(source, old);
                DeleteObject(dot);
                DeleteDC(source);
            }
        }
        self.commands
            .push(DrawCommand::BlendRect { rect, color, alpha });
    }

    fn draw_image(&mut self, x: i32, y: i32, image: &Pixmap) {
        let (width, height) = (image.width(), image.height());
        let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        // 음수 높이: 점들이 위에서 아래 순서다.
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB as _;
        // SAFETY: 그림과 같은 크기의 점 저장소를 만들어 점들을 베끼고, 비치는 정도를
        // 살려 덧칠한 뒤, 만든 것은 모두 지운다. 그림의 점은 윈도우가 바라는 모양
        // (파랑·초록·빨강·비침 순서, 색에 비침이 미리 곱해짐)과 같다.
        unsafe {
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !dib.is_null() && !bits.is_null() {
                let pixels = image.pixels();
                std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
                let source = CreateCompatibleDC(self.dc);
                let old = SelectObject(source, dib);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                AlphaBlend(
                    self.dc, x, y, width, height, source, 0, 0, width, height, blend,
                );
                SelectObject(source, old);
                DeleteDC(source);
            }
            if !dib.is_null() {
                DeleteObject(dib);
            }
        }
        self.commands.push(DrawCommand::Image {
            x,
            y,
            image: image.clone(),
        });
    }

    fn clip(&mut self, rect: Option<Rect>) {
        // SAFETY: DC는 이 캔버스가 사는 동안 살아 있다. 먼저 좁힌 것을 풀고 새로 좁힌다.
        unsafe {
            SelectClipRgn(self.dc, null_mut());
            if let Some(rect) = rect {
                IntersectClipRect(
                    self.dc,
                    rect.x,
                    rect.y,
                    rect.x + rect.width,
                    rect.y + rect.height,
                );
            }
        }
        self.commands.push(DrawCommand::Clip { rect });
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, font_px: i32, color: Color) {
        self.select_font(font_px);
        let units: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: units는 이 호출 동안 살아 있다.
        unsafe {
            SetBkMode(self.dc, TRANSPARENT as _);
            SetTextColor(self.dc, colorref(color));
            TextOutW(self.dc, x, y, units.as_ptr(), units.len() as i32);
        }
        self.commands.push(DrawCommand::Text {
            text: text.to_string(),
            x,
            y,
            font_px,
            color,
        });
    }

    // 돌린 글자: 글꼴을 그 각도로 만들어 그린다 (글자의 왼쪽 위가 (x, y)에 놓이고 그 점을
    // 가운데로 돈다). 비치는 글자: 그 자리의 화면을 베껴 그 위에 글자를 쓰고, 그것을 비치게
    // 덧칠한다. 돌리면서 비치는 글자는 그 길이 없어서, 많이 비치면 그리지 않는다.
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
        if alpha == 0 || !degrees.is_finite() {
            return;
        }
        // GDI의 각도는 시계 반대 방향, 0.1도 단위다.
        let tenths = (-(degrees.rem_euclid(360.0)) * 10.0).round() as i32 % 3600;
        if tenths == 0 {
            if alpha == 255 {
                self.draw_text(text, x, y, font_px, color);
            } else {
                self.draw_faint_text(text, x, y, font_px, color, alpha);
            }
            return;
        }
        if alpha < 64 {
            return;
        }
        self.select_turned_font(font_px, tenths);
        let units: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: units는 이 호출 동안 살아 있다.
        unsafe {
            SetBkMode(self.dc, TRANSPARENT as _);
            SetTextColor(self.dc, colorref(color));
            TextOutW(self.dc, x, y, units.as_ptr(), units.len() as i32);
        }
        self.commands.push(DrawCommand::Text {
            text: text.to_string(),
            x,
            y,
            font_px,
            color,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures");

    /// 아이콘이 있는 앱의 창에는 그 아이콘이 붙고, 없는 앱의 창은 윈도우의 기본 그대로다.
    #[test]
    fn the_window_takes_the_apps_icon() {
        for (name, expected) in [("stack.apk", true), ("hello.apk", false)] {
            let path = Path::new(FIXTURES).join(name);
            let app = App::open_in(&path, None).unwrap();
            let window = Window::open(app, (200, 200)).unwrap();
            assert!(!window.has_icon());
            window.set_icon(&path);
            assert_eq!(window.has_icon(), expected, "{name}");
        }
    }
}
