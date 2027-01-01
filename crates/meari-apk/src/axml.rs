//! 안드로이드 바이너리 XML(AXML) 파서.
//!
//! APK 안의 `AndroidManifest.xml`은 텍스트가 아니라 청크로 이루어진 바이너리다.
//! 형식은 AOSP `ResourceTypes.h`에 공개된 구조를 따르며, 코드는 직접 작성했다.
//!
//! ```text
//! 파일 = 헤더(XML) + 문자열 풀 + [리소스 맵] + (네임스페이스/요소 시작·끝 청크)*
//! 모든 청크 = type:u16, headerSize:u16, size:u32, ...
//! ```

use crate::{Error, Result};

/// `android:` 속성의 네임스페이스 URI.
pub const ANDROID_NS: &str = "http://schemas.android.com/apk/res/android";

pub(crate) const CHUNK_STRING_POOL: u16 = 0x0001;
const CHUNK_XML: u16 = 0x0003;
const CHUNK_XML_START_NAMESPACE: u16 = 0x0100;
const CHUNK_XML_END_NAMESPACE: u16 = 0x0101;
const CHUNK_XML_START_ELEMENT: u16 = 0x0102;
const CHUNK_XML_END_ELEMENT: u16 = 0x0103;
const CHUNK_XML_CDATA: u16 = 0x0104;
const CHUNK_XML_RESOURCE_MAP: u16 = 0x0180;

const STRING_POOL_UTF8: u32 = 1 << 8;
const NO_INDEX: u32 = 0xFFFF_FFFF;

const TYPE_REFERENCE: u8 = 0x01;
const TYPE_STRING: u8 = 0x03;
const TYPE_INT_DEC: u8 = 0x10;
const TYPE_INT_HEX: u8 = 0x11;
const TYPE_INT_BOOLEAN: u8 = 0x12;

/// 요소가 이보다 깊게 중첩되면 깨진 파일로 본다.
const MAX_DEPTH: usize = 256;

/// 파싱된 XML 문서.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub root: Element,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub namespace: Option<String>,
    pub name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Element>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub namespace: Option<String>,
    /// 속성 이름. 일부 도구는 이름 문자열을 비워 두고 `resource_id`만 남긴다.
    pub name: String,
    /// 프레임워크 속성 ID (예: `android:name` = 0x01010003).
    pub resource_id: Option<u32>,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Int(i32),
    Bool(bool),
    /// `@string/app_name` 같은 리소스 참조. 해석하려면 resources.arsc가 필요하다.
    Reference(u32),
    /// 아직 구분하지 않는 값 (색, 크기, 실수 등).
    Other {
        data_type: u8,
        data: u32,
    },
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i32> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }
}

impl Element {
    /// 네임스페이스 없는 속성 (예: `<manifest package=...>`).
    pub fn attr(&self, name: &str) -> Option<&Value> {
        self.attributes
            .iter()
            .find(|a| a.namespace.is_none() && a.name == name)
            .map(|a| &a.value)
    }

    /// `android:` 속성. 리소스 ID가 있으면 그것으로, 없으면 이름으로 찾는다.
    pub fn android_attr(&self, resource_id: u32, name: &str) -> Option<&Value> {
        self.attributes
            .iter()
            .find(|a| {
                a.resource_id == Some(resource_id)
                    || (a.namespace.as_deref() == Some(ANDROID_NS) && a.name == name)
            })
            .map(|a| &a.value)
    }

    /// 주어진 이름의 자식 요소들.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |c| c.name == name)
    }
}

/// 바이너리 XML을 파싱한다.
pub fn parse(data: &[u8]) -> Result<Document> {
    let file = Chunk::read(data, 0)?;
    if file.kind != CHUNK_XML {
        return Err(err(format!(
            "바이너리 XML이 아닙니다 (청크 종류 {:#06x})",
            file.kind
        )));
    }
    let data = &data[..file.size];

    let mut strings: Vec<String> = Vec::new();
    let mut resource_map: Vec<u32> = Vec::new();
    // 열려 있는 요소들. 끝 청크를 만나면 부모의 children으로 옮긴다.
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    let mut offset = file.header_size;
    while offset < data.len() {
        let chunk = Chunk::read(data, offset)?;
        let body = &data[offset..offset + chunk.size];
        match chunk.kind {
            CHUNK_STRING_POOL => strings = parse_string_pool(body)?,
            CHUNK_XML_RESOURCE_MAP => {
                resource_map = body[chunk.header_size..]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| u32::from_le_bytes(*b))
                    .collect();
            }
            CHUNK_XML_START_ELEMENT => {
                if root.is_some() {
                    return Err(err("루트 요소가 둘 이상입니다"));
                }
                if stack.len() >= MAX_DEPTH {
                    return Err(err("요소가 너무 깊게 중첩되어 있습니다"));
                }
                stack.push(parse_start_element(
                    body,
                    chunk.header_size,
                    &strings,
                    &resource_map,
                )?);
            }
            CHUNK_XML_END_ELEMENT => {
                let element = stack
                    .pop()
                    .ok_or_else(|| err("시작 없이 끝나는 요소가 있습니다"))?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(element),
                    None => root = Some(element),
                }
            }
            // 네임스페이스 URI는 각 속성에 직접 들어 있으므로 접두사 선언은 필요 없다.
            CHUNK_XML_START_NAMESPACE | CHUNK_XML_END_NAMESPACE | CHUNK_XML_CDATA => {}
            other => {
                return Err(err(format!(
                    "알 수 없는 청크 종류 {other:#06x} (오프셋 {offset:#x})"
                )))
            }
        }
        offset += chunk.size;
    }

    if !stack.is_empty() {
        return Err(err("닫히지 않은 요소가 있습니다"));
    }
    root.map(|root| Document { root })
        .ok_or_else(|| err("요소가 하나도 없습니다"))
}

fn err(msg: impl Into<String>) -> Error {
    Error::Axml(msg.into())
}

/// 모든 청크에 공통인 8바이트 헤더.
pub(crate) struct Chunk {
    pub(crate) kind: u16,
    pub(crate) header_size: usize,
    pub(crate) size: usize,
}

impl Chunk {
    pub(crate) fn read(data: &[u8], offset: usize) -> Result<Chunk> {
        let kind = read_u16(data, offset)?;
        let header_size = read_u16(data, offset + 2)? as usize;
        let size = read_u32(data, offset + 4)? as usize;
        if header_size < 8 || size < header_size || size > data.len() - offset {
            return Err(err(format!(
                "청크 크기가 잘못되었습니다 (오프셋 {offset:#x}, 헤더 {header_size}, 전체 {size})"
            )));
        }
        Ok(Chunk {
            kind,
            header_size,
            size,
        })
    }
}

pub(crate) fn read_u8(data: &[u8], offset: usize) -> Result<u8> {
    data.get(offset)
        .copied()
        .ok_or_else(|| err(format!("데이터가 중간에 끊겼습니다 (오프셋 {offset:#x})")))
}

pub(crate) fn read_u16(data: &[u8], offset: usize) -> Result<u16> {
    offset
        .checked_add(2)
        .and_then(|end| data.get(offset..end))
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or_else(|| err(format!("데이터가 중간에 끊겼습니다 (오프셋 {offset:#x})")))
}

pub(crate) fn read_u32(data: &[u8], offset: usize) -> Result<u32> {
    offset
        .checked_add(4)
        .and_then(|end| data.get(offset..end))
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| err(format!("데이터가 중간에 끊겼습니다 (오프셋 {offset:#x})")))
}

/// 문자열 풀 청크를 통째로 디코드한다. `chunk`는 청크 헤더부터 시작한다.
pub(crate) fn parse_string_pool(chunk: &[u8]) -> Result<Vec<String>> {
    let header_size = read_u16(chunk, 2)? as usize;
    let string_count = read_u32(chunk, 8)? as usize;
    let flags = read_u32(chunk, 16)?;
    let strings_start = read_u32(chunk, 20)? as usize;
    let utf8 = flags & STRING_POOL_UTF8 != 0;

    // 오프셋 표가 청크 안에 다 들어 있는지 먼저 확인한다 (할당 크기 제한).
    string_count
        .checked_mul(4)
        .and_then(|n| n.checked_add(header_size))
        .filter(|&end| end <= chunk.len())
        .ok_or_else(|| err("문자열 풀의 문자열 개수가 잘못되었습니다"))?;

    let mut strings = Vec::with_capacity(string_count);
    for i in 0..string_count {
        let relative = read_u32(chunk, header_size + i * 4)? as usize;
        let offset = strings_start
            .checked_add(relative)
            .ok_or_else(|| err("문자열 오프셋이 잘못되었습니다"))?;
        strings.push(if utf8 {
            decode_utf8(chunk, offset)?
        } else {
            decode_utf16(chunk, offset)?
        });
    }
    Ok(strings)
}

fn decode_utf16(data: &[u8], mut offset: usize) -> Result<String> {
    // 길이는 u16 하나, 최상위 비트가 켜져 있으면 u16 둘로 적는다.
    let mut len = read_u16(data, offset)? as usize;
    offset += 2;
    if len & 0x8000 != 0 {
        len = ((len & 0x7FFF) << 16) | read_u16(data, offset)? as usize;
        offset += 2;
    }
    let bytes = len
        .checked_mul(2)
        .and_then(|n| offset.checked_add(n))
        .and_then(|end| data.get(offset..end))
        .ok_or_else(|| err("문자열이 청크 밖으로 나갑니다"))?;
    let units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b));
    // 짝 없는 서러게이트는 대체 문자로 바꾼다.
    Ok(char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect())
}

fn decode_utf8(data: &[u8], mut offset: usize) -> Result<String> {
    // 글자 수와 바이트 수가 차례로 온다. 각각 1바이트, 최상위 비트가 켜져 있으면 2바이트.
    let read_len = |offset: &mut usize| -> Result<usize> {
        let mut len = read_u8(data, *offset)? as usize;
        *offset += 1;
        if len & 0x80 != 0 {
            len = ((len & 0x7F) << 8) | read_u8(data, *offset)? as usize;
            *offset += 1;
        }
        Ok(len)
    };
    read_len(&mut offset)?; // 글자 수는 쓰지 않는다
    let byte_count = read_len(&mut offset)?;
    let bytes = offset
        .checked_add(byte_count)
        .and_then(|end| data.get(offset..end))
        .ok_or_else(|| err("문자열이 청크 밖으로 나갑니다"))?;
    // 안드로이드는 수정된 UTF-8을 쓰기도 하므로 깨진 부분은 대체 문자로 바꾼다.
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

fn parse_start_element(
    chunk: &[u8],
    header_size: usize,
    strings: &[String],
    resource_map: &[u32],
) -> Result<Element> {
    let string_at = |index: u32| -> Result<Option<String>> {
        if index == NO_INDEX {
            return Ok(None);
        }
        strings
            .get(index as usize)
            .cloned()
            .map(Some)
            .ok_or_else(|| err(format!("문자열 번호 {index}가 풀에 없습니다")))
    };

    // 청크 헤더 뒤: 줄 번호, 주석 / 그 뒤 확장 부분: ns, name, 속성 표 위치.
    let ext = header_size;
    let namespace = string_at(read_u32(chunk, ext)?)?;
    let name =
        string_at(read_u32(chunk, ext + 4)?)?.ok_or_else(|| err("이름 없는 요소가 있습니다"))?;
    let attribute_start = read_u16(chunk, ext + 8)? as usize;
    let attribute_size = read_u16(chunk, ext + 10)? as usize;
    let attribute_count = read_u16(chunk, ext + 12)? as usize;
    if attribute_size < 20 {
        return Err(err(format!(
            "속성 크기가 잘못되었습니다 ({attribute_size})"
        )));
    }

    let mut attributes = Vec::with_capacity(attribute_count);
    for i in 0..attribute_count {
        let at = ext + attribute_start + i * attribute_size;
        let name_index = read_u32(chunk, at + 4)?;
        let data_type = read_u8(chunk, at + 15)?;
        let data = read_u32(chunk, at + 16)?;
        let value = match data_type {
            TYPE_STRING => Value::String(string_at(data)?.unwrap_or_default()),
            TYPE_INT_DEC | TYPE_INT_HEX => Value::Int(data as i32),
            TYPE_INT_BOOLEAN => Value::Bool(data != 0),
            TYPE_REFERENCE => Value::Reference(data),
            _ => Value::Other { data_type, data },
        };
        attributes.push(Attribute {
            namespace: string_at(read_u32(chunk, at)?)?,
            name: string_at(name_index)?.unwrap_or_default(),
            // 리소스 맵은 문자열 풀의 앞부분과 나란히 놓인다.
            resource_id: resource_map.get(name_index as usize).copied(),
            value,
        });
    }

    Ok(Element {
        namespace,
        name,
        attributes,
        children: Vec::new(),
    })
}
