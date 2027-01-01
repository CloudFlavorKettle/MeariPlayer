//! `String`과 `StringBuilder`의 나머지 메서드, 그리고 `System.arraycopy`.
//!
//! 문자열은 AOSP의 자바 코드를 가져오지 않고 런타임이 직접 갖는다 (내용은 UTF-16).
//! 여기에 없는 메서드를 앱이 부르면 `MethodNotFound` 오류에 이름이 담겨 나온다.

use crate::java::{append, builder, names, object_text, real_text, string_units, utf16};
use crate::native::{double, float, int, long, reference, this};
use crate::{ArrayData, Element, ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

fn new_string(runtime: &mut Runtime, units: Vec<u16>) -> Result<Option<Value>> {
    Ok(Some(runtime.new_string_utf16(units)?.into()))
}

fn boolean(value: bool) -> Result<Option<Value>> {
    Ok(Some(Value::Int(value as i32)))
}

/// `this` 문자열의 내용.
fn mine(runtime: &Runtime, args: &[Value]) -> Result<Vec<u16>> {
    Ok(string_units(runtime, this(args))?.to_vec())
}

/// `index`번째 인자인 문자열의 내용. null이면 NullPointerException.
fn text_arg(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<Vec<u16>> {
    match reference(args, index) {
        Some(string) => Ok(string_units(runtime, string)?.to_vec()),
        None => Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "문자열 인자가 null입니다")),
    }
}

/// `index`번째 인자인 CharSequence의 내용 (`toString()`을 부른다).
fn sequence_arg(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<Vec<u16>> {
    match reference(args, index) {
        Some(sequence) => object_text(runtime, Some(sequence)),
        None => Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "문자열 인자가 null입니다")),
    }
}

/// `index`번째 인자인 char 배열의 내용.
fn chars_arg(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<Vec<u16>> {
    match reference(args, index).map(|array| runtime.array(array)) {
        Some(Some(ArrayData::Char(chars))) => Ok(chars.clone()),
        Some(_) => Err(ErrorKind::InvalidCode("char 배열이 아닌 것을 넘겼습니다".into()).into()),
        None => Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "char 배열이 null입니다")),
    }
}

/// `[start, end)`가 길이 `length` 안의 구간인지 확인한다.
fn range(runtime: &mut Runtime, start: i32, end: i32, length: usize) -> Result<(usize, usize)> {
    if start < 0 || end < start || end as usize > length {
        let message = format!(
            "length={length}; regionStart={start}; regionLength={}",
            end - start
        );
        return Err(runtime.throw(names::STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
    }
    Ok((start as usize, end as usize))
}

fn find(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return (from <= haystack.len()).then_some(from);
    }
    (from..haystack.len().saturating_sub(needle.len() - 1))
        .find(|&at| haystack[at..].starts_with(needle))
}

fn find_last(haystack: &[u16], needle: &[u16]) -> Option<usize> {
    (0..=haystack.len().checked_sub(needle.len())?)
        .rev()
        .find(|&at| haystack[at..].starts_with(needle))
}

fn position(found: Option<usize>) -> Result<Option<Value>> {
    Ok(Some(Value::Int(found.map_or(-1, |at| at as i32))))
}

/// 코드 포인트 하나를 UTF-16 단위들로.
fn code_point(value: i32) -> Vec<u16> {
    match char::from_u32(value as u32) {
        Some(c) if value > 0xFFFF => c.encode_utf16(&mut [0; 2]).to_vec(),
        _ => vec![value as u16],
    }
}

/// 자바의 `compareTo`: 처음 다른 글자의 차이, 없으면 길이의 차이.
fn compare(a: &[u16], b: &[u16]) -> i32 {
    a.iter()
        .zip(b)
        .find(|(x, y)| x != y)
        .map_or(a.len() as i32 - b.len() as i32, |(x, y)| {
            *x as i32 - *y as i32
        })
}

/// 대소문자 변환. 유니코드 규칙은 Rust 표준 라이브러리의 것을 쓴다.
fn change_case(units: &[u16], upper: bool) -> Vec<u16> {
    let text = String::from_utf16_lossy(units);
    let changed = if upper {
        text.to_uppercase()
    } else {
        text.to_lowercase()
    };
    utf16(&changed)
}

/// 대소문자를 무시하고 비교할 때의 꼴: 글자마다 대문자로 바꾼 뒤 소문자로.
fn fold_case(units: &[u16]) -> Vec<u16> {
    change_case(&change_case(units, true), false)
}

fn set_string(runtime: &mut Runtime, args: &[Value], units: Vec<u16>) -> Result<Option<Value>> {
    runtime.object_mut(this(args)).native = Native::String(units.into());
    Ok(None)
}

pub(crate) fn string_methods(class: NativeClass) -> NativeClass {
    class
        .method("<init>", "()V", |runtime, args| {
            set_string(runtime, args, Vec::new())
        })
        .method("<init>", "(Ljava/lang/String;)V", |runtime, args| {
            let text = text_arg(runtime, args, 1)?;
            set_string(runtime, args, text)
        })
        .method("<init>", "([C)V", |runtime, args| {
            let chars = chars_arg(runtime, args, 1)?;
            set_string(runtime, args, chars)
        })
        .method("<init>", "([CII)V", |runtime, args| {
            let chars = chars_arg(runtime, args, 1)?;
            let (offset, count) = (int(args, 2), int(args, 3));
            let (start, end) = range(runtime, offset, offset.saturating_add(count), chars.len())?;
            set_string(runtime, args, chars[start..end].to_vec())
        })
        // 안드로이드 안쪽에서만 쓰는 생성자: (시작, 길이, 글자들).
        .method("<init>", "(II[C)V", |runtime, args| {
            let chars = chars_arg(runtime, args, 3)?;
            let (offset, count) = (int(args, 1), int(args, 2));
            let (start, end) = range(runtime, offset, offset.saturating_add(count), chars.len())?;
            set_string(runtime, args, chars[start..end].to_vec())
        })
        .method("substring", "(I)Ljava/lang/String;", |runtime, args| {
            let units = mine(runtime, args)?;
            let (start, end) = range(runtime, int(args, 1), units.len() as i32, units.len())?;
            new_string(runtime, units[start..end].to_vec())
        })
        .method("substring", "(II)Ljava/lang/String;", |runtime, args| {
            let units = mine(runtime, args)?;
            let (start, end) = range(runtime, int(args, 1), int(args, 2), units.len())?;
            new_string(runtime, units[start..end].to_vec())
        })
        .method(
            "subSequence",
            "(II)Ljava/lang/CharSequence;",
            |runtime, args| {
                let units = mine(runtime, args)?;
                let (start, end) = range(runtime, int(args, 1), int(args, 2), units.len())?;
                new_string(runtime, units[start..end].to_vec())
            },
        )
        .method("indexOf", "(I)I", |runtime, args| {
            position(find(&mine(runtime, args)?, &code_point(int(args, 1)), 0))
        })
        .method("indexOf", "(II)I", |runtime, args| {
            let from = int(args, 2).max(0) as usize;
            position(find(&mine(runtime, args)?, &code_point(int(args, 1)), from))
        })
        .method("indexOf", "(Ljava/lang/String;)I", |runtime, args| {
            let needle = text_arg(runtime, args, 1)?;
            position(find(&mine(runtime, args)?, &needle, 0))
        })
        .method("indexOf", "(Ljava/lang/String;I)I", |runtime, args| {
            let needle = text_arg(runtime, args, 1)?;
            let from = int(args, 2).max(0) as usize;
            position(find(&mine(runtime, args)?, &needle, from))
        })
        .method("lastIndexOf", "(I)I", |runtime, args| {
            position(find_last(&mine(runtime, args)?, &code_point(int(args, 1))))
        })
        .method("lastIndexOf", "(Ljava/lang/String;)I", |runtime, args| {
            let needle = text_arg(runtime, args, 1)?;
            position(find_last(&mine(runtime, args)?, &needle))
        })
        .method(
            "contains",
            "(Ljava/lang/CharSequence;)Z",
            |runtime, args| {
                let needle = sequence_arg(runtime, args, 1)?;
                boolean(find(&mine(runtime, args)?, &needle, 0).is_some())
            },
        )
        .method("startsWith", "(Ljava/lang/String;)Z", |runtime, args| {
            let prefix = text_arg(runtime, args, 1)?;
            boolean(mine(runtime, args)?.starts_with(&prefix))
        })
        .method("startsWith", "(Ljava/lang/String;I)Z", |runtime, args| {
            let prefix = text_arg(runtime, args, 1)?;
            let units = mine(runtime, args)?;
            let from = usize::try_from(int(args, 2))
                .ok()
                .filter(|&from| from <= units.len());
            boolean(from.is_some_and(|from| units[from..].starts_with(&prefix)))
        })
        .method("endsWith", "(Ljava/lang/String;)Z", |runtime, args| {
            let suffix = text_arg(runtime, args, 1)?;
            boolean(mine(runtime, args)?.ends_with(&suffix))
        })
        .method("compareTo", "(Ljava/lang/String;)I", |runtime, args| {
            let other = text_arg(runtime, args, 1)?;
            Ok(Some(Value::Int(compare(&mine(runtime, args)?, &other))))
        })
        // Comparable 인터페이스를 통해 불릴 때의 이름.
        .method("compareTo", "(Ljava/lang/Object;)I", |runtime, args| {
            let other = text_arg(runtime, args, 1)?;
            Ok(Some(Value::Int(compare(&mine(runtime, args)?, &other))))
        })
        .method(
            "compareToIgnoreCase",
            "(Ljava/lang/String;)I",
            |runtime, args| {
                let other = fold_case(&text_arg(runtime, args, 1)?);
                Ok(Some(Value::Int(compare(
                    &fold_case(&mine(runtime, args)?),
                    &other,
                ))))
            },
        )
        .method(
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            |runtime, args| {
                let Some(other) = reference(args, 1) else {
                    return boolean(false);
                };
                let other = string_units(runtime, other)?.to_vec();
                let units = mine(runtime, args)?;
                boolean(fold_case(&units) == fold_case(&other))
            },
        )
        .method(
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            |runtime, args| {
                let mut units = mine(runtime, args)?;
                units.extend(text_arg(runtime, args, 1)?);
                new_string(runtime, units)
            },
        )
        .method("replace", "(CC)Ljava/lang/String;", |runtime, args| {
            let (from, to) = (int(args, 1) as u16, int(args, 2) as u16);
            let units = mine(runtime, args)?;
            new_string(
                runtime,
                units
                    .iter()
                    .map(|&unit| if unit == from { to } else { unit })
                    .collect(),
            )
        })
        .method(
            "replace",
            "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",
            |runtime, args| {
                let (from, to) = (
                    sequence_arg(runtime, args, 1)?,
                    sequence_arg(runtime, args, 2)?,
                );
                let units = mine(runtime, args)?;
                let mut out = Vec::with_capacity(units.len());
                let mut at = 0;
                while let Some(found) = find(&units, &from, at) {
                    out.extend_from_slice(&units[at..found]);
                    out.extend_from_slice(&to);
                    at = found + from.len();
                    // 빈 문자열을 찾을 때는 글자마다 하나씩 끼워 넣는다.
                    if from.is_empty() {
                        if found == units.len() {
                            break;
                        }
                        out.push(units[found]);
                        at = found + 1;
                    }
                }
                out.extend_from_slice(units.get(at..).unwrap_or_default());
                new_string(runtime, out)
            },
        )
        // 앞뒤의 공백(코드 32 이하)을 뗀다.
        .method("trim", "()Ljava/lang/String;", |runtime, args| {
            let units = mine(runtime, args)?;
            let start = units
                .iter()
                .position(|&unit| unit > 32)
                .unwrap_or(units.len());
            let end = units
                .iter()
                .rposition(|&unit| unit > 32)
                .map_or(start, |at| at + 1);
            if start == 0 && end == units.len() {
                return Ok(Some(args[0]));
            }
            new_string(runtime, units[start..end].to_vec())
        })
        .method("toUpperCase", "()Ljava/lang/String;", |runtime, args| {
            let changed = change_case(&mine(runtime, args)?, true);
            new_string(runtime, changed)
        })
        .method("toLowerCase", "()Ljava/lang/String;", |runtime, args| {
            let changed = change_case(&mine(runtime, args)?, false);
            new_string(runtime, changed)
        })
        .method("toCharArray", "()[C", |runtime, args| {
            let units = mine(runtime, args)?;
            Ok(Some(char_array(runtime, units)?.into()))
        })
        .method("getChars", "(II[CI)V", |runtime, args| {
            let units = mine(runtime, args)?;
            let (start, end) = range(runtime, int(args, 1), int(args, 2), units.len())?;
            let target = reference(args, 3);
            let copy = char_array(runtime, units[start..end].to_vec())?;
            array_copy(
                runtime,
                Some(copy),
                0,
                target,
                int(args, 4),
                (end - start) as i32,
            )?;
            Ok(None)
        })
        // 내용이 같은 문자열들의 대표 객체 (문자열 상수와 같은 객체).
        .method("intern", "()Ljava/lang/String;", |runtime, args| {
            let text = String::from_utf16_lossy(&mine(runtime, args)?);
            Ok(Some(runtime.intern_string(&text)?.into()))
        })
        .static_method("valueOf", "(J)Ljava/lang/String;", |runtime, args| {
            new_string(runtime, utf16(&long(args, 0).to_string()))
        })
        .static_method("valueOf", "(C)Ljava/lang/String;", |runtime, args| {
            new_string(runtime, vec![int(args, 0) as u16])
        })
        .static_method("valueOf", "(Z)Ljava/lang/String;", |runtime, args| {
            new_string(
                runtime,
                utf16(if int(args, 0) != 0 { "true" } else { "false" }),
            )
        })
        .static_method("valueOf", "(F)Ljava/lang/String;", |runtime, args| {
            new_string(runtime, utf16(&float_text(float(args, 0))))
        })
        .static_method("valueOf", "(D)Ljava/lang/String;", |runtime, args| {
            new_string(runtime, utf16(&double_text(double(args, 0))))
        })
        .static_method("valueOf", "([C)Ljava/lang/String;", |runtime, args| {
            let chars = chars_arg(runtime, args, 0)?;
            new_string(runtime, chars)
        })
}

/// 실수를 자바가 적는 방식으로.
pub(crate) fn double_text(value: f64) -> String {
    real_text(format!("{:e}", value.abs()), value)
}

pub(crate) fn float_text(value: f32) -> String {
    real_text(format!("{:e}", value.abs()), value as f64)
}

/// 주어진 글자들로 새 char 배열을 만든다.
pub(crate) fn char_array(runtime: &mut Runtime, units: Vec<u16>) -> Result<ObjRef> {
    let class = runtime.find_class("[C")?;
    let array = runtime.new_array(class, 0)?;
    if let Some(place) = runtime.array_mut(array) {
        *place = ArrayData::Char(units);
    }
    Ok(array)
}

/// StringBuilder 안의 위치가 `[0, limit]` 또는 `[0, limit)` 안인지 확인한다.
fn builder_index(runtime: &mut Runtime, index: i32, limit: usize) -> Result<usize> {
    match usize::try_from(index) {
        Ok(index) if index < limit => Ok(index),
        _ => {
            let message = format!("length={limit}; index={index}");
            Err(runtime.throw(names::STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message))
        }
    }
}

pub(crate) fn builder_methods(class: NativeClass) -> NativeClass {
    const SELF: &str = "Ljava/lang/StringBuilder;";
    let returns_self = |params: &str| format!("({params}){SELF}");
    class
        // 처음 용량을 정하는 생성자. 용량은 성능에만 관계되므로 무시한다.
        .method("<init>", "(I)V", |runtime, args| {
            if int(args, 1) < 0 {
                return Err(runtime.throw(
                    names::NEGATIVE_ARRAY_SIZE_EXCEPTION,
                    &int(args, 1).to_string(),
                ));
            }
            runtime.object_mut(this(args)).native = Native::StringBuilder(Vec::new());
            Ok(None)
        })
        .method("<init>", "(Ljava/lang/CharSequence;)V", |runtime, args| {
            let text = sequence_arg(runtime, args, 1)?;
            runtime.object_mut(this(args)).native = Native::StringBuilder(text);
            Ok(None)
        })
        .method(
            "append",
            &returns_self("Ljava/lang/CharSequence;"),
            |runtime, args| {
                let text = object_text(runtime, reference(args, 1))?;
                append(runtime, args, &text)
            },
        )
        .method("append", &returns_self("[C"), |runtime, args| {
            let chars = chars_arg(runtime, args, 1)?;
            append(runtime, args, &chars)
        })
        .method("charAt", "(I)C", |runtime, args| {
            let length = builder(runtime, this(args))?.len();
            let index = builder_index(runtime, int(args, 1), length)?;
            Ok(Some(Value::Int(
                builder(runtime, this(args))?[index] as i32,
            )))
        })
        .method("setCharAt", "(IC)V", |runtime, args| {
            let length = builder(runtime, this(args))?.len();
            let index = builder_index(runtime, int(args, 1), length)?;
            builder(runtime, this(args))?[index] = int(args, 2) as u16;
            Ok(None)
        })
        // 길이를 바꾼다. 늘어난 자리는 코드 0인 글자로 채운다.
        .method("setLength", "(I)V", |runtime, args| {
            let length = int(args, 1);
            if length < 0 {
                let message = format!("length={length}");
                return Err(runtime.throw(names::STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
            }
            builder(runtime, this(args))?.resize(length as usize, 0);
            Ok(None)
        })
        .method("ensureCapacity", "(I)V", |_, _| Ok(None))
        .method("deleteCharAt", &returns_self("I"), |runtime, args| {
            let length = builder(runtime, this(args))?.len();
            let index = builder_index(runtime, int(args, 1), length)?;
            builder(runtime, this(args))?.remove(index);
            Ok(Some(args[0]))
        })
        .method("delete", &returns_self("II"), |runtime, args| {
            let length = builder(runtime, this(args))?.len();
            // 끝이 길이를 넘으면 길이까지로 본다.
            let end = int(args, 2).min(length as i32);
            let (start, end) = range(runtime, int(args, 1), end.max(int(args, 1).min(0)), length)?;
            builder(runtime, this(args))?.drain(start..end);
            Ok(Some(args[0]))
        })
        .method(
            "insert",
            &returns_self("ILjava/lang/String;"),
            |runtime, args| {
                let text = match reference(args, 2) {
                    Some(string) => string_units(runtime, string)?.to_vec(),
                    None => utf16("null"),
                };
                insert(runtime, args, &text)
            },
        )
        .method("insert", &returns_self("IC"), |runtime, args| {
            insert(runtime, args, &[int(args, 2) as u16])
        })
        .method("insert", &returns_self("II"), |runtime, args| {
            insert(runtime, args, &utf16(&int(args, 2).to_string()))
        })
        // 글자 순서를 뒤집는다. 서러게이트 쌍은 쌍으로 유지한다.
        .method("reverse", &returns_self(""), |runtime, args| {
            let units = builder(runtime, this(args))?;
            let decoded: Vec<_> = char::decode_utf16(units.iter().copied()).collect();
            let text: Vec<u16> = decoded
                .into_iter()
                .rev()
                .flat_map(|c| match c {
                    Ok(c) => c.encode_utf16(&mut [0; 2]).to_vec(),
                    Err(lone) => vec![lone.unpaired_surrogate()],
                })
                .collect();
            *units = text;
            Ok(Some(args[0]))
        })
        .method("indexOf", "(Ljava/lang/String;)I", |runtime, args| {
            let needle = text_arg(runtime, args, 1)?;
            position(find(builder(runtime, this(args))?, &needle, 0))
        })
        .method("substring", "(I)Ljava/lang/String;", |runtime, args| {
            let units = builder(runtime, this(args))?.clone();
            let (start, end) = range(runtime, int(args, 1), units.len() as i32, units.len())?;
            new_string(runtime, units[start..end].to_vec())
        })
        .method("substring", "(II)Ljava/lang/String;", |runtime, args| {
            let units = builder(runtime, this(args))?.clone();
            let (start, end) = range(runtime, int(args, 1), int(args, 2), units.len())?;
            new_string(runtime, units[start..end].to_vec())
        })
}

/// `this`의 `args[1]` 위치에 글자들을 끼워 넣고 `this`를 돌려준다.
fn insert(runtime: &mut Runtime, args: &[Value], text: &[u16]) -> Result<Option<Value>> {
    let length = builder(runtime, this(args))?.len();
    let at = builder_index(runtime, int(args, 1), length + 1)?;
    builder(runtime, this(args))?.splice(at..at, text.iter().copied());
    Ok(Some(args[0]))
}

/// `System.arraycopy`: 배열의 한 구간을 다른 배열(또는 같은 배열)로 복사한다.
pub(crate) fn array_copy(
    runtime: &mut Runtime,
    from: Option<ObjRef>,
    from_at: i32,
    to: Option<ObjRef>,
    to_at: i32,
    count: i32,
) -> Result<()> {
    let (Some(from), Some(to)) = (from, to) else {
        return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "System.arraycopy"));
    };
    let mismatch = |runtime: &mut Runtime| {
        runtime.throw(
            names::ARRAY_STORE_EXCEPTION,
            "System.arraycopy: 배열의 타입이 맞지 않습니다",
        )
    };
    let (Some(source), Some(target)) = (runtime.array(from), runtime.array(to)) else {
        return Err(mismatch(runtime));
    };
    let (source_length, target_length) = (source.len(), target.len());
    let fits =
        |at: i32, length: usize| at >= 0 && count >= 0 && at as usize + count as usize <= length;
    if !fits(from_at, source_length) || !fits(to_at, target_length) {
        let message = format!(
            "src.length={source_length} srcPos={from_at} dst.length={target_length} dstPos={to_at} length={count}"
        );
        return Err(runtime.throw(names::ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
    }
    let (a, b, n) = (from_at as usize, to_at as usize, count as usize);

    // 같은 배열 안에서 겹치는 구간도 옳게 복사되도록 먼저 떼어 낸다.
    macro_rules! copy {
        ($($kind:ident),*) => {
            match source {
                $(ArrayData::$kind(values) => {
                    let part = values[a..a + n].to_vec();
                    match runtime.array_mut(to) {
                        Some(ArrayData::$kind(target)) => target[b..b + n].copy_from_slice(&part),
                        _ => return Err(mismatch(runtime)),
                    }
                })*
                ArrayData::Ref(values) => {
                    let part = values[a..a + n].to_vec();
                    // 받는 배열의 원소 타입에 맞지 않는 객체가 있으면 넣지 않는다.
                    let Some(Element::Ref(element)) = runtime.class(runtime.class_of(to)).element
                    else {
                        return Err(mismatch(runtime));
                    };
                    let fits = part.iter().flatten().all(|&object| {
                        runtime.is_subclass(runtime.class_of(object), element)
                    });
                    if !fits {
                        return Err(mismatch(runtime));
                    }
                    if let Some(ArrayData::Ref(target)) = runtime.array_mut(to) {
                        target[b..b + n].copy_from_slice(&part);
                    }
                }
            }
        };
    }
    copy!(Boolean, Byte, Char, Short, Int, Long, Float, Double);
    Ok(())
}
