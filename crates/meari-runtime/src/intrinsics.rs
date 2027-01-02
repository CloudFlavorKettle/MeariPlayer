//! AOSP에서 가져온 클래스의 메서드 가운데 런타임이 Rust로 대신 구현하는 것들.
//!
//! 두 종류다. 원래 기계어로 구현되어 자바 코드가 없는 것(`native` 메서드), 그리고
//! 자바 코드가 있지만 그 코드가 우리에게 없는 부품에 기대는 것(실수를 글자로 바꾸기 등).

use crate::java::names;
use crate::native::{double, float, int, long, reference, this};
use crate::strings::{double_text, float_text};
use crate::{NativeClass, Result, Runtime, Value};

const FLOAT: &str = "Ljava/lang/Float;";
const DOUBLE: &str = "Ljava/lang/Double;";
const MATH: &str = "Ljava/lang/Math;";
const CHARACTER: &str = "Ljava/lang/Character;";

type Unary = fn(f64) -> f64;
type Binary = fn(f64, f64) -> f64;
type CharTest = fn(char) -> bool;
type CharMap = fn(char) -> Option<char>;

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    // 이 컴퓨터의 시간대가 그 시각에 UTC와 얼마나 차이 나는지 (밀리초). 손으로 돌리는
    // 시계에서는 실행할 때마다 같은 결과가 나오도록 언제나 UTC다.
    runtime.register_intrinsic(
        "Ljava/util/TimeZone;",
        "systemOffset",
        "(J)I",
        |runtime, args| {
            if runtime.clock_is_manual() {
                return Ok(Some(Value::Int(0)));
            }
            let offset = chrono::DateTime::from_timestamp_millis(long(args, 0))
                .map(|utc| {
                    use chrono::{Offset, TimeZone};
                    chrono::Local
                        .offset_from_utc_datetime(&utc.naive_utc())
                        .fix()
                        .local_minus_utc()
                })
                .unwrap_or(0);
            Ok(Some(Value::Int(offset.saturating_mul(1000))))
        },
    );
    // 실수와 그 비트 표현 사이의 변환.
    runtime.register_intrinsic(FLOAT, "floatToRawIntBits", "(F)I", |_, args| {
        Ok(Some(Value::Int(float(args, 0).to_bits() as i32)))
    });
    runtime.register_intrinsic(FLOAT, "intBitsToFloat", "(I)F", |_, args| {
        Ok(Some(Value::Float(f32::from_bits(int(args, 0) as u32))))
    });
    runtime.register_intrinsic(DOUBLE, "doubleToRawLongBits", "(D)J", |_, args| {
        Ok(Some(Value::Long(double(args, 0).to_bits() as i64)))
    });
    runtime.register_intrinsic(DOUBLE, "longBitsToDouble", "(J)D", |_, args| {
        Ok(Some(Value::Double(f64::from_bits(long(args, 0) as u64))))
    });

    // 실수 ↔ 글자. AOSP의 자바 코드(RealToString, StringToReal)는 가져오지 않았다.
    runtime.register_intrinsic(
        FLOAT,
        "toString",
        "(F)Ljava/lang/String;",
        |runtime, args| {
            Ok(Some(
                runtime.new_string(&float_text(float(args, 0)))?.into(),
            ))
        },
    );
    runtime.register_intrinsic(
        DOUBLE,
        "toString",
        "(D)Ljava/lang/String;",
        |runtime, args| {
            Ok(Some(
                runtime.new_string(&double_text(double(args, 0)))?.into(),
            ))
        },
    );
    runtime.register_intrinsic(
        FLOAT,
        "parseFloat",
        "(Ljava/lang/String;)F",
        |runtime, args| {
            let text = real_literal(runtime, args, "float")?;
            match text.parse::<f32>() {
                Ok(value) => Ok(Some(Value::Float(value))),
                Err(_) => Err(invalid_number(runtime, "float", &text)),
            }
        },
    );
    runtime.register_intrinsic(
        DOUBLE,
        "parseDouble",
        "(Ljava/lang/String;)D",
        |runtime, args| {
            let text = real_literal(runtime, args, "double")?;
            match text.parse::<f64>() {
                Ok(value) => Ok(Some(Value::Double(value))),
                Err(_) => Err(invalid_number(runtime, "double", &text)),
            }
        },
    );

    register_newer_statics(runtime);
    register_newer_methods(runtime);
    runtime.register_intrinsic("Ljava/nio/ByteOrder;", "isLittleEndian", "()Z", |_, _| {
        Ok(Some(Value::Int(cfg!(target_endian = "little") as i32)))
    });

    // printf와 format. AOSP의 자바 코드는 java.util.Formatter에 맡기는데, 그것 대신
    // 런타임의 서식 해석기를 쓰고 결과를 print(String)으로 넘긴다.
    for class in ["Ljava/io/PrintStream;", "Ljava/io/PrintWriter;"] {
        for name in ["printf", "format"] {
            let descriptor = format!("(Ljava/lang/String;[Ljava/lang/Object;){class}");
            runtime.register_intrinsic(class, name, &descriptor, |runtime, args| {
                let Some(pattern) = reference(args, 1) else {
                    return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "format == null"));
                };
                let pattern = crate::java::string_units(runtime, pattern)?.to_vec();
                let text = crate::format::format(runtime, &pattern, reference(args, 2))?;
                let text = runtime.new_string_utf16(text)?;
                runtime.call_virtual(this(args), "print(Ljava/lang/String;)V", &[text.into()])?;
                Ok(Some(args[0]))
            });
        }
    }

    // Math의 native 메서드들.
    let unary: [(&str, Unary); 19] = [
        ("acos", f64::acos),
        ("asin", f64::asin),
        ("atan", f64::atan),
        ("cbrt", f64::cbrt),
        ("ceil", f64::ceil),
        ("cos", f64::cos),
        ("cosh", f64::cosh),
        ("exp", f64::exp),
        ("expm1", f64::exp_m1),
        ("floor", f64::floor),
        ("log", f64::ln),
        ("log10", f64::log10),
        ("log1p", f64::ln_1p),
        // 가장 가까운 정수로. 딱 중간이면 짝수 쪽으로.
        ("rint", f64::round_ties_even),
        ("sin", f64::sin),
        ("sinh", f64::sinh),
        ("sqrt", f64::sqrt),
        ("tan", f64::tan),
        ("tanh", f64::tanh),
    ];
    for (name, function) in unary {
        runtime.register_intrinsic(MATH, name, "(D)D", move |_, args| {
            Ok(Some(Value::Double(function(double(args, 0)))))
        });
    }
    let binary: [(&str, Binary); 5] = [
        ("atan2", f64::atan2),
        ("hypot", f64::hypot),
        ("pow", pow),
        ("IEEEremainder", ieee_remainder),
        ("nextafter", next_after),
    ];
    for (name, function) in binary {
        runtime.register_intrinsic(MATH, name, "(DD)D", move |_, args| {
            Ok(Some(Value::Double(function(
                double(args, 0),
                double(args, 1),
            ))))
        });
    }

    // StrictMath는 AOSP의 것(fdlibm을 옮긴 코드)을 가져오지 않고, 가져온 부품이 쓰는
    // 둘만 직접 둔다.
    runtime.define_class(
        NativeClass::new("Ljava/lang/StrictMath;", Some(names::OBJECT))
            .static_method("sqrt", "(D)D", |_, args| {
                Ok(Some(Value::Double(double(args, 0).sqrt())))
            })
            .static_method("log", "(D)D", |_, args| {
                Ok(Some(Value::Double(double(args, 0).ln())))
            }),
    )?;

    // Character의 native 메서드 가운데 자주 쓰이는 것들. 유니코드 분류는 Rust 표준
    // 라이브러리의 것을 쓰므로 자바(ICU)와 드물게 다를 수 있다. ASCII 범위는 AOSP의
    // 자바 코드가 먼저 처리하므로 여기까지 오지 않는다.
    let tests: [(&str, CharTest); 7] = [
        ("isDigitImpl", char::is_numeric),
        ("isLetterImpl", char::is_alphabetic),
        ("isLetterOrDigitImpl", char::is_alphanumeric),
        ("isLowerCaseImpl", char::is_lowercase),
        ("isUpperCaseImpl", char::is_uppercase),
        // 자바는 줄바꿈 없는 공백(U+00A0, U+2007, U+202F)을 공백으로 치지 않는다.
        ("isWhitespaceImpl", |c| {
            c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
        }),
        ("isSpaceCharImpl", |c| c.is_whitespace() && !c.is_control()),
    ];
    for (name, test) in tests {
        runtime.register_intrinsic(CHARACTER, name, "(I)Z", move |_, args| {
            let result = char::from_u32(int(args, 0) as u32).is_some_and(test);
            Ok(Some(Value::Int(result as i32)))
        });
    }
    let conversions: [(&str, CharMap); 3] = [
        ("toLowerCaseImpl", |c| single(c.to_lowercase())),
        ("toUpperCaseImpl", |c| single(c.to_uppercase())),
        ("toTitleCaseImpl", |c| single(c.to_uppercase())),
    ];
    for (name, convert) in conversions {
        runtime.register_intrinsic(CHARACTER, name, "(I)I", move |_, args| {
            let code = int(args, 0);
            let converted = char::from_u32(code as u32).and_then(convert);
            Ok(Some(Value::Int(converted.map_or(code, |c| c as i32))))
        });
    }
    // 글자의 방향 종류 (유니코드의 양방향 분류)를 ICU의 번호로. 자바 쪽이 자바의 번호로 옮긴다.
    runtime.register_intrinsic(CHARACTER, "getIcuDirectionality", "(I)B", |_, args| {
        use unicode_bidi::BidiClass as B;
        let Some(c) = u32::try_from(int(args, 0)).ok().and_then(char::from_u32) else {
            return Ok(Some(Value::Int(0)));
        };
        let number = match unicode_bidi::bidi_class(c) {
            B::L => 0,
            B::R => 1,
            B::EN => 2,
            B::ES => 3,
            B::ET => 4,
            B::AN => 5,
            B::CS => 6,
            B::B => 7,
            B::S => 8,
            B::WS => 9,
            B::ON => 10,
            B::LRE => 11,
            B::LRO => 12,
            B::AL => 13,
            B::RLE => 14,
            B::RLO => 15,
            B::PDF => 16,
            B::NSM => 17,
            B::BN => 18,
            B::FSI => 19,
            B::LRI => 20,
            B::RLI => 21,
            B::PDI => 22,
        };
        Ok(Some(Value::Int(number)))
    });
    // 글자가 나타내는 숫자. ASCII 밖의 숫자 글자는 아직 알지 못한다.
    // 글자의 종류 (유니코드의 일반 분류)를 자바의 번호로.
    runtime.register_intrinsic(CHARACTER, "getTypeImpl", "(I)I", |_, args| {
        use unicode_general_category::GeneralCategory as G;
        let Some(c) = u32::try_from(int(args, 0)).ok().and_then(char::from_u32) else {
            // 짝 없는 서러게이트는 글자가 아니지만 자바는 그 종류를 따로 센다.
            let code = int(args, 0);
            return Ok(Some(Value::Int(if (0xD800..=0xDFFF).contains(&code) {
                19
            } else {
                0
            })));
        };
        let kind = match unicode_general_category::get_general_category(c) {
            G::UppercaseLetter => 1,
            G::LowercaseLetter => 2,
            G::TitlecaseLetter => 3,
            G::ModifierLetter => 4,
            G::OtherLetter => 5,
            G::NonspacingMark => 6,
            G::EnclosingMark => 7,
            G::SpacingMark => 8,
            G::DecimalNumber => 9,
            G::LetterNumber => 10,
            G::OtherNumber => 11,
            G::SpaceSeparator => 12,
            G::LineSeparator => 13,
            G::ParagraphSeparator => 14,
            G::Control => 15,
            G::Format => 16,
            G::PrivateUse => 18,
            G::Surrogate => 19,
            G::DashPunctuation => 20,
            G::OpenPunctuation => 21,
            G::ClosePunctuation => 22,
            G::ConnectorPunctuation => 23,
            G::OtherPunctuation => 24,
            G::MathSymbol => 25,
            G::CurrencySymbol => 26,
            G::ModifierSymbol => 27,
            G::OtherSymbol => 28,
            G::InitialPunctuation => 29,
            G::FinalPunctuation => 30,
            _ => 0,
        };
        Ok(Some(Value::Int(kind)))
    });
    runtime.register_intrinsic(CHARACTER, "digitImpl", "(II)I", |_, args| {
        let digit = char::from_u32(int(args, 0) as u32)
            .filter(|_| (2..=36).contains(&int(args, 1)))
            .and_then(|c| c.to_digit(int(args, 1) as u32));
        Ok(Some(Value::Int(digit.map_or(-1, |d| d as i32))))
    });
    Ok(())
}

/// 대소문자 변환 결과가 글자 하나일 때만 그 글자.
fn single(mut converted: impl Iterator<Item = char>) -> Option<char> {
    let first = converted.next()?;
    converted.next().is_none().then_some(first)
}

fn invalid_number(runtime: &mut Runtime, kind: &str, text: &str) -> crate::Error {
    let message = format!("Invalid {kind}: \"{text}\"");
    runtime.throw("Ljava/lang/NumberFormatException;", &message)
}

/// 실수로 읽을 문자열을 Rust의 파서가 받는 꼴로 다듬는다. 자바가 받지 않는 꼴이면
/// NumberFormatException.
fn real_literal(runtime: &mut Runtime, args: &[Value], kind: &str) -> Result<String> {
    let Some(text) = reference(args, 0).and_then(|string| runtime.string_value(string)) else {
        return Err(runtime.throw(
            names::NULL_POINTER_EXCEPTION,
            "실수로 읽을 문자열이 null입니다",
        ));
    };
    let trimmed = text.trim_matches(|c: char| c <= ' ');
    let (sign, body) = match trimmed.strip_prefix(['+', '-']) {
        Some(body) => (&trimmed[..1], body),
        None => ("", trimmed),
    };
    if body == "NaN" {
        return Ok("NaN".into());
    }
    if body == "Infinity" {
        return Ok(format!("{sign}inf"));
    }
    // 끝의 f, F, d, D는 타입 표시다.
    let digits = body.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(body);
    let plain = digits
        .bytes()
        .all(|b| b.is_ascii_digit() || b".eE+-".contains(&b))
        && digits.bytes().any(|b| b.is_ascii_digit());
    if !plain {
        // 16진 실수(0x1.8p1)는 아직 읽지 못한다. 그 밖은 잘못된 입력이다.
        return Err(invalid_number(runtime, kind, &text));
    }
    Ok(format!("{sign}{digits}"))
}

/// `Math.pow`. C와 다른 자바의 규칙 둘을 먼저 처리한다.
fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        return 1.0;
    }
    if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) {
        return f64::NAN;
    }
    x.powf(y)
}

/// `Math.IEEEremainder`: x에서 y의 가장 가까운 정수배를 뺀 값.
fn ieee_remainder(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() || x.is_infinite() || y == 0.0 {
        return f64::NAN;
    }
    if y.is_infinite() {
        return x;
    }
    let (size, half) = (y.abs(), y.abs() / 2.0);
    let mut rest = x % y;
    // 딱 중간이면 몫이 짝수가 되는 쪽을 고른다.
    let odd_quotient = ((x - rest) / y).abs() % 2.0 == 1.0;
    if rest.abs() > half || (rest.abs() == half && odd_quotient) {
        rest -= size.copysign(rest);
    }
    rest
}

/// x에서 y 쪽으로 바로 다음에 있는 실수.
fn next_after(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else if x == y {
        y
    } else if y > x {
        x.next_up()
    } else {
        x.next_down()
    }
}

/// 가져온 부품(안드로이드 6.0)에는 없고 요즘 자바에는 있는 static 메서드들. 셈 몇 가지뿐이라
/// Rust로 덧붙인다.
/// 요즘 자바가 옛 클래스·인터페이스에 덧붙인 메서드들: 가져온 부품(안드로이드 6.0)에는 없어서
/// 런타임이 덧붙이고, 하는 일은 자바로 쓴 `dev.meari.runtime.Newer`의 같은 이름 메서드에 맡긴다.
/// 인터페이스에 붙인 것은 default 메서드가 되어, 그것을 구현한 클래스가 스스로 갖고 있지 않으면 쓰인다.
fn register_newer_methods(runtime: &mut Runtime) {
    const HELPER: &str = "Ldev/meari/runtime/Newer;";
    const OBJ: &str = "Ljava/lang/Object;";
    const MAP: &str = "Ljava/util/Map;";
    const BI_FUNCTION: &str = "Ljava/util/function/BiFunction;";
    const FUNCTION: &str = "Ljava/util/function/Function;";
    const CONSUMER: &str = "Ljava/util/function/Consumer;";
    const COMPARATOR: &str = "Ljava/util/Comparator;";
    const INTEGER: &str = "Ljava/lang/Integer;";
    const LONG: &str = "Ljava/lang/Long;";
    const OBJECTS: &str = "Ljava/util/Objects;";
    const STRING: &str = "Ljava/lang/String;";
    // (클래스, 이름, 인자들, 돌려주는 것, static인가)
    let table: Vec<(&str, &str, String, &str, bool)> = vec![
        (MAP, "getOrDefault", format!("{OBJ}{OBJ}"), OBJ, false),
        (
            MAP,
            "forEach",
            "Ljava/util/function/BiConsumer;".into(),
            "V",
            false,
        ),
        (MAP, "replaceAll", BI_FUNCTION.into(), "V", false),
        (MAP, "putIfAbsent", format!("{OBJ}{OBJ}"), OBJ, false),
        (MAP, "remove", format!("{OBJ}{OBJ}"), "Z", false),
        (MAP, "replace", format!("{OBJ}{OBJ}{OBJ}"), "Z", false),
        (MAP, "replace", format!("{OBJ}{OBJ}"), OBJ, false),
        (
            MAP,
            "computeIfAbsent",
            format!("{OBJ}{FUNCTION}"),
            OBJ,
            false,
        ),
        (
            MAP,
            "computeIfPresent",
            format!("{OBJ}{BI_FUNCTION}"),
            OBJ,
            false,
        ),
        (MAP, "compute", format!("{OBJ}{BI_FUNCTION}"), OBJ, false),
        (MAP, "merge", format!("{OBJ}{OBJ}{BI_FUNCTION}"), OBJ, false),
        (
            "Ljava/lang/Iterable;",
            "forEach",
            CONSUMER.into(),
            "V",
            false,
        ),
        (
            "Ljava/util/Collection;",
            "removeIf",
            "Ljava/util/function/Predicate;".into(),
            "Z",
            false,
        ),
        (
            "Ljava/util/List;",
            "replaceAll",
            "Ljava/util/function/UnaryOperator;".into(),
            "V",
            false,
        ),
        ("Ljava/util/List;", "sort", COMPARATOR.into(), "V", false),
        (
            "Ljava/util/Iterator;",
            "forEachRemaining",
            CONSUMER.into(),
            "V",
            false,
        ),
        (COMPARATOR, "reversed", String::new(), COMPARATOR, false),
        (
            COMPARATOR,
            "thenComparing",
            COMPARATOR.into(),
            COMPARATOR,
            false,
        ),
        (
            COMPARATOR,
            "thenComparing",
            FUNCTION.into(),
            COMPARATOR,
            false,
        ),
        (COMPARATOR, "naturalOrder", String::new(), COMPARATOR, true),
        (COMPARATOR, "reverseOrder", String::new(), COMPARATOR, true),
        (COMPARATOR, "comparing", FUNCTION.into(), COMPARATOR, true),
        (
            COMPARATOR,
            "comparing",
            format!("{FUNCTION}{COMPARATOR}"),
            COMPARATOR,
            true,
        ),
        (
            COMPARATOR,
            "comparingInt",
            "Ljava/util/function/ToIntFunction;".into(),
            COMPARATOR,
            true,
        ),
        (OBJECTS, "isNull", OBJ.into(), "Z", true),
        (OBJECTS, "nonNull", OBJ.into(), "Z", true),
        (
            OBJECTS,
            "requireNonNullElse",
            format!("{OBJ}{OBJ}"),
            OBJ,
            true,
        ),
        (INTEGER, "compareUnsigned", "II".into(), "I", true),
        (INTEGER, "divideUnsigned", "II".into(), "I", true),
        (INTEGER, "remainderUnsigned", "II".into(), "I", true),
        (INTEGER, "toUnsignedLong", "I".into(), "J", true),
        (INTEGER, "toUnsignedString", "I".into(), STRING, true),
        (INTEGER, "toUnsignedString", "II".into(), STRING, true),
        (INTEGER, "parseUnsignedInt", STRING.into(), "I", true),
        (INTEGER, "parseUnsignedInt", format!("{STRING}I"), "I", true),
        (LONG, "compareUnsigned", "JJ".into(), "I", true),
        (LONG, "divideUnsigned", "JJ".into(), "J", true),
        (LONG, "remainderUnsigned", "JJ".into(), "J", true),
        (LONG, "toUnsignedString", "J".into(), STRING, true),
    ];
    for (class, name, params, ret, is_static) in table {
        let receiver = if is_static { "" } else { class };
        runtime.forward_method(
            class,
            name,
            &format!("({params}){ret}"),
            is_static,
            HELPER,
            format!("{name}({receiver}{params}){ret}"),
        );
    }
}

fn register_newer_statics(runtime: &mut Runtime) {
    const MATH: &str = "Ljava/lang/Math;";
    const INTEGER: &str = "Ljava/lang/Integer;";
    const LONG: &str = "Ljava/lang/Long;";

    fn ints(args: &[Value]) -> (i32, i32) {
        (int(args, 0), int(args, 1))
    }
    fn longs(args: &[Value]) -> (i64, i64) {
        (long(args, 0), long(args, 1))
    }
    fn zero(runtime: &mut Runtime) -> crate::Error {
        runtime.throw("Ljava/lang/ArithmeticException;", "divide by zero")
    }
    fn overflow(runtime: &mut Runtime, what: &str) -> crate::Error {
        runtime.throw("Ljava/lang/ArithmeticException;", what)
    }

    // 내림 나눗셈과 그 나머지 (나머지의 부호가 나누는 수를 따른다).
    runtime.add_static_method(MATH, "floorDiv", "(II)I", |runtime, args| {
        let (a, b) = ints(args);
        if b == 0 {
            return Err(zero(runtime));
        }
        Ok(Some(Value::Int(floor_div(a as i64, b as i64) as i32)))
    });
    runtime.add_static_method(MATH, "floorMod", "(II)I", |runtime, args| {
        let (a, b) = ints(args);
        if b == 0 {
            return Err(zero(runtime));
        }
        Ok(Some(Value::Int(floor_mod(a as i64, b as i64) as i32)))
    });
    runtime.add_static_method(MATH, "floorDiv", "(JJ)J", |runtime, args| {
        let (a, b) = longs(args);
        if b == 0 {
            return Err(zero(runtime));
        }
        Ok(Some(Value::Long(floor_div(a, b))))
    });
    runtime.add_static_method(MATH, "floorMod", "(JJ)J", |runtime, args| {
        let (a, b) = longs(args);
        if b == 0 {
            return Err(zero(runtime));
        }
        Ok(Some(Value::Long(floor_mod(a, b))))
    });
    // 넘치면 예외를 던지는 셈.
    runtime.add_static_method(MATH, "addExact", "(II)I", |runtime, args| {
        let (a, b) = ints(args);
        a.checked_add(b)
            .map(|sum| Some(Value::Int(sum)))
            .ok_or_else(|| overflow(runtime, "integer overflow"))
    });
    runtime.add_static_method(MATH, "subtractExact", "(II)I", |runtime, args| {
        let (a, b) = ints(args);
        a.checked_sub(b)
            .map(|sum| Some(Value::Int(sum)))
            .ok_or_else(|| overflow(runtime, "integer overflow"))
    });
    runtime.add_static_method(MATH, "multiplyExact", "(II)I", |runtime, args| {
        let (a, b) = ints(args);
        a.checked_mul(b)
            .map(|sum| Some(Value::Int(sum)))
            .ok_or_else(|| overflow(runtime, "integer overflow"))
    });
    runtime.add_static_method(MATH, "addExact", "(JJ)J", |runtime, args| {
        let (a, b) = longs(args);
        a.checked_add(b)
            .map(|sum| Some(Value::Long(sum)))
            .ok_or_else(|| overflow(runtime, "long overflow"))
    });
    runtime.add_static_method(MATH, "subtractExact", "(JJ)J", |runtime, args| {
        let (a, b) = longs(args);
        a.checked_sub(b)
            .map(|sum| Some(Value::Long(sum)))
            .ok_or_else(|| overflow(runtime, "long overflow"))
    });
    runtime.add_static_method(MATH, "multiplyExact", "(JJ)J", |runtime, args| {
        let (a, b) = longs(args);
        a.checked_mul(b)
            .map(|sum| Some(Value::Long(sum)))
            .ok_or_else(|| overflow(runtime, "long overflow"))
    });
    runtime.add_static_method(MATH, "toIntExact", "(J)I", |runtime, args| {
        i32::try_from(long(args, 0))
            .map(|value| Some(Value::Int(value)))
            .map_err(|_| overflow(runtime, "integer overflow"))
    });

    // 값의 해시와 둘 사이의 셈 (메서드 참조로 쓰려고 생긴 것들).
    runtime.add_static_method(INTEGER, "hashCode", "(I)I", |_, args| Ok(Some(args[0])));
    runtime.add_static_method(INTEGER, "sum", "(II)I", |_, args| {
        let (a, b) = ints(args);
        Ok(Some(Value::Int(a.wrapping_add(b))))
    });
    runtime.add_static_method(INTEGER, "max", "(II)I", |_, args| {
        let (a, b) = ints(args);
        Ok(Some(Value::Int(a.max(b))))
    });
    runtime.add_static_method(INTEGER, "min", "(II)I", |_, args| {
        let (a, b) = ints(args);
        Ok(Some(Value::Int(a.min(b))))
    });
    runtime.add_static_method(LONG, "hashCode", "(J)I", |_, args| {
        let value = long(args, 0);
        Ok(Some(Value::Int(
            (value ^ (value as u64 >> 32) as i64) as i32,
        )))
    });
    runtime.add_static_method(LONG, "sum", "(JJ)J", |_, args| {
        let (a, b) = longs(args);
        Ok(Some(Value::Long(a.wrapping_add(b))))
    });
    runtime.add_static_method(LONG, "max", "(JJ)J", |_, args| {
        let (a, b) = longs(args);
        Ok(Some(Value::Long(a.max(b))))
    });
    runtime.add_static_method(LONG, "min", "(JJ)J", |_, args| {
        let (a, b) = longs(args);
        Ok(Some(Value::Long(a.min(b))))
    });
    runtime.add_static_method("Ljava/lang/Float;", "hashCode", "(F)I", |_, args| {
        let Value::Float(value) = args[0] else {
            return Ok(Some(Value::Int(0)));
        };
        // floatToIntBits: NaN은 모두 한 값으로 본다.
        let bits = if value.is_nan() {
            0x7fc0_0000
        } else {
            value.to_bits()
        };
        Ok(Some(Value::Int(bits as i32)))
    });
    runtime.add_static_method("Ljava/lang/Double;", "hashCode", "(D)I", |_, args| {
        let Value::Double(value) = args[0] else {
            return Ok(Some(Value::Int(0)));
        };
        let bits = if value.is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            value.to_bits()
        };
        Ok(Some(Value::Int((bits ^ (bits >> 32)) as i32)))
    });
    runtime.add_static_method("Ljava/lang/Boolean;", "hashCode", "(Z)I", |_, args| {
        Ok(Some(Value::Int(if int(args, 0) != 0 {
            1231
        } else {
            1237
        })))
    });
    runtime.add_static_method("Ljava/lang/Character;", "hashCode", "(C)I", |_, args| {
        Ok(Some(args[0]))
    });
}

/// 내림 나눗셈 (몫을 음의 무한대 쪽으로 내린다).
fn floor_div(a: i64, b: i64) -> i64 {
    let quotient = a.wrapping_div(b);
    if a.wrapping_rem(b) != 0 && ((a < 0) != (b < 0)) {
        quotient - 1
    } else {
        quotient
    }
}

/// 내림 나눗셈의 나머지 (부호가 나누는 수를 따른다).
fn floor_mod(a: i64, b: i64) -> i64 {
    let remainder = a.wrapping_rem(b);
    if remainder != 0 && ((remainder < 0) != (b < 0)) {
        remainder + b
    } else {
        remainder
    }
}
