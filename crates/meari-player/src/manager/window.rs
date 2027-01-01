//! 관리 창의 윈도우 쪽: [`view`](super::view)가 만든 도형을 그리고, 누른 자리를
//! [`Manager`]에 전한다.
//!
//! 도형은 [`raster`](super::raster)가 점들에 직접 그리고, 글자는 GDI가 그 위에 얹는다.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject,
    EndPaint, GdiFlush, GetTextExtentPoint32W, InvalidateRect, RedrawWindow, ScreenToClient,
    SelectObject, SetBkMode, SetTextColor, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, HDC,
    HFONT, OUT_DEFAULT_PRECIS, PAINTSTRUCT, RDW_INVALIDATE, RDW_UPDATENOW, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Shell::{
    DragAcceptFiles, DragFinish, DragQueryFileW, SetCurrentProcessExplicitAppUserModelID,
    ShellExecuteW, HDROP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW, IsWindow, KillTimer, LoadCursorW,
    PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TranslateMessage, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, GWLP_USERDATA, IDC_ARROW, IDC_HAND, MSG, SWP_NOMOVE, SWP_NOZORDER, SW_SHOW,
    SW_SHOWNORMAL, WM_DESTROY, WM_DROPFILES, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_NCCREATE, WM_PAINT, WM_SETCURSOR, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};

use super::raster::{self, Surface};
use super::view::{self, Argb, Font, Measure, Scene, Shape, LARGE_SIZE, SMALL_SIZE};
use super::{Effect, Manager};
use crate::assoc;
use crate::win32::{show_error, wide};

/// 클립보드의 유니코드 글 형식.
const CF_UNICODETEXT: u32 = 13;
/// `WM_SETCURSOR`의 lParam 아래쪽: 마우스가 창 안쪽에 있음.
const HTCLIENT: LPARAM = 1;
const TIMER_ID: usize = 1;

/// 메아리 관리 창을 띄우고 사용자가 닫을 때까지 돈다.
pub fn open_manager() -> Result<(), String> {
    let opener = std::env::current_exe()
        .map_err(|e| format!("실행 파일의 위치를 알 수 없습니다: {e}"))?
        .with_file_name("meariw.exe");
    let id = wide("MeariPlayer.Manager");
    // SAFETY: id는 이 호출 동안 살아 있는 널 종료 문자열이다.
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()) };
    let mut manager = Manager::new(meari_runtime::default_data_root(), opener);
    manager.associated = Some(assoc::is_registered(assoc::USER_CLASSES));
    ManagerWindow::open(manager)?.run();
    Ok(())
}

/// 글꼴을 만들어 두고 글자 너비를 재는 것.
struct Fonts {
    /// 재는 데만 쓰는 DC.
    dc: HDC,
    made: HashMap<Font, HFONT>,
}

impl Fonts {
    fn new() -> Fonts {
        Fonts {
            // SAFETY: 화면과 맞는 메모리 DC를 만든다. Drop에서 지운다.
            dc: unsafe { CreateCompatibleDC(null_mut()) },
            made: HashMap::new(),
        }
    }

    fn get(&mut self, font: Font) -> HFONT {
        *self.made.entry(font).or_insert_with(|| {
            let face = wide(if font.mono {
                "Consolas"
            } else {
                "Malgun Gothic"
            });
            // SAFETY: face는 이 호출 동안 살아 있는 널 종료 문자열이다. 높이가 음수면
            // 글자 크기(픽셀)로 받아들인다.
            unsafe {
                CreateFontW(
                    -font.px,
                    0,
                    0,
                    0,
                    if font.bold { 700 } else { 400 },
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
        })
    }
}

impl Measure for Fonts {
    fn width(&mut self, text: &str, font: Font) -> f32 {
        let handle = self.get(font);
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        // SAFETY: dc와 글꼴은 이 구조체가 살아 있는 동안 유효하고, units와 size는 이
        // 호출 동안 살아 있다.
        unsafe {
            SelectObject(self.dc, handle);
            GetTextExtentPoint32W(self.dc, units.as_ptr(), units.len() as i32, &mut size);
        }
        size.cx as f32
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        // SAFETY: DC를 먼저 지워 글꼴을 놓게 한 뒤, 우리가 만든 글꼴을 지운다.
        unsafe {
            DeleteDC(self.dc);
            for &font in self.made.values() {
                DeleteObject(font);
            }
        }
    }
}

struct State {
    manager: Manager,
    fonts: Fonts,
    /// 마지막으로 그린 화면. 누른 자리를 찾을 때 쓴다.
    scene: Scene,
}

pub struct ManagerWindow {
    hwnd: HWND,
    // 창 프로시저가 이 주소를 들고 있으므로 Box로 자리를 고정한다.
    state: Box<RefCell<State>>,
}

/// 안쪽 크기가 `size`가 되는 창의 바깥 크기.
fn outer_size(size: (i32, i32)) -> (i32, i32) {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: size.0,
        bottom: size.1,
    };
    // SAFETY: rect는 이 호출 동안 살아 있다.
    unsafe { AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, 0, 0) };
    (rect.right - rect.left, rect.bottom - rect.top)
}

impl ManagerWindow {
    pub fn open(manager: Manager) -> Result<ManagerWindow, String> {
        let state = Box::new(RefCell::new(State {
            manager,
            fonts: Fonts::new(),
            scene: Scene::default(),
        }));
        let class_name = wide("MeariManagerWindow");
        let title = wide("메아리 플레이어");
        let (width, height) = outer_size(LARGE_SIZE);
        // SAFETY: 넘기는 포인터들(클래스 이름, 제목, 상태)은 이 호출들이 끝날 때까지
        // 살아 있고, 상태는 ManagerWindow가 살아 있는 동안 같은 주소에 있다.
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
            RegisterClassW(&class);
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                width,
                height,
                null_mut(),
                null_mut(),
                instance,
                &*state as *const RefCell<State> as *const c_void,
            )
        };
        if hwnd.is_null() {
            // SAFETY: 인자 없는 단순 조회다.
            let code = unsafe { GetLastError() };
            return Err(format!("창을 만들지 못했습니다 (윈도우 오류 코드 {code})"));
        }
        // SAFETY: 방금 만든 유효한 창 핸들이다.
        unsafe {
            DragAcceptFiles(hwnd, 1);
            SetTimer(hwnd, TIMER_ID, 500, None);
            ShowWindow(hwnd, SW_SHOW);
        }
        let window = ManagerWindow { hwnd, state };
        window.paint_now();
        Ok(window)
    }

    fn paint_now(&self) {
        // SAFETY: 창이 살아 있을 때만 부른다.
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
    }

    /// 마지막으로 그린 화면.
    pub fn scene(&self) -> Scene {
        self.state.borrow().scene.clone()
    }

    /// 창의 `(x, y)`를 마우스로 누른 것과 같은 메시지를 보내고 다시 그린다.
    pub fn click(&self, x: i32, y: i32) {
        let position = ((y as u16 as LPARAM) << 16) | (x as u16 as LPARAM);
        // SAFETY: 창이 살아 있을 때만 메시지를 보낸다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                SendMessageW(self.hwnd, WM_LBUTTONDOWN, 1, position);
                SendMessageW(self.hwnd, WM_LBUTTONUP, 0, position);
            }
        }
        self.paint_now();
    }

    /// 앱이 끝났는지 등을 지금 살피고 다시 그린다 (보통은 0.5초마다 저절로 한다).
    pub fn refresh(&self) {
        self.state.borrow_mut().manager.tick();
        self.paint_now();
    }

    /// 창을 띄우지 않고 APK를 목록에 넣는다 (끌어다 놓은 것과 같다).
    pub fn add(&self, path: &Path) -> Result<(), String> {
        let result = self.state.borrow_mut().manager.add(path);
        self.paint_now();
        result
    }

    /// 사용자가 창을 닫을 때까지 메시지를 처리한다.
    pub fn run(self) {
        // SAFETY: MSG는 0으로 채워도 유효한 단순 구조체이고, GetMessageW가 채운 것을
        // 그대로 넘긴다.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

impl Drop for ManagerWindow {
    fn drop(&mut self) {
        // SAFETY: 창이 아직 살아 있을 때만 없앤다. 상태보다 창을 먼저 없앤다.
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = lparam as *const CREATESTRUCTW;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize);
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<State>;
    if state.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    // 상태는 ManagerWindow가 살아 있는 동안 유효하다.
    let state = &*state;

    match message {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            paint(hwnd, state);
            0
        }
        WM_LBUTTONUP => {
            let x = (lparam & 0xFFFF) as u16 as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
            // 알림 상자나 파일 고르기 창이 떠 있는 동안에는 상태를 쥐고 있지 않도록,
            // 할 일만 받아 두고 상태를 놓은 뒤에 한다.
            let effect = state.try_borrow_mut().ok().and_then(|mut state| {
                let action = state.scene.action_at(x, y)?;
                Some(state.manager.act(action))
            });
            if let Some(effect) = effect {
                apply(hwnd, state, effect);
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_TIMER => {
            let changed = state
                .try_borrow_mut()
                .map(|mut state| state.manager.tick())
                .unwrap_or(false);
            if changed {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_DROPFILES => {
            let drop = wparam as HDROP;
            let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
            let mut paths = Vec::new();
            for index in 0..count {
                let length = DragQueryFileW(drop, index, null_mut(), 0) as usize;
                let mut buffer = vec![0u16; length + 1];
                let written = DragQueryFileW(drop, index, buffer.as_mut_ptr(), buffer.len() as u32);
                paths.push(PathBuf::from(String::from_utf16_lossy(
                    &buffer[..written as usize],
                )));
            }
            DragFinish(drop);
            add_files(hwnd, state, &paths);
            0
        }
        WM_SETCURSOR if (lparam & 0xFFFF) == HTCLIENT => {
            // 누를 수 있는 것 위에서는 손 모양으로 바꾼다.
            let mut point = POINT { x: 0, y: 0 };
            GetCursorPos(&mut point);
            ScreenToClient(hwnd, &mut point);
            let over = state
                .try_borrow()
                .map(|state| state.scene.action_at(point.x, point.y).is_some())
                .unwrap_or(false);
            SetCursor(LoadCursorW(
                null_mut(),
                if over { IDC_HAND } else { IDC_ARROW },
            ));
            1
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

/// APK들을 목록에 넣는다. 넣지 못한 것은 알린다.
unsafe fn add_files(hwnd: HWND, state: &RefCell<State>, paths: &[PathBuf]) {
    let mut errors = Vec::new();
    for path in paths {
        if let Ok(mut state) = state.try_borrow_mut() {
            if let Err(error) = state.manager.add(path) {
                errors.push(error);
            }
        }
    }
    InvalidateRect(hwnd, null(), 0);
    if !errors.is_empty() {
        show_error(&errors.join("\n\n"));
    }
}

/// 누른 뒤에 창이 해 줘야 하는 일을 한다. 상태를 쥐지 않은 채로 불린다.
unsafe fn apply(hwnd: HWND, state: &RefCell<State>, effect: Effect) {
    match effect {
        Effect::None => {}
        Effect::Error(message) => show_error(&message),
        Effect::Resize(small) => {
            let (width, height) = outer_size(if small { SMALL_SIZE } else { LARGE_SIZE });
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                width,
                height,
                SWP_NOMOVE | SWP_NOZORDER,
            );
        }
        Effect::PickFile => {
            if let Some(path) = pick_apk(hwnd) {
                add_files(hwnd, state, &[path]);
            }
        }
        Effect::Copy(text) => {
            let done = copy_to_clipboard(hwnd, &text);
            if let Ok(mut state) = state.try_borrow_mut() {
                state.manager.copy_label = Some(
                    if done {
                        "복사했어요"
                    } else {
                        "복사하지 못했어요"
                    }
                    .to_string(),
                );
            }
        }
        Effect::OpenFolder(folder) => {
            let (verb, folder) = (wide("open"), wide(&folder.to_string_lossy()));
            ShellExecuteW(
                hwnd,
                verb.as_ptr(),
                folder.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
        }
        Effect::TogglePin { apk, name, package } => {
            let result = match crate::shortcut::is_pinned(&name, &package) {
                Some(true) => crate::shortcut::unpin(&name, &package),
                _ => std::env::current_exe()
                    .map_err(|e| e.to_string())
                    .and_then(|exe| {
                        let root = meari_runtime::default_data_root();
                        crate::shortcut::pin(&crate::shortcut::Pin {
                            apk: &apk,
                            name: &name,
                            package: &package,
                            opener: &exe.with_file_name("meariw.exe"),
                            root: root.as_deref(),
                        })
                        .map(|_| ())
                    }),
            };
            if let Err(message) = result {
                show_error(&message);
            }
        }
        Effect::ToggleAssociation => {
            let result = toggle_association();
            let now = assoc::is_registered(assoc::USER_CLASSES);
            if let Ok(mut state) = state.try_borrow_mut() {
                state.manager.associated = Some(now);
            }
            if let Err(message) = result {
                show_error(&message);
            }
        }
    }
}

/// `.apk` 더블클릭 연결을 켜져 있으면 끄고, 꺼져 있으면 켠다.
fn toggle_association() -> Result<(), String> {
    if assoc::is_registered(assoc::USER_CLASSES) {
        assoc::unregister(assoc::USER_CLASSES)?;
    } else {
        let opener = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("meariw.exe");
        if !opener.is_file() {
            return Err(format!(
                "{}가 없어서 연결하지 못했습니다.",
                opener.display()
            ));
        }
        assoc::register(assoc::USER_CLASSES, &opener)?;
    }
    assoc::notify_shell();
    Ok(())
}

/// 파일 고르기 창을 띄운다. 고르지 않았으면 `None`.
unsafe fn pick_apk(hwnd: HWND) -> Option<PathBuf> {
    let filter: Vec<u16> = "안드로이드 앱 (*.apk)\0*.apk\0모든 파일\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = wide("메아리에 넣을 앱 고르기");
    let mut file = vec![0u16; 4096];
    let mut dialog: OPENFILENAMEW = std::mem::zeroed();
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    dialog.hwndOwner = hwnd;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrFile = file.as_mut_ptr();
    dialog.nMaxFile = file.len() as u32;
    dialog.lpstrTitle = title.as_ptr();
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY;
    if GetOpenFileNameW(&mut dialog) == 0 {
        return None;
    }
    let length = file.iter().position(|&unit| unit == 0)?;
    Some(PathBuf::from(String::from_utf16_lossy(&file[..length])))
}

unsafe fn copy_to_clipboard(hwnd: HWND, text: &str) -> bool {
    let units = wide(text);
    if OpenClipboard(hwnd) == 0 {
        return false;
    }
    EmptyClipboard();
    let bytes = units.len() * 2;
    let memory = GlobalAlloc(GMEM_MOVEABLE, bytes);
    let mut done = false;
    if !memory.is_null() {
        let target = GlobalLock(memory) as *mut u16;
        if !target.is_null() {
            std::ptr::copy_nonoverlapping(units.as_ptr(), target, units.len());
            GlobalUnlock(memory);
            // 성공하면 메모리는 클립보드의 것이 된다.
            done = !SetClipboardData(CF_UNICODETEXT, memory as _).is_null();
        }
    }
    CloseClipboard();
    done
}

/// 화면을 그린다. 화면 밖의 비트맵에 다 그린 뒤 한 번에 창으로 옮긴다.
unsafe fn paint(hwnd: HWND, state: &RefCell<State>) {
    let mut paint_info: PAINTSTRUCT = std::mem::zeroed();
    let window_dc = BeginPaint(hwnd, &mut paint_info);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let (width, height) = (client.right - client.left, client.bottom - client.top);
    if width > 0 && height > 0 {
        if let Ok(mut state) = state.try_borrow_mut() {
            let state = &mut *state;
            let model = state.manager.model();
            let scene = view::build(&model, width, height, &mut state.fonts);

            // 점들을 직접 볼 수 있는 비트맵을 만든다 (위에서 아래로, 점 하나에 4바이트).
            // 도형(GDI+)과 글자(GDI)가 같은 점들 위에 그린다.
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut c_void = null_mut();
            let buffer_dc = CreateCompatibleDC(window_dc);
            let bitmap =
                CreateDIBSection(window_dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bitmap.is_null() && !bits.is_null() {
                let old_bitmap = SelectObject(buffer_dc, bitmap);
                draw(
                    buffer_dc,
                    bits as *mut u8,
                    (width, height),
                    &scene,
                    &mut state.fonts,
                );
                BitBlt(window_dc, 0, 0, width, height, buffer_dc, 0, 0, SRCCOPY);
                SelectObject(buffer_dc, old_bitmap);
                DeleteObject(bitmap);
            }
            DeleteDC(buffer_dc);
            state.scene = scene;
        }
    }
    EndPaint(hwnd, &paint_info);
}

/// `0xAARRGGBB`의 색을 GDI의 `0x00BBGGRR`로.
fn colorref(color: Argb) -> u32 {
    ((color & 0xFF) << 16) | (color & 0xFF00) | ((color >> 16) & 0xFF)
}

/// 화면을 그린다. `bits`는 `dc`에 골라 둔 비트맵의 점들(`size` 크기)이다.
unsafe fn draw(dc: HDC, bits: *mut u8, size: (i32, i32), scene: &Scene, fonts: &mut Fonts) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    SetBkMode(dc, TRANSPARENT as _);
    let original_font = SelectObject(
        dc,
        fonts.get(Font {
            px: 16,
            bold: false,
            mono: false,
        }),
    );
    for shape in &scene.shapes {
        if let Shape::Text {
            text,
            x,
            y,
            font,
            color,
        } = shape
        {
            let units: Vec<u16> = text.encode_utf16().collect();
            SelectObject(dc, fonts.get(*font));
            SetTextColor(dc, colorref(*color));
            TextOutW(
                dc,
                x.round() as i32,
                y.round() as i32,
                units.as_ptr(),
                units.len() as i32,
            );
        } else {
            // 앞서 얹은 글자가 점들에 다 반영된 뒤에 도형을 그린다.
            GdiFlush();
            // SAFETY: bits는 width×height 점(점마다 4바이트)을 가리키고, 이 조각은
            // 이 도형을 그리는 동안만 쓴다.
            let pixels = std::slice::from_raw_parts_mut(bits, width * height * 4);
            raster::draw(
                &mut Surface {
                    pixels,
                    width,
                    height,
                },
                shape,
            );
        }
    }
    GdiFlush();
    SelectObject(dc, original_font);
}
