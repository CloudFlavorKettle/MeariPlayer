//! 자바 기본 클래스의 네이티브 구현.
//!
//! 테스트 앱에 필요한 것부터 최소한으로 채운다. 여기에 없는 메서드를 앱이 부르면
//! `MethodNotFound` 오류에 클래스와 메서드 이름이 담겨 나오므로, 그때 더한다.

use crate::native::{double, float, int, long, reference, this};
use crate::runtime::binary_name;
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

pub use names::*;

/// 기본 클래스들의 디스크립터.
pub mod names {
    pub const OBJECT: &str = "Ljava/lang/Object;";
    pub const CLASS: &str = "Ljava/lang/Class;";
    pub const STRING: &str = "Ljava/lang/String;";
    pub const STRING_BUILDER: &str = "Ljava/lang/StringBuilder;";
    pub const CHAR_SEQUENCE: &str = "Ljava/lang/CharSequence;";
    pub const ENUM: &str = "Ljava/lang/Enum;";

    pub const THROWABLE: &str = "Ljava/lang/Throwable;";
    pub const EXCEPTION: &str = "Ljava/lang/Exception;";
    pub const RUNTIME_EXCEPTION: &str = "Ljava/lang/RuntimeException;";
    pub const NULL_POINTER_EXCEPTION: &str = "Ljava/lang/NullPointerException;";
    pub const ARITHMETIC_EXCEPTION: &str = "Ljava/lang/ArithmeticException;";
    pub const CLASS_CAST_EXCEPTION: &str = "Ljava/lang/ClassCastException;";
    pub const ARRAY_STORE_EXCEPTION: &str = "Ljava/lang/ArrayStoreException;";
    pub const NEGATIVE_ARRAY_SIZE_EXCEPTION: &str = "Ljava/lang/NegativeArraySizeException;";
    pub const INDEX_OUT_OF_BOUNDS_EXCEPTION: &str = "Ljava/lang/IndexOutOfBoundsException;";
    pub const ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION: &str =
        "Ljava/lang/ArrayIndexOutOfBoundsException;";
    pub const STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION: &str =
        "Ljava/lang/StringIndexOutOfBoundsException;";
    pub const ILLEGAL_STATE_EXCEPTION: &str = "Ljava/lang/IllegalStateException;";
    pub const ILLEGAL_ARGUMENT_EXCEPTION: &str = "Ljava/lang/IllegalArgumentException;";

    pub const ERROR: &str = "Ljava/lang/Error;";
    pub const STACK_OVERFLOW_ERROR: &str = "Ljava/lang/StackOverflowError;";
    pub const OUT_OF_MEMORY_ERROR: &str = "Ljava/lang/OutOfMemoryError;";
    pub const NO_CLASS_DEF_FOUND_ERROR: &str = "Ljava/lang/NoClassDefFoundError;";
    pub const EXCEPTION_IN_INITIALIZER_ERROR: &str = "Ljava/lang/ExceptionInInitializerError;";
    pub const INCOMPATIBLE_CLASS_CHANGE_ERROR: &str = "Ljava/lang/IncompatibleClassChangeError;";
    pub const ABSTRACT_METHOD_ERROR: &str = "Ljava/lang/AbstractMethodError;";
    pub const INSTANTIATION_ERROR: &str = "Ljava/lang/InstantiationError;";
}

/// 예외 클래스들과 그 상위 클래스. 생성자와 메서드는 모두 Throwable의 것을 쓴다.
const THROWABLES: &[(&str, &str)] = &[
    (EXCEPTION, THROWABLE),
    (RUNTIME_EXCEPTION, EXCEPTION),
    ("Ljava/lang/CloneNotSupportedException;", EXCEPTION),
    ("Ljava/lang/InterruptedException;", EXCEPTION),
    (NULL_POINTER_EXCEPTION, RUNTIME_EXCEPTION),
    (ARITHMETIC_EXCEPTION, RUNTIME_EXCEPTION),
    (CLASS_CAST_EXCEPTION, RUNTIME_EXCEPTION),
    (ARRAY_STORE_EXCEPTION, RUNTIME_EXCEPTION),
    (NEGATIVE_ARRAY_SIZE_EXCEPTION, RUNTIME_EXCEPTION),
    (INDEX_OUT_OF_BOUNDS_EXCEPTION, RUNTIME_EXCEPTION),
    (
        ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION,
        INDEX_OUT_OF_BOUNDS_EXCEPTION,
    ),
    (
        STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION,
        INDEX_OUT_OF_BOUNDS_EXCEPTION,
    ),
    (ILLEGAL_STATE_EXCEPTION, RUNTIME_EXCEPTION),
    (ILLEGAL_ARGUMENT_EXCEPTION, RUNTIME_EXCEPTION),
    (
        "Ljava/lang/NumberFormatException;",
        ILLEGAL_ARGUMENT_EXCEPTION,
    ),
    (
        "Ljava/lang/UnsupportedOperationException;",
        RUNTIME_EXCEPTION,
    ),
    (ERROR, THROWABLE),
    ("Ljava/lang/AssertionError;", ERROR),
    ("Ljava/lang/VirtualMachineError;", ERROR),
    (STACK_OVERFLOW_ERROR, "Ljava/lang/VirtualMachineError;"),
    (OUT_OF_MEMORY_ERROR, "Ljava/lang/VirtualMachineError;"),
    ("Ljava/lang/LinkageError;", ERROR),
    (NO_CLASS_DEF_FOUND_ERROR, "Ljava/lang/LinkageError;"),
    (EXCEPTION_IN_INITIALIZER_ERROR, "Ljava/lang/LinkageError;"),
    (INCOMPATIBLE_CLASS_CHANGE_ERROR, "Ljava/lang/LinkageError;"),
    (ABSTRACT_METHOD_ERROR, INCOMPATIBLE_CLASS_CHANGE_ERROR),
    (INSTANTIATION_ERROR, INCOMPATIBLE_CLASS_CHANGE_ERROR),
    (
        "Ljava/lang/NoSuchFieldError;",
        INCOMPATIBLE_CLASS_CHANGE_ERROR,
    ),
    (
        "Ljava/lang/NoSuchMethodError;",
        INCOMPATIBLE_CLASS_CHANGE_ERROR,
    ),
];

const TO_STRING: &str = "toString()Ljava/lang/String;";

/// 기본 클래스들을 런타임에 등록한다. [`Runtime::new`]가 부른다.
pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    runtime.define_class(
        NativeClass::new(OBJECT, None)
            .method("<init>", "()V", |_, _| Ok(None))
            // 기본 equals는 같은 객체인지만 본다.
            .method("equals", "(Ljava/lang/Object;)Z", |_, args| {
                Ok(Some(Value::Int((args[0] == args[1]) as i32)))
            })
            .method("hashCode", "()I", |_, args| {
                Ok(Some(Value::Int(identity_hash(this(args)))))
            })
            // 기본 toString은 `클래스이름@해시(16진수)`.
            .method("toString", "()Ljava/lang/String;", |runtime, args| {
                let object = this(args);
                let text = format!(
                    "{}@{:x}",
                    class_name(runtime, object),
                    identity_hash(object)
                );
                Ok(Some(runtime.new_string(&text)?.into()))
            })
            .method("getClass", "()Ljava/lang/Class;", |runtime, args| {
                let class = runtime.class_of(this(args));
                Ok(Some(runtime.class_object(class)?.into()))
            })
            // 배열의 복사만 된다 (`values()` 등이 쓴다).
            .method("clone", "()Ljava/lang/Object;", |runtime, args| {
                let object = this(args);
                let class = runtime.class_of(object);
                let Some(data) = runtime.array(object).cloned() else {
                    return Err(ErrorKind::Unsupported("배열이 아닌 객체의 clone()".into()).into());
                };
                let copy = runtime.new_array(class, 0)?;
                runtime.object_mut(copy).native = Native::Array(data);
                Ok(Some(copy.into()))
            }),
    )?;

    runtime.define_class(NativeClass::new(CLASS, Some(OBJECT)).method(
        "getName",
        "()Ljava/lang/String;",
        |runtime, args| {
            let Native::Class(class) = runtime.object(this(args)).native else {
                return Err(
                    ErrorKind::InvalidCode("Class가 아닌 객체를 Class로 썼습니다".into()).into(),
                );
            };
            let name = binary_name(&runtime.class(class).descriptor);
            Ok(Some(runtime.new_string(&name)?.into()))
        },
    ))?;

    runtime.define_class(
        NativeClass::interface(CHAR_SEQUENCE)
            .abstract_method("length", "()I")
            .abstract_method("toString", "()Ljava/lang/String;"),
    )?;

    // 문자열의 내용은 객체의 네이티브 데이터에 UTF-16으로 들어 있다.
    runtime.define_class(
        NativeClass::new(STRING, Some(OBJECT))
            .implements(CHAR_SEQUENCE)
            .method("length", "()I", |runtime, args| {
                Ok(Some(Value::Int(
                    string_units(runtime, this(args))?.len() as i32
                )))
            })
            .method("isEmpty", "()Z", |runtime, args| {
                Ok(Some(Value::Int(
                    string_units(runtime, this(args))?.is_empty() as i32,
                )))
            })
            .method("charAt", "(I)C", |runtime, args| {
                let index = int(args, 1);
                let units = string_units(runtime, this(args))?;
                match usize::try_from(index).ok().and_then(|i| units.get(i)) {
                    Some(&unit) => Ok(Some(Value::Int(unit as i32))),
                    None => {
                        let message = format!("length={}; index={index}", units.len());
                        Err(runtime.throw(STRING_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message))
                    }
                }
            })
            .static_method(
                "valueOf",
                "(Ljava/lang/Object;)Ljava/lang/String;",
                |runtime, args| {
                    let text = object_text(runtime, reference(args, 0))?;
                    Ok(Some(runtime.new_string_utf16(text)?.into()))
                },
            )
            .static_method("valueOf", "(I)Ljava/lang/String;", |runtime, args| {
                Ok(Some(runtime.new_string(&int(args, 0).to_string())?.into()))
            })
            .method("equals", "(Ljava/lang/Object;)Z", |runtime, args| {
                let mine = string_units(runtime, this(args))?;
                let same = match reference(args, 1) {
                    Some(other) => runtime.string_units(other) == Some(mine),
                    None => false,
                };
                Ok(Some(Value::Int(same as i32)))
            })
            // s[0]*31^(n-1) + s[1]*31^(n-2) + … (자바 명세에 정해진 계산).
            .method("hashCode", "()I", |runtime, args| {
                let hash = string_units(runtime, this(args))?
                    .iter()
                    .fold(0i32, |h, &unit| {
                        h.wrapping_mul(31).wrapping_add(unit as i32)
                    });
                Ok(Some(Value::Int(hash)))
            })
            .method("toString", "()Ljava/lang/String;", |_, args| {
                Ok(Some(args[0]))
            }),
    )?;

    runtime.define_class(
        NativeClass::new(STRING_BUILDER, Some(OBJECT))
            .implements(CHAR_SEQUENCE)
            .method("<init>", "()V", |runtime, args| {
                runtime.object_mut(this(args)).native = Native::StringBuilder(Vec::new());
                Ok(None)
            })
            .method("<init>", "(Ljava/lang/String;)V", |runtime, args| {
                let text = match reference(args, 1) {
                    Some(string) => string_units(runtime, string)?.to_vec(),
                    None => {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "new StringBuilder(null)"))
                    }
                };
                runtime.object_mut(this(args)).native = Native::StringBuilder(text);
                Ok(None)
            })
            .method(
                "append",
                "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                |runtime, args| {
                    let text = match reference(args, 1) {
                        Some(string) => string_units(runtime, string)?.to_vec(),
                        None => utf16("null"),
                    };
                    append(runtime, args, &text)
                },
            )
            .method(
                "append",
                "(Ljava/lang/Object;)Ljava/lang/StringBuilder;",
                |runtime, args| {
                    let text = object_text(runtime, reference(args, 1))?;
                    append(runtime, args, &text)
                },
            )
            .method("append", "(I)Ljava/lang/StringBuilder;", |runtime, args| {
                append(runtime, args, &utf16(&int(args, 1).to_string()))
            })
            .method("append", "(J)Ljava/lang/StringBuilder;", |runtime, args| {
                append(runtime, args, &utf16(&long(args, 1).to_string()))
            })
            .method("append", "(F)Ljava/lang/StringBuilder;", |runtime, args| {
                let value = float(args, 1);
                let text = real_text(format!("{:e}", value.abs()), value as f64);
                append(runtime, args, &utf16(&text))
            })
            .method("append", "(D)Ljava/lang/StringBuilder;", |runtime, args| {
                let value = double(args, 1);
                let text = real_text(format!("{:e}", value.abs()), value);
                append(runtime, args, &utf16(&text))
            })
            .method("append", "(C)Ljava/lang/StringBuilder;", |runtime, args| {
                append(runtime, args, &[int(args, 1) as u16])
            })
            .method("append", "(Z)Ljava/lang/StringBuilder;", |runtime, args| {
                let text = if int(args, 1) != 0 { "true" } else { "false" };
                append(runtime, args, &utf16(text))
            })
            .method("length", "()I", |runtime, args| {
                Ok(Some(Value::Int(builder(runtime, this(args))?.len() as i32)))
            })
            .method("toString", "()Ljava/lang/String;", |runtime, args| {
                let units = builder(runtime, this(args))?.clone();
                Ok(Some(runtime.new_string_utf16(units)?.into()))
            }),
    )?;

    // 예외. 메시지와 원인은 객체의 네이티브 데이터에 둔다.
    let init = |message: Option<usize>, cause: Option<usize>| {
        move |runtime: &mut Runtime, args: &[Value]| {
            runtime.object_mut(this(args)).native = Native::Throwable {
                message: message.and_then(|at| reference(args, at)),
                cause: cause.and_then(|at| reference(args, at)),
            };
            Ok(None)
        }
    };
    runtime.define_class(
        NativeClass::new(THROWABLE, Some(OBJECT))
            .method("<init>", "()V", init(None, None))
            .method("<init>", "(Ljava/lang/String;)V", init(Some(1), None))
            .method(
                "<init>",
                "(Ljava/lang/String;Ljava/lang/Throwable;)V",
                init(Some(1), Some(2)),
            )
            .method("<init>", "(Ljava/lang/Throwable;)V", init(None, Some(1)))
            .method("getMessage", "()Ljava/lang/String;", |runtime, args| {
                Ok(Some(Value::Ref(throwable(runtime, this(args)).0)))
            })
            .method("getCause", "()Ljava/lang/Throwable;", |runtime, args| {
                Ok(Some(Value::Ref(throwable(runtime, this(args)).1)))
            })
            // `클래스이름: 메시지`, 메시지가 없으면 클래스 이름만.
            .method("toString", "()Ljava/lang/String;", |runtime, args| {
                let object = this(args);
                let mut text = class_name(runtime, object);
                let message = throwable(runtime, object).0;
                if let Some(message) = message.and_then(|m| runtime.string_value(m)) {
                    text = format!("{text}: {message}");
                }
                Ok(Some(runtime.new_string(&text)?.into()))
            }),
    )?;
    for (class, superclass) in THROWABLES {
        runtime.define_class(NativeClass::new(class, Some(superclass)))?;
    }

    // 기본 타입을 나타내는 클래스(`int.class` 등)와, 그것을 `TYPE`으로 갖는 클래스들.
    // 숫자를 객체로 감싸는 기능(Integer.valueOf 등)은 아직 없다.
    for (primitive, wrapper) in [
        ("Z", "Ljava/lang/Boolean;"),
        ("B", "Ljava/lang/Byte;"),
        ("C", "Ljava/lang/Character;"),
        ("S", "Ljava/lang/Short;"),
        ("I", "Ljava/lang/Integer;"),
        ("J", "Ljava/lang/Long;"),
        ("F", "Ljava/lang/Float;"),
        ("D", "Ljava/lang/Double;"),
        ("V", "Ljava/lang/Void;"),
    ] {
        let primitive = runtime.define_class(NativeClass::new(primitive, None))?;
        let mirror = runtime.class_object(primitive)?;
        let wrapper = runtime.define_class(NativeClass::new(wrapper, Some(OBJECT)))?;
        runtime.add_static_field(wrapper, "TYPE:Ljava/lang/Class;", mirror.into());
    }

    // 다차원 배열(`new int[3][4]`)은 컴파일러가 이 메서드 호출로 바꿔 놓는다.
    runtime.define_class(
        NativeClass::new("Ljava/lang/reflect/Array;", Some(OBJECT))
            .static_method(
                "newInstance",
                "(Ljava/lang/Class;I)Ljava/lang/Object;",
                |runtime, args| {
                    let array = new_multi_array(runtime, reference(args, 0), &[int(args, 1)])?;
                    Ok(Some(array.into()))
                },
            )
            .static_method(
                "newInstance",
                "(Ljava/lang/Class;[I)Ljava/lang/Object;",
                |runtime, args| {
                    let lengths = match reference(args, 1).and_then(|a| runtime.array(a)) {
                        Some(crate::ArrayData::Int(lengths)) => lengths.clone(),
                        _ => return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Array.newInstance")),
                    };
                    let array = new_multi_array(runtime, reference(args, 0), &lengths)?;
                    Ok(Some(array.into()))
                },
            ),
    )?;

    // 컴파일러가 null 검사를 위해 넣는 호출 (`outer.new Inner()` 등).
    runtime.define_class(
        NativeClass::new("Ljava/util/Objects;", Some(OBJECT)).static_method(
            "requireNonNull",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            |runtime, args| match reference(args, 0) {
                Some(_) => Ok(Some(args[0])),
                None => Err(runtime.throw(NULL_POINTER_EXCEPTION, "Objects.requireNonNull")),
            },
        ),
    )?;

    runtime.define_class(
        NativeClass::new(ENUM, Some(OBJECT))
            .method("<init>", "(Ljava/lang/String;I)V", |runtime, args| {
                runtime.object_mut(this(args)).native = Native::Enum {
                    name: reference(args, 1),
                    ordinal: int(args, 2),
                };
                Ok(None)
            })
            .method("ordinal", "()I", |runtime, args| {
                Ok(Some(Value::Int(enum_data(runtime, this(args))?.1)))
            })
            .method("name", "()Ljava/lang/String;", |runtime, args| {
                Ok(Some(Value::Ref(enum_data(runtime, this(args))?.0)))
            })
            .method("toString", "()Ljava/lang/String;", |runtime, args| {
                Ok(Some(Value::Ref(enum_data(runtime, this(args))?.0)))
            }),
    )?;
    Ok(())
}

/// 다차원 배열을 한 번에 만들 때 허용하는 원소의 총 개수.
const MAX_MULTI_ARRAY_ELEMENTS: u64 = 16 << 20;

/// `element` 클래스를 원소로 하는, 차원별 길이가 `lengths`인 배열을 만든다.
fn new_multi_array(
    runtime: &mut Runtime,
    element: Option<ObjRef>,
    lengths: &[i32],
) -> Result<ObjRef> {
    let element = match element.map(|class| &runtime.object(class).native) {
        Some(Native::Class(class)) => runtime.class(*class).descriptor.clone(),
        _ => return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Array.newInstance")),
    };
    if element == "V" || lengths.is_empty() || lengths.len() > 255 {
        return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "Array.newInstance"));
    }
    // 만들기 전에 길이를 모두 확인한다.
    let mut total: u64 = 1;
    for &length in lengths {
        if length < 0 {
            return Err(runtime.throw(NEGATIVE_ARRAY_SIZE_EXCEPTION, &length.to_string()));
        }
        total = total.saturating_mul(length.max(1) as u64);
    }
    if total > MAX_MULTI_ARRAY_ELEMENTS {
        return Err(runtime.throw(OUT_OF_MEMORY_ERROR, "배열이 너무 큽니다"));
    }
    let descriptor = format!("{}{element}", "[".repeat(lengths.len()));
    fill_dimensions(runtime, &descriptor, lengths)
}

fn fill_dimensions(runtime: &mut Runtime, descriptor: &str, lengths: &[i32]) -> Result<ObjRef> {
    let class = runtime.find_class(descriptor)?;
    let array = runtime.new_array(class, lengths[0])?;
    if lengths.len() > 1 {
        for index in 0..lengths[0] as usize {
            let inner = fill_dimensions(runtime, &descriptor[1..], &lengths[1..])?;
            if let Some(crate::ArrayData::Ref(elements)) = runtime.array_mut(array) {
                elements[index] = Some(inner);
            }
        }
    }
    Ok(array)
}

/// 객체의 클래스 이름 (`java.lang.Object` 꼴).
fn class_name(runtime: &Runtime, object: ObjRef) -> String {
    binary_name(&runtime.class(runtime.class_of(object)).descriptor)
}

/// 예외 객체의 (메시지, 원인). 생성자를 거치지 않았으면 둘 다 없다.
fn throwable(runtime: &Runtime, object: ObjRef) -> (Option<ObjRef>, Option<ObjRef>) {
    match runtime.object(object).native {
        Native::Throwable { message, cause } => (message, cause),
        _ => (None, None),
    }
}

fn enum_data(runtime: &Runtime, object: ObjRef) -> Result<(Option<ObjRef>, i32)> {
    match runtime.object(object).native {
        Native::Enum { name, ordinal } => Ok((name, ordinal)),
        _ => Err(ErrorKind::InvalidCode("생성자를 거치지 않은 enum 값을 썼습니다".into()).into()),
    }
}

/// `String.valueOf(obj)`: null이면 "null", 아니면 `obj.toString()`.
fn object_text(runtime: &mut Runtime, object: Option<ObjRef>) -> Result<Vec<u16>> {
    let Some(object) = object else {
        return Ok(utf16("null"));
    };
    match runtime.call_virtual(object, TO_STRING, &[])? {
        Some(Value::Ref(Some(string))) => Ok(string_units(runtime, string)?.to_vec()),
        _ => Ok(utf16("null")),
    }
}

/// 실수를 자바의 `Double.toString`·`Float.toString`처럼 적는다.
///
/// `shortest`는 절댓값을, 원래 값과 구별되는 가장 짧은 숫자들로 적은 것이다
/// (`1.2345e-5` 꼴). 자바는 0.001 이상 10,000,000 미만이면 보통 소수로, 그 밖이면
/// `1.2345E-5` 꼴로 적고, 소수점 뒤에 적어도 한 자리를 둔다.
fn real_text(shortest: String, value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}Infinity");
    }
    if value == 0.0 {
        return format!("{sign}0.0");
    }
    let (mantissa, exponent) = shortest.split_once('e').unwrap_or((&shortest, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let or_zero = |text: &str| {
        if text.is_empty() {
            "0".to_string()
        } else {
            text.to_string()
        }
    };
    if (-3..7).contains(&exponent) {
        if exponent < 0 {
            let zeros = "0".repeat((-exponent - 1) as usize);
            format!("{sign}0.{zeros}{digits}")
        } else {
            let whole = exponent as usize + 1;
            let padded = format!("{digits:0<whole$}");
            format!("{sign}{}.{}", &padded[..whole], or_zero(&padded[whole..]))
        }
    } else {
        format!(
            "{sign}{}.{}E{exponent}",
            &digits[..1],
            or_zero(&digits[1..])
        )
    }
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// 객체마다 다른 해시값. 핸들 번호를 그대로 쓴다.
fn identity_hash(object: ObjRef) -> i32 {
    object.0.get() as i32
}

fn string_units(runtime: &Runtime, object: ObjRef) -> Result<&[u16]> {
    runtime.string_units(object).ok_or_else(|| {
        ErrorKind::InvalidCode("문자열이 아닌 객체를 문자열로 썼습니다".into()).into()
    })
}

fn builder(runtime: &mut Runtime, object: ObjRef) -> Result<&mut Vec<u16>> {
    match &mut runtime.object_mut(object).native {
        Native::StringBuilder(units) => Ok(units),
        _ => Err(
            ErrorKind::InvalidCode("생성자를 거치지 않은 StringBuilder를 썼습니다".into()).into(),
        ),
    }
}

/// `this`의 끝에 글자들을 붙이고 `this`를 돌려준다.
fn append(runtime: &mut Runtime, args: &[Value], text: &[u16]) -> Result<Option<Value>> {
    builder(runtime, this(args))?.extend_from_slice(text);
    Ok(Some(args[0]))
}
