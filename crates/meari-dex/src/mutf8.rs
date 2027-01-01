//! DEX의 문자열 인코딩인 "수정된 UTF-8"(MUTF-8) 디코더.
//!
//! 보통 UTF-8과 다른 점: U+0000을 `C0 80` 두 바이트로 적고, BMP 밖의 글자는
//! UTF-16 서러게이트 두 개를 각각 3바이트로 적는다. 4바이트 형식은 없다.

use crate::{Error, Result};

/// `data`의 맨 앞에서 0 바이트가 나올 때까지 읽어 UTF-16 단위들로 돌려준다.
pub(crate) fn decode_utf16(data: &[u8]) -> Result<Vec<u16>> {
    let bad = || Error::Invalid("문자열 인코딩(MUTF-8)이 잘못되었습니다".into());
    let mut units = Vec::new();
    let mut bytes = data.iter().copied();
    let continuation = |bytes: &mut dyn Iterator<Item = u8>| -> Result<u16> {
        match bytes.next() {
            Some(b) if b & 0xC0 == 0x80 => Ok((b & 0x3F) as u16),
            _ => Err(bad()),
        }
    };
    loop {
        let first = bytes
            .next()
            .ok_or_else(|| Error::Invalid("문자열이 끝나지 않고 파일이 끝났습니다".into()))?;
        let unit = match first {
            0 => return Ok(units),
            0x01..=0x7F => first as u16,
            0xC0..=0xDF => ((first & 0x1F) as u16) << 6 | continuation(&mut bytes)?,
            0xE0..=0xEF => {
                let second = continuation(&mut bytes)?;
                ((first & 0x0F) as u16) << 12 | second << 6 | continuation(&mut bytes)?
            }
            _ => return Err(bad()),
        };
        units.push(unit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(data: &[u8]) -> String {
        String::from_utf16(&decode_utf16(data).unwrap()).unwrap()
    }

    #[test]
    fn decodes_ascii_and_korean() {
        assert_eq!(decode(b"abc\0rest"), "abc");
        assert_eq!(decode("안녕\0".as_bytes()), "안녕");
    }

    #[test]
    fn decodes_embedded_nul_and_surrogate_pairs() {
        assert_eq!(decode(&[b'a', 0xC0, 0x80, b'b', 0]), "a\0b");
        // U+1F600 = D83D DE00, 서러게이트마다 3바이트.
        assert_eq!(
            decode(&[0xED, 0xA0, 0xBD, 0xED, 0xB8, 0x80, 0]),
            "\u{1F600}"
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(decode_utf16(b"no terminator").is_err());
        assert!(decode_utf16(&[0xE0, 0x41, 0]).is_err());
        assert!(decode_utf16(&[0xF0, 0x9F, 0x98, 0x80, 0]).is_err());
    }
}
