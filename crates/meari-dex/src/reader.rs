//! 범위를 검사하며 리틀엔디언 값을 읽는 도구.

use crate::{Error, Result};

fn truncated(offset: usize) -> Error {
    Error::Invalid(format!("데이터가 중간에 끊겼습니다 (오프셋 {offset:#x})"))
}

pub(crate) fn u16_at(data: &[u8], offset: usize) -> Result<u16> {
    offset
        .checked_add(2)
        .and_then(|end| data.get(offset..end))
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or_else(|| truncated(offset))
}

pub(crate) fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    offset
        .checked_add(4)
        .and_then(|end| data.get(offset..end))
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| truncated(offset))
}

/// `offset`에서 시작하는 `count`개짜리 표(항목 하나가 `item_size`바이트)를 잘라 준다.
/// 표가 파일 밖으로 나가면 오류. 개수만큼 메모리를 잡기 전에 반드시 거친다.
pub(crate) fn table<'a>(
    data: &'a [u8],
    offset: u32,
    count: u32,
    item_size: usize,
    what: &str,
) -> Result<&'a [u8]> {
    if count == 0 {
        return Ok(&[]);
    }
    let start = offset as usize;
    (count as usize)
        .checked_mul(item_size)
        .and_then(|len| start.checked_add(len))
        .and_then(|end| data.get(start..end))
        .ok_or_else(|| Error::Invalid(format!("{what} 표가 파일 밖으로 나갑니다")))
}

/// 앞에서부터 차례로 읽는 커서.
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(data: &'a [u8], pos: usize) -> Self {
        Cursor { data, pos }
    }

    pub(crate) fn pos(&self) -> usize {
        self.pos
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        let byte = *self.data.get(self.pos).ok_or_else(|| truncated(self.pos))?;
        self.pos += 1;
        Ok(byte)
    }

    pub(crate) fn u16(&mut self) -> Result<u16> {
        let value = u16_at(self.data, self.pos)?;
        self.pos += 2;
        Ok(value)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        let value = u32_at(self.data, self.pos)?;
        self.pos += 4;
        Ok(value)
    }

    /// 부호 있는 LEB128. 마지막 바이트의 둘째 비트(0x40)가 부호다.
    pub(crate) fn sleb128(&mut self) -> Result<i32> {
        let start = self.pos;
        let mut value: i32 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.u8()?;
            value |= ((byte & 0x7F) as i32) << shift;
            if byte & 0x80 == 0 {
                // 남은 위쪽 비트를 부호로 채운다.
                if shift + 7 < 32 && byte & 0x40 != 0 {
                    value |= -1i32 << (shift + 7);
                }
                return Ok(value);
            }
        }
        Err(Error::Invalid(format!(
            "LEB128 값이 너무 깁니다 (오프셋 {start:#x})"
        )))
    }

    /// 부호 없는 LEB128. 한 바이트에 7비트씩, 최대 5바이트.
    pub(crate) fn uleb128(&mut self) -> Result<u32> {
        let start = self.pos;
        let mut value: u32 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.u8()?;
            value |= ((byte & 0x7F) as u32) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(Error::Invalid(format!(
            "LEB128 값이 너무 깁니다 (오프셋 {start:#x})"
        )))
    }
}
