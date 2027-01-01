//! 자바 기본 클래스의 네이티브 구현.
//!
//! 테스트 앱에 필요한 것부터 최소한으로 채운다. 여기에 없는 메서드를 앱이 부르면
//! `MethodNotFound` 오류에 클래스와 메서드 이름이 담겨 나오므로, 그때 더한다.

use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

pub const OBJECT: &str = "Ljava/lang/Object;";
pub const STRING: &str = "Ljava/lang/String;";
pub const STRING_BUILDER: &str = "Ljava/lang/StringBuilder;";
pub const CHAR_SEQUENCE: &str = "Ljava/lang/CharSequence;";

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
                let descriptor = &runtime.class(runtime.class_of(object)).descriptor;
                let name = descriptor
                    .strip_prefix('L')
                    .and_then(|d| d.strip_suffix(';'))
                    .unwrap_or(descriptor)
                    .replace('/', ".");
                let text = format!("{name}@{:x}", identity_hash(object));
                Ok(Some(runtime.new_string(&text)?.into()))
            }),
    )?;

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
                        return Err(ErrorKind::NullPointer("new StringBuilder(null)".into()).into())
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
                    // String.valueOf(obj): null이면 "null", 아니면 obj.toString().
                    let text = match reference(args, 1) {
                        Some(object) => match runtime.call_virtual(object, TO_STRING, &[])? {
                            Some(Value::Ref(Some(string))) => {
                                string_units(runtime, string)?.to_vec()
                            }
                            _ => utf16("null"),
                        },
                        None => utf16("null"),
                    };
                    append(runtime, args, &text)
                },
            )
            .method("append", "(I)Ljava/lang/StringBuilder;", |runtime, args| {
                append(runtime, args, &utf16(&int(args, 1).to_string()))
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
    Ok(())
}

// 아래 도우미들은 Runtime::invoke가 인자의 개수와 종류를 이미 검사했다는 데 기댄다.

/// 인스턴스 메서드의 `this`. invoke가 null이 아님을 보장한다.
fn this(args: &[Value]) -> ObjRef {
    match args[0] {
        Value::Ref(Some(object)) => object,
        _ => unreachable!("invoke가 this를 검사한다"),
    }
}

/// `index`번째 인자를 참조로 읽는다. null이면 `None`.
fn reference(args: &[Value], index: usize) -> Option<ObjRef> {
    match args[index] {
        Value::Ref(object) => object,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
    }
}

fn int(args: &[Value], index: usize) -> i32 {
    match args[index] {
        Value::Int(value) => value,
        _ => unreachable!("invoke가 인자 종류를 검사한다"),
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
