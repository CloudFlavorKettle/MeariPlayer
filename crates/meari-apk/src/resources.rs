//! 리소스 표(`resources.arsc`) 읽기.
//!
//! 앱은 글자·색·크기·화면 파일을 코드에 직접 적지 않고 번호(`0x7f050001` 같은 리소스
//! ID)로 부른다. 그 번호가 무엇을 가리키는지 적힌 표가 APK 안의 `resources.arsc`다.
//! 형식은 AOSP `ResourceTypes.h`에 공개된 구조를 따르며, 코드는 직접 작성했다.
//!
//! ```text
//! 파일 = 헤더(TABLE) + 문자열 풀(값으로 쓰이는 문자열) + 패키지*
//! 패키지 = 헤더 + 종류 이름 풀 + 항목 이름 풀 + (종류 설명 | 종류별 항목 표)*
//! 리소스 ID = 패키지(8비트) · 종류(8비트) · 항목(16비트)
//! ```
//!
//! 같은 항목에 값이 여럿일 수 있다 (언어별 글자, 화면 밀도별 그림). 지금은 조건이 없는
//! 기본값을 고르고, 기본값이 없으면 밀도가 가장 높은 것을 고른다.

use std::collections::HashMap;

use crate::axml::{parse_string_pool, read_u16, read_u32, read_u8, Chunk, CHUNK_STRING_POOL};
use crate::{Error, Result};

const CHUNK_TABLE: u16 = 0x0002;
const CHUNK_PACKAGE: u16 = 0x0200;
const CHUNK_TYPE: u16 = 0x0201;

const NO_ENTRY: u32 = 0xFFFF_FFFF;
const TYPE_FLAG_SPARSE: u8 = 0x01;
const TYPE_FLAG_OFFSET16: u8 = 0x02;
const ENTRY_FLAG_COMPLEX: u16 = 0x0001;
const ENTRY_FLAG_COMPACT: u16 = 0x0008;

/// 참조가 참조를 가리키는 것을 이만큼까지만 따라간다 (서로 가리키는 고리를 막는다).
const MAX_REFERENCE_DEPTH: usize = 16;

/// 리소스 하나의 값.
#[derive(Debug, Clone, PartialEq)]
pub enum ResValue {
    /// 글자. 화면·그림 파일은 APK 안의 경로가 글자로 들어 있다 (`res/layout/main.xml`).
    String(String),
    Int(i32),
    Bool(bool),
    /// 색. `0xAARRGGBB`.
    Color(u32),
    Float(f32),
    /// 크기 (`16dp`, `12sp` 등).
    Dimension {
        value: f32,
        unit: Unit,
    },
    /// 다른 리소스를 가리킨다.
    Reference(u32),
    /// 값이 없다 (`@null`).
    Null,
    /// 여러 값의 묶음 (스타일, 배열, 복수형). 이름 번호와 값의 쌍. `parent`는 스타일이
    /// 물려받는 스타일의 번호 (없으면 0).
    Bag {
        parent: u32,
        items: Vec<(u32, ResValue)>,
    },
    /// 아직 구분하지 않는 값.
    Other {
        data_type: u8,
        data: u32,
    },
}

/// 크기의 단위.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Px,
    Dp,
    Sp,
    Pt,
    In,
    Mm,
}

/// 값이 쓰이는 조건 가운데 우리가 보는 것.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    /// 조건이 하나도 없다 (기본값).
    pub is_default: bool,
    /// 언어 (`ko`, `en`). 없으면 빈 글자.
    pub language: String,
    /// 화면 밀도 (dpi). 0이면 상관없음.
    pub density: u16,
    /// 조건이 "안드로이드 버전이 이 수 이상"(`-v21` 등) 하나뿐일 때 그 수. 아니면 0.
    pub version: u16,
    /// 조건이 화면 방향(`-port` 1, `-land` 2) 하나뿐이거나 거기에 버전만 더 붙었을 때 그 방향.
    /// 아니면 0. 이런 값은 `version`이 0이다 (버전만으로 고르는 길에 끼지 않게).
    pub orientation: u8,
}

/// 메아리가 앱에 알려 주는 안드로이드 버전 (API 23). 이보다 새 버전용 값은 고르지 않는다.
pub const PLATFORM_VERSION: u16 = 23;

/// 조건별 값 가운데 평소에 쓸 것: 조건 없는 기본값과 "버전 N 이상"뿐인 것들 가운데, 메아리의
/// 버전에 맞는 가장 새 것 (폰이 고르는 방식과 같다). 그런 것이 없으면 `None`.
pub fn base_variant<T>(values: &[(Config, T)]) -> Option<&(Config, T)> {
    values
        .iter()
        .filter(|(config, _)| config.is_default || (1..=PLATFORM_VERSION).contains(&config.version))
        .max_by_key(|(config, _)| config.version)
}

#[derive(Debug, Clone)]
struct Entry {
    type_name: String,
    name: String,
    /// 조건별 값. 파일에 나온 순서대로.
    values: Vec<(Config, ResValue)>,
}

/// 읽어 들인 리소스 표.
#[derive(Debug, Clone, Default)]
pub struct Resources {
    entries: HashMap<u32, Entry>,
    /// 화면이 세로로 긴가. 정해 두면 화면 방향별로 따로 둔 파일(`layout-port` 등)을 고른다.
    portrait: Option<bool>,
}

fn err(msg: impl Into<String>) -> Error {
    Error::Resources(msg.into())
}

/// 바이너리 XML과 함께 쓰는 읽기 함수들의 오류를 리소스 오류로 바꾼다.
fn res<T>(result: Result<T>) -> Result<T> {
    result.map_err(|e| match e {
        Error::Axml(msg) => Error::Resources(msg),
        other => other,
    })
}

/// 안드로이드 자체의 색(`@android:color/…`, `android.R.color`). 앱의 표에는 번호만 있고
/// 값은 폰에 들어 있는 것이라, 공개된 값을 여기에 적어 둔다. 상태에 따라 달라지는 글자색은
/// 평소의 색 하나로 답한다.
const FRAMEWORK_COLORS: &[(u32, ResValue)] = &[
    // 안드로이드 자체의 숫자 셋 (`android.R.integer`): 움직임의 길이(밀리초).
    (0x010e_0000, ResValue::Int(200)), // config_shortAnimTime
    (0x010e_0001, ResValue::Int(400)), // config_mediumAnimTime
    (0x010e_0002, ResValue::Int(500)), // config_longAnimTime
    (0x0106_0000, ResValue::Color(0xFFAA_AAAA)), // darker_gray
    (0x0106_0001, ResValue::Color(0xFFFF_FFFF)), // primary_text_dark
    (0x0106_0002, ResValue::Color(0xFFFF_FFFF)), // primary_text_dark_nodisable
    (0x0106_0003, ResValue::Color(0xFF00_0000)), // primary_text_light
    (0x0106_0004, ResValue::Color(0xFF00_0000)), // primary_text_light_nodisable
    (0x0106_0005, ResValue::Color(0xFFBE_BEBE)), // secondary_text_dark
    (0x0106_0006, ResValue::Color(0xFFBE_BEBE)), // secondary_text_dark_nodisable
    (0x0106_0007, ResValue::Color(0xFF80_8080)), // secondary_text_light
    (0x0106_0008, ResValue::Color(0xFF80_8080)), // secondary_text_light_nodisable
    (0x0106_0009, ResValue::Color(0xFF80_8080)), // tab_indicator_text
    (0x0106_000a, ResValue::Color(0xFF00_0000)), // widget_edittext_dark
    (0x0106_000b, ResValue::Color(0xFFFF_FFFF)), // white
    (0x0106_000c, ResValue::Color(0xFF00_0000)), // black
    (0x0106_000d, ResValue::Color(0x0000_0000)), // transparent
    (0x0106_000e, ResValue::Color(0xFF00_0000)), // background_dark
    (0x0106_000f, ResValue::Color(0xFFFF_FFFF)), // background_light
    (0x0106_0010, ResValue::Color(0xFF80_8080)), // tertiary_text_dark
    (0x0106_0011, ResValue::Color(0xFF80_8080)), // tertiary_text_light
    (0x0106_0012, ResValue::Color(0xFF33_B5E5)), // holo_blue_light
    (0x0106_0013, ResValue::Color(0xFF00_99CC)), // holo_blue_dark
    (0x0106_0014, ResValue::Color(0xFF99_CC00)), // holo_green_light
    (0x0106_0015, ResValue::Color(0xFF66_9900)), // holo_green_dark
    (0x0106_0016, ResValue::Color(0xFFFF_4444)), // holo_red_light
    (0x0106_0017, ResValue::Color(0xFFCC_0000)), // holo_red_dark
    (0x0106_0018, ResValue::Color(0xFFFF_BB33)), // holo_orange_light
    (0x0106_0019, ResValue::Color(0xFFFF_8800)), // holo_orange_dark
    (0x0106_001a, ResValue::Color(0xFFAA_66CC)), // holo_purple
    (0x0106_001b, ResValue::Color(0xFF00_DDFF)), // holo_blue_bright
];

/// 안드로이드 자체의 글자(`@android:string/…`, `android.R.string`) 가운데 흔히 쓰이는 것.
/// 폰에서는 폰의 언어를 따르지만 메아리에는 영어 것만 있다.
const FRAMEWORK_STRINGS: &[(u32, &str)] = &[
    (0x0104_0000, "Cancel"),
    (0x0104_0001, "Copy"),
    (0x0104_0002, "Copy URL"),
    (0x0104_0003, "Cut"),
    (0x0104_0009, "No"),
    (0x0104_000a, "OK"),
    (0x0104_000b, "Paste"),
    (0x0104_000c, "Search"),
    (0x0104_000d, "Select all"),
    (0x0104_000e, "Unknown"),
    (0x0104_000f, "<Untitled>"),
    (0x0104_0013, "Yes"),
    (0x0104_0014, "Attention"),
];

fn framework_string(id: u32) -> Option<&'static ResValue> {
    static VALUES: std::sync::OnceLock<Vec<(u32, ResValue)>> = std::sync::OnceLock::new();
    VALUES
        .get_or_init(|| {
            FRAMEWORK_STRINGS
                .iter()
                .map(|(number, text)| (*number, ResValue::String(text.to_string())))
                .collect()
        })
        .iter()
        .find(|(number, _)| *number == id)
        .map(|(_, value)| value)
}

fn framework_color(id: u32) -> Option<&'static ResValue> {
    FRAMEWORK_COLORS
        .iter()
        .find(|(number, _)| *number == id)
        .map(|(_, value)| value)
}

impl Resources {
    /// 리소스가 없는 앱을 위한 빈 표.
    pub fn empty() -> Resources {
        Resources::default()
    }

    /// `resources.arsc`의 내용을 읽는다.
    pub fn parse(data: &[u8]) -> Result<Resources> {
        let file = res(Chunk::read(data, 0))?;
        if file.kind != CHUNK_TABLE {
            return Err(err(format!(
                "리소스 표가 아닙니다 (청크 종류 {:#06x})",
                file.kind
            )));
        }
        let data = &data[..file.size];
        let mut resources = Resources::default();
        let mut strings: Vec<String> = Vec::new();
        let mut offset = file.header_size;
        while offset < data.len() {
            let chunk = res(Chunk::read(data, offset))?;
            let body = &data[offset..offset + chunk.size];
            match chunk.kind {
                CHUNK_STRING_POOL => strings = res(parse_string_pool(body))?,
                CHUNK_PACKAGE => resources.read_package(body, chunk.header_size, &strings)?,
                // 모르는 청크는 건너뛴다. 새 도구가 덧붙이는 것들이 있다.
                _ => {}
            }
            offset += chunk.size;
        }
        Ok(resources)
    }

    fn read_package(&mut self, body: &[u8], header_size: usize, strings: &[String]) -> Result<()> {
        let package_id = res(read_u32(body, 8))? & 0xFF;
        let type_strings_at = res(read_u32(body, 268))? as usize;
        let key_strings_at = res(read_u32(body, 276))? as usize;
        let pool_at = |at: usize| -> Result<Vec<String>> {
            if at == 0 {
                return Ok(Vec::new());
            }
            let chunk = res(Chunk::read(body, at))?;
            if chunk.kind != CHUNK_STRING_POOL {
                return Err(err(
                    "패키지의 이름 풀이 있어야 할 자리에 다른 것이 있습니다",
                ));
            }
            res(parse_string_pool(&body[at..at + chunk.size]))
        };
        let type_names = pool_at(type_strings_at)?;
        let key_names = pool_at(key_strings_at)?;

        let mut offset = header_size;
        while offset < body.len() {
            let chunk = res(Chunk::read(body, offset))?;
            if chunk.kind == CHUNK_TYPE {
                self.read_type(
                    &body[offset..offset + chunk.size],
                    chunk.header_size,
                    package_id,
                    &type_names,
                    &key_names,
                    strings,
                )?;
            }
            offset += chunk.size;
        }
        Ok(())
    }

    fn read_type(
        &mut self,
        body: &[u8],
        header_size: usize,
        package_id: u32,
        type_names: &[String],
        key_names: &[String],
        strings: &[String],
    ) -> Result<()> {
        let type_id = res(read_u8(body, 8))? as u32;
        let flags = res(read_u8(body, 9))?;
        let entry_count = res(read_u32(body, 12))? as usize;
        let entries_start = res(read_u32(body, 16))? as usize;
        if type_id == 0 {
            return Err(err("리소스 종류 번호가 0입니다"));
        }
        let type_name = type_names
            .get(type_id as usize - 1)
            .cloned()
            .unwrap_or_else(|| format!("type{type_id}"));
        let config = read_config(body, 20)?;

        // 항목 위치 표가 청크 안에 다 들어 있는지 먼저 확인한다.
        let width = if flags & TYPE_FLAG_SPARSE != 0 || flags & TYPE_FLAG_OFFSET16 == 0 {
            4
        } else {
            2
        };
        entry_count
            .checked_mul(width)
            .and_then(|n| n.checked_add(header_size))
            .filter(|&end| end <= body.len())
            .ok_or_else(|| err("리소스 항목 개수가 잘못되었습니다"))?;

        for i in 0..entry_count {
            // (항목 번호, 항목이 있는 위치)
            let (index, at) = if flags & TYPE_FLAG_SPARSE != 0 {
                let index = res(read_u16(body, header_size + i * 4))? as u32;
                let at = res(read_u16(body, header_size + i * 4 + 2))? as usize * 4;
                (index, at)
            } else if flags & TYPE_FLAG_OFFSET16 != 0 {
                let at = res(read_u16(body, header_size + i * 2))?;
                if at == 0xFFFF {
                    continue;
                }
                (i as u32, at as usize * 4)
            } else {
                let at = res(read_u32(body, header_size + i * 4))?;
                if at == NO_ENTRY {
                    continue;
                }
                (i as u32, at as usize)
            };
            if index > 0xFFFF {
                return Err(err("리소스 항목 번호가 너무 큽니다"));
            }
            let at = entries_start
                .checked_add(at)
                .ok_or_else(|| err("리소스 항목 위치가 잘못되었습니다"))?;
            let (key, value) = read_entry(body, at, strings)?;
            let id = (package_id << 24) | (type_id << 16) | index;
            let entry = self.entries.entry(id).or_insert_with(|| Entry {
                type_name: type_name.clone(),
                name: key_names
                    .get(key as usize)
                    .cloned()
                    .unwrap_or_else(|| format!("entry{index}")),
                values: Vec::new(),
            });
            entry.values.push((config.clone(), value));
        }
        Ok(())
    }

    /// 이 번호의 리소스가 있는가.
    pub fn contains(&self, id: u32) -> bool {
        self.entries.contains_key(&id)
    }

    /// 리소스의 종류와 이름 (`("string", "app_name")`).
    pub fn name(&self, id: u32) -> Option<(&str, &str)> {
        self.entries
            .get(&id)
            .map(|e| (e.type_name.as_str(), e.name.as_str()))
    }

    /// 오류 메시지에 쓸 이름: `@string/app_name (0x7f050001)` 또는 번호만.
    pub fn describe(&self, id: u32) -> String {
        match self.name(id) {
            Some((kind, name)) => format!("@{kind}/{name} ({id:#010x})"),
            None => format!("{id:#010x}"),
        }
    }

    /// 종류와 이름으로 번호를 찾는다.
    pub fn find(&self, type_name: &str, name: &str) -> Option<u32> {
        self.entries
            .iter()
            .find(|(_, e)| e.type_name == type_name && e.name == name)
            .map(|(id, _)| *id)
    }

    /// 화면의 방향을 알려 둔다 (세로로 긴가). 그 뒤로 방향별로 따로 둔 값을 고른다.
    pub fn set_portrait(&mut self, portrait: bool) {
        self.portrait = Some(portrait);
    }

    /// 조건별 값 가운데 지금 화면 방향에 맞춰 따로 둔 것 (`-port`·`-land`). 없으면 `None`.
    pub fn oriented<'a, T>(&self, values: &'a [(Config, T)]) -> Option<&'a (Config, T)> {
        let wanted = match self.portrait? {
            true => 1,
            false => 2,
        };
        values
            .iter()
            .find(|(config, _)| config.orientation == wanted)
    }

    /// 리소스의 값. 참조는 따라가지 않는다.
    pub fn get(&self, id: u32) -> Option<&ResValue> {
        let Some(entry) = self.entries.get(&id) else {
            return framework_color(id).or_else(|| framework_string(id));
        };
        let values = &entry.values;
        if let Some((_, value)) = self.oriented(values) {
            return Some(value);
        }
        // 버전별로 따로 둔 것은 파일(화면, 그림 등)일 때만 새 것을 고른다. 값(스타일, 크기
        // 등)은 새 버전용이 안드로이드 자체의 스타일에 기대는데 메아리에는 그것이 없다.
        let is_file =
            |value: &ResValue| matches!(value, ResValue::String(path) if path.starts_with("res/"));
        base_variant(values)
            .filter(|(config, value)| config.version == 0 || is_file(value))
            .or_else(|| values.iter().find(|(config, _)| config.is_default))
            .or_else(|| base_variant(values))
            .or_else(|| {
                // 기본값이 없으면 (밀도별 그림 등) 언어 조건이 없는 것 가운데 밀도가 가장
                // 높은 것. 그것도 없으면 처음 나온 것.
                values
                    .iter()
                    .filter(|(config, _)| config.language.is_empty())
                    .max_by_key(|(config, _)| config.density)
            })
            .or(values.first())
            .map(|(_, value)| value)
    }

    /// 리소스의 값. 다른 리소스를 가리키면 끝까지 따라간다.
    pub fn resolve(&self, id: u32) -> Option<&ResValue> {
        let mut id = id;
        for _ in 0..MAX_REFERENCE_DEPTH {
            match self.get(id)? {
                ResValue::Reference(next) => id = *next,
                value => return Some(value),
            }
        }
        None
    }

    /// 글자 리소스.
    pub fn string(&self, id: u32) -> Option<&str> {
        match self.resolve(id)? {
            ResValue::String(text) => Some(text),
            _ => None,
        }
    }

    /// 모든 리소스의 번호를 작은 것부터.
    pub fn ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = self.entries.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// 한 리소스의 조건별 값 전부.
    pub fn variants(&self, id: u32) -> &[(Config, ResValue)] {
        self.entries.get(&id).map_or(&[], |e| &e.values)
    }
}

fn read_config(body: &[u8], at: usize) -> Result<Config> {
    let size = res(read_u32(body, at))? as usize;
    let bytes = at
        .checked_add(size)
        .and_then(|end| body.get(at..end))
        .ok_or_else(|| err("리소스 조건이 청크 밖으로 나갑니다"))?;
    // 크기 칸(4바이트) 뒤가 모두 0이면 조건이 없는 기본값이다.
    let is_default = bytes.iter().skip(4).all(|&b| b == 0);
    let language = match bytes.get(8..10) {
        Some(&[a, b]) if a != 0 && a & 0x80 == 0 => [a, b]
            .iter()
            .filter(|&&c| c != 0)
            .map(|&c| c as char)
            .collect(),
        // 세 글자 언어 코드(압축 표기)는 구분만 해 둔다.
        Some(&[a, _]) if a != 0 => "?".to_string(),
        _ => String::new(),
    };
    let density = match bytes.get(14..16) {
        Some(&[a, b]) => u16::from_le_bytes([a, b]),
        _ => 0,
    };
    // 버전 칸(24~25번째 바이트)만 차 있고 나머지가 모두 0이면 버전 조건뿐이다.
    let version = match bytes.get(24..26) {
        Some(&[a, b])
            if bytes
                .iter()
                .enumerate()
                .skip(4)
                .all(|(index, &byte)| byte == 0 || index == 24 || index == 25) =>
        {
            u16::from_le_bytes([a, b])
        }
        _ => 0,
    };
    // 방향 칸(12번째 바이트)이 차 있고, 그 밖에는 버전 칸만 차 있을 수 있다.
    let orientation = match bytes.get(12) {
        Some(&side @ (1 | 2))
            if bytes
                .iter()
                .enumerate()
                .skip(4)
                .all(|(index, &byte)| byte == 0 || matches!(index, 12 | 24 | 25)) =>
        {
            side
        }
        _ => 0,
    };
    let newer = bytes
        .get(24..26)
        .is_some_and(|v| u16::from_le_bytes([v[0], v[1]]) > PLATFORM_VERSION);
    Ok(Config {
        is_default,
        language,
        density,
        version,
        // 메아리의 버전보다 새 버전용인 것은 고르지 않는다.
        orientation: if newer { 0 } else { orientation },
    })
}

/// 항목 하나를 읽어 (이름 번호, 값)을 돌려준다.
fn read_entry(body: &[u8], at: usize, strings: &[String]) -> Result<(u32, ResValue)> {
    let size = res(read_u16(body, at))?;
    let flags = res(read_u16(body, at + 2))?;
    if flags & ENTRY_FLAG_COMPACT != 0 {
        // 줄여 적은 항목: 크기 칸에 이름 번호가, 플래그의 위 8비트에 값의 종류가 있다.
        let data = res(read_u32(body, at + 4))?;
        return Ok((size as u32, decode_value((flags >> 8) as u8, data, strings)));
    }
    let key = res(read_u32(body, at + 4))?;
    if flags & ENTRY_FLAG_COMPLEX == 0 {
        let value_at = at + size as usize;
        let data_type = res(read_u8(body, value_at + 3))?;
        let data = res(read_u32(body, value_at + 4))?;
        return Ok((key, decode_value(data_type, data, strings)));
    }
    // 묶음: 부모(4) · 개수(4) 뒤에 (이름 번호(4) · 값(8))이 개수만큼.
    let parent = res(read_u32(body, at + 8))?;
    let count = res(read_u32(body, at + 12))? as usize;
    let first = at + size as usize;
    count
        .checked_mul(12)
        .and_then(|n| n.checked_add(first))
        .filter(|&end| end <= body.len())
        .ok_or_else(|| err("리소스 묶음의 개수가 잘못되었습니다"))?;
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let item = first + i * 12;
        let name = res(read_u32(body, item))?;
        let data_type = res(read_u8(body, item + 7))?;
        let data = res(read_u32(body, item + 8))?;
        items.push((name, decode_value(data_type, data, strings)));
    }
    Ok((key, ResValue::Bag { parent, items }))
}

/// `Res_value`의 종류와 데이터를 값으로 바꾼다. 바이너리 XML의 속성 값도 같은 모양이다.
pub fn decode_value(data_type: u8, data: u32, strings: &[String]) -> ResValue {
    match data_type {
        0x00 => ResValue::Null,
        0x01 => ResValue::Reference(data),
        0x03 => match strings.get(data as usize) {
            Some(text) => ResValue::String(text.clone()),
            None => ResValue::Other { data_type, data },
        },
        0x04 => ResValue::Float(f32::from_bits(data)),
        0x05 => decode_dimension(data),
        0x10 | 0x11 => ResValue::Int(data as i32),
        0x12 => ResValue::Bool(data != 0),
        // #AARRGGBB, #RRGGBB, #ARGB, #RGB 모두 데이터는 펼쳐진 AARRGGBB다.
        0x1c..=0x1f => ResValue::Color(data),
        _ => ResValue::Other { data_type, data },
    }
}

/// 크기 값: 아래 4비트가 단위, 그 위 2비트가 소수점 위치, 나머지 24비트가 숫자.
pub fn decode_dimension(data: u32) -> ResValue {
    let unit = match data & 0xF {
        0 => Unit::Px,
        1 => Unit::Dp,
        2 => Unit::Sp,
        3 => Unit::Pt,
        4 => Unit::In,
        5 => Unit::Mm,
        _ => {
            return ResValue::Other {
                data_type: 0x05,
                data,
            }
        }
    };
    let mantissa = (data as i32) >> 8;
    let scale = match (data >> 4) & 0x3 {
        0 => 1.0,
        1 => 1.0 / (1 << 7) as f32,
        2 => 1.0 / (1 << 15) as f32,
        _ => 1.0 / (1 << 23) as f32,
    };
    ResValue::Dimension {
        value: mantissa as f32 * scale,
        unit,
    }
}
