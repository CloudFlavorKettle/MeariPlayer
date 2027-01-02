//! 클래스·필드·메서드에 붙은 주석(annotation) 읽기.
//!
//! DEX에서 주석은 클래스마다 "주석 목록"(annotations_directory_item)으로 모여 있다:
//! 클래스 자신의 것, 필드별, 메서드별, 메서드의 매개변수별. 자바의 제네릭 타입
//! (`dalvik.annotation.Signature`)과 안쪽 클래스 정보(`InnerClass`, `EnclosingMethod` 등)도
//! 주석의 모양으로 적혀 있다.

use crate::reader::{u32_at, Cursor};
use crate::{invalid, Result};

/// 주석이 누구에게 보이는가.
pub const VISIBILITY_BUILD: u8 = 0;
/// 실행 중에 리플렉션으로 읽을 수 있다.
pub const VISIBILITY_RUNTIME: u8 = 1;
/// 런타임만 보는 것 (제네릭 서명, 안쪽 클래스 정보 등).
pub const VISIBILITY_SYSTEM: u8 = 2;

/// 주석 하나: 타입과, 이름 붙은 값들.
#[derive(Debug, Clone, PartialEq)]
pub struct Annotation {
    pub visibility: u8,
    /// 주석의 타입 번호.
    pub type_: u32,
    /// (이름의 문자열 번호, 값).
    pub elements: Vec<(u32, AnnotationValue)>,
}

/// 주석에 적힌 값.
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationValue {
    Byte(i8),
    Short(i16),
    Char(u16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    /// 문자열 번호.
    String(u32),
    /// 타입 번호.
    Type(u32),
    /// 필드 번호.
    Field(u32),
    /// 메서드 번호.
    Method(u32),
    /// enum 상수: 그 상수인 필드의 번호.
    Enum(u32),
    Array(Vec<AnnotationValue>),
    Annotation(Annotation),
    Null,
    Boolean(bool),
    /// 메서드 핸들·메서드 타입: 쓰지 않는다.
    Other,
}

/// 한 클래스에 붙은 주석 전부.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClassAnnotations {
    pub class: Vec<Annotation>,
    /// (필드 번호, 주석들).
    pub fields: Vec<(u32, Vec<Annotation>)>,
    /// (메서드 번호, 주석들).
    pub methods: Vec<(u32, Vec<Annotation>)>,
    /// (메서드 번호, 매개변수마다의 주석들).
    pub parameters: Vec<(u32, Vec<Vec<Annotation>>)>,
}

impl ClassAnnotations {
    pub fn is_empty(&self) -> bool {
        self.class.is_empty()
            && self.fields.is_empty()
            && self.methods.is_empty()
            && self.parameters.is_empty()
    }
}

/// 표들의 크기. 번호가 표 안에 있는지 확인하는 데 쓴다.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub strings: usize,
    pub types: usize,
    pub fields: usize,
    pub methods: usize,
}

/// 겹쳐 든 값(배열 안의 배열, 주석 안의 주석)의 한도.
const MAX_DEPTH: usize = 32;

/// 클래스의 주석 목록을 읽는다.
pub(crate) fn parse_directory(
    data: &[u8],
    offset: usize,
    limits: Limits,
) -> Result<ClassAnnotations> {
    let class_off = u32_at(data, offset)?;
    let field_count = u32_at(data, offset + 4)? as usize;
    let method_count = u32_at(data, offset + 8)? as usize;
    let parameter_count = u32_at(data, offset + 12)? as usize;
    let total = field_count
        .checked_add(method_count)
        .and_then(|n| n.checked_add(parameter_count))
        .and_then(|n| n.checked_mul(8))
        .ok_or_else(|| invalid("주석 목록이 너무 큽니다"))?;
    if offset + 16 + total > data.len() {
        return Err(invalid("주석 목록이 파일 밖으로 나갑니다"));
    }
    let mut found = ClassAnnotations::default();
    if class_off != 0 {
        found.class = parse_set(data, class_off as usize, limits)?;
    }
    let mut at = offset + 16;
    for _ in 0..field_count {
        let field = u32_at(data, at)?;
        if field as usize >= limits.fields {
            return Err(invalid("주석이 붙은 필드 번호가 표에 없습니다"));
        }
        let set = parse_set(data, u32_at(data, at + 4)? as usize, limits)?;
        found.fields.push((field, set));
        at += 8;
    }
    for _ in 0..method_count {
        let method = u32_at(data, at)?;
        if method as usize >= limits.methods {
            return Err(invalid("주석이 붙은 메서드 번호가 표에 없습니다"));
        }
        let set = parse_set(data, u32_at(data, at + 4)? as usize, limits)?;
        found.methods.push((method, set));
        at += 8;
    }
    for _ in 0..parameter_count {
        let method = u32_at(data, at)?;
        if method as usize >= limits.methods {
            return Err(invalid("주석이 붙은 메서드 번호가 표에 없습니다"));
        }
        // annotation_set_ref_list: 개수, 그리고 매개변수마다 주석 묶음의 자리 (0이면 없음).
        let list = u32_at(data, at + 4)? as usize;
        let count = u32_at(data, list)? as usize;
        if count > data.len() / 4 {
            return Err(invalid("매개변수 주석의 개수가 잘못되었습니다"));
        }
        let mut sets = Vec::with_capacity(count);
        for i in 0..count {
            sets.push(match u32_at(data, list + 4 + i * 4)? {
                0 => Vec::new(),
                set => parse_set(data, set as usize, limits)?,
            });
        }
        found.parameters.push((method, sets));
        at += 8;
    }
    Ok(found)
}

/// annotation_set_item: 개수와 주석들의 자리.
fn parse_set(data: &[u8], offset: usize, limits: Limits) -> Result<Vec<Annotation>> {
    let count = u32_at(data, offset)? as usize;
    if count > data.len() / 4 {
        return Err(invalid("주석 묶음의 개수가 잘못되었습니다"));
    }
    let mut annotations = Vec::with_capacity(count);
    for i in 0..count {
        let item = u32_at(data, offset + 4 + i * 4)? as usize;
        // annotation_item: 보이는 범위 한 바이트, 그리고 주석.
        let mut cursor = Cursor::new(data, item);
        let visibility = cursor.u8()?;
        let mut annotation = parse_annotation(&mut cursor, data.len(), limits, 0)?;
        annotation.visibility = visibility;
        annotations.push(annotation);
    }
    Ok(annotations)
}

fn parse_annotation(
    cursor: &mut Cursor,
    size: usize,
    limits: Limits,
    depth: usize,
) -> Result<Annotation> {
    let type_ = cursor.uleb128()?;
    if type_ as usize >= limits.types {
        return Err(invalid("주석의 타입 번호가 표에 없습니다"));
    }
    let count = cursor.uleb128()? as usize;
    if count > size {
        return Err(invalid("주석의 값 개수가 잘못되었습니다"));
    }
    let mut elements = Vec::with_capacity(count.min(64));
    for _ in 0..count {
        let name = cursor.uleb128()?;
        if name as usize >= limits.strings {
            return Err(invalid("주석 값의 이름 번호가 표에 없습니다"));
        }
        elements.push((name, parse_value(cursor, size, limits, depth)?));
    }
    Ok(Annotation {
        visibility: VISIBILITY_RUNTIME,
        type_,
        elements,
    })
}

fn parse_value(
    cursor: &mut Cursor,
    size: usize,
    limits: Limits,
    depth: usize,
) -> Result<AnnotationValue> {
    if depth > MAX_DEPTH {
        return Err(invalid("주석의 값이 너무 깊이 겹쳐 있습니다"));
    }
    // 첫 바이트: 위 3비트는 (뒤따르는 바이트 수 - 1), 아래 5비트는 값의 종류.
    let header = cursor.u8()?;
    let (kind, arg) = (header & 0x1F, (header >> 5) as usize);
    let mut read = |max: usize| -> Result<(u64, usize)> {
        let len = arg + 1;
        if len > max {
            return Err(invalid("주석 값의 길이가 잘못되었습니다"));
        }
        let mut raw = 0u64;
        for i in 0..len {
            raw |= (cursor.u8()? as u64) << (8 * i);
        }
        Ok((raw, len))
    };
    let signed = |(raw, len): (u64, usize)| -> i64 {
        let shift = 64 - 8 * len as u32;
        ((raw << shift) as i64) >> shift
    };
    let index = |(raw, _): (u64, usize), limit: usize, what: &str| -> Result<u32> {
        if (raw as usize) < limit {
            Ok(raw as u32)
        } else {
            Err(invalid(format!("{what} 번호 {raw}가 표에 없습니다")))
        }
    };
    Ok(match kind {
        0x00 => AnnotationValue::Byte(signed(read(1)?) as i8),
        0x02 => AnnotationValue::Short(signed(read(2)?) as i16),
        0x03 => AnnotationValue::Char(read(2)?.0 as u16),
        0x04 => AnnotationValue::Int(signed(read(4)?) as i32),
        0x06 => AnnotationValue::Long(signed(read(8)?)),
        0x10 => {
            let (raw, len) = read(4)?;
            AnnotationValue::Float(f32::from_bits((raw as u32) << (32 - 8 * len as u32)))
        }
        0x11 => {
            let (raw, len) = read(8)?;
            AnnotationValue::Double(f64::from_bits(raw << (64 - 8 * len as u32)))
        }
        0x15 | 0x16 => {
            read(4)?;
            AnnotationValue::Other
        }
        0x17 => AnnotationValue::String(index(read(4)?, limits.strings, "문자열")?),
        0x18 => AnnotationValue::Type(index(read(4)?, limits.types, "타입")?),
        0x19 => AnnotationValue::Field(index(read(4)?, limits.fields, "필드")?),
        0x1a => AnnotationValue::Method(index(read(4)?, limits.methods, "메서드")?),
        0x1b => AnnotationValue::Enum(index(read(4)?, limits.fields, "필드")?),
        0x1c => {
            let count = cursor.uleb128()? as usize;
            if count > size {
                return Err(invalid("주석의 배열 크기가 잘못되었습니다"));
            }
            let mut items = Vec::with_capacity(count.min(64));
            for _ in 0..count {
                items.push(parse_value(cursor, size, limits, depth + 1)?);
            }
            AnnotationValue::Array(items)
        }
        0x1d => AnnotationValue::Annotation(parse_annotation(cursor, size, limits, depth + 1)?),
        0x1e => AnnotationValue::Null,
        0x1f => AnnotationValue::Boolean(arg != 0),
        other => return Err(invalid(format!("주석 값의 종류 {other:#04x}"))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        strings: 16,
        types: 16,
        fields: 16,
        methods: 16,
    };

    #[test]
    fn reads_nested_values() {
        // 타입 3, 값 둘: 이름 1 = 배열 [문자열 2, 참], 이름 4 = enum(필드 5).
        let bytes = [3, 2, 1, 0x1c, 2, 0x17, 2, 0x3f, 4, 0x1b, 5];
        let mut cursor = Cursor::new(&bytes, 0);
        let annotation = parse_annotation(&mut cursor, bytes.len(), LIMITS, 0).unwrap();
        assert_eq!(annotation.type_, 3);
        assert_eq!(
            annotation.elements,
            vec![
                (
                    1,
                    AnnotationValue::Array(vec![
                        AnnotationValue::String(2),
                        AnnotationValue::Boolean(true)
                    ])
                ),
                (4, AnnotationValue::Enum(5)),
            ]
        );
    }

    #[test]
    fn damaged_input_is_an_error_not_a_panic() {
        let bytes = [3u8, 2, 1, 0x1c, 200, 0x17, 2, 0x3f, 4, 0x1b, 99];
        for end in 0..bytes.len() {
            let mut cursor = Cursor::new(&bytes[..end], 0);
            let _ = parse_annotation(&mut cursor, end, LIMITS, 0);
            let _ = parse_directory(&bytes[..end], 0, LIMITS);
        }
        let mut cursor = Cursor::new(&bytes, 0);
        assert!(parse_annotation(&mut cursor, bytes.len(), LIMITS, 0).is_err());
    }
}
