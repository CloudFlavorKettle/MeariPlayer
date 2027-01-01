//! 앱을 윈도우의 시작 메뉴에 넣고 빼기, 그리고 거기에 쓸 아이콘 파일 만들기.
//!
//! 시작 메뉴에 넣는다는 것은 현재 사용자의 시작 메뉴 폴더 안 "메아리" 폴더에 바로 가기
//! (`앱 이름.lnk`)를 하나 만드는 일이다. 바로 가기는 `meariw.exe "파일.apk"`를 가리키고,
//! 아이콘은 APK에서 꺼내 저장 폴더의 `.meari/icons/<패키지>.ico`에 적어 둔 것이다.
//! 관리자 권한이 필요 없고, 뺄 때는 메아리가 만든 그 폴더 안의 것만 지운다.

use std::path::{Path, PathBuf};

use meari_runtime::icon;

/// 시작 메뉴 안에서 메아리의 바로 가기들을 두는 폴더 이름.
const FOLDER: &str = "메아리";

/// 현재 사용자의 시작 메뉴에서 메아리의 바로 가기를 두는 폴더. 알 수 없으면 `None`
/// (윈도우가 아니거나 `APPDATA`가 없다).
pub fn folder() -> Option<PathBuf> {
    let roaming = std::env::var_os("APPDATA").filter(|value| !value.is_empty())?;
    Some(
        PathBuf::from(roaming)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(FOLDER),
    )
}

/// 앱 이름을 파일 이름으로: 파일 이름에 쓸 수 없는 글자는 빈칸으로 바꾼다. 남는 것이
/// 없으면 `fallback`(패키지 이름)을 쓴다.
pub fn file_stem(name: &str, fallback: &str) -> String {
    let clean = |text: &str| -> String {
        let replaced: String = text
            .chars()
            .map(|c| match c {
                '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        let joined = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
        joined.trim_matches('.').chars().take(80).collect()
    };
    match clean(name) {
        stem if !stem.is_empty() => stem,
        _ => match clean(fallback) {
            stem if !stem.is_empty() => stem,
            _ => "앱".to_string(),
        },
    }
}

/// 이 앱의 바로 가기가 놓일 자리.
pub fn link_path(folder: &Path, name: &str, package: &str) -> PathBuf {
    folder.join(format!("{}.lnk", file_stem(name, package)))
}

/// 이 앱이 시작 메뉴에 들어 있는가. 알 수 없으면 `None`.
pub fn is_pinned(name: &str, package: &str) -> Option<bool> {
    Some(link_path(&folder()?, name, package).is_file())
}

/// 앱 아이콘을 윈도우 아이콘 파일(.ico)의 내용으로. 크기 넷(16·32·48·256)이 들어간다.
/// 읽을 수 있는 아이콘이 없으면 `None`.
pub fn ico_bytes(apk: &Path) -> Option<Vec<u8>> {
    let mut images: Vec<(u32, Vec<u8>)> = Vec::new();
    for size in [16u32, 32, 48] {
        let picture = icon::load(apk, size as i32)?;
        // 작은 것들은 압축하지 않은 비트맵이다: 머리말, 아래 줄부터 BGRA, 빈 가림판.
        let mut image = Vec::new();
        image.extend(40u32.to_le_bytes());
        image.extend(size.to_le_bytes());
        image.extend((size * 2).to_le_bytes());
        image.extend(1u16.to_le_bytes());
        image.extend(32u16.to_le_bytes());
        image.extend([0u8; 24]);
        let pixels = icon::straight_pixels(&picture);
        for row in pixels.chunks(size as usize).rev() {
            for pixel in row {
                image.extend(pixel.to_le_bytes());
            }
        }
        let mask_row = (size as usize).div_ceil(32) * 4;
        image.extend(std::iter::repeat_n(0u8, mask_row * size as usize));
        images.push((size, image));
    }
    // 큰 것은 PNG 그대로 넣는다.
    images.push((256, icon::png_bytes(&icon::load(apk, 256)?)?));

    let mut out = Vec::new();
    out.extend(0u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend((images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, image) in &images {
        // 크기 칸은 한 바이트라 256은 0으로 적는다.
        out.extend([(*size % 256) as u8, (*size % 256) as u8, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((image.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for (_, image) in images {
        out.extend(image);
    }
    Some(out)
}

/// 앱의 아이콘 파일을 저장 폴더에 적고 그 자리를 돌려준다. 아이콘이 없는 앱이거나 적지
/// 못하면 `None`.
pub fn save_icon(root: &Path, apk: &Path, package: &str) -> Option<PathBuf> {
    let bytes = ico_bytes(apk)?;
    let folder = root.join(".meari").join("icons");
    std::fs::create_dir_all(&folder).ok()?;
    let file = folder.join(format!("{}.ico", file_stem(package, "app")));
    std::fs::write(&file, bytes).ok()?;
    Some(file)
}

/// 시작 메뉴에 넣을 앱.
pub struct Pin<'a> {
    pub apk: &'a Path,
    pub name: &'a str,
    pub package: &'a str,
    /// 앱 창을 띄우는 프로그램 (`meariw.exe`).
    pub opener: &'a Path,
    /// 메아리의 저장 폴더 (아이콘 파일을 둘 곳).
    pub root: Option<&'a Path>,
}

/// 앱을 시작 메뉴에 넣는다. 만든 바로 가기의 자리를 돌려준다.
#[cfg(windows)]
pub fn pin(pin: &Pin) -> Result<PathBuf, String> {
    let folder = folder().ok_or("시작 메뉴 폴더를 찾지 못했습니다")?;
    pin_in(&folder, pin)
}

/// [`pin`]과 같지만 바로 가기를 둘 폴더를 직접 정한다 (테스트용).
#[cfg(windows)]
pub fn pin_in(folder: &Path, pin: &Pin) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("시작 메뉴 폴더를 만들지 못했습니다: {e}"))?;
    let link = link_path(folder, pin.name, pin.package);
    let icon = pin
        .root
        .and_then(|root| save_icon(root, pin.apk, pin.package));
    let arguments = format!("\"{}\"", pin.apk.display());
    com::write_link(&link, pin.opener, &arguments, icon.as_deref(), pin.name)?;
    Ok(link)
}

/// 앱을 시작 메뉴에서 뺀다. 들어 있지 않았으면 아무 일도 하지 않는다. 폴더가 비면 폴더도
/// 지운다.
pub fn unpin(name: &str, package: &str) -> Result<(), String> {
    match folder() {
        Some(folder) => unpin_in(&folder, name, package),
        None => Ok(()),
    }
}

/// [`unpin`]과 같지만 폴더를 직접 정한다 (테스트용).
pub fn unpin_in(folder: &Path, name: &str, package: &str) -> Result<(), String> {
    let link = link_path(folder, name, package);
    match std::fs::remove_file(&link) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("바로 가기를 지우지 못했습니다: {error}")),
    }
    // 비어 있을 때만 지워진다 (남은 것이 있으면 실패하고, 그대로 둔다).
    let _ = std::fs::remove_dir(folder);
    Ok(())
}

/// 바로 가기 파일을 읽고 쓰기. 윈도우의 셸 부품(COM의 ShellLink)에 맡긴다.
#[cfg(windows)]
pub mod com {
    use std::ffi::c_void;
    use std::path::Path;
    use std::ptr::null_mut;

    use windows_sys::core::{GUID, HRESULT};
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };

    use crate::win32::wide;

    const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_C000_000000000046);
    const IID_SHELL_LINK_W: GUID = GUID::from_u128(0x000214F9_0000_0000_C000_000000000046);
    const IID_PERSIST_FILE: GUID = GUID::from_u128(0x0000010B_0000_0000_C000_000000000046);

    // 인터페이스의 메서드 번호 (표에서의 자리).
    const QUERY_INTERFACE: usize = 0;
    const RELEASE: usize = 2;
    const LINK_GET_PATH: usize = 3;
    const LINK_SET_DESCRIPTION: usize = 7;
    const LINK_GET_ARGUMENTS: usize = 10;
    const LINK_SET_ARGUMENTS: usize = 11;
    const LINK_SET_ICON_LOCATION: usize = 17;
    const LINK_SET_PATH: usize = 20;
    const FILE_LOAD: usize = 5;
    const FILE_SAVE: usize = 6;

    /// COM 객체의 `index`번째 메서드의 주소.
    ///
    /// # Safety
    /// `object`는 살아 있는 COM 객체여야 하고, 그 인터페이스에 `index`번째 메서드가 있어야 한다.
    unsafe fn method(object: *mut c_void, index: usize) -> *const c_void {
        let table = *(object as *const *const *const c_void);
        *table.add(index)
    }

    /// 글자 하나를 받는 메서드(`SetPath` 등)를 부른다.
    ///
    /// # Safety
    /// [`method`]와 같고, 그 메서드가 `(this, 글자)` 꼴이어야 한다.
    unsafe fn call_text(object: *mut c_void, index: usize, text: &str) -> HRESULT {
        type Function = unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT;
        let function: Function = std::mem::transmute(method(object, index));
        function(object, wide(text).as_ptr())
    }

    /// # Safety
    /// `object`는 살아 있는 COM 객체여야 한다.
    unsafe fn release(object: *mut c_void) {
        type Function = unsafe extern "system" fn(*mut c_void) -> u32;
        let function: Function = std::mem::transmute(method(object, RELEASE));
        function(object);
    }

    fn check(result: HRESULT, what: &str) -> Result<(), String> {
        match result {
            result if result >= 0 => Ok(()),
            result => Err(format!("{what} (오류 0x{:08X})", result as u32)),
        }
    }

    /// 빈 ShellLink 객체를 만들어 `body`에 넘긴다: (바로 가기 쪽, 파일 쪽).
    fn with_link<T>(
        body: impl FnOnce(*mut c_void, *mut c_void) -> Result<T, String>,
    ) -> Result<T, String> {
        // SAFETY: COM을 이 스레드에서 쓰겠다고 알리고, 끝나면 되돌린다. 이미 켜져 있었으면
        // (0이나 1) 그대로 쓰고 짝을 맞춰 끈다. 다른 방식으로 켜져 있었으면(음수) 끄지 않는다.
        let started = unsafe { CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32) };
        let result = (|| {
            let mut link: *mut c_void = null_mut();
            // SAFETY: 클래스·인터페이스 번호는 윈도우가 정해 둔 것이고, 결과는 link에 적힌다.
            let created = unsafe {
                CoCreateInstance(
                    &CLSID_SHELL_LINK,
                    null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_SHELL_LINK_W,
                    &mut link,
                )
            };
            check(created, "바로 가기 부품을 만들지 못했습니다")?;
            let mut file: *mut c_void = null_mut();
            // SAFETY: link는 방금 만든 살아 있는 객체다. QueryInterface는 (this, 번호, 결과) 꼴이다.
            let asked = unsafe {
                type Function = unsafe extern "system" fn(
                    *mut c_void,
                    *const GUID,
                    *mut *mut c_void,
                ) -> HRESULT;
                let function: Function = std::mem::transmute(method(link, QUERY_INTERFACE));
                function(link, &IID_PERSIST_FILE, &mut file)
            };
            let result = check(asked, "바로 가기 파일 부품을 얻지 못했습니다")
                .and_then(|()| body(link, file));
            // SAFETY: 둘 다 위에서 얻은 살아 있는 객체이고, 여기서 한 번씩만 놓는다.
            unsafe {
                if !file.is_null() {
                    release(file);
                }
                release(link);
            }
            result
        })();
        if started >= 0 {
            // SAFETY: 위의 CoInitializeEx와 짝이다.
            unsafe { CoUninitialize() };
        }
        result
    }

    /// 바로 가기 파일을 쓴다: `target`을 `arguments`와 함께 실행하고, `icon`을 아이콘으로 쓴다.
    pub fn write_link(
        link_file: &Path,
        target: &Path,
        arguments: &str,
        icon: Option<&Path>,
        description: &str,
    ) -> Result<(), String> {
        with_link(|link, file| {
            // SAFETY: link·file은 with_link가 준 살아 있는 객체이고, 부르는 메서드들의 꼴은
            // 윈도우 문서의 IShellLinkW·IPersistFile과 같다. 글자들은 호출 동안 살아 있다.
            unsafe {
                let target = target.to_string_lossy();
                check(
                    call_text(link, LINK_SET_PATH, &target),
                    "실행할 프로그램을 적지 못했습니다",
                )?;
                check(
                    call_text(link, LINK_SET_ARGUMENTS, arguments),
                    "인자를 적지 못했습니다",
                )?;
                check(
                    call_text(link, LINK_SET_DESCRIPTION, description),
                    "설명을 적지 못했습니다",
                )?;
                if let Some(icon) = icon {
                    type Function =
                        unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT;
                    let function: Function =
                        std::mem::transmute(method(link, LINK_SET_ICON_LOCATION));
                    let path = wide(&icon.to_string_lossy());
                    check(function(link, path.as_ptr(), 0), "아이콘을 적지 못했습니다")?;
                }
                type Save = unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT;
                let save: Save = std::mem::transmute(method(file, FILE_SAVE));
                let path = wide(&link_file.to_string_lossy());
                check(
                    save(file, path.as_ptr(), 1),
                    "바로 가기를 저장하지 못했습니다",
                )
            }
        })
    }

    /// 바로 가기 파일을 읽는다: (실행할 프로그램, 인자).
    pub fn read_link(link_file: &Path) -> Result<(String, String), String> {
        with_link(|link, file| {
            // SAFETY: write_link와 같다. 받는 버퍼는 넘긴 길이만큼 잡혀 있다.
            unsafe {
                type Load = unsafe extern "system" fn(*mut c_void, *const u16, u32) -> HRESULT;
                let load: Load = std::mem::transmute(method(file, FILE_LOAD));
                let path = wide(&link_file.to_string_lossy());
                check(load(file, path.as_ptr(), 0), "바로 가기를 읽지 못했습니다")?;
                let mut buffer = [0u16; 1024];
                type GetPath = unsafe extern "system" fn(
                    *mut c_void,
                    *mut u16,
                    i32,
                    *mut c_void,
                    u32,
                ) -> HRESULT;
                let get_path: GetPath = std::mem::transmute(method(link, LINK_GET_PATH));
                // 마지막 값 4: 적혀 있는 경로를 그대로 (SLGP_RAWPATH).
                let got = get_path(
                    link,
                    buffer.as_mut_ptr(),
                    buffer.len() as i32,
                    null_mut(),
                    4,
                );
                check(got, "바로 가기의 프로그램을 읽지 못했습니다")?;
                let text = |buffer: &[u16]| {
                    let end = buffer
                        .iter()
                        .position(|unit| *unit == 0)
                        .unwrap_or(buffer.len());
                    String::from_utf16_lossy(&buffer[..end])
                };
                let target = text(&buffer);
                type GetArguments =
                    unsafe extern "system" fn(*mut c_void, *mut u16, i32) -> HRESULT;
                let get_arguments: GetArguments =
                    std::mem::transmute(method(link, LINK_GET_ARGUMENTS));
                buffer.fill(0);
                let got = get_arguments(link, buffer.as_mut_ptr(), buffer.len() as i32);
                check(got, "바로 가기의 인자를 읽지 못했습니다")?;
                Ok((target, text(&buffer)))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LABEL_APK: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/stack.apk"
    );

    #[test]
    fn app_names_become_safe_file_names() {
        assert_eq!(file_stem("메아리 쌓기 계산기", "p"), "메아리 쌓기 계산기");
        assert_eq!(file_stem("a/b:c*?", "p"), "a b c");
        assert_eq!(file_stem("..", "dev.meari.x"), "dev.meari.x");
        assert_eq!(file_stem("\u{0}\n", ""), "앱");
        assert!(file_stem(&"가".repeat(500), "p").chars().count() <= 80);
    }

    /// 아이콘 파일의 모양: 머리말의 개수와 자리들이 맞고, 그림 넷이 차례로 들어 있다.
    #[test]
    fn the_icon_file_holds_four_sizes() {
        let bytes = ico_bytes(LABEL_APK.as_ref()).expect("테스트 앱에는 아이콘이 있다");
        assert_eq!(&bytes[..6], &[0, 0, 1, 0, 4, 0]);
        let mut end = 6 + 16 * 4;
        for (at, size) in [16u32, 32, 48, 256].into_iter().enumerate() {
            let entry = &bytes[6 + 16 * at..][..16];
            assert_eq!(entry[0] as u32, size % 256);
            let length = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
            assert_eq!(offset, end, "{size}");
            if size < 256 {
                let mask = (size as usize).div_ceil(32) * 4 * size as usize;
                assert_eq!(length, 40 + (size * size * 4) as usize + mask);
            } else {
                assert_eq!(&bytes[offset..offset + 4], b"\x89PNG");
            }
            end += length;
        }
        assert_eq!(end, bytes.len());
    }

    /// 넣고, 읽어 보고, 뺀다. 바로 가기는 메아리의 앱 창 프로그램과 APK를 가리킨다.
    #[cfg(windows)]
    #[test]
    fn an_app_is_pinned_and_unpinned() {
        let base = std::env::temp_dir().join(format!("meari-pin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let folder = base.join("시작 메뉴").join("메아리");
        let root = base.join("data");
        let opener = std::env::current_exe().unwrap();
        let pin = Pin {
            apk: LABEL_APK.as_ref(),
            name: "메아리 쌓기 계산기",
            package: "dev.meari.stack",
            opener: &opener,
            root: Some(&root),
        };
        let link = pin_in(&folder, &pin).unwrap();
        assert_eq!(link, folder.join("메아리 쌓기 계산기.lnk"));
        assert!(link.is_file());
        assert!(root.join(".meari/icons/dev.meari.stack.ico").is_file());
        let (target, arguments) = com::read_link(&link).unwrap();
        assert_eq!(Path::new(&target), opener);
        assert_eq!(arguments, format!("\"{LABEL_APK}\""));
        // 다시 넣어도 된다 (덮어쓴다).
        pin_in(&folder, &pin).unwrap();

        unpin_in(&folder, pin.name, pin.package).unwrap();
        assert!(!link.exists());
        assert!(!folder.exists(), "비게 된 폴더도 지운다");
        // 없는 것을 빼도 오류가 아니다.
        unpin_in(&folder, pin.name, pin.package).unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }
}
