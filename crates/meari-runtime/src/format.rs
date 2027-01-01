//! `String.format`과 `printf`가 쓰는 서식 문자열(`"%5d개, %.2f"` 등)의 해석.
//!
//! AOSP의 `java.util.Formatter`는 숫자를 적을 때 ICU(기계어 라이브러리)에 기대므로
//! 가져오지 않고 직접 구현했다. 지원하는 변환: `d x X o s S c C b B h H f e E n %`.
//! 숫자 표기는 언어 설정과 무관하게 영어식(`1,234.5`)이다. 지원하지 않는 변환
//! (`g`, `a`, 날짜의 `t`)을 만나면 이름을 담은 오류로 멈춘다.

use crate::java::{names, object_text, utf16};
use crate::{ArrayData, ErrorKind, ObjRef, Result, Runtime, Value};

/// `%[순번$][플래그][너비][.정밀도]변환` 하나.
#[derive(Debug, Default)]
struct Spec {
    /// 쓸 인자: 순번을 적었으면 그 번호(0부터), `<`이면 직전 것.
    index: Option<usize>,
    previous: bool,
    left: bool,
    plus: bool,
    space: bool,
    zero: bool,
    comma: bool,
    paren: bool,
    alternate: bool,
    width: Option<usize>,
    precision: Option<usize>,
    conversion: char,
    /// 오류 메시지에 쓸 원래 글 (`%5d`).
    text: String,
}

/// 서식 문자열을 인자들로 채운 결과.
pub(crate) fn format(
    runtime: &mut Runtime,
    pattern: &[u16],
    args: Option<ObjRef>,
) -> Result<Vec<u16>> {
    let args: Vec<Option<ObjRef>> = match args.map(|array| runtime.array(array)) {
        Some(Some(ArrayData::Ref(values))) => values.clone(),
        _ => Vec::new(),
    };
    let pattern: Vec<char> = char::decode_utf16(pattern.iter().copied())
        .map(|c| c.unwrap_or('\u{fffd}'))
        .collect();
    let mut out = String::new();
    let (mut at, mut next, mut last) = (0, 0, None);
    while at < pattern.len() {
        if pattern[at] != '%' {
            out.push(pattern[at]);
            at += 1;
            continue;
        }
        let (spec, end) = parse(runtime, &pattern, at)?;
        at = end;
        let text = match spec.conversion {
            'n' => "\n".to_string(),
            '%' => "%".to_string(),
            _ => {
                let index = if spec.previous {
                    last
                } else if let Some(index) = spec.index {
                    Some(index)
                } else {
                    next += 1;
                    Some(next - 1)
                };
                let Some(&arg) = index.and_then(|index| args.get(index)) else {
                    return Err(throw_new(
                        runtime,
                        "Ljava/util/MissingFormatArgumentException;",
                        "(Ljava/lang/String;)V",
                        &spec.text,
                    ));
                };
                last = index;
                convert(runtime, &spec, arg)?
            }
        };
        pad(&mut out, &spec, &text);
    }
    Ok(utf16(&out))
}

/// 너비에 맞춰 공백을 채워 붙인다. (0으로 채우는 것은 숫자 변환이 이미 했다.)
fn pad(out: &mut String, spec: &Spec, text: &str) {
    let missing = spec.width.unwrap_or(0).saturating_sub(text.chars().count());
    if !spec.left {
        out.extend(std::iter::repeat_n(' ', missing));
    }
    out.push_str(text);
    if spec.left {
        out.extend(std::iter::repeat_n(' ', missing));
    }
}

/// `pattern[start]`의 `%`부터 변환 글자까지 읽는다. 변환 다음 위치도 돌려준다.
fn parse(runtime: &mut Runtime, pattern: &[char], start: usize) -> Result<(Spec, usize)> {
    let mut spec = Spec::default();
    let mut at = start + 1;
    let number = |at: &mut usize| {
        let begin = *at;
        while pattern.get(*at).is_some_and(char::is_ascii_digit) {
            *at += 1;
        }
        // 터무니없이 큰 너비로 메모리를 다 쓰지 않게 막는다.
        let digits: String = pattern[begin..*at].iter().collect();
        (begin != *at).then(|| digits.parse::<usize>().unwrap_or(usize::MAX).min(1 << 20))
    };

    // 순번(`2$`)인지 너비인지는 숫자 뒤에 `$`가 오는지로 가른다.
    let mut probe = at;
    if let Some(index) = number(&mut probe) {
        if pattern.get(probe) == Some(&'$') && index > 0 {
            spec.index = Some(index - 1);
            at = probe + 1;
        }
    } else if pattern.get(at) == Some(&'<') {
        spec.previous = true;
        at += 1;
    }
    loop {
        match pattern.get(at) {
            Some('-') => spec.left = true,
            Some('+') => spec.plus = true,
            Some(' ') => spec.space = true,
            Some('0') => spec.zero = true,
            Some(',') => spec.comma = true,
            Some('(') => spec.paren = true,
            Some('#') => spec.alternate = true,
            _ => break,
        }
        at += 1;
    }
    spec.width = number(&mut at);
    if pattern.get(at) == Some(&'.') {
        at += 1;
        spec.precision = number(&mut at);
    }
    let conversion = pattern.get(at).copied();
    let end = (at + conversion.is_some() as usize).min(pattern.len());
    spec.text = pattern[start..end].iter().collect();
    let Some(conversion) = conversion else {
        return Err(unknown(runtime, "%"));
    };
    spec.conversion = conversion;
    match conversion {
        'd' | 'x' | 'X' | 'o' | 's' | 'S' | 'c' | 'C' | 'b' | 'B' | 'h' | 'H' | 'f' | 'e' | 'E'
        | 'n' | '%' => Ok((spec, end)),
        'g' | 'G' | 'a' | 'A' | 't' | 'T' => Err(ErrorKind::Unsupported(format!(
            "서식 문자열의 변환 '{}' (java.util.Formatter)",
            spec.text
        ))
        .into()),
        other => Err(unknown(runtime, &other.to_string())),
    }
}

fn unknown(runtime: &mut Runtime, conversion: &str) -> crate::Error {
    throw_new(
        runtime,
        "Ljava/util/UnknownFormatConversionException;",
        "(Ljava/lang/String;)V",
        conversion,
    )
}

/// 문자열 하나를 받는 생성자로 예외를 만들어 던진다.
fn throw_new(runtime: &mut Runtime, class: &str, constructor: &str, text: &str) -> crate::Error {
    let created: Result<ObjRef> = (|| {
        let class = runtime.find_class(class)?;
        let Some(init) = runtime.find_method(class, &format!("<init>{constructor}")) else {
            return Err(ErrorKind::MethodNotFound(format!("<init>{constructor}")).into());
        };
        let object = runtime.new_object(class)?;
        let text = runtime.new_string(text)?;
        runtime.invoke(init, &[object.into(), text.into()])?;
        Ok(object)
    })();
    match created {
        Ok(object) => runtime.exception(object),
        Err(error) => error,
    }
}

/// 인자의 종류가 변환과 맞지 않을 때 (`%d`에 문자열 등).
fn mismatch(runtime: &mut Runtime, spec: &Spec, arg: ObjRef) -> crate::Error {
    let created: Result<ObjRef> = (|| {
        let class = runtime.find_class("Ljava/util/IllegalFormatConversionException;")?;
        let key = "<init>(CLjava/lang/Class;)V";
        let Some(init) = runtime.find_method(class, key) else {
            return Err(ErrorKind::MethodNotFound(key.into()).into());
        };
        let object = runtime.new_object(class)?;
        let kind = runtime.class_object(runtime.class_of(arg))?;
        let conversion = Value::Int(spec.conversion as i32);
        runtime.invoke(init, &[object.into(), conversion, kind.into()])?;
        Ok(object)
    })();
    match created {
        Ok(object) => runtime.exception(object),
        Err(error) => error,
    }
}

/// 숫자를 감싼 객체에서 꺼낸 값.
enum Number {
    /// 정수와 그 비트 수 (음수를 16진수로 적을 때 쓴다).
    Integer(i64, u32),
    Real(f64),
}

fn number(runtime: &mut Runtime, arg: ObjRef) -> Result<Option<Number>> {
    let descriptor = runtime.class(runtime.class_of(arg)).descriptor.clone();
    let bits = match descriptor.as_str() {
        "Ljava/lang/Byte;" => 8,
        "Ljava/lang/Short;" => 16,
        "Ljava/lang/Integer;" => 32,
        "Ljava/lang/Long;" => 64,
        "Ljava/lang/Float;" | "Ljava/lang/Double;" => {
            return match runtime.call_virtual(arg, "doubleValue()D", &[])? {
                Some(Value::Double(value)) => Ok(Some(Number::Real(value))),
                _ => Ok(None),
            };
        }
        _ => return Ok(None),
    };
    match runtime.call_virtual(arg, "longValue()J", &[])? {
        Some(Value::Long(value)) => Ok(Some(Number::Integer(value, bits))),
        _ => Ok(None),
    }
}

fn convert(runtime: &mut Runtime, spec: &Spec, arg: Option<ObjRef>) -> Result<String> {
    let upper = spec.conversion.is_ascii_uppercase();
    let finish = |text: String| if upper { text.to_uppercase() } else { text };
    let conversion = spec.conversion.to_ascii_lowercase();

    if conversion == 'b' {
        let value = match arg {
            None => false,
            Some(object)
                if runtime.class(runtime.class_of(object)).descriptor == "Ljava/lang/Boolean;" =>
            {
                runtime.call_virtual(object, "booleanValue()Z", &[])? == Some(Value::Int(1))
            }
            Some(_) => true,
        };
        return Ok(finish(truncate(spec, value.to_string())));
    }
    let Some(object) = arg else {
        return Ok(finish(truncate(spec, "null".into())));
    };
    match conversion {
        's' => {
            let text = String::from_utf16_lossy(&object_text(runtime, Some(object))?);
            Ok(finish(truncate(spec, text)))
        }
        'h' => match runtime.call_virtual(object, "hashCode()I", &[])? {
            Some(Value::Int(hash)) => Ok(finish(format!("{hash:x}"))),
            _ => Err(mismatch(runtime, spec, object)),
        },
        'c' => {
            let descriptor = runtime.class(runtime.class_of(object)).descriptor.clone();
            let code = if descriptor == "Ljava/lang/Character;" {
                match runtime.call_virtual(object, "charValue()C", &[])? {
                    Some(Value::Int(code)) => Some(code as u32),
                    _ => None,
                }
            } else {
                match number(runtime, object)? {
                    Some(Number::Integer(code, bits)) if bits <= 32 => u32::try_from(code).ok(),
                    _ => None,
                }
            };
            match code.map(|code| char::from_u32(code).unwrap_or('\u{fffd}')) {
                Some(c) => Ok(finish(c.to_string())),
                None => Err(mismatch(runtime, spec, object)),
            }
        }
        'd' | 'x' | 'o' => match number(runtime, object)? {
            Some(Number::Integer(value, bits)) => {
                Ok(finish(integer(spec, conversion, value, bits)))
            }
            _ => Err(mismatch(runtime, spec, object)),
        },
        _ => match number(runtime, object)? {
            Some(Number::Real(value)) => Ok(finish(real(spec, conversion, value))),
            _ => Err(mismatch(runtime, spec, object)),
        },
    }
}

/// `%.3s`처럼 정밀도가 있으면 그 글자 수까지만.
fn truncate(spec: &Spec, text: String) -> String {
    match spec.precision {
        Some(precision) => text.chars().take(precision).collect(),
        None => text,
    }
}

fn integer(spec: &Spec, conversion: char, value: i64, bits: u32) -> String {
    if conversion != 'd' {
        // 16진수·8진수는 부호 없이, 그 타입의 비트 수만큼으로 적는다.
        let unsigned = if bits == 64 {
            value as u64
        } else {
            (value as u64) & ((1u64 << bits) - 1)
        };
        let (digits, prefix) = match conversion {
            'x' => (format!("{unsigned:x}"), "0x"),
            _ => (format!("{unsigned:o}"), "0"),
        };
        let prefix = if spec.alternate { prefix } else { "" };
        return zero_pad(spec, prefix, digits, "");
    }
    let mut digits = value.unsigned_abs().to_string();
    if spec.comma {
        digits = group(&digits);
    }
    signed(spec, value < 0, digits)
}

/// 부호 표시(`-`, `+`, 공백, 괄호)를 붙이고 필요하면 0으로 너비를 채운다.
fn signed(spec: &Spec, negative: bool, digits: String) -> String {
    let (prefix, suffix) = match (negative, spec.paren) {
        (true, true) => ("(", ")"),
        (true, false) => ("-", ""),
        (false, _) if spec.plus => ("+", ""),
        (false, _) if spec.space => (" ", ""),
        (false, _) => ("", ""),
    };
    zero_pad(spec, prefix, digits, suffix)
}

fn zero_pad(spec: &Spec, prefix: &str, digits: String, suffix: &str) -> String {
    let length = prefix.len() + digits.chars().count() + suffix.len();
    let zeros = match spec.width {
        Some(width) if spec.zero && !spec.left => width.saturating_sub(length),
        _ => 0,
    };
    format!("{prefix}{}{digits}{suffix}", "0".repeat(zeros))
}

/// 세 자리마다 쉼표를 넣는다.
fn group(digits: &str) -> String {
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn real(spec: &Spec, conversion: char, value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    let negative = value.is_sign_negative();
    if value.is_infinite() {
        // 0으로 채우지 않는다.
        return match (negative, spec.paren) {
            (true, true) => "(Infinity)".into(),
            (true, false) => "-Infinity".into(),
            (false, _) if spec.plus => "+Infinity".into(),
            (false, _) if spec.space => " Infinity".into(),
            (false, _) => "Infinity".into(),
        };
    }
    let precision = spec.precision.unwrap_or(6).min(1 << 12);
    // 자바처럼, 값을 구별하는 가장 짧은 십진수에서 출발해 반올림(5 이상 올림)한다.
    let (digits, exponent) = shortest(value.abs());
    let digits = if conversion == 'f' {
        let (digits, exponent) = round(digits, exponent, exponent + 1 + precision as i64);
        // digits는 이제 정수부 (exponent + 1)자리와 소수부 precision자리다.
        let whole = (exponent + 1).max(1) as usize;
        let mut text: String = if exponent < 0 {
            // 0.00ddd 꼴: 앞에 0을 채운다.
            let mut padded = vec![0; (-exponent) as usize];
            padded.extend(&digits);
            padded.truncate(1 + precision);
            padded.iter().map(|d| (b'0' + d) as char).collect()
        } else {
            digits.iter().map(|d| (b'0' + d) as char).collect()
        };
        while text.len() < whole + precision {
            text.push('0');
        }
        let (whole_part, fraction) = text.split_at(whole);
        let whole_part = if spec.comma {
            group(whole_part)
        } else {
            whole_part.to_string()
        };
        if precision == 0 {
            if spec.alternate {
                format!("{whole_part}.")
            } else {
                whole_part
            }
        } else {
            format!("{whole_part}.{fraction}")
        }
    } else {
        let (mut digits, exponent) = round(digits, exponent, 1 + precision as i64);
        digits.resize(1 + precision, 0);
        let exponent = if value == 0.0 { 0 } else { exponent };
        let text: String = digits.iter().map(|d| (b'0' + d) as char).collect();
        let (first, rest) = text.split_at(1);
        let point = if precision > 0 || spec.alternate {
            "."
        } else {
            ""
        };
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{first}{point}{rest}e{sign}{:02}", exponent.abs())
    };
    signed(spec, negative, digits)
}

/// 값을 구별하는 가장 짧은 십진 숫자들과, 첫 숫자의 자릿수(10의 지수).
fn shortest(value: f64) -> (Vec<u8>, i64) {
    let text = format!("{value:e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// 숫자들을 앞에서 `keep`개만 남기고 반올림한다 (5 이상이면 올림). 올림으로 자릿수가
/// 늘면 지수가 하나 커진다. `keep`이 0 이하이면 결과는 0이거나 (올림되어) 1이다.
fn round(mut digits: Vec<u8>, mut exponent: i64, keep: i64) -> (Vec<u8>, i64) {
    if keep < 0 {
        return (vec![0], exponent);
    }
    let keep = keep as usize;
    if digits.len() <= keep {
        return (digits, exponent);
    }
    let up = digits[keep] >= 5;
    digits.truncate(keep);
    if up {
        let mut at = keep;
        loop {
            if at == 0 {
                digits.insert(0, 1);
                exponent += 1;
                break;
            }
            at -= 1;
            if digits[at] == 9 {
                digits[at] = 0;
            } else {
                digits[at] += 1;
                break;
            }
        }
    }
    if digits.is_empty() {
        digits.push(0);
    }
    (digits, exponent)
}

/// `String.format(String, Object...)`.
pub(crate) fn string_format(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let (pattern, values) = (
        crate::native::reference(args, 0),
        crate::native::reference(args, 1),
    );
    let Some(pattern) = pattern else {
        return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "서식 문자열이 null입니다"));
    };
    let pattern = crate::java::string_units(runtime, pattern)?.to_vec();
    let text = format(runtime, &pattern, values)?;
    Ok(Some(runtime.new_string_utf16(text)?.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(value: f64, precision: usize) -> String {
        let spec = Spec {
            precision: Some(precision),
            ..Spec::default()
        };
        real(&spec, 'f', value)
    }

    #[test]
    fn fixed_point_rounds_half_up_from_the_shortest_digits() {
        assert_eq!(fixed(0.15, 1), "0.2");
        assert_eq!(fixed(2.5, 0), "3");
        assert_eq!(fixed(0.125, 2), "0.13");
        assert_eq!(fixed(9.999, 2), "10.00");
        assert_eq!(fixed(0.0004, 3), "0.000");
        assert_eq!(fixed(0.0005, 3), "0.001");
        assert_eq!(fixed(0.05, 0), "0");
        assert_eq!(fixed(0.5, 0), "1");
        assert_eq!(fixed(123.0, 2), "123.00");
        assert_eq!(fixed(0.0, 2), "0.00");
        assert_eq!(fixed(-1.5, 1), "-1.5");
        assert_eq!(fixed(1e21, 1), "1000000000000000000000.0");
        assert_eq!(fixed(1.0e-7, 3), "0.000");
    }

    #[test]
    fn scientific_notation() {
        let spec = Spec {
            precision: Some(3),
            ..Spec::default()
        };
        assert_eq!(real(&spec, 'e', 12345.678), "1.235e+04");
        assert_eq!(real(&spec, 'e', 0.0), "0.000e+00");
        assert_eq!(real(&spec, 'e', 9.9996e-5), "1.000e-04");
    }

    #[test]
    fn integers() {
        let spec = Spec {
            comma: true,
            ..Spec::default()
        };
        assert_eq!(integer(&spec, 'd', -1234567, 32), "-1,234,567");
        assert_eq!(integer(&Spec::default(), 'x', -1, 32), "ffffffff");
        assert_eq!(integer(&Spec::default(), 'x', -1, 8), "ff");
        assert_eq!(
            integer(&Spec::default(), 'd', i64::MIN, 64),
            "-9223372036854775808"
        );
    }
}
