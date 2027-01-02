//! DEX 파일 파서.
//!
//! DEX는 안드로이드 앱의 실제 프로그램이 들어 있는 파일이다. 형식은 AOSP 문서
//! "Dalvik Executable format"에 공개되어 있으며, 코드는 직접 작성했다.
//!
//! ```text
//! 헤더 → 문자열 표 → 타입 표 → 프로토(메서드 모양) 표 → 필드 표 → 메서드 표
//!      → 클래스 정의 → 데이터(클래스 내용, 코드, 문자열 본문 …)
//! ```
//!
//! 표끼리는 번호(인덱스)로 서로를 가리킨다. 파싱할 때 이 번호들이 모두 유효한지
//! 확인하므로, [`Dex`]가 만들어진 뒤에는 안에 든 번호를 믿고 쓸 수 있다.

pub mod access;
pub mod annotations;
pub mod insn;
mod mutf8;
mod reader;

use std::fmt;

use reader::{table, u16_at, u32_at, Cursor};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// DEX 파일이 아니거나 깨졌다.
    Invalid(String),
    /// 올바른 DEX일 수 있지만 아직 지원하지 않는 형태다.
    Unsupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Invalid(msg) => write!(f, "DEX 오류: {msg}"),
            Error::Unsupported(msg) => write!(f, "지원하지 않는 DEX: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

fn invalid(msg: impl Into<String>) -> Error {
    Error::Invalid(msg.into())
}

const HEADER_SIZE: usize = 0x70;
const ENDIAN_CONSTANT: u32 = 0x1234_5678;
const NO_INDEX: u32 = 0xFFFF_FFFF;
/// 지원하는 DEX 버전. 041부터는 파일 배치가 달라져 따로 다뤄야 한다.
const SUPPORTED_VERSIONS: [&str; 5] = ["035", "037", "038", "039", "040"];

/// 파싱된 DEX 파일.
#[derive(Debug, Clone, PartialEq)]
pub struct Dex {
    /// 형식 버전 (예: `"035"`).
    pub version: String,
    strings: Vec<String>,
    /// 타입 번호 → 디스크립터 문자열 번호.
    types: Vec<u32>,
    protos: Vec<Proto>,
    fields: Vec<FieldId>,
    methods: Vec<MethodId>,
    classes: Vec<ClassDef>,
}

/// 메서드의 모양: 반환 타입과 매개변수 타입들.
#[derive(Debug, Clone, PartialEq)]
pub struct Proto {
    pub shorty: u32,
    pub return_type: u32,
    pub parameters: Vec<u32>,
}

/// 필드를 가리키는 이름표: 어느 클래스의, 어떤 타입의, 무슨 이름.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldId {
    pub class: u32,
    pub type_: u32,
    pub name: u32,
}

/// 메서드를 가리키는 이름표: 어느 클래스의, 어떤 모양의, 무슨 이름.
/// 이 DEX에 정의되지 않은 메서드(예: `android.app.Activity.onCreate`)도 가리킨다.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodId {
    pub class: u32,
    pub proto: u32,
    pub name: u32,
}

/// 이 DEX에 정의된 클래스 하나.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDef {
    pub class: u32,
    pub access_flags: u32,
    pub superclass: Option<u32>,
    pub interfaces: Vec<u32>,
    pub source_file: Option<u32>,
    /// static 필드의 초기값. `static_fields`의 앞에서부터 차례로 대응하고,
    /// 여기에 없는 필드는 0/null로 시작한다.
    pub static_values: Vec<EncodedValue>,
    /// 클래스와 그 필드·메서드에 붙은 주석. 읽지 못한 것은 없는 것으로 둔다.
    pub annotations: annotations::ClassAnnotations,
    pub static_fields: Vec<EncodedField>,
    pub instance_fields: Vec<EncodedField>,
    /// static, private, 생성자.
    pub direct_methods: Vec<EncodedMethod>,
    /// 나머지 (하위 클래스가 재정의할 수 있는 메서드).
    pub virtual_methods: Vec<EncodedMethod>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EncodedField {
    /// [`Dex::field`]에 넘길 번호.
    pub field: u32,
    pub access_flags: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EncodedMethod {
    /// [`Dex::method`]에 넘길 번호.
    pub method: u32,
    pub access_flags: u32,
    /// abstract나 native 메서드에는 코드가 없다.
    pub code: Option<Code>,
}

/// DEX에 상수로 적힌 값. static 필드의 초기값에 쓰인다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EncodedValue {
    Byte(i8),
    Short(i16),
    Char(u16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    /// 문자열 번호.
    String(u32),
    /// 타입 번호 (클래스 상수).
    Type(u32),
    Null,
    Boolean(bool),
}

/// try 블록 하나: 코드의 어느 구간에서 난 예외를 어디서 받는가.
#[derive(Debug, Clone, PartialEq)]
pub struct TryItem {
    /// 구간의 시작 (16비트 단위).
    pub start: u32,
    /// 구간의 길이 (16비트 단위).
    pub count: u32,
    /// `catch (타입)`들. 앞에서부터 차례로 맞춰 본다.
    pub handlers: Vec<Handler>,
    /// 모든 예외를 받는 처리기의 위치 (`finally` 등).
    pub catch_all: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handler {
    /// 받을 예외의 타입 번호.
    pub type_: u32,
    /// 처리기의 위치 (16비트 단위).
    pub address: u32,
}

/// 메서드의 바이트코드.
#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    /// 이 메서드가 쓰는 레지스터 수.
    pub registers_size: u16,
    /// 그중 인자가 차지하는 수 (레지스터의 맨 뒤쪽에 놓인다).
    pub ins_size: u16,
    /// 다른 메서드를 부를 때 넘기는 인자 공간.
    pub outs_size: u16,
    /// 명령어들. 16비트 단위.
    pub insns: Vec<u16>,
    /// try 블록들. 구간이 서로 겹치지 않는다.
    pub tries: Vec<TryItem>,
}

impl Dex {
    /// DEX를 파싱한다. 체크섬이 맞지 않으면 오류.
    pub fn parse(data: &[u8]) -> Result<Dex> {
        Self::parse_impl(data, true)
    }

    /// 체크섬을 확인하지 않고 파싱한다. 구조 검사는 똑같이 한다.
    pub fn parse_without_checksum(data: &[u8]) -> Result<Dex> {
        Self::parse_impl(data, false)
    }

    fn parse_impl(data: &[u8], verify_checksum: bool) -> Result<Dex> {
        if data.len() < HEADER_SIZE {
            return Err(invalid("파일이 DEX 헤더보다 짧습니다"));
        }
        if &data[..4] != b"dex\n" || data[7] != 0 {
            return Err(invalid("DEX 파일이 아닙니다 (매직 값이 다름)"));
        }
        let version = String::from_utf8_lossy(&data[4..7]).into_owned();
        if !SUPPORTED_VERSIONS.contains(&version.as_str()) {
            return Err(Error::Unsupported(format!("DEX 버전 {version}")));
        }

        let file_size = u32_at(data, 0x20)? as usize;
        if file_size < HEADER_SIZE || file_size > data.len() {
            return Err(invalid(format!(
                "헤더의 파일 크기({file_size})가 실제 크기({})와 맞지 않습니다",
                data.len()
            )));
        }
        let data = &data[..file_size];
        if u32_at(data, 0x24)? as usize != HEADER_SIZE {
            return Err(invalid("헤더 크기가 0x70이 아닙니다"));
        }
        match u32_at(data, 0x28)? {
            ENDIAN_CONSTANT => {}
            0x7856_3412 => return Err(Error::Unsupported("빅엔디언 DEX".into())),
            other => {
                return Err(invalid(format!(
                    "엔디언 표시가 잘못되었습니다 ({other:#x})"
                )))
            }
        }
        if verify_checksum {
            let expected = u32_at(data, 8)?;
            let actual = adler32(&data[12..]);
            if expected != actual {
                return Err(invalid(format!(
                    "체크섬이 맞지 않습니다 (헤더 {expected:#010x}, 계산 {actual:#010x})"
                )));
            }
        }

        let section =
            |at: usize| -> Result<(u32, u32)> { Ok((u32_at(data, at)?, u32_at(data, at + 4)?)) };
        let (string_count, string_off) = section(0x38)?;
        let (type_count, type_off) = section(0x40)?;
        let (proto_count, proto_off) = section(0x48)?;
        let (field_count, field_off) = section(0x50)?;
        let (method_count, method_off) = section(0x58)?;
        let (class_count, class_off) = section(0x60)?;

        let strings = table(data, string_off, string_count, 4, "문자열")?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| parse_string(data, u32::from_le_bytes(*b)))
            .collect::<Result<Vec<_>>>()?;

        // 번호가 가리키는 표의 크기 안에 있는지 확인한다.
        let check = |index: u32, len: usize, what: &str| -> Result<u32> {
            if (index as usize) < len {
                Ok(index)
            } else {
                Err(invalid(format!("{what} 번호 {index}가 표에 없습니다")))
            }
        };

        let types = table(data, type_off, type_count, 4, "타입")?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| check(u32::from_le_bytes(*b), strings.len(), "문자열"))
            .collect::<Result<Vec<_>>>()?;

        let type_list = |offset: u32| -> Result<Vec<u32>> {
            if offset == 0 {
                return Ok(Vec::new());
            }
            let count = u32_at(data, offset as usize)?;
            let start = offset
                .checked_add(4)
                .ok_or_else(|| invalid("타입 목록 위치가 잘못되었습니다"))?;
            table(data, start, count, 2, "타입 목록")?
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| check(u16::from_le_bytes(*b) as u32, types.len(), "타입"))
                .collect()
        };

        let protos = table(data, proto_off, proto_count, 12, "프로토")?
            .as_chunks::<12>()
            .0
            .iter()
            .map(|b| {
                Ok(Proto {
                    shorty: check(u32_at(b, 0)?, strings.len(), "문자열")?,
                    return_type: check(u32_at(b, 4)?, types.len(), "타입")?,
                    parameters: type_list(u32_at(b, 8)?)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let fields = table(data, field_off, field_count, 8, "필드")?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| {
                Ok(FieldId {
                    class: check(u16_at(b, 0)? as u32, types.len(), "타입")?,
                    type_: check(u16_at(b, 2)? as u32, types.len(), "타입")?,
                    name: check(u32_at(b, 4)?, strings.len(), "문자열")?,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let methods = table(data, method_off, method_count, 8, "메서드")?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| {
                Ok(MethodId {
                    class: check(u16_at(b, 0)? as u32, types.len(), "타입")?,
                    proto: check(u16_at(b, 2)? as u32, protos.len(), "프로토")?,
                    name: check(u32_at(b, 4)?, strings.len(), "문자열")?,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let optional = |index: u32, len: usize, what: &str| -> Result<Option<u32>> {
            if index == NO_INDEX {
                Ok(None)
            } else {
                check(index, len, what).map(Some)
            }
        };

        let classes = table(data, class_off, class_count, 32, "클래스")?
            .as_chunks::<32>()
            .0
            .iter()
            .map(|b| {
                let class_data_off = u32_at(b, 24)?;
                let members = if class_data_off == 0 {
                    ClassData::default()
                } else {
                    parse_class_data(
                        data,
                        class_data_off as usize,
                        fields.len(),
                        methods.len(),
                        types.len(),
                    )?
                };
                let static_values = match u32_at(b, 28)? {
                    0 => Vec::new(),
                    offset => {
                        parse_static_values(data, offset as usize, strings.len(), types.len())?
                    }
                };
                // 주석은 실행에 꼭 필요하지 않다: 깨져 있으면 없는 것으로 둔다.
                let annotations = match u32_at(b, 20)? {
                    0 => annotations::ClassAnnotations::default(),
                    offset => annotations::parse_directory(
                        data,
                        offset as usize,
                        annotations::Limits {
                            strings: strings.len(),
                            types: types.len(),
                            fields: fields.len(),
                            methods: methods.len(),
                        },
                    )
                    .unwrap_or_default(),
                };
                Ok(ClassDef {
                    annotations,
                    class: check(u32_at(b, 0)?, types.len(), "타입")?,
                    access_flags: u32_at(b, 4)?,
                    superclass: optional(u32_at(b, 8)?, types.len(), "타입")?,
                    interfaces: type_list(u32_at(b, 12)?)?,
                    source_file: optional(u32_at(b, 16)?, strings.len(), "문자열")?,
                    static_values,
                    static_fields: members.static_fields,
                    instance_fields: members.instance_fields,
                    direct_methods: members.direct_methods,
                    virtual_methods: members.virtual_methods,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Dex {
            version,
            strings,
            types,
            protos,
            fields,
            methods,
            classes,
        })
    }

    pub fn strings(&self) -> &[String] {
        &self.strings
    }

    pub fn type_count(&self) -> usize {
        self.types.len()
    }

    pub fn protos(&self) -> &[Proto] {
        &self.protos
    }

    pub fn fields(&self) -> &[FieldId] {
        &self.fields
    }

    pub fn methods(&self) -> &[MethodId] {
        &self.methods
    }

    /// 이 DEX에 정의된 클래스들.
    pub fn classes(&self) -> &[ClassDef] {
        &self.classes
    }

    // 아래 조회 함수들은 바이트코드에서 읽은 번호(검사되지 않은 값)로도 부를 수
    // 있도록 Option을 돌려준다.

    pub fn string(&self, index: u32) -> Option<&str> {
        self.strings.get(index as usize).map(String::as_str)
    }

    /// 타입 디스크립터 (예: `Landroid/app/Activity;`, `I`, `[Ljava/lang/String;`).
    pub fn type_descriptor(&self, index: u32) -> Option<&str> {
        self.types.get(index as usize).map(|&s| self.str(s))
    }

    pub fn proto(&self, index: u32) -> Option<&Proto> {
        self.protos.get(index as usize)
    }

    pub fn field(&self, index: u32) -> Option<&FieldId> {
        self.fields.get(index as usize)
    }

    pub fn method(&self, index: u32) -> Option<&MethodId> {
        self.methods.get(index as usize)
    }

    /// 디스크립터로 클래스 정의를 찾는다 (예: `Ldev/meari/hello/HelloActivity;`).
    pub fn find_class(&self, descriptor: &str) -> Option<&ClassDef> {
        self.classes
            .iter()
            .find(|c| self.type_str(c.class) == descriptor)
    }

    /// 타입을 자바 식 이름으로 (예: `android.app.Activity`, `int[]`).
    pub fn type_name(&self, index: u32) -> Option<String> {
        self.type_descriptor(index).map(descriptor_to_java)
    }

    /// 필드를 `타입 이름` 꼴로 적는다.
    pub fn field_display(&self, index: u32) -> Option<String> {
        let field = self.field(index)?;
        Some(format!(
            "{} {}",
            descriptor_to_java(self.type_str(field.type_)),
            self.str(field.name)
        ))
    }

    /// 메서드를 `반환타입 이름(매개변수, …)` 꼴로 적는다.
    pub fn method_display(&self, index: u32) -> Option<String> {
        let method = self.method(index)?;
        let proto = &self.protos[method.proto as usize];
        let parameters: Vec<String> = proto
            .parameters
            .iter()
            .map(|&t| descriptor_to_java(self.type_str(t)))
            .collect();
        Some(format!(
            "{} {}({})",
            descriptor_to_java(self.type_str(proto.return_type)),
            self.str(method.name),
            parameters.join(", ")
        ))
    }

    /// 프로토를 디스크립터로 적는다 (예: `(Landroid/os/Bundle;)V`).
    pub fn proto_descriptor(&self, index: u32) -> Option<String> {
        let proto = self.proto(index)?;
        let mut out = String::from("(");
        for &parameter in &proto.parameters {
            out.push_str(self.type_str(parameter));
        }
        out.push(')');
        out.push_str(self.type_str(proto.return_type));
        Some(out)
    }

    /// 메서드 이름표를 smali 표기로 (예: `Landroid/app/Activity;->onCreate(Landroid/os/Bundle;)V`).
    pub fn method_ref_display(&self, index: u32) -> Option<String> {
        let method = self.method(index)?;
        Some(format!(
            "{}->{}{}",
            self.type_str(method.class),
            self.str(method.name),
            self.proto_descriptor(method.proto)?
        ))
    }

    /// 필드 이름표를 smali 표기로 (예: `Lcom/example/Foo;->count:I`).
    pub fn field_ref_display(&self, index: u32) -> Option<String> {
        let field = self.field(index)?;
        Some(format!(
            "{}->{}:{}",
            self.type_str(field.class),
            self.str(field.name),
            self.type_str(field.type_)
        ))
    }

    /// 명령어 하나를 smali와 비슷한 글로 적는다. `pc`는 분기 목적지를 계산하는 데 쓴다.
    pub fn disassemble(&self, pc: usize, insn: &insn::Instruction) -> String {
        use insn::Format::*;
        let name = insn.opcode.name();
        let (a, b, c, literal) = (insn.a, insn.b, insn.c, insn.literal);
        let target = || format!("{:04x}", (pc as i64).wrapping_add(literal));
        // 표 번호가 무엇을 가리키는지는 명령어 종류에 따라 다르다.
        let reference = |index: u32| -> String {
            let found = match insn.opcode.0 {
                0x1a | 0x1b => self.string(index).map(|s| format!("{s:?}")),
                0x1c | 0x1f | 0x20 | 0x22..=0x25 => self.type_descriptor(index).map(str::to_string),
                0x52..=0x6d => self.field_ref_display(index),
                0x6e..=0x78 => self.method_ref_display(index),
                _ => None,
            };
            found.unwrap_or_else(|| format!("@{index}"))
        };
        match insn.opcode.format() {
            F10x => name.to_string(),
            F12x | F22x | F32x => format!("{name} v{a}, v{b}"),
            F11x => format!("{name} v{a}"),
            F11n | F21s | F31i | F51l | F21h => format!("{name} v{a}, #{literal}"),
            F10t | F20t | F30t => format!("{name} {}", target()),
            F21t | F31t => format!("{name} v{a}, {}", target()),
            F22t => format!("{name} v{a}, v{b}, {}", target()),
            F21c | F31c => format!("{name} v{a}, {}", reference(b)),
            F22c => format!("{name} v{a}, v{b}, {}", reference(c)),
            F23x => format!("{name} v{a}, v{b}, v{c}"),
            F22b | F22s => format!("{name} v{a}, v{b}, #{literal}"),
            F35c | F3rc | F45cc | F4rcc => {
                let registers: Vec<String> =
                    insn.arg_registers().map(|r| format!("v{r}")).collect();
                format!("{name} {{{}}}, {}", registers.join(", "), reference(b))
            }
        }
    }

    // 파싱할 때 검사를 마친 번호 전용.
    fn str(&self, index: u32) -> &str {
        &self.strings[index as usize]
    }

    fn type_str(&self, index: u32) -> &str {
        self.str(self.types[index as usize])
    }
}

/// 디스크립터를 자바 식 이름으로 바꾼다.
/// `Ljava/lang/String;` → `java.lang.String`, `[I` → `int[]`, `V` → `void`.
pub fn descriptor_to_java(descriptor: &str) -> String {
    let element = descriptor.trim_start_matches('[');
    let dimensions = descriptor.len() - element.len();
    let base = match element {
        "V" => "void".to_string(),
        "Z" => "boolean".to_string(),
        "B" => "byte".to_string(),
        "S" => "short".to_string(),
        "C" => "char".to_string(),
        "I" => "int".to_string(),
        "J" => "long".to_string(),
        "F" => "float".to_string(),
        "D" => "double".to_string(),
        _ => match element.strip_prefix('L').and_then(|s| s.strip_suffix(';')) {
            Some(class) => class.replace('/', "."),
            None => element.to_string(),
        },
    };
    base + &"[]".repeat(dimensions)
}

/// 문자열 본문 하나를 읽는다: UTF-16 길이(LEB128) + MUTF-8 바이트 + 0.
fn parse_string(data: &[u8], offset: u32) -> Result<String> {
    let mut cursor = Cursor::new(data, offset as usize);
    let utf16_len = cursor.uleb128()? as usize;
    let rest = data
        .get(cursor.pos()..)
        .ok_or_else(|| invalid("문자열 위치가 파일 밖입니다"))?;
    let units = mutf8::decode_utf16(rest)?;
    if units.len() != utf16_len {
        return Err(invalid(format!(
            "문자열 길이가 맞지 않습니다 (적힌 값 {utf16_len}, 실제 {})",
            units.len()
        )));
    }
    // 자바 문자열은 짝 없는 서러게이트를 담을 수 있지만 Rust String은 못 담는다.
    // 지금은 대체 문자로 바꾼다. 런타임의 문자열 표현을 정할 때 다시 본다.
    Ok(String::from_utf16_lossy(&units))
}

#[derive(Default)]
struct ClassData {
    static_fields: Vec<EncodedField>,
    instance_fields: Vec<EncodedField>,
    direct_methods: Vec<EncodedMethod>,
    virtual_methods: Vec<EncodedMethod>,
}

fn parse_class_data(
    data: &[u8],
    offset: usize,
    field_count: usize,
    method_count: usize,
    type_count: usize,
) -> Result<ClassData> {
    let mut cursor = Cursor::new(data, offset);
    let static_fields_size = cursor.uleb128()?;
    let instance_fields_size = cursor.uleb128()?;
    let direct_methods_size = cursor.uleb128()?;
    let virtual_methods_size = cursor.uleb128()?;

    // 번호는 앞 항목과의 차이로 적혀 있다. 항목마다 1바이트 이상 읽으므로,
    // 개수가 터무니없이 커도 파일 끝에서 오류로 멈춘다 (미리 할당하지 않는다).
    let mut read_fields = |count: u32| -> Result<Vec<EncodedField>> {
        let mut fields = Vec::new();
        let mut index: u32 = 0;
        for _ in 0..count {
            index = index
                .checked_add(cursor.uleb128()?)
                .filter(|&i| (i as usize) < field_count)
                .ok_or_else(|| invalid("클래스의 필드 번호가 표에 없습니다"))?;
            fields.push(EncodedField {
                field: index,
                access_flags: cursor.uleb128()?,
            });
        }
        Ok(fields)
    };
    let static_fields = read_fields(static_fields_size)?;
    let instance_fields = read_fields(instance_fields_size)?;

    let mut read_methods = |count: u32| -> Result<Vec<EncodedMethod>> {
        let mut methods = Vec::new();
        let mut index: u32 = 0;
        for _ in 0..count {
            index = index
                .checked_add(cursor.uleb128()?)
                .filter(|&i| (i as usize) < method_count)
                .ok_or_else(|| invalid("클래스의 메서드 번호가 표에 없습니다"))?;
            let access_flags = cursor.uleb128()?;
            let code_off = cursor.uleb128()?;
            methods.push(EncodedMethod {
                method: index,
                access_flags,
                code: match code_off {
                    0 => None,
                    off => Some(parse_code(data, off as usize, type_count)?),
                },
            });
        }
        Ok(methods)
    };
    let direct_methods = read_methods(direct_methods_size)?;
    let virtual_methods = read_methods(virtual_methods_size)?;

    Ok(ClassData {
        static_fields,
        instance_fields,
        direct_methods,
        virtual_methods,
    })
}

fn parse_code(data: &[u8], offset: usize, type_count: usize) -> Result<Code> {
    let mut cursor = Cursor::new(data, offset);
    let registers_size = cursor.u16()?;
    let ins_size = cursor.u16()?;
    let outs_size = cursor.u16()?;
    let tries_size = cursor.u16()? as usize;
    let _debug_info_off = cursor.u32()?;
    let insns_size = cursor.u32()?;
    if ins_size > registers_size {
        return Err(invalid("인자 수가 레지스터 수보다 많습니다"));
    }
    let insns_off =
        u32::try_from(cursor.pos()).map_err(|_| invalid("코드 위치가 잘못되었습니다"))?;
    let insns: Vec<u16> = table(data, insns_off, insns_size, 2, "명령어")?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();

    let mut tries = Vec::new();
    if tries_size > 0 {
        // 명령어 뒤, 4바이트 경계에 맞춰 try 표가 오고 그 뒤에 처리기 목록이 온다.
        let tries_off = (insns_off as usize + insns.len() * 2).next_multiple_of(4);
        let handlers_off = tries_off + tries_size * 8;
        let in_code = |address: u32| -> Result<u32> {
            if (address as usize) < insns.len() {
                Ok(address)
            } else {
                Err(invalid("예외 처리기의 위치가 코드 밖입니다"))
            }
        };
        for i in 0..tries_size {
            let at = tries_off + i * 8;
            let start = u32_at(data, at)?;
            let count = u16_at(data, at + 4)? as u32;
            if start as usize + count as usize > insns.len() {
                return Err(invalid("try 구간이 코드 밖으로 나갑니다"));
            }
            let mut cursor = Cursor::new(data, handlers_off + u16_at(data, at + 6)? as usize);
            // 개수가 0 이하이면 그 절댓값만큼의 catch 뒤에 "모두 받기"가 하나 붙는다.
            let size = cursor.sleb128()?;
            let mut handlers = Vec::new();
            for _ in 0..size.unsigned_abs() {
                let type_ = cursor.uleb128()?;
                if type_ as usize >= type_count {
                    return Err(invalid(format!("타입 번호 {type_}가 표에 없습니다")));
                }
                handlers.push(Handler {
                    type_,
                    address: in_code(cursor.uleb128()?)?,
                });
            }
            let catch_all = if size <= 0 {
                Some(in_code(cursor.uleb128()?)?)
            } else {
                None
            };
            tries.push(TryItem {
                start,
                count,
                handlers,
                catch_all,
            });
        }
    }
    Ok(Code {
        registers_size,
        ins_size,
        outs_size,
        insns,
        tries,
    })
}

/// 클래스의 static 필드 초기값 목록을 읽는다.
fn parse_static_values(
    data: &[u8],
    offset: usize,
    string_count: usize,
    type_count: usize,
) -> Result<Vec<EncodedValue>> {
    let mut cursor = Cursor::new(data, offset);
    let count = cursor.uleb128()?;
    let mut values = Vec::new();
    for _ in 0..count {
        // 첫 바이트: 위 3비트는 (뒤따르는 바이트 수 - 1), 아래 5비트는 값의 종류.
        let header = cursor.u8()?;
        let (kind, arg) = (header & 0x1F, (header >> 5) as usize);
        // 뒤따르는 바이트들을 리틀엔디언 정수로 모은다.
        let mut read = |max: usize| -> Result<(u64, usize)> {
            let len = arg + 1;
            if len > max {
                return Err(invalid("상수 값의 길이가 잘못되었습니다"));
            }
            let mut raw = 0u64;
            for i in 0..len {
                raw |= (cursor.u8()? as u64) << (8 * i);
            }
            Ok((raw, len))
        };
        // 부호 있는 값은 적힌 바이트의 최상위 비트로 부호를 확장한다.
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
        values.push(match kind {
            0x00 => EncodedValue::Byte(signed(read(1)?) as i8),
            0x02 => EncodedValue::Short(signed(read(2)?) as i16),
            0x03 => EncodedValue::Char(read(2)?.0 as u16),
            0x04 => EncodedValue::Int(signed(read(4)?) as i32),
            0x06 => EncodedValue::Long(signed(read(8)?)),
            // 실수는 아래쪽(오른쪽) 바이트가 생략되므로 위쪽으로 밀어 올린다.
            0x10 => {
                let (raw, len) = read(4)?;
                EncodedValue::Float(f32::from_bits((raw as u32) << (32 - 8 * len as u32)))
            }
            0x11 => {
                let (raw, len) = read(8)?;
                EncodedValue::Double(f64::from_bits(raw << (64 - 8 * len as u32)))
            }
            0x17 => EncodedValue::String(index(read(4)?, string_count, "문자열")?),
            0x18 => EncodedValue::Type(index(read(4)?, type_count, "타입")?),
            0x1e => EncodedValue::Null,
            0x1f => EncodedValue::Boolean(arg != 0),
            other => {
                return Err(Error::Unsupported(format!(
                    "static 필드 초기값의 종류 {other:#04x}"
                )))
            }
        });
    }
    Ok(values)
}

/// DEX 헤더의 체크섬 알고리즘.
fn adler32(data: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    // 5552바이트까지는 나머지 연산 없이 더해도 u32를 넘지 않는다.
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += byte as u32;
            b += a;
        }
        a %= MODULUS;
        b %= MODULUS;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adler32_matches_known_value() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn descriptors_become_java_names() {
        assert_eq!(descriptor_to_java("V"), "void");
        assert_eq!(descriptor_to_java("I"), "int");
        assert_eq!(descriptor_to_java("Ljava/lang/String;"), "java.lang.String");
        assert_eq!(descriptor_to_java("[[I"), "int[][]");
        assert_eq!(
            descriptor_to_java("[Landroid/view/View;"),
            "android.view.View[]"
        );
    }
}
