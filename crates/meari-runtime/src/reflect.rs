//! 이름으로 메서드를 찾아 부르기 (리플렉션)의 작은 부분.
//!
//! `Class.getMethod`로 public 메서드를 찾고 `Method.invoke`로 부른다. 필드, 생성자,
//! 어노테이션 등 나머지는 아직 없다.

use crate::java::{ILLEGAL_ARGUMENT_EXCEPTION, NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{reference, this};
use meari_dex::access;

use crate::{
    ArrayData, ClassId, ErrorKind, MethodId, Native, NativeClass, ObjRef, Result, Runtime, Value,
};

pub const METHOD: &str = "Ljava/lang/reflect/Method;";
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

fn mirror_class(runtime: &Runtime, mirror: ObjRef) -> Option<ClassId> {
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
    class.method(
        "getMethod",
        "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        get_method,
    )
}

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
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
