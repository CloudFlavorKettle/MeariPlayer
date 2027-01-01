//! 윈도우의 키를 안드로이드의 키 번호로 바꾸기. 윈도우 코드가 없어 어디서나 테스트된다.

use meari_runtime::keys;

/// 윈도우의 가상 키 번호 (`VK_*`) 가운데 쓰는 것들.
pub mod vk {
    pub const BACK: u32 = 0x08;
    pub const TAB: u32 = 0x09;
    pub const RETURN: u32 = 0x0D;
    pub const ESCAPE: u32 = 0x1B;
    pub const SPACE: u32 = 0x20;
    pub const END: u32 = 0x23;
    pub const HOME: u32 = 0x24;
    pub const LEFT: u32 = 0x25;
    pub const UP: u32 = 0x26;
    pub const RIGHT: u32 = 0x27;
    pub const DOWN: u32 = 0x28;
    pub const DELETE: u32 = 0x2E;
    /// 메뉴 키 (오른쪽 Ctrl 옆).
    pub const APPS: u32 = 0x5D;
}

/// 윈도우의 가상 키를 안드로이드의 키 번호로 바꾼다. 짝이 없는 키는 `None`.
///
/// Esc는 폰의 "뒤로" 버튼, 방향키는 방향 패드, 메뉴 키는 "메뉴" 버튼이 된다.
pub fn android_key(virtual_key: u32) -> Option<i32> {
    Some(match virtual_key {
        vk::ESCAPE => keys::BACK,
        vk::LEFT => keys::DPAD_LEFT,
        vk::UP => keys::DPAD_UP,
        vk::RIGHT => keys::DPAD_RIGHT,
        vk::DOWN => keys::DPAD_DOWN,
        vk::RETURN => keys::ENTER,
        vk::SPACE => keys::SPACE,
        vk::TAB => keys::TAB,
        vk::BACK => keys::DEL,
        vk::DELETE => keys::FORWARD_DEL,
        vk::HOME => keys::MOVE_HOME,
        vk::END => keys::MOVE_END,
        vk::APPS => keys::MENU,
        // 숫자와 글자는 윈도우에서 글자 코드와 같고, 안드로이드에서는 차례로 이어진다.
        0x30..=0x39 => keys::DIGIT_0 + (virtual_key - 0x30) as i32,
        0x41..=0x5A => keys::A + (virtual_key - 0x41) as i32,
        _ => return None,
    })
}

/// 명령줄에서 쓰는 키 이름(`left`, `back`, `a`, `7` 등)을 윈도우의 가상 키로 바꾼다.
pub fn virtual_key_named(name: &str) -> Option<u32> {
    let name = name.to_ascii_lowercase();
    Some(match name.as_str() {
        "left" => vk::LEFT,
        "right" => vk::RIGHT,
        "up" => vk::UP,
        "down" => vk::DOWN,
        "back" | "esc" => vk::ESCAPE,
        "enter" => vk::RETURN,
        "space" => vk::SPACE,
        "tab" => vk::TAB,
        "backspace" => vk::BACK,
        "delete" => vk::DELETE,
        "home" => vk::HOME,
        "end" => vk::END,
        "menu" => vk::APPS,
        _ => {
            let mut letters = name.chars();
            match (letters.next(), letters.next()) {
                (Some(letter @ ('a'..='z' | '0'..='9')), None) => {
                    letter.to_ascii_uppercase() as u32
                }
                _ => return None,
            }
        }
    })
}

/// 마우스 휠 한 칸에 화면이 밀리는 양 (픽셀).
pub const WHEEL_STEP: i32 = 48;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_android_codes() {
        assert_eq!(android_key(vk::LEFT), Some(21));
        assert_eq!(android_key(vk::UP), Some(19));
        assert_eq!(android_key(vk::ESCAPE), Some(4));
        assert_eq!(android_key('A' as u32), Some(29));
        assert_eq!(android_key('Z' as u32), Some(54));
        assert_eq!(android_key('0' as u32), Some(7));
        assert_eq!(android_key('9' as u32), Some(16));
        // F1처럼 짝이 없는 키.
        assert_eq!(android_key(0x70), None);
    }

    #[test]
    fn key_names_are_understood() {
        assert_eq!(virtual_key_named("left"), Some(vk::LEFT));
        assert_eq!(virtual_key_named("Back"), Some(vk::ESCAPE));
        assert_eq!(virtual_key_named("q"), Some('Q' as u32));
        assert_eq!(virtual_key_named("5"), Some('5' as u32));
        assert_eq!(virtual_key_named("f1"), None);
        assert_eq!(virtual_key_named(""), None);
    }
}
