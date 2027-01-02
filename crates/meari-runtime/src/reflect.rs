//! 이름으로 메서드를 찾아 부르기 (리플렉션)의 작은 부분.
//!
//! `Class.getMethod`로 public 메서드를 찾고 `Method.invoke`로 부른다. 필드는
//! `Class.getDeclaredFields` 등으로 찾아 `Field`(자바로 쓴 클래스)로 읽고 쓴다. 생성자,
//! 어노테이션 등 나머지는 아직 없다.

use crate::java::{ILLEGAL_ARGUMENT_EXCEPTION, NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{reference, this};
use meari_dex::access;

use crate::{
    ArrayData, ClassId, ErrorKind, MethodId, Native, NativeClass, ObjRef, Result, Runtime, Value,
};

pub const METHOD: &str = "Ljava/lang/reflect/Method;";
const FIELD: &str = "Ljava/lang/reflect/Field;";
const NO_SUCH_METHOD_EXCEPTION: &str = "Ljava/lang/NoSuchMethodException;";
const INVOCATION_TARGET_EXCEPTION: &str = "Ljava/lang/reflect/InvocationTargetException;";

/// 기본 타입 하나를 객체로 싸고 푸는 방법: (타입 글자, 싸는 클래스, 푸는 메서드).
const BOXES: &[(&str, &str, &str)] = &[
    ("Z", "Ljava/lang/Boolean;", "booleanValue"),
    ("B", "Ljava/lang/Byte;", "byteValue"),
    ("C", "Ljava/lang/Character;", "charValue"),
    ("S", "Ljava/lang/Short;", "shortValue"),
    ("I", "Ljava/lang/Integer;", "intValue"),
    ("J", "Ljava/lang/Long;", "longValue"),
    ("F", "Ljava/lang/Float;", "floatValue"),
    ("D", "Ljava/lang/Double;", "doubleValue"),
];

pub(crate) fn mirror_class(runtime: &Runtime, mirror: ObjRef) -> Option<ClassId> {
    match runtime.object(mirror).native {
        Native::Class(class) => Some(class),
        _ => None,
    }
}

fn method_of(runtime: &Runtime, object: ObjRef) -> Result<MethodId> {
    match runtime.object(object).native {
        Native::Method(method) => Ok(method),
        _ => Err(ErrorKind::InvalidCode("Method가 아닌 객체를 Method로 썼습니다".into()).into()),
    }
}

/// 클래스와 그 부모·인터페이스에서 이름과 매개변수(`(…)` 부분)가 맞는 public 메서드를 찾는다.
fn find_public(runtime: &Runtime, class: ClassId, name: &str, params: &str) -> Option<MethodId> {
    let mut pending = vec![class];
    let mut seen = Vec::new();
    while let Some(id) = pending.pop() {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let info = runtime.class(id);
        let prefix = format!("{name}{params}");
        let mut found: Vec<(&String, MethodId)> = info
            .methods
            .iter()
            .filter(|(key, &method)| {
                key.starts_with(&prefix)
                    && runtime.method(method).access_flags & access::PUBLIC != 0
            })
            .map(|(key, &method)| (key, method))
            .collect();
        // 반환 타입만 다른 것이 여럿이면(다리 메서드) 항상 같은 것을 고른다.
        found.sort_by_key(|&(key, _)| key);
        if let Some(&(_, method)) = found.first() {
            return Some(method);
        }
        // 부모를 인터페이스보다 먼저 본다 (스택이라 나중에 넣은 것이 먼저 나온다).
        pending.extend(info.interfaces.iter().rev());
        pending.extend(info.superclass);
    }
    None
}

/// 메서드 설명(`(ILjava/lang/String;)V`)을 매개변수 타입들과 반환 타입으로 나눈다.
fn split_descriptor(descriptor: &str) -> (Vec<&str>, &str) {
    let (params, ret) = descriptor
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(')'))
        .unwrap_or(("", "V"));
    let mut types = Vec::new();
    let bytes = params.as_bytes();
    let mut start = 0;
    while start < bytes.len() {
        let mut end = start;
        while end < bytes.len() && bytes[end] == b'[' {
            end += 1;
        }
        if end < bytes.len() && bytes[end] == b'L' {
            end = params[end..]
                .find(';')
                .map_or(bytes.len() - 1, |at| end + at);
        }
        end = (end + 1).min(bytes.len());
        types.push(&params[start..end]);
        start = end;
    }
    (types, ret)
}

fn get_method(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let Some(class) = mirror_class(runtime, this(args)) else {
        return Err(ErrorKind::InvalidCode("Class가 아닌 객체를 Class로 썼습니다".into()).into());
    };
    let Some(name) = reference(args, 1).and_then(|name| runtime.string_value(name)) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "name == null"));
    };
    // 매개변수 타입들을 설명 글자로 바꾼다. null이면 매개변수가 없는 것이다.
    let mut params = String::from("(");
    if let Some(types) = reference(args, 2) {
        let elements = match runtime.array(types) {
            Some(ArrayData::Ref(elements)) => elements.clone(),
            _ => Vec::new(),
        };
        for element in elements {
            match element.and_then(|mirror| mirror_class(runtime, mirror)) {
                Some(class) => params.push_str(&runtime.class(class).descriptor),
                None => return Err(runtime.throw(NULL_POINTER_EXCEPTION, "parameterType == null")),
            }
        }
    }
    params.push(')');
    let found = match name.as_str() {
        "<init>" | "<clinit>" => None,
        _ => find_public(runtime, class, &name, &params),
    };
    let Some(method) = found else {
        let what = format!(
            "{}.{name}{params}",
            crate::runtime::binary_name(&runtime.class(class).descriptor)
        );
        return Err(runtime.throw(NO_SUCH_METHOD_EXCEPTION, &what));
    };
    let mirror_class = runtime.find_class(METHOD)?;
    let object = runtime.new_object(mirror_class)?;
    runtime.object_mut(object).native = Native::Method(method);
    Ok(Some(object.into()))
}

fn invoke(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let method = method_of(runtime, this(args))?;
    let info = runtime.method(method);
    let (is_static, declaring) = (info.is_static(), info.class);
    let (name, descriptor) = (info.name.clone(), info.descriptor.clone());
    let (types, ret) = split_descriptor(&descriptor);

    let mut call_args = Vec::with_capacity(types.len() + 1);
    let mut target = method;
    if !is_static {
        let Some(receiver) = reference(args, 1) else {
            return Err(runtime.throw(NULL_POINTER_EXCEPTION, "receiver == null"));
        };
        let class = runtime.class_of(receiver);
        if !runtime.is_subclass(class, declaring) {
            return Err(runtime.throw(
                ILLEGAL_ARGUMENT_EXCEPTION,
                "객체가 이 메서드의 클래스가 아닙니다",
            ));
        }
        // 받는 객체의 클래스가 재정의했으면 그것을 부른다.
        let key = format!("{name}{descriptor}");
        target = runtime.find_virtual(class, &key).unwrap_or(method);
        call_args.push(Value::Ref(Some(receiver)));
    }
    let given = match reference(args, 2).and_then(|array| runtime.array(array)) {
        Some(ArrayData::Ref(elements)) => elements.clone(),
        _ => Vec::new(),
    };
    if given.len() != types.len() {
        return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "인자의 개수가 맞지 않습니다"));
    }
    for (&kind, value) in types.iter().zip(given) {
        match BOXES.iter().find(|(letter, ..)| *letter == kind) {
            // 기본 타입 자리에는 싸인 객체가 온다. 풀어서 넘긴다.
            Some(&(letter, boxed, unbox)) => {
                let wrapper = runtime.find_class(boxed)?;
                let Some(value) = value.filter(|&v| runtime.class_of(v) == wrapper) else {
                    return Err(
                        runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "인자의 타입이 맞지 않습니다")
                    );
                };
                let plain = runtime.call_virtual(value, &format!("{unbox}(){letter}"), &[])?;
                call_args.push(plain.unwrap_or(Value::Int(0)));
            }
            None => {
                if let Some(object) = value {
                    let wanted = runtime.find_class(kind)?;
                    let actual = runtime.class_of(object);
                    if !runtime.is_subclass(actual, wanted) {
                        return Err(runtime
                            .throw(ILLEGAL_ARGUMENT_EXCEPTION, "인자의 타입이 맞지 않습니다"));
                    }
                }
                call_args.push(Value::Ref(value));
            }
        }
    }

    let result = match runtime.invoke(target, &call_args) {
        Ok(result) => result,
        // 부른 메서드가 던진 예외는 InvocationTargetException에 싸서 던진다.
        Err(error) => {
            let ErrorKind::Exception { object, .. } = error.kind else {
                return Err(error);
            };
            let class = runtime.find_class(INVOCATION_TARGET_EXCEPTION)?;
            let wrapper = runtime.new_object(class)?;
            runtime.object_mut(wrapper).native = Native::Throwable {
                message: None,
                cause: Some(object),
            };
            return Err(runtime.exception(wrapper));
        }
    };
    // 기본 타입 결과는 객체로 싸서 돌려준다. void면 null.
    match (result, BOXES.iter().find(|(letter, ..)| *letter == ret)) {
        (Some(value), Some(&(letter, boxed, _))) => {
            runtime.call(boxed, &format!("valueOf({letter}){boxed}"), &[value])
        }
        (Some(value), None) => Ok(Some(value)),
        (None, _) => Ok(Some(Value::NULL)),
    }
}

/// `java.lang.Class`에 다는 메서드.
pub(crate) fn class_methods(class: NativeClass) -> NativeClass {
    class
        .method(
            "getMethod",
            "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
            get_method,
        )
        .method(
            "getDeclaredFields",
            "()[Ljava/lang/reflect/Field;",
            |runtime, args| fields_of(runtime, args, false),
        )
        .method(
            "getFields",
            "()[Ljava/lang/reflect/Field;",
            |runtime, args| fields_of(runtime, args, true),
        )
        .method(
            "getDeclaredField",
            "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
            |runtime, args| field_named(runtime, args, false),
        )
        .method(
            "getField",
            "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
            |runtime, args| field_named(runtime, args, true),
        )
}

/// 클래스에 선언된 필드들: (이름, 타입, static인가). 선언된 차례대로 (인스턴스 필드 먼저).
fn declared_fields(runtime: &Runtime, class: ClassId) -> Vec<(String, String, bool)> {
    let info = runtime.class(class);
    let mut all = Vec::new();
    for (table, is_static) in [(&info.fields, false), (&info.static_fields, true)] {
        let mut listed: Vec<(&String, &usize)> = table.iter().collect();
        listed.sort_by_key(|&(key, slot)| (*slot, key.clone()));
        for (key, _) in listed {
            if let Some((name, kind)) = key.split_once(':') {
                all.push((name.to_string(), kind.to_string(), is_static));
            }
        }
    }
    all
}

/// 클래스의 필드들과, `inherited`이면 부모·인터페이스의 것까지. (선언한 클래스와 함께.)
fn listed_fields(
    runtime: &Runtime,
    class: ClassId,
    inherited: bool,
) -> Vec<(ClassId, String, String, bool)> {
    let mut all = Vec::new();
    let mut pending = vec![class];
    let mut seen = Vec::new();
    while let Some(current) = pending.pop() {
        if seen.contains(&current) {
            continue;
        }
        seen.push(current);
        for (name, kind, is_static) in declared_fields(runtime, current) {
            all.push((current, name, kind, is_static));
        }
        if inherited {
            let info = runtime.class(current);
            pending.extend(info.interfaces.iter().copied());
            pending.extend(info.superclass);
        }
    }
    all
}

fn new_field(
    runtime: &mut Runtime,
    (class, name, kind, is_static): (ClassId, String, String, bool),
) -> Result<ObjRef> {
    let mirror = runtime.class_object(class)?;
    let field_class = runtime.find_class(FIELD)?;
    let object = runtime.new_object(field_class)?;
    let name = runtime.new_string(&name)?;
    // 이름 객체는 아직 어디에도 걸려 있지 않다: 이 사이에 자바 코드가 돌지 않는 한 괜찮다
    // (생성자는 필드에 담기만 한다).
    let kind = runtime.new_string(&kind)?;
    runtime.call(
        FIELD,
        "<init>(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/String;Z)V",
        &[
            object.into(),
            mirror.into(),
            name.into(),
            kind.into(),
            Value::Int(is_static as i32),
        ],
    )?;
    Ok(object)
}

fn fields_of(runtime: &mut Runtime, args: &[Value], inherited: bool) -> Result<Option<Value>> {
    let Some(class) = mirror_class(runtime, this(args)) else {
        return Err(ErrorKind::InvalidCode("Class가 아닌 객체를 Class로 썼습니다".into()).into());
    };
    let listed = listed_fields(runtime, class, inherited);
    let array_class = runtime.find_class("[Ljava/lang/reflect/Field;")?;
    let array = runtime.new_array(array_class, listed.len() as i32)?;
    // 배열은 이 함수가 돌려줄 때까지 어디에도 걸려 있지 않지만, 수집은 조용한 때에만 돈다.
    for (index, field) in listed.into_iter().enumerate() {
        let object = new_field(runtime, field)?;
        if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
            slots[index] = Some(object);
        }
    }
    Ok(Some(array.into()))
}

fn field_named(runtime: &mut Runtime, args: &[Value], inherited: bool) -> Result<Option<Value>> {
    let Some(class) = mirror_class(runtime, this(args)) else {
        return Err(ErrorKind::InvalidCode("Class가 아닌 객체를 Class로 썼습니다".into()).into());
    };
    let Some(name) = reference(args, 1).and_then(|name| runtime.string_value(name)) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "name == null"));
    };
    let found = listed_fields(runtime, class, inherited)
        .into_iter()
        .find(|(_, field, ..)| *field == name);
    match found {
        Some(field) => Ok(Some(new_field(runtime, field)?.into())),
        None => Err(runtime.throw("Ljava/lang/NoSuchFieldException;", &name)),
    }
}

/// `Field` 객체가 가리키는 곳: (선언한 클래스, `이름:타입`, 타입, static인가).
pub(crate) fn field_target(
    runtime: &mut Runtime,
    field: ObjRef,
) -> Result<(ClassId, String, String, bool)> {
    let text = |runtime: &Runtime, key: &str| -> Result<String> {
        Ok(match runtime.get_field(field, key)? {
            Value::Ref(Some(string)) => runtime.string_value(string).unwrap_or_default(),
            _ => String::new(),
        })
    };
    let name = text(runtime, "name:Ljava/lang/String;")?;
    let kind = text(runtime, "descriptor:Ljava/lang/String;")?;
    let is_static = matches!(runtime.get_field(field, "isStatic:Z")?, Value::Int(1));
    let class = match runtime.get_field(field, "declaringClass:Ljava/lang/Class;")? {
        Value::Ref(Some(mirror)) => mirror_class(runtime, mirror),
        _ => None,
    };
    let Some(class) = class else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "Field"));
    };
    Ok((class, format!("{name}:{kind}"), kind, is_static))
}

/// 필드의 인스턴스 쪽 자리를 찾는다: 받는 객체가 그 클래스의 것이어야 한다.
fn instance_slot(
    runtime: &mut Runtime,
    target: Option<ObjRef>,
    class: ClassId,
    key: &str,
) -> Result<(ObjRef, usize)> {
    let Some(target) = target else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "receiver == null"));
    };
    if !runtime.is_subclass(runtime.class_of(target), class) {
        return Err(runtime.throw(
            ILLEGAL_ARGUMENT_EXCEPTION,
            "객체가 이 필드의 클래스가 아닙니다",
        ));
    }
    match runtime.class(class).fields.get(key) {
        Some(&slot) => Ok((target, slot)),
        None => Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, key)),
    }
}

fn register_field(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        FIELD,
        "nGet",
        "(Ljava/lang/Object;)Ljava/lang/Object;",
        |runtime, args| {
            let (class, key, kind, is_static) = field_target(runtime, this(args))?;
            let value = if is_static {
                runtime.ensure_initialized(class)?;
                match runtime.class(class).static_fields.get(&key) {
                    Some(&slot) => runtime.static_field(class, slot),
                    None => return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, &key)),
                }
            } else {
                let (target, slot) = instance_slot(runtime, reference(args, 1), class, &key)?;
                runtime.object(target).fields[slot]
            };
            // 기본 타입 값은 객체로 싸서 돌려준다.
            match BOXES.iter().find(|(letter, ..)| *letter == kind) {
                Some(&(letter, boxed, _)) => {
                    runtime.call(boxed, &format!("valueOf({letter}){boxed}"), &[value])
                }
                None => Ok(Some(value)),
            }
        },
    );
    runtime.register_intrinsic(
        FIELD,
        "nSet",
        "(Ljava/lang/Object;Ljava/lang/Object;)V",
        |runtime, args| {
            let (class, key, kind, is_static) = field_target(runtime, this(args))?;
            let given = reference(args, 2);
            let value = match BOXES.iter().find(|(letter, ..)| *letter == kind) {
                Some(&(letter, boxed, unbox)) => {
                    let wrapper = runtime.find_class(boxed)?;
                    let Some(given) = given.filter(|&v| runtime.class_of(v) == wrapper) else {
                        return Err(
                            runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "값의 타입이 맞지 않습니다")
                        );
                    };
                    runtime
                        .call_virtual(given, &format!("{unbox}(){letter}"), &[])?
                        .unwrap_or(Value::Int(0))
                }
                None => {
                    if let Some(object) = given {
                        let wanted = runtime.find_class(&kind)?;
                        if !runtime.is_subclass(runtime.class_of(object), wanted) {
                            return Err(runtime
                                .throw(ILLEGAL_ARGUMENT_EXCEPTION, "값의 타입이 맞지 않습니다"));
                        }
                    }
                    Value::Ref(given)
                }
            };
            if is_static {
                runtime.ensure_initialized(class)?;
                match runtime.class(class).static_fields.get(&key) {
                    Some(&slot) => runtime.set_static_field(class, slot, value),
                    None => return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, &key)),
                }
            } else {
                let (target, slot) = instance_slot(runtime, reference(args, 1), class, &key)?;
                runtime.object_mut(target).fields[slot] = value;
            }
            Ok(None)
        },
    );
    // 접근 표시 (`Modifier`의 값들). 런타임이 Rust로 구현한 클래스의 필드는 public(과 static)이라고만 안다.
    runtime.register_intrinsic(FIELD, "nModifiers", "()I", |runtime, args| {
        let (class, key, _, is_static) = field_target(runtime, this(args))?;
        let flags = match runtime.class(class).field_flags.get(&key) {
            // 자바의 Modifier가 아는 것만 남긴다 (합성·enum 표시는 뺀다).
            Some(&flags) => (flags & 0xdf) as i32,
            None if is_static => 9,
            None => 1,
        };
        Ok(Some(Value::Int(flags)))
    });
    runtime.register_intrinsic(FIELD, "nType", "()Ljava/lang/Class;", |runtime, args| {
        let (_, _, kind, _) = field_target(runtime, this(args))?;
        // 기본 타입은 싸는 클래스의 TYPE이 그 타입이다.
        match BOXES.iter().find(|(letter, ..)| *letter == kind) {
            Some(&(_, boxed, _)) => {
                let class = runtime.find_class(boxed)?;
                runtime.ensure_initialized(class)?;
                let found = runtime.find_static_field(class, "TYPE:Ljava/lang/Class;");
                Ok(Some(match found {
                    Some((owner, slot)) => runtime.static_field(owner, slot),
                    None => Value::NULL,
                }))
            }
            None => {
                let class = runtime.find_class(&kind)?;
                Ok(Some(runtime.class_object(class)?.into()))
            }
        }
    });
}

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    register_field(runtime);
    runtime.define_class(
        NativeClass::new(METHOD, Some(OBJECT))
            .method(
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
                invoke,
            )
            .method("getName", "()Ljava/lang/String;", |runtime, args| {
                let method = method_of(runtime, this(args))?;
                let name = runtime.method(method).name.clone();
                Ok(Some(runtime.new_string(&name)?.into()))
            })
            .method(
                "getDeclaringClass",
                "()Ljava/lang/Class;",
                |runtime, args| {
                    let method = method_of(runtime, this(args))?;
                    let class = runtime.method(method).class;
                    Ok(Some(runtime.class_object(class)?.into()))
                },
            ),
    )?;
    Ok(())
}
