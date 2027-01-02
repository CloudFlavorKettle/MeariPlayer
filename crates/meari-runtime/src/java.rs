//! 자바 기본 클래스의 네이티브 구현.
//!
//! 테스트 앱에 필요한 것부터 최소한으로 채운다. 여기에 없는 메서드를 앱이 부르면
//! `MethodNotFound` 오류에 클래스와 메서드 이름이 담겨 나오므로, 그때 더한다.

use crate::native::{int, reference, this};
use crate::runtime::binary_name;
use crate::{ArrayData, ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

pub use names::*;

/// 기본 클래스들의 디스크립터.
pub mod names {
    pub const OBJECT: &str = "Ljava/lang/Object;";
    pub const CLASS: &str = "Ljava/lang/Class;";
    pub const STRING: &str = "Ljava/lang/String;";
    pub const STRING_BUILDER: &str = "Ljava/lang/StringBuilder;";
    pub const CHAR_SEQUENCE: &str = "Ljava/lang/CharSequence;";
    pub const ENUM: &str = "Ljava/lang/Enum;";
    // 아래 둘은 AOSP에서 가져온 것이다 (core.dex).
    pub const COMPARABLE: &str = "Ljava/lang/Comparable;";
    pub const SERIALIZABLE: &str = "Ljava/io/Serializable;";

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
    ("Ljava/lang/ClassNotFoundException;", EXCEPTION),
    ("Ljava/lang/IllegalAccessException;", EXCEPTION),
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
        "Ljava/lang/IllegalThreadStateException;",
        ILLEGAL_ARGUMENT_EXCEPTION,
    ),
    (
        crate::threads::ILLEGAL_MONITOR_STATE_EXCEPTION,
        RUNTIME_EXCEPTION,
    ),
    (
        "Ljava/lang/NumberFormatException;",
        ILLEGAL_ARGUMENT_EXCEPTION,
    ),
    (
        "Ljava/lang/UnsupportedOperationException;",
        RUNTIME_EXCEPTION,
    ),
    ("Ljava/lang/ReflectiveOperationException;", EXCEPTION),
    (
        "Ljava/lang/NoSuchMethodException;",
        "Ljava/lang/ReflectiveOperationException;",
    ),
    (
        "Ljava/lang/reflect/InvocationTargetException;",
        "Ljava/lang/ReflectiveOperationException;",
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
            // wait·notify: synchronized로 쥔 객체에서 다른 스레드의 신호를 기다린다.
            .method("wait", "()V", |runtime, args| {
                runtime.object_wait(this(args), 0)?;
                Ok(None)
            })
            .method("wait", "(J)V", |runtime, args| {
                runtime.object_wait(this(args), crate::native::long(args, 1))?;
                Ok(None)
            })
            .method("wait", "(JI)V", |runtime, args| {
                let millis = crate::native::long(args, 1);
                let extra = (crate::native::int(args, 2) > 0) as i64;
                runtime.object_wait(this(args), millis.saturating_add(extra))?;
                Ok(None)
            })
            .method("notify", "()V", |runtime, args| {
                runtime.object_notify(this(args), false)?;
                Ok(None)
            })
            .method("notifyAll", "()V", |runtime, args| {
                runtime.object_notify(this(args), true)?;
                Ok(None)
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
            // 얕은 복사: 배열은 원소들을, `Cloneable`인 객체는 필드들을 그대로 베낀다.
            .method("clone", "()Ljava/lang/Object;", |runtime, args| {
                let object = this(args);
                let class = runtime.class_of(object);
                let Some(data) = runtime.array(object).cloned() else {
                    let cloneable = runtime.find_class("Ljava/lang/Cloneable;")?;
                    if !runtime.is_subclass(class, cloneable) {
                        let name = class_name(runtime, object);
                        return Err(runtime.throw("Ljava/lang/CloneNotSupportedException;", &name));
                    }
                    // 런타임이 속을 따로 들고 있는 객체(뷰, 그림 등)는 필드만 베껴서는 안 된다.
                    if runtime.object(object).native != Native::None {
                        let name = class_name(runtime, object);
                        return Err(ErrorKind::Unsupported(format!("{name}의 clone()")).into());
                    }
                    let fields = runtime.object(object).fields.clone();
                    let copy = runtime.new_object(class)?;
                    runtime.object_mut(copy).fields = fields;
                    return Ok(Some(copy.into()));
                };
                let copy = runtime.new_array(class, 0)?;
                runtime.object_mut(copy).native = Native::Array(data);
                Ok(Some(copy.into()))
            }),
    )?;

    runtime.define_class(
        NativeClass::new(CLASS, Some(OBJECT))
            .implements(SERIALIZABLE)
            .implements("Ljava/lang/reflect/Type;")
            .implements("Ljava/lang/reflect/AnnotatedElement;")
            .implements("Ljava/lang/reflect/GenericDeclaration;")
            // 이 클래스가 (직접) 구현한 인터페이스들. 인터페이스라면 물려받은 인터페이스들.
            .method("getInterfaces", "()[Ljava/lang/Class;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let interfaces = runtime.class(class).interfaces.clone();
                let array_class = runtime.find_class("[Ljava/lang/Class;")?;
                let array = runtime.new_array(array_class, interfaces.len() as i32)?;
                for (index, interface) in interfaces.into_iter().enumerate() {
                    let mirror = runtime.class_object(interface)?;
                    if let Some(crate::ArrayData::Ref(slots)) = runtime.array_mut(array) {
                        slots[index] = Some(mirror);
                    }
                }
                Ok(Some(array.into()))
            })
            .method("isAnnotation", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let flags = runtime.class(class).access_flags;
                Ok(Some(Value::Int(
                    (flags & meari_dex::access::ANNOTATION != 0) as i32,
                )))
            })
            .method("isSynthetic", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let flags = runtime.class(class).access_flags;
                Ok(Some(Value::Int((flags & 0x1000 != 0) as i32)))
            })
            .with(crate::reflect::class_methods)
            // 이름으로 클래스 찾기 ("a.b.C", 배열은 "[I"·"[La.b.C;").
            .static_method(
                "forName",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                |runtime, args| {
                    let Some(name) = reference(args, 0).and_then(|n| runtime.string_value(n))
                    else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "className == null"));
                    };
                    let descriptor = if name.starts_with('[') {
                        name.replace('.', "/")
                    } else {
                        format!("L{};", name.replace('.', "/"))
                    };
                    // 이름이 이상하면(기본 타입 이름, 빈 글 등) 찾을 것도 없다.
                    let odd = name.is_empty()
                        || name.contains('/')
                        || (!name.starts_with('[') && name.contains(';'));
                    let class = match runtime.find_class(&descriptor) {
                        Ok(class) if !odd => class,
                        Ok(_) => {
                            return Err(runtime.throw("Ljava/lang/ClassNotFoundException;", &name))
                        }
                        Err(error) if matches!(error.kind, ErrorKind::ClassNotFound(_)) => {
                            return Err(runtime.throw("Ljava/lang/ClassNotFoundException;", &name))
                        }
                        Err(error) => return Err(error),
                    };
                    runtime.ensure_initialized(class)?;
                    Ok(Some(runtime.class_object(class)?.into()))
                },
            )
            .method("getName", "()Ljava/lang/String;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let name = binary_name(&runtime.class(class).descriptor);
                Ok(Some(runtime.new_string(&name)?.into()))
            })
            // 꾸러미와 바깥 클래스의 이름을 뗀 이름. 배열은 뒤에 "[]"가 붙는다.
            // (이름 없는 클래스는 자바에서는 빈 글이지만 여기서는 번호가 남는다.)
            // 클래스가 든 꾸러미 (이름만 안다).
            .method("getPackage", "()Ljava/lang/Package;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let name = binary_name(&runtime.class(class).descriptor);
                let name = runtime.new_string(&name)?;
                runtime.call(
                    "Ljava/lang/Package;",
                    "of(Ljava/lang/String;)Ljava/lang/Package;",
                    &[name.into()],
                )
            })
            // 소스에 적는 이름: 안쪽 클래스의 `$`가 점이 된다. (이름 없는 클래스는 자바에서는
            // null이지만 여기서는 번호가 남는다.)
            .method(
                "getCanonicalName",
                "()Ljava/lang/String;",
                |runtime, args| {
                    let class = class_of_mirror(runtime, this(args))?;
                    let descriptor = runtime.class(class).descriptor.clone();
                    let depth = descriptor.bytes().take_while(|b| *b == b'[').count();
                    let element = match &descriptor[depth..] {
                        "Z" => "boolean".to_string(),
                        "B" => "byte".to_string(),
                        "C" => "char".to_string(),
                        "S" => "short".to_string(),
                        "I" => "int".to_string(),
                        "J" => "long".to_string(),
                        "F" => "float".to_string(),
                        "D" => "double".to_string(),
                        other => binary_name(other).replace('$', "."),
                    };
                    let name = format!("{element}{}", "[]".repeat(depth));
                    Ok(Some(runtime.new_string(&name)?.into()))
                },
            )
            // 클래스를 찾는 이는 앱 전체에 하나뿐이다.
            .method(
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                |runtime, _| {
                    runtime.call(
                        "Ljava/lang/ClassLoader;",
                        "getSystemClassLoader()Ljava/lang/ClassLoader;",
                        &[],
                    )
                },
            )
            .static_method(
                "forName",
                "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;",
                |runtime, args| {
                    runtime.call(
                        "Ljava/lang/Class;",
                        "forName(Ljava/lang/String;)Ljava/lang/Class;",
                        &args[..1],
                    )
                },
            )
            // 인자 없는 생성자로 새 객체를 만든다.
            .method("newInstance", "()Ljava/lang/Object;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let descriptor = runtime.class(class).descriptor.clone();
                if runtime.find_method(class, "<init>()V").is_none() {
                    let name = crate::runtime::binary_name(&descriptor);
                    return Err(runtime.throw("Ljava/lang/InstantiationException;", &name));
                }
                let object = runtime.new_object(class)?;
                runtime.call(&descriptor, "<init>()V", &[object.into()])?;
                Ok(Some(object.into()))
            })
            .method(
                "getResourceAsStream",
                "(Ljava/lang/String;)Ljava/io/InputStream;",
                |runtime, args| {
                    runtime.call(
                        "Ljava/lang/ClassLoader;",
                        "classResource(Ljava/lang/Class;Ljava/lang/String;)Ljava/io/InputStream;",
                        args,
                    )
                },
            )
            .method("getSimpleName", "()Ljava/lang/String;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let descriptor = runtime.class(class).descriptor.clone();
                let depth = descriptor.bytes().take_while(|b| *b == b'[').count();
                let element = &descriptor[depth..];
                let base = match element {
                    "Z" => "boolean",
                    "B" => "byte",
                    "C" => "char",
                    "S" => "short",
                    "I" => "int",
                    "J" => "long",
                    "F" => "float",
                    "D" => "double",
                    "V" => "void",
                    other => other
                        .trim_start_matches('L')
                        .trim_end_matches(';')
                        .rsplit(['/', '$'])
                        .next()
                        .unwrap_or(""),
                };
                let name = format!("{base}{}", "[]".repeat(depth));
                Ok(Some(runtime.new_string(&name)?.into()))
            })
            .method("toString", "()Ljava/lang/String;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let info = runtime.class(class);
                let kind = if info.access_flags & meari_dex::access::INTERFACE != 0 {
                    "interface "
                } else if info.descriptor.len() == 1 {
                    "" // 기본 타입
                } else {
                    "class "
                };
                let text = format!("{kind}{}", binary_name(&info.descriptor));
                Ok(Some(runtime.new_string(&text)?.into()))
            })
            .method(
                "getComponentType",
                "()Ljava/lang/Class;",
                |runtime, args| {
                    let class = class_of_mirror(runtime, this(args))?;
                    let descriptor = runtime.class(class).descriptor.clone();
                    let Some(element) = descriptor.strip_prefix('[') else {
                        return Ok(Some(Value::NULL));
                    };
                    let element = runtime.find_class(element)?;
                    Ok(Some(runtime.class_object(element)?.into()))
                },
            )
            .method("getSuperclass", "()Ljava/lang/Class;", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let info = runtime.class(class);
                match info.superclass {
                    Some(superclass) if info.access_flags & meari_dex::access::INTERFACE == 0 => {
                        Ok(Some(runtime.class_object(superclass)?.into()))
                    }
                    _ => Ok(Some(Value::NULL)),
                }
            })
            .method("isArray", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                Ok(Some(Value::Int(
                    runtime.class(class).element.is_some() as i32
                )))
            })
            .method("isPrimitive", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                Ok(Some(Value::Int(
                    (runtime.class(class).descriptor.len() == 1) as i32,
                )))
            })
            // 이름 없는 클래스는 이름이 "바깥$숫자" 꼴이다.
            .method("isAnonymousClass", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let descriptor = &runtime.class(class).descriptor;
                let last = descriptor.trim_end_matches(';').rsplit('$').next();
                let anonymous = descriptor.contains('$')
                    && last.is_some_and(|part| {
                        !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
                    });
                Ok(Some(Value::Int(anonymous as i32)))
            })
            .method("isMemberClass", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let descriptor = &runtime.class(class).descriptor;
                let last = descriptor.trim_end_matches(';').rsplit('$').next();
                let member = descriptor.contains('$')
                    && last.is_some_and(|part| !part.bytes().all(|b| b.is_ascii_digit()));
                Ok(Some(Value::Int(member as i32)))
            })
            .method("isLocalClass", "()Z", |_, _| Ok(Some(Value::Int(0))))
            .method("isEnum", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let parent = runtime.class(class).superclass;
                let is_enum = runtime.class(class).access_flags & 0x4000 != 0
                    && parent.is_some_and(|parent| {
                        runtime.class(parent).descriptor == "Ljava/lang/Enum;"
                    });
                Ok(Some(Value::Int(is_enum as i32)))
            })
            .method("getModifiers", "()I", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                // 자바가 Class에 알려 주는 표시만 남긴다 (public, final, interface, abstract 등).
                let flags = runtime.class(class).access_flags & 0x7631;
                // 안쪽 클래스가 static인지는 DEX의 클래스 표시에 없다: 바깥 객체를 쥐는
                // 필드(this$0)가 없으면 static으로 본다.
                let descriptor = runtime.class(class).descriptor.clone();
                let outer = descriptor
                    .rfind('$')
                    .map(|at| format!("this$0:{};", &descriptor[..at]));
                let is_static = outer.is_some_and(|key| runtime.find_field(class, &key).is_none());
                Ok(Some(Value::Int(
                    (flags | if is_static { 0x8 } else { 0 }) as i32,
                )))
            })
            .method("isInterface", "()Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let flags = runtime.class(class).access_flags;
                Ok(Some(Value::Int(
                    (flags & meari_dex::access::INTERFACE != 0) as i32,
                )))
            })
            .method(
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                |runtime, args| {
                    let class = class_of_mirror(runtime, this(args))?;
                    let Some(other) = reference(args, 1) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "c == null"));
                    };
                    let other = class_of_mirror(runtime, other)?;
                    Ok(Some(Value::Int(runtime.is_subclass(other, class) as i32)))
                },
            )
            .method("isInstance", "(Ljava/lang/Object;)Z", |runtime, args| {
                let class = class_of_mirror(runtime, this(args))?;
                let is_instance = reference(args, 1)
                    .is_some_and(|object| runtime.is_subclass(runtime.class_of(object), class));
                Ok(Some(Value::Int(is_instance as i32)))
            })
            // 이 클래스가 그 클래스의 것(또는 그 아래)이면 자기를 돌려준다.
            .method(
                "asSubclass",
                "(Ljava/lang/Class;)Ljava/lang/Class;",
                |runtime, args| {
                    let class = class_of_mirror(runtime, this(args))?;
                    let Some(other) = reference(args, 1) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "clazz == null"));
                    };
                    let of = class_of_mirror(runtime, other)?;
                    if !runtime.is_subclass(class, of) {
                        let message = binary_name(&runtime.class(class).descriptor);
                        return Err(runtime.throw("Ljava/lang/ClassCastException;", &message));
                    }
                    Ok(Some(args[0]))
                },
            )
            // 그 클래스의 것인지 확인하고 그대로 돌려준다 (null은 그대로 null).
            .method(
                "cast",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                |runtime, args| {
                    let class = class_of_mirror(runtime, this(args))?;
                    if let Some(object) = reference(args, 1) {
                        if !runtime.is_subclass(runtime.class_of(object), class) {
                            let message = format!(
                                "{} cannot be cast to {}",
                                class_name(runtime, object),
                                binary_name(&runtime.class(class).descriptor)
                            );
                            return Err(runtime.throw("Ljava/lang/ClassCastException;", &message));
                        }
                    }
                    Ok(Some(Value::Ref(reference(args, 1))))
                },
            )
            // `assert`를 쓰는 클래스가 초기화할 때 묻는다. assert는 꺼 둔다 (안드로이드와 같다).
            .method("desiredAssertionStatus", "()Z", |_, _| {
                Ok(Some(Value::Int(0)))
            }),
    )?;

    runtime.define_class(
        NativeClass::interface(CHAR_SEQUENCE)
            .abstract_method("length", "()I")
            .abstract_method("charAt", "(I)C")
            .abstract_method("subSequence", "(II)Ljava/lang/CharSequence;")
            .abstract_method("toString", "()Ljava/lang/String;"),
    )?;

    // 문자열의 내용은 객체의 네이티브 데이터에 UTF-16으로 들어 있다.
    runtime.define_class(
        NativeClass::new(STRING, Some(OBJECT))
            .implements(CHAR_SEQUENCE)
            .implements(COMPARABLE)
            .implements(SERIALIZABLE)
            .with(crate::strings::string_methods)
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

    // StringBuffer는 스레드가 하나뿐인 지금 StringBuilder와 똑같이 동작한다.
    runtime.define_class(crate::strings::builder_class(STRING_BUILDER))?;
    runtime.define_class(crate::strings::builder_class("Ljava/lang/StringBuffer;"))?;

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
            .implements(SERIALIZABLE)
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
            // 예외가 난 자리들: 메아리는 자리를 자바 객체로 담아 두지 않아서 언제나 비어 있다.
            .method(
                "getStackTrace",
                "()[Ljava/lang/StackTraceElement;",
                |runtime, _| {
                    let class = runtime.find_class("[Ljava/lang/StackTraceElement;")?;
                    Ok(Some(runtime.new_array(class, 0)?.into()))
                },
            )
            .method(
                "setStackTrace",
                "([Ljava/lang/StackTraceElement;)V",
                |_, _| Ok(None),
            )
            // 함께 난 다른 예외(try-with-resources가 덧붙이는 것)는 담아 두지 않는다.
            .method("addSuppressed", "(Ljava/lang/Throwable;)V", |_, _| Ok(None))
            .method("getSuppressed", "()[Ljava/lang/Throwable;", |runtime, _| {
                let class = runtime.find_class("[Ljava/lang/Throwable;")?;
                Ok(Some(runtime.new_array(class, 0)?.into()))
            })
            // 예외의 설명과, 방금 잡힌 예외라면 그것이 난 자리들을 표준 오류에 적는다.
            // (자바의 것과 모양이 다르다: 자리는 메아리가 아는 만큼만 나온다.)
            .method("printStackTrace", "()V", |runtime, args| {
                let object = this(args);
                let text = runtime.call_virtual(object, TO_STRING, &[])?;
                let mut text = match text {
                    Some(Value::Ref(Some(text))) => runtime.string_value(text).unwrap_or_default(),
                    _ => String::new(),
                };
                for place in runtime.caught_trace(object) {
                    text.push_str("\n\tat ");
                    text.push_str(&place);
                }
                text.push('\n');
                runtime.write_console(true, text.as_bytes());
                Ok(None)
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

    // 기본 타입을 나타내는 클래스 (`int.class` 등). `Integer.TYPE` 등이 가리킨다.
    for primitive in ["Z", "B", "C", "S", "I", "J", "F", "D", "V"] {
        runtime.define_class(NativeClass::new(primitive, None))?;
    }

    // 다차원 배열(`new int[3][4]`)은 컴파일러가 이 메서드 호출로 바꿔 놓는다.
    runtime.define_class(
        NativeClass::new("Ljava/lang/reflect/Array;", Some(OBJECT))
            // 어떤 종류인지 모르는 배열의 길이와 칸. 기본형의 칸은 상자(Integer 등)에 담아 준다.
            .static_method(
                "getLength",
                "(Ljava/lang/Object;)I",
                |runtime, args| match reference(args, 0).and_then(|array| runtime.array(array)) {
                    Some(data) => Ok(Some(Value::Int(data.len() as i32))),
                    None => Err(not_an_array(runtime, reference(args, 0))),
                },
            )
            .static_method(
                "get",
                "(Ljava/lang/Object;I)Ljava/lang/Object;",
                |runtime, args| {
                    use crate::ArrayData;
                    let index = int(args, 1);
                    let Some(data) = reference(args, 0).and_then(|array| runtime.array(array))
                    else {
                        return Err(not_an_array(runtime, reference(args, 0)));
                    };
                    if index < 0 || index as usize >= data.len() {
                        let message = format!("length={}; index={index}", data.len());
                        return Err(
                            runtime.throw("Ljava/lang/ArrayIndexOutOfBoundsException;", &message)
                        );
                    }
                    let at = index as usize;
                    let (class, key, value) = match data {
                        ArrayData::Ref(items) => return Ok(Some(Value::Ref(items[at]))),
                        ArrayData::Boolean(items) => (
                            "Ljava/lang/Boolean;",
                            "valueOf(Z)Ljava/lang/Boolean;",
                            Value::Int(items[at] as i32),
                        ),
                        ArrayData::Byte(items) => (
                            "Ljava/lang/Byte;",
                            "valueOf(B)Ljava/lang/Byte;",
                            Value::Int(items[at] as i32),
                        ),
                        ArrayData::Char(items) => (
                            "Ljava/lang/Character;",
                            "valueOf(C)Ljava/lang/Character;",
                            Value::Int(items[at] as i32),
                        ),
                        ArrayData::Short(items) => (
                            "Ljava/lang/Short;",
                            "valueOf(S)Ljava/lang/Short;",
                            Value::Int(items[at] as i32),
                        ),
                        ArrayData::Int(items) => (
                            "Ljava/lang/Integer;",
                            "valueOf(I)Ljava/lang/Integer;",
                            Value::Int(items[at]),
                        ),
                        ArrayData::Long(items) => (
                            "Ljava/lang/Long;",
                            "valueOf(J)Ljava/lang/Long;",
                            Value::Long(items[at]),
                        ),
                        ArrayData::Float(items) => (
                            "Ljava/lang/Float;",
                            "valueOf(F)Ljava/lang/Float;",
                            Value::Float(items[at]),
                        ),
                        ArrayData::Double(items) => (
                            "Ljava/lang/Double;",
                            "valueOf(D)Ljava/lang/Double;",
                            Value::Double(items[at]),
                        ),
                    };
                    runtime.call(class, key, &[value])
                },
            )
            // 칸에 값을 넣는다. 기본 타입의 배열이면 싸인 값을 풀어 넣는다.
            .static_method(
                "set",
                "(Ljava/lang/Object;ILjava/lang/Object;)V",
                |runtime, args| {
                    let Some(array) = reference(args, 0) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "array == null"));
                    };
                    let index = int(args, 1);
                    let value = reference(args, 2);
                    let (letter, length) = match runtime.array(array) {
                        Some(ArrayData::Ref(items)) => ("L", items.len()),
                        Some(ArrayData::Boolean(items)) => ("Z", items.len()),
                        Some(ArrayData::Byte(items)) => ("B", items.len()),
                        Some(ArrayData::Char(items)) => ("C", items.len()),
                        Some(ArrayData::Short(items)) => ("S", items.len()),
                        Some(ArrayData::Int(items)) => ("I", items.len()),
                        Some(ArrayData::Long(items)) => ("J", items.len()),
                        Some(ArrayData::Float(items)) => ("F", items.len()),
                        Some(ArrayData::Double(items)) => ("D", items.len()),
                        None => {
                            return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "배열이 아닙니다"))
                        }
                    };
                    if index < 0 || index as usize >= length {
                        return Err(runtime.throw(
                            "Ljava/lang/ArrayIndexOutOfBoundsException;",
                            &format!("length={length}; index={index}"),
                        ));
                    }
                    let at = index as usize;
                    if letter == "L" {
                        if let Some(ArrayData::Ref(items)) = runtime.array_mut(array) {
                            items[at] = value;
                        }
                        return Ok(None);
                    }
                    let Some(value) = value else {
                        return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "value == null"));
                    };
                    // 싸인 값을 배열의 타입으로 푼다. 글자와 참·거짓은 제 타입의 배열에만 들어간다.
                    let wrapper = runtime.class(runtime.class_of(value)).descriptor.clone();
                    let key = match (wrapper.as_str(), letter) {
                        ("Ljava/lang/Boolean;", "Z") => "booleanValue()Z",
                        ("Ljava/lang/Character;", "C") => "charValue()C",
                        (
                            "Ljava/lang/Byte;"
                            | "Ljava/lang/Short;"
                            | "Ljava/lang/Integer;"
                            | "Ljava/lang/Long;"
                            | "Ljava/lang/Float;"
                            | "Ljava/lang/Double;",
                            _,
                        ) => match letter {
                            "B" => "byteValue()B",
                            "S" => "shortValue()S",
                            "I" => "intValue()I",
                            "J" => "longValue()J",
                            "F" => "floatValue()F",
                            "D" => "doubleValue()D",
                            _ => "",
                        },
                        _ => "",
                    };
                    if key.is_empty() {
                        return Err(
                            runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "값의 타입이 맞지 않습니다")
                        );
                    }
                    let plain = runtime.call_virtual(value, key, &[])?;
                    match (runtime.array_mut(array), plain) {
                        (Some(ArrayData::Boolean(items)), Some(Value::Int(v))) => {
                            items[at] = v as u8
                        }
                        (Some(ArrayData::Byte(items)), Some(Value::Int(v))) => items[at] = v as i8,
                        (Some(ArrayData::Char(items)), Some(Value::Int(v))) => items[at] = v as u16,
                        (Some(ArrayData::Short(items)), Some(Value::Int(v))) => {
                            items[at] = v as i16
                        }
                        (Some(ArrayData::Int(items)), Some(Value::Int(v))) => items[at] = v,
                        (Some(ArrayData::Long(items)), Some(Value::Long(v))) => items[at] = v,
                        (Some(ArrayData::Float(items)), Some(Value::Float(v))) => items[at] = v,
                        (Some(ArrayData::Double(items)), Some(Value::Double(v))) => items[at] = v,
                        _ => {}
                    }
                    Ok(None)
                },
            )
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

    // ThreadLocal: 스레드마다 값을 하나씩 담는 상자.
    runtime.define_class(
        NativeClass::new("Ljava/lang/ThreadLocal;", Some(OBJECT))
            .method("<init>", "()V", |runtime, args| {
                runtime.object_mut(this(args)).native = Native::ThreadLocal(Vec::new());
                Ok(None)
            })
            .method("initialValue", "()Ljava/lang/Object;", |_, _| {
                Ok(Some(Value::NULL))
            })
            .method("get", "()Ljava/lang/Object;", |runtime, args| {
                let local = this(args);
                let thread = runtime.current_thread();
                if let Native::ThreadLocal(values) = &runtime.object(local).native {
                    if let Some(&(_, value)) = values.iter().find(|(owner, _)| *owner == thread) {
                        return Ok(Some(Value::Ref(value)));
                    }
                }
                let initial =
                    runtime.call_virtual(local, "initialValue()Ljava/lang/Object;", &[])?;
                let value = initial.and_then(Value::as_ref).flatten();
                set_thread_local(runtime, local, thread, Some(value));
                Ok(Some(Value::Ref(value)))
            })
            .method("set", "(Ljava/lang/Object;)V", |runtime, args| {
                let thread = runtime.current_thread();
                set_thread_local(runtime, this(args), thread, Some(reference(args, 1)));
                Ok(None)
            })
            .method("remove", "()V", |runtime, args| {
                let thread = runtime.current_thread();
                set_thread_local(runtime, this(args), thread, None);
                Ok(None)
            }),
    )?;

    // 객체를 파일에 저장하는 기능(직렬화)은 아직 없다. 가져온 컬렉션들이 초기화할 때
    // 저장할 필드 목록을 만들기 때문에, 그 목록의 항목이 되는 빈 클래스만 둔다.
    runtime.define_class(
        NativeClass::new("Ljava/io/ObjectStreamField;", Some(OBJECT)).method(
            "<init>",
            "(Ljava/lang/String;Ljava/lang/Class;)V",
            |_, _| Ok(None),
        ),
    )?;

    // System.out·System.err이 글을 내보내는 곳. 런타임의 콘솔로 이어진다.
    for (class, error) in [(CONSOLE_OUT, false), (CONSOLE_ERR, true)] {
        runtime.define_class(
            NativeClass::new(class, Some("Ljava/io/OutputStream;"))
                .method("write", "(I)V", move |runtime, args| {
                    runtime.write_console(error, &[int(args, 1) as u8]);
                    Ok(None)
                })
                .method("write", "([BII)V", move |runtime, args| {
                    let bytes = match reference(args, 1).map(|array| runtime.array(array)) {
                        Some(Some(ArrayData::Byte(bytes))) => bytes.clone(),
                        _ => return Err(runtime.throw(NULL_POINTER_EXCEPTION, "write(null)")),
                    };
                    let (offset, count) = (int(args, 2), int(args, 3));
                    let end = offset.saturating_add(count);
                    if offset < 0 || count < 0 || end as usize > bytes.len() {
                        let message =
                            format!("length={}; offset={offset}; count={count}", bytes.len());
                        return Err(runtime.throw(ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
                    }
                    let bytes: Vec<u8> = bytes[offset as usize..end as usize]
                        .iter()
                        .map(|&b| b as u8)
                        .collect();
                    runtime.write_console(error, &bytes);
                    Ok(None)
                }),
        )?;
    }

    let system = runtime.define_class(
        NativeClass::new("Ljava/lang/System;", Some(OBJECT))
            // 끝낼 때 마무리 메서드를 부르라는 말: 메아리는 finalize를 부르지 않는다.
            .static_method("runFinalizersOnExit", "(Z)V", |_, _| Ok(None))
            .static_method("runFinalization", "()V", |_, _| Ok(None))
            .static_method(
                "arraycopy",
                "(Ljava/lang/Object;ILjava/lang/Object;II)V",
                |runtime, args| {
                    let (from, to) = (reference(args, 0), reference(args, 2));
                    crate::strings::array_copy(
                        runtime,
                        from,
                        int(args, 1),
                        to,
                        int(args, 3),
                        int(args, 4),
                    )?;
                    Ok(None)
                },
            )
            .with(|mut class| {
                // AOSP의 자바 코드는 배열 타입별로 나뉜 안쪽 메서드를 부른다.
                for kind in ["Z", "B", "C", "S", "I", "J", "F", "D"] {
                    class = class.static_method(
                        "arraycopy",
                        &format!("([{kind}I[{kind}II)V"),
                        |runtime, args| {
                            let (from, to) = (reference(args, 0), reference(args, 2));
                            crate::strings::array_copy(
                                runtime,
                                from,
                                int(args, 1),
                                to,
                                int(args, 3),
                                int(args, 4),
                            )?;
                            Ok(None)
                        },
                    );
                }
                class
            })
            // 표준 출력·표준 오류. System이 처음 쓰일 때 만든다.
            .static_method("<clinit>", "()V", |runtime, _| {
                let system = runtime.find_class("Ljava/lang/System;")?;
                for (name, class) in [("out", CONSOLE_OUT), ("err", CONSOLE_ERR)] {
                    let stream = runtime.find_class(class)?;
                    let stream = runtime.new_object(stream)?;
                    let print_stream = runtime.find_class("Ljava/io/PrintStream;")?;
                    let printer = runtime.new_object(print_stream)?;
                    let key = "<init>(Ljava/io/OutputStream;Z)V";
                    let Some(init) = runtime.find_method(print_stream, key) else {
                        return Err(ErrorKind::MethodNotFound(format!("PrintStream.{key}")).into());
                    };
                    runtime.invoke(init, &[printer.into(), stream.into(), Value::Int(1)])?;
                    let field = format!("{name}:Ljava/io/PrintStream;");
                    if let Some((owner, slot)) = runtime.find_static_field(system, &field) {
                        runtime.set_static_field(owner, slot, printer.into());
                    }
                }
                Ok(None)
            })
            .static_method("lineSeparator", "()Ljava/lang/String;", |runtime, _| {
                Ok(Some(runtime.intern_string("\n")?.into()))
            })
            // 환경 변수. 앱에는 이 컴퓨터의 환경 변수를 보여 주지 않는다.
            .static_method(
                "getenv",
                "(Ljava/lang/String;)Ljava/lang/String;",
                |_, _| Ok(Some(Value::NULL)),
            )
            // 시스템 속성. 없는 것은 자바처럼 null(또는 주어진 기본값)이다.
            .static_method(
                "getProperty",
                "(Ljava/lang/String;)Ljava/lang/String;",
                |runtime, args| {
                    let key = reference(args, 0).and_then(|key| runtime.string_value(key));
                    match key.and_then(|key| runtime.property(&key).map(str::to_string)) {
                        Some(value) => Ok(Some(runtime.new_string(&value)?.into())),
                        None => Ok(Some(Value::NULL)),
                    }
                },
            )
            .static_method(
                "getProperty",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                |runtime, args| {
                    let key = reference(args, 0).and_then(|key| runtime.string_value(key));
                    match key.and_then(|key| runtime.property(&key).map(str::to_string)) {
                        Some(value) => Ok(Some(runtime.new_string(&value)?.into())),
                        None => Ok(Some(args[1])),
                    }
                },
            )
            // 지금은 수집할 수 없다 (이 부품을 부른 자바 코드가 돌고 있다). 다음 조용한
            // 때에 하도록 적어 둔다.
            // 보안 관리자는 없다 (안드로이드에도 없다).
            .static_method(
                "getSecurityManager",
                "()Ljava/lang/SecurityManager;",
                |_, _| Ok(Some(Value::NULL)),
            )
            .static_method("gc", "()V", |runtime, _| {
                runtime.heap.request_collection();
                Ok(None)
            })
            .static_method("identityHashCode", "(Ljava/lang/Object;)I", |_, args| {
                Ok(Some(Value::Int(
                    reference(args, 0).map_or(0, identity_hash),
                )))
            })
            // 시간은 런타임의 시계로 잰다 (테스트에서는 손으로 돌리는 시계일 수 있다).
            .static_method("currentTimeMillis", "()J", |runtime, _| {
                Ok(Some(Value::Long(runtime.wall_millis())))
            })
            .static_method("nanoTime", "()J", |runtime, _| {
                Ok(Some(Value::Long(runtime.now_nanos() as i64)))
            }),
    )?;
    for name in ["out", "err"] {
        runtime.add_static_field(
            system,
            &format!("{name}:Ljava/io/PrintStream;"),
            Value::NULL,
        );
    }

    runtime.define_class(
        NativeClass::new(ENUM, Some(OBJECT))
            .implements(COMPARABLE)
            .implements(SERIALIZABLE)
            // enum 클래스의 값들 (EnumMap 등이 쓴다).
            .static_method(
                "getSharedConstants",
                "(Ljava/lang/Class;)[Ljava/lang/Enum;",
                |runtime, args| {
                    Ok(Some(Value::Ref(enum_constants(
                        runtime,
                        reference(args, 0),
                    )?)))
                },
            )
            .static_method(
                "valueOf",
                "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
                |runtime, args| {
                    let Some(wanted) = reference(args, 1).and_then(|n| runtime.string_value(n))
                    else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "name == null"));
                    };
                    let Some(constants) = enum_constants(runtime, reference(args, 0))? else {
                        return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "enum이 아닙니다"));
                    };
                    let values = match runtime.array(constants) {
                        Some(crate::ArrayData::Ref(values)) => values.clone(),
                        _ => Vec::new(),
                    };
                    for value in values.into_iter().flatten() {
                        let name = enum_data(runtime, value)?.0;
                        if name.and_then(|n| runtime.string_value(n)).as_deref() == Some(&wanted) {
                            return Ok(Some(value.into()));
                        }
                    }
                    let message = format!("{wanted} is not a constant in the enum");
                    Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, &message))
                },
            )
            .method("compareTo", "(Ljava/lang/Enum;)I", enum_compare)
            .method("compareTo", "(Ljava/lang/Object;)I", enum_compare)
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

/// System.out과 System.err의 바탕이 되는 출력 스트림 클래스 (메아리 것).
const CONSOLE_OUT: &str = "Ldev/meari/runtime/ConsoleOut;";
const CONSOLE_ERR: &str = "Ldev/meari/runtime/ConsoleErr;";

/// `java.lang.Class` 객체가 나타내는 클래스.
pub(crate) fn class_of_mirror(runtime: &Runtime, mirror: ObjRef) -> Result<crate::ClassId> {
    match runtime.object(mirror).native {
        Native::Class(class) => Ok(class),
        _ => Err(ErrorKind::InvalidCode("Class가 아닌 객체를 Class로 썼습니다".into()).into()),
    }
}

/// `Enum.compareTo`: 선언된 순서의 차이.
fn enum_compare(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let Some(other) = reference(args, 1) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Enum.compareTo(null)"));
    };
    let (mine, theirs) = (
        enum_data(runtime, this(args))?.1,
        enum_data(runtime, other)?.1,
    );
    Ok(Some(Value::Int(mine - theirs)))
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
pub(crate) fn object_text(runtime: &mut Runtime, object: Option<ObjRef>) -> Result<Vec<u16>> {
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
pub(crate) fn real_text(shortest: String, value: f64) -> String {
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

pub(crate) fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// 객체마다 다른 해시값. 핸들 번호를 그대로 쓴다.
pub(crate) fn identity_hash(object: ObjRef) -> i32 {
    object.0.get() as i32
}

pub(crate) fn string_units(runtime: &Runtime, object: ObjRef) -> Result<&[u16]> {
    runtime.string_units(object).ok_or_else(|| {
        ErrorKind::InvalidCode("문자열이 아닌 객체를 문자열로 썼습니다".into()).into()
    })
}

pub(crate) fn builder(runtime: &mut Runtime, object: ObjRef) -> Result<&mut Vec<u16>> {
    match &mut runtime.object_mut(object).native {
        Native::StringBuilder(units) => Ok(units),
        _ => Err(
            ErrorKind::InvalidCode("생성자를 거치지 않은 StringBuilder를 썼습니다".into()).into(),
        ),
    }
}

/// `this`의 끝에 글자들을 붙이고 `this`를 돌려준다.
pub(crate) fn append(runtime: &mut Runtime, args: &[Value], text: &[u16]) -> Result<Option<Value>> {
    builder(runtime, this(args))?.extend_from_slice(text);
    Ok(Some(args[0]))
}

/// ThreadLocal에서 한 스레드의 값을 바꾼다. `None`이면 지운다.
fn set_thread_local(
    runtime: &mut Runtime,
    local: ObjRef,
    thread: usize,
    value: Option<Option<ObjRef>>,
) {
    if let Native::ThreadLocal(values) = &mut runtime.object_mut(local).native {
        values.retain(|(owner, _)| *owner != thread);
        if let Some(value) = value {
            values.push((thread, value));
        }
    }
}

/// `java.lang.reflect.Array`에 배열이 아닌 것을 줬다.
fn not_an_array(runtime: &mut Runtime, object: Option<ObjRef>) -> crate::Error {
    match object {
        None => runtime.throw(NULL_POINTER_EXCEPTION, "array == null"),
        Some(_) => runtime.throw("Ljava/lang/IllegalArgumentException;", "Not an array"),
    }
}

/// enum 클래스의 값들: 컴파일러가 만들어 둔 `values()`를 부른다. enum이 아니면 없다.
fn enum_constants(runtime: &mut Runtime, class: Option<ObjRef>) -> Result<Option<ObjRef>> {
    let Some(class) = class else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "enumType == null"));
    };
    let class = class_of_mirror(runtime, class)?;
    let enum_class = runtime.find_class("Ljava/lang/Enum;")?;
    if class == enum_class || !runtime.is_subclass(class, enum_class) {
        return Ok(None);
    }
    let descriptor = runtime.class(class).descriptor.clone();
    let key = format!("values()[{descriptor}");
    match runtime.call(&descriptor, &key, &[])? {
        Some(Value::Ref(values)) => Ok(values),
        _ => Ok(None),
    }
}
