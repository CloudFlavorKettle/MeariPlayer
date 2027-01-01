//! 객체 저장과 되살리기 (`java.io.ObjectOutputStream`·`ObjectInputStream`의 밑).
//!
//! 자바의 직렬화 형식을 따르지 않는다. 객체에서 닿는 것들을 지금 런타임 안에 있는 모양
//! 그대로(필드 이름과 값) 적어 두었다가 그대로 되살린다. 그래서:
//! - 메아리가 쓴 것만 메아리가 읽는다 (폰이나 진짜 자바가 쓴 파일은 읽지 못한다).
//! - 클래스의 `writeObject`·`readObject`는 부르지 않는다. 그런 메서드를 가진 클래스는
//!   `transient` 필드까지 적어서 내부 상태를 그대로 되살린다 (`HashMap`의 표, `BigInteger`의
//!   숫자들). 그 밖의 클래스는 자바처럼 `transient` 필드를 적지 않는다.
//! - 깨진 내용에서는 패닉하지 않고 `StreamCorruptedException`을 던진다.
//!
//! 깊이 이어진 객체(긴 연결 목록)에서 Rust 스택이 넘치지 않게, 닿는 객체들에 먼저 번호를
//! 매기고 객체마다 한 토막씩 적는다. 토막 안에서 다른 객체는 번호로 가리킨다.

use std::collections::HashMap;

use crate::class::{Element, Kind};
use crate::native::reference;
use crate::{ArrayData, ClassId, Native, ObjRef, Result, Runtime, Value};

const MAGIC: &[u8; 5] = b"MSER\x01";
const SERIALIZABLE: &str = "Ljava/io/Serializable;";
const NOT_SERIALIZABLE: &str = "Ljava/io/NotSerializableException;";
const INVALID_CLASS: &str = "Ljava/io/InvalidClassException;";
const CORRUPTED: &str = "Ljava/io/StreamCorruptedException;";
const ENUM: &str = "Ljava/lang/Enum;";
const WRITE_OBJECT: &str = "writeObject(Ljava/io/ObjectOutputStream;)V";
const READ_OBJECT: &str = "readObject(Ljava/io/ObjectInputStream;)V";

fn binary_name(descriptor: &str) -> String {
    descriptor
        .trim_start_matches('L')
        .trim_end_matches(';')
        .replace('/', ".")
}

/// 이 객체를 저장할 수 있는가: 보통 객체이고 클래스가 `Serializable`이거나, 런타임이
/// 내용을 아는 것(글자, 배열, enum, Class, StringBuilder)이다.
fn storable(runtime: &mut Runtime, object: ObjRef) -> Result<bool> {
    Ok(match &runtime.object(object).native {
        Native::String(_)
        | Native::Array(_)
        | Native::Enum { .. }
        | Native::Class(_)
        | Native::StringBuilder(_) => true,
        Native::None => {
            let serializable = runtime.find_class(SERIALIZABLE)?;
            let class = runtime.class_of(object);
            runtime.is_subclass(class, serializable)
        }
        _ => false,
    })
}

/// 클래스와 그 위 클래스들 (맨 위부터).
fn lineage(runtime: &Runtime, class: ClassId) -> Vec<ClassId> {
    let mut chain = vec![class];
    while let Some(parent) = runtime.class(*chain.last().unwrap_or(&class)).superclass {
        chain.push(parent);
    }
    chain.reverse();
    chain
}

/// 이 클래스가 저장 방법을 스스로 정하는가 (`writeObject`나 `readObject`가 있다). 그런
/// 클래스는 내부 상태를 통째로 적는다.
fn custom(runtime: &Runtime, class: ClassId) -> bool {
    let methods = &runtime.class(class).methods;
    methods.contains_key(WRITE_OBJECT) || methods.contains_key(READ_OBJECT)
}

/// `target`이 `class`의 static 필드에 들어 있는 객체라면 그 필드의 키. 어디서나 하나뿐인
/// 객체(`TreeMap`의 "기본 순서" 등)를 내용 대신 "어느 클래스의 어느 static"으로 적는 데 쓴다.
fn static_home(runtime: &Runtime, class: ClassId, target: ObjRef) -> Option<String> {
    let info = runtime.class(class);
    let mut keys: Vec<&String> = info
        .static_fields
        .iter()
        .filter(|(_, slot)| info.statics.get(**slot) == Some(&Value::Ref(Some(target))))
        .map(|(key, _)| key)
        .collect();
    keys.sort();
    keys.first().map(|key| key.to_string())
}

/// 한 클래스에 선언된 필드 가운데 적을 것들: (키, 자리, transient인가).
type StoredFields = Vec<(String, usize, bool)>;

/// 이 클래스에 선언된 필드 가운데 적을 것들. 이름순.
fn stored_fields(runtime: &Runtime, class: ClassId) -> StoredFields {
    let info = runtime.class(class);
    let custom = custom(runtime, class);
    let mut fields: Vec<(String, usize, bool)> = info
        .fields
        .iter()
        .map(|(key, slot)| (key.clone(), *slot, info.transient_fields.contains(key)))
        .filter(|(_, _, transient)| custom || !transient)
        .collect();
    fields.sort();
    fields
}

struct Writer {
    out: Vec<u8>,
    /// 객체 → 번호 (1부터. 0은 null).
    numbers: HashMap<ObjRef, u32>,
    /// 번호를 받았지만 아직 적지 않은 객체들 (번호순).
    queue: Vec<ObjRef>,
    /// 내용 대신 "어느 클래스의 어느 static"으로 적을 객체들: (클래스, 필드 키).
    homes: HashMap<ObjRef, (String, String)>,
    /// 저장 방법을 스스로 정하는 클래스의 속에 든 객체들 (`TreeMap`의 마디 등). 이런 객체는
    /// `Serializable`이 아니어도 그대로 적고, 그 객체가 쥔 것들도 마찬가지다.
    inner: std::collections::HashSet<ObjRef>,
}

impl Writer {
    fn text(&mut self, text: &str) {
        self.out
            .extend_from_slice(&(text.len() as u32).to_le_bytes());
        self.out.extend_from_slice(text.as_bytes());
    }

    fn units(&mut self, units: &[u16]) {
        self.out
            .extend_from_slice(&(units.len() as u32).to_le_bytes());
        for unit in units {
            self.out.extend_from_slice(&unit.to_le_bytes());
        }
    }

    /// 다른 객체를 가리키는 번호를 적는다. 처음 보는 객체는 번호를 매기고 줄에 세운다.
    fn pointer(&mut self, target: Option<ObjRef>) {
        let number = match target {
            None => 0,
            Some(object) => match self.numbers.get(&object) {
                Some(number) => *number,
                None => {
                    self.queue.push(object);
                    let number = self.queue.len() as u32;
                    self.numbers.insert(object, number);
                    number
                }
            },
        };
        self.out.extend_from_slice(&number.to_le_bytes());
    }
}

/// `root`에서 닿는 객체들을 바이트들로 적는다.
fn encode(runtime: &mut Runtime, root: ObjRef) -> Result<Vec<u8>> {
    let mut writer = Writer {
        out: MAGIC.to_vec(),
        numbers: HashMap::new(),
        queue: Vec::new(),
        homes: HashMap::new(),
        inner: std::collections::HashSet::new(),
    };
    if !storable(runtime, root)? {
        let name = binary_name(&runtime.class(runtime.class_of(root)).descriptor);
        return Err(runtime.throw(NOT_SERIALIZABLE, &name));
    }
    // 객체 수는 다 적은 뒤에 채운다.
    let count_at = writer.out.len();
    writer.out.extend_from_slice(&[0; 4]);
    writer.numbers.insert(root, 1);
    writer.queue.push(root);
    let mut next = 0;
    while next < writer.queue.len() {
        let object = writer.queue[next];
        next += 1;
        if let Some((home, key)) = writer.homes.get(&object).cloned() {
            writer.out.push(b'T');
            writer.text(&home);
            writer.text(&key);
            continue;
        }
        let class = runtime.class_of(object);
        let descriptor = runtime.class(class).descriptor.clone();
        match runtime.object(object).native.clone() {
            Native::String(units) => {
                writer.out.push(b'S');
                writer.units(&units);
            }
            Native::StringBuilder(units) => {
                writer.out.push(b'B');
                writer.text(&descriptor);
                writer.units(&units);
            }
            Native::Class(named) => {
                writer.out.push(b'C');
                let name = runtime.class(named).descriptor.clone();
                writer.text(&name);
            }
            Native::Enum { name, .. } => {
                // 상수마다 몸통이 따로인 enum은 상수의 클래스가 enum의 하위 클래스다.
                let enum_class = runtime.find_class(ENUM)?;
                let mut declaring = class;
                while let Some(parent) = runtime.class(declaring).superclass {
                    if parent == enum_class {
                        break;
                    }
                    declaring = parent;
                }
                writer.out.push(b'E');
                let declaring = runtime.class(declaring).descriptor.clone();
                writer.text(&declaring);
                let name = name
                    .and_then(|name| runtime.string_value(name))
                    .unwrap_or_default();
                writer.text(&name);
            }
            Native::Array(data) => {
                writer.out.push(b'A');
                writer.text(&descriptor);
                writer
                    .out
                    .extend_from_slice(&(data.len() as u32).to_le_bytes());
                match data {
                    ArrayData::Boolean(values) => writer.out.extend_from_slice(&values),
                    ArrayData::Byte(values) => {
                        writer.out.extend(values.iter().map(|value| *value as u8));
                    }
                    ArrayData::Char(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Short(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Int(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Long(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Float(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Double(values) => {
                        values
                            .iter()
                            .for_each(|v| writer.out.extend_from_slice(&v.to_le_bytes()));
                    }
                    ArrayData::Ref(values) => {
                        let lenient = writer.inner.contains(&object);
                        for value in values {
                            if let Some(target) = value {
                                let plain = matches!(
                                    runtime.object(target).native,
                                    Native::None | Native::Array(_)
                                );
                                if lenient && plain {
                                    writer.inner.insert(target);
                                } else if !storable(runtime, target)?
                                    && !writer.homes.contains_key(&target)
                                    && !writer.inner.contains(&target)
                                {
                                    let class = runtime.class_of(target);
                                    let name = binary_name(&runtime.class(class).descriptor);
                                    return Err(runtime.throw(NOT_SERIALIZABLE, &name));
                                }
                            }
                            writer.pointer(value);
                        }
                    }
                }
            }
            _ => {
                writer.out.push(b'O');
                writer.text(&descriptor);
                let groups: Vec<(ClassId, StoredFields)> = lineage(runtime, class)
                    .into_iter()
                    .map(|class| (class, stored_fields(runtime, class)))
                    .filter(|(_, fields)| !fields.is_empty())
                    .collect();
                writer
                    .out
                    .extend_from_slice(&(groups.len() as u32).to_le_bytes());
                for (declaring_class, fields) in groups {
                    let declaring = runtime.class(declaring_class).descriptor.clone();
                    writer.text(&declaring);
                    writer
                        .out
                        .extend_from_slice(&(fields.len() as u32).to_le_bytes());
                    for (key, slot, transient) in fields {
                        writer.text(&key);
                        match runtime.object(object).fields.get(slot).copied() {
                            Some(Value::Int(value)) => {
                                writer.out.extend_from_slice(&value.to_le_bytes());
                            }
                            Some(Value::Long(value)) => {
                                writer.out.extend_from_slice(&value.to_le_bytes());
                            }
                            Some(Value::Float(value)) => {
                                writer.out.extend_from_slice(&value.to_le_bytes());
                            }
                            Some(Value::Double(value)) => {
                                writer.out.extend_from_slice(&value.to_le_bytes());
                            }
                            Some(Value::Ref(Some(target))) => {
                                // 속을 통째로 적는 객체 안에서는 Serializable이 아닌 보통
                                // 객체도 받는다.
                                let lenient = custom(runtime, declaring_class)
                                    || writer.inner.contains(&object);
                                let known = writer.homes.contains_key(&target)
                                    || writer.inner.contains(&target);
                                let plain = matches!(runtime.object(target).native, Native::None);
                                let home = match known || !lenient {
                                    true => None,
                                    false => static_home(runtime, declaring_class, target),
                                };
                                match (storable(runtime, target)? || known, home) {
                                    (true, _) => {
                                        // 속에 든 배열의 원소들도 속에 든 것이다.
                                        let array = matches!(
                                            runtime.object(target).native,
                                            Native::Array(_)
                                        );
                                        if lenient && array {
                                            writer.inner.insert(target);
                                        }
                                        writer.pointer(Some(target));
                                    }
                                    (false, Some(key)) => {
                                        writer.homes.insert(target, (declaring.clone(), key));
                                        writer.pointer(Some(target));
                                    }
                                    (false, None) if lenient && plain => {
                                        writer.inner.insert(target);
                                        writer.pointer(Some(target));
                                    }
                                    // 런타임의 것(스레드, 뷰 등)을 쥔 transient 필드는 비운다.
                                    (false, None) if transient => writer.pointer(None),
                                    (false, None) => {
                                        let class = runtime.class_of(target);
                                        let name = binary_name(&runtime.class(class).descriptor);
                                        return Err(runtime.throw(NOT_SERIALIZABLE, &name));
                                    }
                                }
                            }
                            _ => writer.pointer(None),
                        }
                    }
                }
            }
        }
    }
    let count = writer.queue.len() as u32;
    writer.out[count_at..count_at + 4].copy_from_slice(&count.to_le_bytes());
    Ok(writer.out)
}

/// 깨진 내용을 만났다.
struct Broken;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> std::result::Result<&[u8], Broken> {
        let end = self.at.checked_add(count).ok_or(Broken)?;
        let bytes = self.data.get(self.at..end).ok_or(Broken)?;
        self.at = end;
        Ok(bytes)
    }

    fn u32(&mut self) -> std::result::Result<u32, Broken> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn u64(&mut self) -> std::result::Result<u64, Broken> {
        let bytes = self.take(8)?;
        let mut eight = [0; 8];
        eight.copy_from_slice(bytes);
        Ok(u64::from_le_bytes(eight))
    }

    /// 개수 하나. 남은 바이트로는 담을 수 없는 개수(원소 하나가 `each` 바이트)면 깨진 것이다.
    fn count(&mut self, each: usize) -> std::result::Result<usize, Broken> {
        let count = self.u32()? as usize;
        match count.checked_mul(each.max(1)) {
            Some(bytes) if bytes <= self.data.len() - self.at => Ok(count),
            _ => Err(Broken),
        }
    }

    fn text(&mut self) -> std::result::Result<String, Broken> {
        let length = self.count(1)?;
        String::from_utf8(self.take(length)?.to_vec()).map_err(|_| Broken)
    }

    fn units(&mut self) -> std::result::Result<Vec<u16>, Broken> {
        let length = self.count(2)?;
        let bytes = self.take(length * 2)?;
        Ok(bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect())
    }
}

/// 나중에 채울 것: 객체의 필드나 배열의 원소가 가리키는 번호.
enum Pending {
    Field(ObjRef, usize, u32),
    Element(ObjRef, usize, u32),
}

/// 저장된 이름의 클래스. 없는 이름(깨진 내용이거나, 저장한 뒤에 없어진 클래스)이면 런타임
/// 오류가 아니라 앱이 받을 수 있는 자바 예외다.
fn known_class(runtime: &mut Runtime, descriptor: &str) -> Result<ClassId> {
    match runtime.find_class(descriptor) {
        Ok(class) => Ok(class),
        Err(_) => {
            let name: String = binary_name(descriptor).chars().take(200).collect();
            Err(runtime.throw(INVALID_CLASS, &name))
        }
    }
}

fn decode(runtime: &mut Runtime, data: &[u8]) -> Result<Option<ObjRef>> {
    let corrupted = |runtime: &mut Runtime| runtime.throw(CORRUPTED, "저장된 객체가 깨졌습니다");
    macro_rules! read {
        ($value:expr) => {
            match $value {
                Ok(value) => value,
                Err(Broken) => return Err(corrupted(runtime)),
            }
        };
    }
    if !data.starts_with(MAGIC) {
        return Err(runtime.throw(CORRUPTED, "메아리가 저장한 객체가 아닙니다"));
    }
    let mut reader = Reader {
        data,
        at: MAGIC.len(),
    };
    let count = read!(reader.count(1));
    let mut objects: Vec<ObjRef> = Vec::with_capacity(count);
    let mut pending = Vec::new();
    for _ in 0..count {
        let kind = read!(reader.take(1))[0];
        let object = match kind {
            b'S' => {
                let units = read!(reader.units());
                runtime.new_string_utf16(units)?
            }
            b'B' => {
                let descriptor = read!(reader.text());
                let units = read!(reader.units());
                let class = known_class(runtime, &descriptor)?;
                let made = runtime.new_object(class)?;
                runtime.object_mut(made).native = Native::StringBuilder(units);
                made
            }
            b'C' => {
                let descriptor = read!(reader.text());
                let class = known_class(runtime, &descriptor)?;
                runtime.class_object(class)?
            }
            b'E' => {
                let descriptor = read!(reader.text());
                let name = read!(reader.text());
                let class = known_class(runtime, &descriptor)?;
                runtime.ensure_initialized(class)?;
                let key = format!("{name}:{descriptor}");
                let constant = runtime
                    .find_static_field(class, &key)
                    .map(|(owner, slot)| runtime.static_field(owner, slot));
                match constant {
                    Some(Value::Ref(Some(constant))) => constant,
                    _ => {
                        let message = format!("{}.{name}", binary_name(&descriptor));
                        return Err(runtime.throw(INVALID_CLASS, &message));
                    }
                }
            }
            b'T' => {
                let descriptor = read!(reader.text());
                let key = read!(reader.text());
                let class = known_class(runtime, &descriptor)?;
                runtime.ensure_initialized(class)?;
                let info = runtime.class(class);
                let held = info
                    .static_fields
                    .get(&key)
                    .and_then(|slot| info.statics.get(*slot));
                match held {
                    Some(Value::Ref(Some(held))) => *held,
                    _ => return Err(runtime.throw(INVALID_CLASS, &binary_name(&descriptor))),
                }
            }
            b'A' => {
                let descriptor = read!(reader.text());
                let class = known_class(runtime, &descriptor)?;
                let Some(element) = runtime.class(class).element else {
                    return Err(corrupted(runtime));
                };
                let each = match element {
                    Element::Boolean | Element::Byte => 1,
                    Element::Char | Element::Short => 2,
                    Element::Int | Element::Float | Element::Ref(_) => 4,
                    Element::Long | Element::Double => 8,
                };
                let length = read!(reader.count(each));
                let made = runtime.new_array(class, length as i32)?;
                let bytes = read!(reader.take(length * each)).to_vec();
                let mut pointers = Vec::new();
                match runtime.array_mut(made) {
                    Some(ArrayData::Boolean(slots)) => slots.copy_from_slice(&bytes),
                    Some(ArrayData::Byte(slots)) => {
                        slots
                            .iter_mut()
                            .zip(&bytes)
                            .for_each(|(slot, byte)| *slot = *byte as i8);
                    }
                    Some(ArrayData::Char(slots)) => {
                        let values = bytes.as_chunks::<2>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = u16::from_le_bytes(*v));
                    }
                    Some(ArrayData::Short(slots)) => {
                        let values = bytes.as_chunks::<2>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = i16::from_le_bytes(*v));
                    }
                    Some(ArrayData::Int(slots)) => {
                        let values = bytes.as_chunks::<4>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = i32::from_le_bytes(*v));
                    }
                    Some(ArrayData::Float(slots)) => {
                        let values = bytes.as_chunks::<4>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = f32::from_le_bytes(*v));
                    }
                    Some(ArrayData::Long(slots)) => {
                        let values = bytes.as_chunks::<8>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = i64::from_le_bytes(*v));
                    }
                    Some(ArrayData::Double(slots)) => {
                        let values = bytes.as_chunks::<8>().0.iter();
                        slots
                            .iter_mut()
                            .zip(values)
                            .for_each(|(s, v)| *s = f64::from_le_bytes(*v));
                    }
                    Some(ArrayData::Ref(_)) => {
                        let values = bytes.as_chunks::<4>().0.iter();
                        pointers.extend(values.map(|value| u32::from_le_bytes(*value)));
                    }
                    None => return Err(corrupted(runtime)),
                }
                for (index, number) in pointers.into_iter().enumerate() {
                    pending.push(Pending::Element(made, index, number));
                }
                made
            }
            b'O' => {
                let descriptor = read!(reader.text());
                let class = known_class(runtime, &descriptor)?;
                let made = runtime.new_object(class)?;
                let groups = read!(reader.count(8));
                for _ in 0..groups {
                    let declaring = read!(reader.text());
                    let declaring = known_class(runtime, &declaring)?;
                    let known = runtime.is_subclass(class, declaring);
                    let fields = read!(reader.count(8));
                    for _ in 0..fields {
                        let key = read!(reader.text());
                        let kind = key.split_once(':').and_then(|(_, kind)| Kind::of(kind));
                        // 지금의 클래스에 없는 필드(클래스가 바뀌었다)는 읽고 버린다.
                        let slot = match known {
                            true => runtime.class(declaring).fields.get(&key).copied(),
                            false => None,
                        };
                        let value = match kind {
                            Some(Kind::Int) => Value::Int(read!(reader.u32()) as i32),
                            Some(Kind::Float) => Value::Float(f32::from_bits(read!(reader.u32()))),
                            Some(Kind::Long) => Value::Long(read!(reader.u64()) as i64),
                            Some(Kind::Double) => {
                                Value::Double(f64::from_bits(read!(reader.u64())))
                            }
                            Some(Kind::Ref) => {
                                let number = read!(reader.u32());
                                if let Some(slot) = slot {
                                    pending.push(Pending::Field(made, slot, number));
                                }
                                continue;
                            }
                            None => return Err(corrupted(runtime)),
                        };
                        if let Some(slot) = slot {
                            if let Some(field) = runtime.object_mut(made).fields.get_mut(slot) {
                                *field = value;
                            }
                        }
                    }
                }
                made
            }
            _ => return Err(corrupted(runtime)),
        };
        objects.push(object);
    }
    // 객체가 모두 만들어졌으니 서로를 가리키는 자리들을 채운다.
    for entry in pending {
        let (Pending::Field(_, _, number) | Pending::Element(_, _, number)) = entry;
        let target = match number {
            0 => None,
            number => match objects.get(number as usize - 1) {
                Some(target) => Some(*target),
                None => return Err(corrupted(runtime)),
            },
        };
        match entry {
            Pending::Field(object, slot, _) => {
                if let Some(field) = runtime.object_mut(object).fields.get_mut(slot) {
                    *field = Value::Ref(target);
                }
            }
            Pending::Element(array, index, _) => {
                // 배열의 원소 타입에 맞지 않는 객체는 넣지 않는다.
                let fits = match (target, runtime.class(runtime.class_of(array)).element) {
                    (None, _) => true,
                    (Some(target), Some(Element::Ref(element))) => {
                        runtime.is_subclass(runtime.class_of(target), element)
                    }
                    _ => false,
                };
                if !fits {
                    return Err(corrupted(runtime));
                }
                if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
                    slots[index] = target;
                }
            }
        }
    }
    Ok(objects.first().copied())
}

pub(crate) fn register(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        "Ljava/io/ObjectOutputStream;",
        "encode",
        "(Ljava/lang/Object;)[B",
        |runtime, args| {
            let Some(root) = reference(args, 0) else {
                return Ok(Some(Value::NULL));
            };
            let bytes = encode(runtime, root)?;
            let class = runtime.find_class("[B")?;
            let array = runtime.new_array(class, bytes.len() as i32)?;
            if let Some(ArrayData::Byte(slots)) = runtime.array_mut(array) {
                slots
                    .iter_mut()
                    .zip(&bytes)
                    .for_each(|(slot, byte)| *slot = *byte as i8);
            }
            Ok(Some(array.into()))
        },
    );
    runtime.register_intrinsic(
        "Ljava/io/ObjectInputStream;",
        "decode",
        "([B)Ljava/lang/Object;",
        |runtime, args| {
            let bytes: Vec<u8> = match reference(args, 0).and_then(|array| runtime.array(array)) {
                Some(ArrayData::Byte(data)) => data.iter().map(|byte| *byte as u8).collect(),
                _ => Vec::new(),
            };
            Ok(Some(Value::Ref(decode(runtime, &bytes)?)))
        },
    );
}
