//! `.apk` 파일 연결: 탐색기에서 더블클릭하면 메아리로 열리게 한다.
//!
//! 현재 사용자의 레지스트리(`HKEY_CURRENT_USER\Software\Classes`)에만 쓰므로 관리자
//! 권한이 필요 없다. 만드는 키:
//!
//! ```text
//! MeariPlayer.apk                     파일 종류. shell\open\command에 실행 명령
//! Applications\meariw.exe             "연결 프로그램" 목록에 보일 이름
//! .apk                                기본값이 비어 있을 때만 MeariPlayer.apk로 지정
//! .apk\OpenWithProgids                "연결 프로그램" 후보로 추가
//! ```
//!
//! 다른 프로그램이 이미 `.apk`의 기본 프로그램이면 덮어쓰지 않는다.

use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
    RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

use crate::win32::wide;

/// 현재 사용자의 파일 연결이 있는 곳 (`HKEY_CURRENT_USER` 아래).
pub const USER_CLASSES: &str = "Software\\Classes";
/// 메아리가 여는 파일 종류의 이름.
pub const PROG_ID: &str = "MeariPlayer.apk";
const OPENER_EXE: &str = "meariw.exe";
const FRIENDLY_NAME: &str = "메아리 플레이어";

fn error(what: &str, code: u32) -> String {
    format!("레지스트리 {what} 실패 (윈도우 오류 코드 {code})")
}

/// 열려 있는 레지스트리 키. 버려질 때 닫힌다.
struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: 우리가 열어서 아직 닫지 않은 키다.
        unsafe { RegCloseKey(self.0) };
    }
}

impl Key {
    /// `HKEY_CURRENT_USER\{path}`를 연다. 없으면 만든다.
    fn create(path: &str) -> Result<Key, String> {
        let path_w = wide(path);
        let mut key: HKEY = null_mut();
        // SAFETY: path_w는 널 종료 문자열이고 key는 유효한 출력 자리다.
        let code = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                path_w.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE,
                null(),
                &mut key,
                null_mut(),
            )
        };
        match code {
            ERROR_SUCCESS => Ok(Key(key)),
            code => Err(error(&format!("키 만들기({path})"), code)),
        }
    }

    /// `HKEY_CURRENT_USER\{path}`를 연다. 없으면 `None`.
    fn open(path: &str) -> Result<Option<Key>, String> {
        let path_w = wide(path);
        let mut key: HKEY = null_mut();
        // SAFETY: path_w는 널 종료 문자열이고 key는 유효한 출력 자리다.
        let code = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                path_w.as_ptr(),
                0,
                KEY_READ | KEY_WRITE,
                &mut key,
            )
        };
        match code {
            ERROR_SUCCESS => Ok(Some(Key(key))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => Err(error(&format!("키 열기({path})"), code)),
        }
    }

    /// 문자열 값을 쓴다. `name`이 `None`이면 키의 기본값.
    fn set_string(&self, name: Option<&str>, value: &str) -> Result<(), String> {
        let name_w = name.map(wide);
        let value_w = wide(value);
        // SAFETY: 포인터들은 이 호출 동안 살아 있고, 크기는 널까지 포함한 바이트 수다.
        let code = unsafe {
            RegSetValueExW(
                self.0,
                name_w.as_ref().map_or(null(), |n| n.as_ptr()),
                0,
                REG_SZ,
                value_w.as_ptr().cast(),
                (value_w.len() * 2) as u32,
            )
        };
        match code {
            ERROR_SUCCESS => Ok(()),
            code => Err(error("값 쓰기", code)),
        }
    }

    /// 문자열 값을 읽는다. 없거나 문자열이 아니면 `None`.
    fn get_string(&self, name: Option<&str>) -> Option<String> {
        let name_w = name.map(wide);
        let name_ptr = name_w.as_ref().map_or(null(), |n| n.as_ptr());
        let mut bytes: u32 = 0;
        // SAFETY: 먼저 필요한 크기만 묻고, 그 크기의 버퍼로 다시 읽는다.
        unsafe {
            let code = RegGetValueW(
                self.0,
                null(),
                name_ptr,
                RRF_RT_REG_SZ,
                null_mut(),
                null_mut(),
                &mut bytes,
            );
            if code != ERROR_SUCCESS {
                return None;
            }
            let mut buffer = vec![0u16; (bytes as usize).div_ceil(2)];
            let code = RegGetValueW(
                self.0,
                null(),
                name_ptr,
                RRF_RT_REG_SZ,
                null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            );
            if code != ERROR_SUCCESS {
                return None;
            }
            let length = buffer
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(buffer.len());
            Some(String::from_utf16_lossy(&buffer[..length]))
        }
    }

    /// 값을 지운다. 원래 없었어도 성공이다.
    fn delete_value(&self, name: Option<&str>) -> Result<(), String> {
        let name_w = name.map(wide);
        // SAFETY: 이름은 이 호출 동안 살아 있는 널 종료 문자열이거나 null(기본값)이다.
        let code =
            unsafe { RegDeleteValueW(self.0, name_w.as_ref().map_or(null(), |n| n.as_ptr())) };
        match code {
            ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
            code => Err(error("값 지우기", code)),
        }
    }
}

/// `HKEY_CURRENT_USER\{path}`와 그 아래를 모두 지운다. 원래 없었어도 성공이다.
fn delete_tree(path: &str) -> Result<(), String> {
    let path_w = wide(path);
    // SAFETY: path_w는 널 종료 문자열이다.
    match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path_w.as_ptr()) } {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        code => Err(error(&format!("키 지우기({path})"), code)),
    }
}

/// `.apk`를 `opener`(meariw.exe의 경로)로 열도록 등록한다.
///
/// `classes`는 파일 연결이 있는 곳으로, 실제로는 [`USER_CLASSES`]다.
/// 메아리가 `.apk`의 기본 프로그램이 되었으면 `true`, 다른 프로그램이 이미 기본이라
/// 후보로만 추가했으면 `false`.
pub fn register(classes: &str, opener: &Path) -> Result<bool, String> {
    let command = format!("\"{}\" \"%1\"", opener.display());

    Key::create(&format!("{classes}\\{PROG_ID}"))?.set_string(None, "안드로이드 앱")?;
    Key::create(&format!("{classes}\\{PROG_ID}\\shell\\open\\command"))?
        .set_string(None, &command)?;

    let application = format!("{classes}\\Applications\\{OPENER_EXE}");
    Key::create(&application)?.set_string(Some("FriendlyAppName"), FRIENDLY_NAME)?;
    Key::create(&format!("{application}\\shell\\open\\command"))?.set_string(None, &command)?;
    Key::create(&format!("{application}\\SupportedTypes"))?.set_string(Some(".apk"), "")?;

    let extension = Key::create(&format!("{classes}\\.apk"))?;
    Key::create(&format!("{classes}\\.apk\\OpenWithProgids"))?.set_string(Some(PROG_ID), "")?;
    match extension.get_string(None).as_deref() {
        None | Some("") => extension.set_string(None, PROG_ID)?,
        Some(current) if current == PROG_ID => {}
        Some(_) => return Ok(false),
    }
    Ok(true)
}

/// 메아리가 `.apk`를 열도록 등록되어 있는가 ([`register`]를 한 적이 있는가).
pub fn is_registered(classes: &str) -> bool {
    matches!(Key::open(&format!("{classes}\\{PROG_ID}")), Ok(Some(_)))
}

/// [`register`]가 만든 것을 지운다. 다른 프로그램의 설정은 건드리지 않는다.
pub fn unregister(classes: &str) -> Result<(), String> {
    delete_tree(&format!("{classes}\\{PROG_ID}"))?;
    delete_tree(&format!("{classes}\\Applications\\{OPENER_EXE}"))?;
    if let Some(candidates) = Key::open(&format!("{classes}\\.apk\\OpenWithProgids"))? {
        candidates.delete_value(Some(PROG_ID))?;
    }
    if let Some(extension) = Key::open(&format!("{classes}\\.apk"))? {
        if extension.get_string(None).as_deref() == Some(PROG_ID) {
            extension.delete_value(None)?;
        }
    }
    Ok(())
}

/// 파일 연결이 바뀌었음을 탐색기에 알린다 (아이콘과 더블클릭 동작이 바로 반영되게).
pub fn notify_shell() {
    // SAFETY: 이 알림은 추가 데이터가 없어 두 포인터 모두 null이다.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as _, SHCNF_IDLIST, null(), null()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 테스트는 실제 파일 연결을 건드리지 않도록 따로 만든 자리에서 한다.
    struct Sandbox(String);

    impl Sandbox {
        fn new(name: &str) -> Sandbox {
            let root = format!("Software\\MeariPlayerTest-{}-{name}", std::process::id());
            delete_tree(&root).unwrap();
            Sandbox(root)
        }

        fn classes(&self) -> String {
            format!("{}\\Classes", self.0)
        }

        fn read(&self, key: &str, name: Option<&str>) -> Option<String> {
            Key::open(&format!("{}\\{key}", self.classes()))
                .unwrap()?
                .get_string(name)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            delete_tree(&self.0).unwrap();
        }
    }

    const OPENER: &str = "C:\\Program Files\\Meari\\meariw.exe";
    const COMMAND: &str = "\"C:\\Program Files\\Meari\\meariw.exe\" \"%1\"";

    #[test]
    fn register_makes_meari_the_default_when_nothing_else_is() {
        let sandbox = Sandbox::new("fresh");
        assert!(register(&sandbox.classes(), Path::new(OPENER)).unwrap());

        assert_eq!(sandbox.read(".apk", None).as_deref(), Some(PROG_ID));
        assert_eq!(
            sandbox
                .read(".apk\\OpenWithProgids", Some(PROG_ID))
                .as_deref(),
            Some("")
        );
        let command = format!("{PROG_ID}\\shell\\open\\command");
        assert_eq!(sandbox.read(&command, None).as_deref(), Some(COMMAND));
        assert_eq!(
            sandbox
                .read("Applications\\meariw.exe", Some("FriendlyAppName"))
                .as_deref(),
            Some("메아리 플레이어")
        );

        // 다시 등록해도 같은 결과다 (경로가 바뀌었을 때 다시 실행하는 경우).
        assert!(register(&sandbox.classes(), Path::new(OPENER)).unwrap());
    }

    #[test]
    fn unregister_removes_everything_it_added() {
        let sandbox = Sandbox::new("remove");
        register(&sandbox.classes(), Path::new(OPENER)).unwrap();
        unregister(&sandbox.classes()).unwrap();

        assert_eq!(sandbox.read(".apk", None), None);
        assert_eq!(sandbox.read(".apk\\OpenWithProgids", Some(PROG_ID)), None);
        assert!(Key::open(&format!("{}\\{PROG_ID}", sandbox.classes()))
            .unwrap()
            .is_none());
        assert!(
            Key::open(&format!("{}\\Applications\\meariw.exe", sandbox.classes()))
                .unwrap()
                .is_none()
        );

        // 등록한 적이 없어도 해제는 성공한다.
        unregister(&sandbox.classes()).unwrap();
    }

    #[test]
    fn another_programs_default_is_left_alone() {
        let sandbox = Sandbox::new("other");
        let extension = format!("{}\\.apk", sandbox.classes());
        Key::create(&extension)
            .unwrap()
            .set_string(None, "OtherTool.apk")
            .unwrap();

        assert!(!register(&sandbox.classes(), Path::new(OPENER)).unwrap());
        assert_eq!(sandbox.read(".apk", None).as_deref(), Some("OtherTool.apk"));
        // 후보로는 추가된다.
        assert_eq!(
            sandbox
                .read(".apk\\OpenWithProgids", Some(PROG_ID))
                .as_deref(),
            Some("")
        );

        unregister(&sandbox.classes()).unwrap();
        assert_eq!(sandbox.read(".apk", None).as_deref(), Some("OtherTool.apk"));
        assert_eq!(sandbox.read(".apk\\OpenWithProgids", Some(PROG_ID)), None);
    }
}
