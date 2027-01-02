//! 자바 기본 부품의 맨 밑: 객체의 필드와 배열의 칸을 자리 번호로 읽고 쓰기(`sun.misc.Unsafe`)와
//! 약한 참조(`java.lang.ref.Reference`).
//!
//! AOSP의 `java.util.concurrent`는 잠금 없이 "지금 값이 이것이면 저것으로 바꾼다"(compare-and-swap)
//! 는 연산 위에 지어져 있다. 메아리의 스레드는 한 번에 하나만 돌고 네이티브 메서드 도중에는
//! 차례가 넘어가지 않으므로, 그 연산은 그냥 "읽고, 같으면 쓴다"로 충분하다.
//!
//! 자리 번호는 메아리만의 것이다: 객체는 필드의 번호, 배열은 칸의 번호 (그래서 배열의
//! "첫 칸의 자리"는 0이고 "칸의 크기"는 1이다).

use crate::heap::{ArrayData, Native};
use crate::java::{ILLEGAL_ARGUMENT_EXCEPTION, NULL_POINTER_EXCEPTION};
use crate::native::{int, long, reference, this};
use crate::{Result, Runtime, Value};

const UNSAFE: &str = "Lsun/misc/Unsafe;";
const REFERENCE: &str = "Ljava/lang/ref/Reference;";

/// 객체의 필드 하나, 또는 배열의 칸 하나를 읽는다.
fn read(runtime: &mut Runtime, args: &[Value]) -> Result<Value> {
    let Some(object) = reference(args, 1) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Unsafe: obj == null"));
    };
    let offset = long(args, 2);
    let index = usize::try_from(offset).ok();
    let found = match (&runtime.object(object).native, index) {
        (Native::Array(data), Some(index)) => match data {
            ArrayData::Int(values) => values.get(index).map(|v| Value::Int(*v)),
            ArrayData::Long(values) => values.get(index).map(|v| Value::Long(*v)),
            ArrayData::Ref(values) => values.get(index).map(|v| Value::Ref(*v)),
            _ => None,
        },
        (_, Some(index)) => runtime.object(object).fields.get(index).copied(),
        (_, None) => None,
    };
    match found {
        Some(value) => Ok(value),
        None => Err(runtime.throw(
            ILLEGAL_ARGUMENT_EXCEPTION,
            &format!("Unsafe: 자리 {offset}"),
        )),
    }
}

/// 객체의 필드 하나, 또는 배열의 칸 하나에 쓴다. 종류가 맞지 않는 값은 쓰지 않는다.
fn write(runtime: &mut Runtime, args: &[Value], value: Value) -> Result<()> {
    let Some(object) = reference(args, 1) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Unsafe: obj == null"));
    };
    let offset = long(args, 2);
    let index = usize::try_from(offset).ok();
    let target = runtime.object_mut(object);
    let done = match (&mut target.native, index, value) {
        (Native::Array(ArrayData::Int(values)), Some(index), Value::Int(new)) => {
            values.get_mut(index).map(|slot| *slot = new).is_some()
        }
        (Native::Array(ArrayData::Long(values)), Some(index), Value::Long(new)) => {
            values.get_mut(index).map(|slot| *slot = new).is_some()
        }
        (Native::Array(ArrayData::Ref(values)), Some(index), Value::Ref(new)) => {
            values.get_mut(index).map(|slot| *slot = new).is_some()
        }
        (Native::Array(_), ..) => false,
        (_, Some(index), new) => match target.fields.get_mut(index) {
            // 필드와 같은 종류의 값만 쓴다.
            Some(slot) if std::mem::discriminant(slot) == std::mem::discriminant(&new) => {
                *slot = new;
                true
            }
            _ => false,
        },
        (_, None, _) => false,
    };
    if done {
        Ok(())
    } else {
        Err(runtime.throw(
            ILLEGAL_ARGUMENT_EXCEPTION,
            &format!("Unsafe: 자리 {offset}"),
        ))
    }
}

pub(crate) fn register(runtime: &mut Runtime) {
    // 앱 파일(APK) 안의 파일 하나의 내용 (`ClassLoader.getResourceAsStream`의 밑). 없으면 null.
    runtime.register_intrinsic(
        "Ljava/lang/ClassLoader;",
        "resourceBytes",
        "(Ljava/lang/String;)[B",
        |runtime, args| {
            let path = match args.first() {
                Some(Value::Ref(Some(text))) => runtime.string_value(*text),
                _ => None,
            };
            let Some(path) = path else {
                return Ok(Some(Value::NULL));
            };
            let Ok(bytes) = runtime.read_app_file(&path) else {
                return Ok(Some(Value::NULL));
            };
            let class = runtime.find_class("[B")?;
            let array = runtime.new_array(class, bytes.len() as i32)?;
            if let Some(crate::ArrayData::Byte(slots)) = runtime.array_mut(array) {
                for (slot, byte) in slots.iter_mut().zip(&bytes) {
                    *slot = *byte as i8;
                }
            }
            Ok(Some(array.into()))
        },
    );
    // 필드의 자리 번호. static 필드는 다루지 않는다 (안드로이드의 Unsafe에도 없다).
    runtime.register_intrinsic(
        UNSAFE,
        "objectFieldOffset",
        "(Ljava/lang/reflect/Field;)J",
        |runtime, args| {
            let Some(field) = reference(args, 1) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "field == null"));
            };
            let (class, key, _, is_static) = crate::reflect::field_target(runtime, field)?;
            match runtime.class(class).fields.get(&key) {
                Some(&slot) if !is_static => Ok(Some(Value::Long(slot as i64))),
                _ => Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, &key)),
            }
        },
    );
    // 생성자를 부르지 않고 객체를 만든다.
    runtime.register_intrinsic(
        UNSAFE,
        "allocateInstance",
        "(Ljava/lang/Class;)Ljava/lang/Object;",
        |runtime, args| {
            let class =
                reference(args, 1).and_then(|mirror| crate::reflect::mirror_class(runtime, mirror));
            let Some(class) = class else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "c == null"));
            };
            Ok(Some(runtime.new_object(class)?.into()))
        },
    );

    // 읽기: 보통·volatile 모두 같다.
    for (names, letter) in [
        (["getInt", "getIntVolatile"], "I"),
        (["getLong", "getLongVolatile"], "J"),
        (["getObject", "getObjectVolatile"], "Ljava/lang/Object;"),
    ] {
        for name in names {
            runtime.register_intrinsic(
                UNSAFE,
                name,
                &format!("(Ljava/lang/Object;J){letter}"),
                |runtime, args| Ok(Some(read(runtime, args)?)),
            );
        }
    }
    // 쓰기: 보통·volatile·"차례만 지켜" 쓰기 모두 같다.
    for (names, letter) in [
        (["putInt", "putIntVolatile", "putOrderedInt"], "I"),
        (["putLong", "putLongVolatile", "putOrderedLong"], "J"),
        (
            ["putObject", "putObjectVolatile", "putOrderedObject"],
            "Ljava/lang/Object;",
        ),
    ] {
        for name in names {
            runtime.register_intrinsic(
                UNSAFE,
                name,
                &format!("(Ljava/lang/Object;J{letter})V"),
                |runtime, args| {
                    write(runtime, args, args[3])?;
                    Ok(None)
                },
            );
        }
    }
    // 지금 값이 `expected`이면 `new`로 바꾼다. 바꿨으면 참.
    for (name, letter) in [
        ("compareAndSwapInt", "I"),
        ("compareAndSwapLong", "J"),
        ("compareAndSwapObject", "Ljava/lang/Object;"),
    ] {
        runtime.register_intrinsic(
            UNSAFE,
            name,
            &format!("(Ljava/lang/Object;J{letter}{letter})Z"),
            |runtime, args| {
                let same = read(runtime, args)? == args[3];
                if same {
                    write(runtime, args, args[4])?;
                }
                Ok(Some(Value::Int(same as i32)))
            },
        );
    }

    // 읽고 나서 바꾸기·더하기 (요즘 라이브러리가 쓴다). 돌려주는 것은 바꾸기 전의 값이다.
    for (name, letter) in [
        ("getAndSetInt", "I"),
        ("getAndSetLong", "J"),
        ("getAndSetObject", "Ljava/lang/Object;"),
    ] {
        runtime.register_intrinsic(
            UNSAFE,
            name,
            &format!("(Ljava/lang/Object;J{letter}){letter}"),
            |runtime, args| {
                let old = read(runtime, args)?;
                write(runtime, args, args[3])?;
                Ok(Some(old))
            },
        );
    }
    runtime.register_intrinsic(
        UNSAFE,
        "getAndAddInt",
        "(Ljava/lang/Object;JI)I",
        |runtime, args| {
            let old = read(runtime, args)?;
            if let (Value::Int(old), Value::Int(delta)) = (old, args[3]) {
                write(runtime, args, Value::Int(old.wrapping_add(delta)))?;
            }
            Ok(Some(old))
        },
    );
    runtime.register_intrinsic(
        UNSAFE,
        "getAndAddLong",
        "(Ljava/lang/Object;JJ)J",
        |runtime, args| {
            let old = read(runtime, args)?;
            if let (Value::Long(old), Value::Long(delta)) = (old, args[3]) {
                write(runtime, args, Value::Long(old.wrapping_add(delta)))?;
            }
            Ok(Some(old))
        },
    );

    // 64비트 값도 잠금 없이 바꿀 수 있는가: 그렇다 (네이티브 메서드 도중에는 차례가 넘어가지 않는다).
    runtime.register_intrinsic(
        "Ljava/util/concurrent/atomic/AtomicLong;",
        "VMSupportsCS8",
        "()Z",
        |_, _| Ok(Some(Value::Int(1))),
    );
    runtime.register_intrinsic("Ljava/lang/Runtime;", "nUsedBytes", "()J", |runtime, _| {
        Ok(Some(Value::Long(runtime.memory().bytes as i64)))
    });

    // 보안용 난수: 운영체제가 주는 난수로 배열을 채운다.
    runtime.register_intrinsic(
        "Ljava/security/SecureRandom;",
        "nFill",
        "([B)V",
        |runtime, args| {
            let Some(array) = reference(args, 0) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "bytes == null"));
            };
            let length = runtime.array(array).map_or(0, ArrayData::len);
            let mut bytes = vec![0u8; length];
            if getrandom::fill(&mut bytes).is_err() {
                return Err(runtime.throw(
                    "Ljava/lang/IllegalStateException;",
                    "이 컴퓨터에서 난수를 얻지 못했습니다",
                ));
            }
            if let Some(ArrayData::Byte(slots)) = runtime.array_mut(array) {
                for (slot, byte) in slots.iter_mut().zip(bytes) {
                    *slot = byte as i8;
                }
            }
            Ok(None)
        },
    );

    // 약한 참조: 가리키는 객체를 자바 필드가 아니라 수집이 따라가지 않는 자리에 둔다.
    runtime.register_intrinsic(
        REFERENCE,
        "nSet",
        "(Ljava/lang/Object;)V",
        |runtime, args| {
            runtime.has_weak_references = true;
            runtime.object_mut(this(args)).native = Native::Weak(reference(args, 1));
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        REFERENCE,
        "nGet",
        "()Ljava/lang/Object;",
        |runtime, args| {
            let referent = match runtime.object(this(args)).native {
                Native::Weak(referent) => referent,
                _ => None,
            };
            Ok(Some(Value::Ref(referent)))
        },
    );
    // 수집이 비운 참조들을 가져간다 (자바 쪽이 저마다의 줄에 세운다). 한 번에 `limit`개까지.
    runtime.register_intrinsic(
        REFERENCE,
        "nTakeCleared",
        "(I)[Ljava/lang/ref/Reference;",
        |runtime, args| {
            let count = runtime
                .cleared_references
                .len()
                .min(int(args, 0).max(0) as usize);
            let class = runtime.find_class("[Ljava/lang/ref/Reference;")?;
            let array = runtime.new_array(class, count as i32)?;
            let taken: Vec<_> = runtime.cleared_references.drain(..count).collect();
            if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
                for (slot, reference) in slots.iter_mut().zip(taken) {
                    *slot = Some(reference);
                }
            }
            Ok(Some(array.into()))
        },
    );
}
