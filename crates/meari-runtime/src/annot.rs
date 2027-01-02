//! 주석(annotation)을 자바에 내주기와, 동적 대리 객체(`java.lang.reflect.Proxy`)의 밑.
//!
//! 주석은 DEX에 적힌 그대로를 자바 객체로 옮겨 주기만 한다 (`dev.meari.runtime.Annotations`의
//! 네이티브 메서드들). 그것을 주석 인터페이스를 구현한 객체로 만드는 일, 제네릭 서명을 푸는
//! 일은 자바 쪽이 한다. 주석 객체 자신이 대리 객체다.
//!
//! 대리 객체의 클래스는 실행 중에 만든다: 인터페이스들의 메서드마다, 받은 인자를 `Object[]`로
//! 싸서 `InvocationHandler.invoke`로 넘기는 본문을 단다.

use std::rc::Rc;

use meari_dex::annotations::{Annotation, AnnotationValue};

use crate::class::LoadedDex;
use crate::java::{class_of_mirror, ILLEGAL_ARGUMENT_EXCEPTION, NULL_POINTER_EXCEPTION};
use crate::native::reference;
use crate::reflect::{method_mirror, method_of, split_descriptor, BOXES};
use crate::{ArrayData, ClassId, MethodId, NativeClass, ObjRef, Result, Runtime, Value};

const ANNOTATIONS: &str = "Ldev/meari/runtime/Annotations;";
const PROXY: &str = "Ljava/lang/reflect/Proxy;";
const OBJECT_ARRAY: &str = "[Ljava/lang/Object;";
const HANDLER_FIELD: &str = "h:Ljava/lang/reflect/InvocationHandler;";
const HANDLER_INVOKE: &str =
    "invoke(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;";

/// `Object[]`를 만들어 채운다.
fn object_array(runtime: &mut Runtime, items: Vec<Option<ObjRef>>) -> Result<ObjRef> {
    let class = runtime.find_class(OBJECT_ARRAY)?;
    let array = runtime.new_array(class, items.len() as i32)?;
    if let Some(ArrayData::Ref(slots)) = runtime.array_mut(array) {
        slots.copy_from_slice(&items);
    }
    Ok(array)
}

/// 기본 타입 값을 객체로 싼다 (`letter`는 타입 글자).
fn boxed(runtime: &mut Runtime, letter: &str, value: Value) -> Result<Option<ObjRef>> {
    let Some(&(_, class, _)) = BOXES.iter().find(|(l, ..)| *l == letter) else {
        return Ok(None);
    };
    match runtime.call(class, &format!("valueOf({letter}){class}"), &[value])? {
        Some(Value::Ref(object)) => Ok(object),
        _ => Ok(None),
    }
}

/// 이름으로 클래스의 `Class` 객체를 얻는다. 없는 클래스면 `None` (주석이 가리키는 클래스가 앱에
/// 들어 있지 않은 일은 흔하다).
fn class_mirror(runtime: &mut Runtime, descriptor: &str) -> Result<Option<ObjRef>> {
    let Some(class) = runtime.lookup_class(descriptor) else {
        return Ok(None);
    };
    Ok(Some(runtime.class_object(class)?))
}

/// 주석에 적힌 값 하나를 자바 객체로 옮긴다.
fn value_object(
    runtime: &mut Runtime,
    loaded: &Rc<LoadedDex>,
    value: &AnnotationValue,
) -> Result<Option<ObjRef>> {
    let dex = &loaded.dex;
    Ok(match value {
        AnnotationValue::Byte(v) => boxed(runtime, "B", Value::Int(*v as i32))?,
        AnnotationValue::Short(v) => boxed(runtime, "S", Value::Int(*v as i32))?,
        AnnotationValue::Char(v) => boxed(runtime, "C", Value::Int(*v as i32))?,
        AnnotationValue::Int(v) => boxed(runtime, "I", Value::Int(*v))?,
        AnnotationValue::Long(v) => boxed(runtime, "J", Value::Long(*v))?,
        AnnotationValue::Float(v) => boxed(runtime, "F", Value::Float(*v))?,
        AnnotationValue::Double(v) => boxed(runtime, "D", Value::Double(*v))?,
        AnnotationValue::Boolean(v) => boxed(runtime, "Z", Value::Int(*v as i32))?,
        AnnotationValue::String(index) => {
            let text = dex.string(*index).unwrap_or_default().to_string();
            Some(runtime.new_string(&text)?)
        }
        AnnotationValue::Type(index) => {
            let descriptor = dex.type_descriptor(*index).unwrap_or_default().to_string();
            class_mirror(runtime, &descriptor)?
        }
        // enum 상수: 그 클래스의 static 필드에 든 객체.
        AnnotationValue::Enum(index) => {
            let Some(field) = dex.fields().get(*index as usize) else {
                return Ok(None);
            };
            let owner = dex.type_descriptor(field.class).unwrap_or_default();
            let key = format!(
                "{}:{}",
                dex.string(field.name).unwrap_or_default(),
                dex.type_descriptor(field.type_).unwrap_or_default()
            );
            let Some(class) = runtime.lookup_class(owner) else {
                return Ok(None);
            };
            runtime.ensure_initialized(class)?;
            match runtime.find_static_field(class, &key) {
                Some((owner, slot)) => match runtime.static_field(owner, slot) {
                    Value::Ref(object) => object,
                    _ => None,
                },
                None => None,
            }
        }
        // 메서드 (이 클래스를 감싼 메서드 등): 찾으면 Method 객체.
        AnnotationValue::Method(index) => {
            let Some(id) = dex.methods().get(*index as usize) else {
                return Ok(None);
            };
            let owner = dex.type_descriptor(id.class).unwrap_or_default();
            let key = format!(
                "{}{}",
                dex.string(id.name).unwrap_or_default(),
                dex.proto_descriptor(id.proto).unwrap_or_default()
            );
            let Some(class) = runtime.lookup_class(owner) else {
                return Ok(None);
            };
            match runtime.class(class).methods.get(&key).copied() {
                Some(method) => Some(method_mirror(runtime, method)?),
                None => None,
            }
        }
        AnnotationValue::Array(items) => {
            let mut objects = Vec::with_capacity(items.len());
            for item in items {
                objects.push(value_object(runtime, loaded, item)?);
            }
            Some(object_array(runtime, objects)?)
        }
        AnnotationValue::Annotation(inner) => raw(runtime, loaded, inner)?,
        AnnotationValue::Field(_) | AnnotationValue::Null | AnnotationValue::Other => None,
    })
}

/// 주석 하나를 자바 쪽의 `Annotations.Raw`로 옮긴다. 주석의 타입이 없는 클래스면 `None`.
fn raw(
    runtime: &mut Runtime,
    loaded: &Rc<LoadedDex>,
    annotation: &Annotation,
) -> Result<Option<ObjRef>> {
    let dex = &loaded.dex;
    let descriptor = dex
        .type_descriptor(annotation.type_)
        .unwrap_or_default()
        .to_string();
    // 런타임만 보는 주석(`dalvik.annotation.*`)은 클래스가 없어도 이름으로 알아본다.
    let type_mirror = class_mirror(runtime, &descriptor)?;
    let type_name = runtime.new_string(&crate::runtime::binary_name(&descriptor))?;
    let mut names = Vec::with_capacity(annotation.elements.len());
    let mut values = Vec::with_capacity(annotation.elements.len());
    for (name, value) in &annotation.elements {
        let name = dex.string(*name).unwrap_or_default().to_string();
        names.push(Some(runtime.new_string(&name)?));
        values.push(value_object(runtime, loaded, value)?);
    }
    let names = object_array(runtime, names)?;
    let values = object_array(runtime, values)?;
    let made = runtime.call(
        ANNOTATIONS,
        "raw(Ljava/lang/String;Ljava/lang/Class;I[Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        &[
            type_name.into(),
            Value::Ref(type_mirror),
            Value::Int(annotation.visibility as i32),
            names.into(),
            values.into(),
        ],
    )?;
    Ok(match made {
        Some(Value::Ref(object)) => object,
        _ => None,
    })
}

/// 주석 묶음을 `Object[]`(원소는 `Annotations.Raw`)로.
fn raw_set(
    runtime: &mut Runtime,
    loaded: &Rc<LoadedDex>,
    annotations: &[Annotation],
) -> Result<ObjRef> {
    let mut found = Vec::with_capacity(annotations.len());
    for annotation in annotations {
        if let Some(object) = raw(runtime, loaded, annotation)? {
            found.push(Some(object));
        }
    }
    object_array(runtime, found)
}

fn empty(runtime: &mut Runtime) -> Result<Option<Value>> {
    Ok(Some(object_array(runtime, Vec::new())?.into()))
}

/// 메서드가 DEX에서 몇 번인지 (주석 목록은 메서드를 번호로 가리킨다).
fn same_method(loaded: &LoadedDex, index: u32, name: &str, descriptor: &str) -> bool {
    let dex = &loaded.dex;
    dex.methods().get(index as usize).is_some_and(|id| {
        dex.string(id.name) == Some(name)
            && dex.proto_descriptor(id.proto).as_deref() == Some(descriptor)
    })
}

fn of_class(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let Some(mirror) = reference(args, 0) else {
        return empty(runtime);
    };
    let class = class_of_mirror(runtime, mirror)?;
    let Some((loaded, index)) = runtime.class(class).source.clone() else {
        return empty(runtime);
    };
    let set = loaded.dex.classes()[index].annotations.class.clone();
    Ok(Some(raw_set(runtime, &loaded, &set)?.into()))
}

/// 메서드(또는 생성자) 객체가 가리키는 메서드와 그 클래스의 DEX.
fn method_source(
    runtime: &Runtime,
    mirror: Option<ObjRef>,
) -> Result<Option<(Rc<LoadedDex>, usize, MethodId)>> {
    let Some(mirror) = mirror else {
        return Ok(None);
    };
    let method = method_of(runtime, mirror)?;
    let class = runtime.method(method).class;
    Ok(runtime
        .class(class)
        .source
        .clone()
        .map(|(loaded, index)| (loaded, index, method)))
}

fn of_method(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let Some((loaded, index, method)) = method_source(runtime, reference(args, 0))? else {
        return empty(runtime);
    };
    let info = runtime.method(method);
    let set = loaded.dex.classes()[index]
        .annotations
        .methods
        .iter()
        .find(|(id, _)| same_method(&loaded, *id, &info.name, &info.descriptor))
        .map(|(_, set)| set.clone());
    match set {
        Some(set) => Ok(Some(raw_set(runtime, &loaded, &set)?.into())),
        None => empty(runtime),
    }
}

/// 매개변수마다의 주석: `Object[]`의 `Object[]`. 주석이 하나도 없으면 빈 배열.
fn of_parameters(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let Some((loaded, index, method)) = method_source(runtime, reference(args, 0))? else {
        return empty(runtime);
    };
    let info = runtime.method(method);
    let sets = loaded.dex.classes()[index]
        .annotations
        .parameters
        .iter()
        .find(|(id, _)| same_method(&loaded, *id, &info.name, &info.descriptor))
        .map(|(_, sets)| sets.clone());
    let Some(sets) = sets else {
        return empty(runtime);
    };
    let mut found = Vec::with_capacity(sets.len());
    for set in &sets {
        found.push(Some(raw_set(runtime, &loaded, set)?));
    }
    Ok(Some(object_array(runtime, found)?.into()))
}

fn of_field(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let (Some(mirror), Some(name)) = (reference(args, 0), reference(args, 1)) else {
        return empty(runtime);
    };
    let class = class_of_mirror(runtime, mirror)?;
    let name = runtime.string_value(name).unwrap_or_default();
    let Some((loaded, index)) = runtime.class(class).source.clone() else {
        return empty(runtime);
    };
    let dex = &loaded.dex;
    let set = dex.classes()[index]
        .annotations
        .fields
        .iter()
        .find(|(id, _)| {
            dex.fields()
                .get(*id as usize)
                .is_some_and(|field| dex.string(field.name) == Some(name.as_str()))
        })
        .map(|(_, set)| set.clone());
    match set {
        Some(set) => Ok(Some(raw_set(runtime, &loaded, &set)?.into())),
        None => empty(runtime),
    }
}

/// 대리 객체의 메서드 하나: 인자를 싸서 `InvocationHandler.invoke`로 넘기고 결과를 푼다.
fn forward(runtime: &mut Runtime, target: MethodId, args: &[Value]) -> Result<Option<Value>> {
    let Some(Value::Ref(Some(proxy))) = args.first().copied() else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "proxy == null"));
    };
    let Value::Ref(Some(handler)) = runtime.get_field(proxy, HANDLER_FIELD)? else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "InvocationHandler == null"));
    };
    let descriptor = runtime.method(target).descriptor.clone();
    let (types, ret) = split_descriptor(&descriptor);
    let mirror = method_mirror(runtime, target)?;
    // 인자가 없으면 자바에서처럼 null을 넘긴다.
    let packed = if types.is_empty() {
        None
    } else {
        let mut objects = Vec::with_capacity(types.len());
        for (kind, value) in types.iter().zip(&args[1..]) {
            objects.push(match value {
                Value::Ref(object) => *object,
                plain => boxed(runtime, kind, *plain)?,
            });
        }
        Some(object_array(runtime, objects)?)
    };
    let result = runtime.call_virtual(
        handler,
        HANDLER_INVOKE,
        &[proxy.into(), mirror.into(), Value::Ref(packed)],
    )?;
    let result = match result {
        Some(Value::Ref(object)) => object,
        _ => None,
    };
    if ret == "V" {
        return Ok(None);
    }
    match BOXES.iter().find(|(letter, ..)| *letter == ret) {
        Some(&(letter, _, unbox)) => {
            let Some(result) = result else {
                return Err(runtime.throw(
                    NULL_POINTER_EXCEPTION,
                    "대리 객체의 메서드가 기본 타입을 돌려줘야 하는데 null을 받았습니다",
                ));
            };
            // 숫자는 종류가 달라도(Integer를 long 자리에 등) 자바와 달리 받아 준다.
            runtime.call_virtual(result, &format!("{unbox}(){letter}"), &[])
        }
        None => Ok(Some(Value::Ref(result))),
    }
}

/// 인터페이스와 그 부모 인터페이스들의 메서드를 모은다 (같은 이름·모양은 처음 것만).
fn collect(runtime: &Runtime, interface: ClassId, found: &mut Vec<(String, MethodId)>, depth: u32) {
    if depth > 64 {
        return;
    }
    let class = runtime.class(interface);
    let mut own: Vec<(&String, MethodId)> = class.methods.iter().map(|(k, &m)| (k, m)).collect();
    own.sort_by(|a, b| a.0.cmp(b.0));
    for (key, method) in own {
        let info = runtime.method(method);
        if info.is_static() || info.name.starts_with('<') {
            continue;
        }
        if !found.iter().any(|(seen, _)| seen == key) {
            found.push((key.clone(), method));
        }
    }
    for &parent in &class.interfaces {
        collect(runtime, parent, found, depth + 1);
    }
}

/// `Proxy.define(이름, 인터페이스들)`: 대리 객체의 클래스를 만든다.
fn define_proxy(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let name = reference(args, 0)
        .and_then(|name| runtime.string_value(name))
        .unwrap_or_default();
    let interfaces = match reference(args, 1).and_then(|array| runtime.array(array)) {
        Some(ArrayData::Ref(items)) => items.clone(),
        _ => Vec::new(),
    };
    let mut definition = NativeClass::new(&format!("L{};", name.replace('.', "/")), Some(PROXY));
    definition.access_flags |= meari_dex::access::FINAL;
    let mut methods = Vec::new();
    for interface in interfaces {
        let Some(interface) = interface else {
            return Err(runtime.throw(NULL_POINTER_EXCEPTION, "interface == null"));
        };
        let class = class_of_mirror(runtime, interface)?;
        if runtime.class(class).access_flags & meari_dex::access::INTERFACE == 0 {
            let name = crate::runtime::binary_name(&runtime.class(class).descriptor);
            return Err(runtime.throw(
                ILLEGAL_ARGUMENT_EXCEPTION,
                &format!("{name} is not an interface"),
            ));
        }
        definition = definition.implements(&runtime.class(class).descriptor.clone());
        collect(runtime, class, &mut methods, 0);
    }
    // Object의 세 메서드도 자바에서처럼 대리인에게 넘긴다.
    let object = runtime.find_class("Ljava/lang/Object;")?;
    for key in [
        "equals(Ljava/lang/Object;)Z",
        "hashCode()I",
        "toString()Ljava/lang/String;",
    ] {
        if let Some(&method) = runtime.class(object).methods.get(key) {
            if !methods.iter().any(|(seen, _)| seen == key) {
                methods.push((key.to_string(), method));
            }
        }
    }
    for (_, target) in methods {
        let info = runtime.method(target);
        let (name, descriptor) = (info.name.clone(), info.descriptor.clone());
        definition = definition.method(&name, &descriptor, move |runtime, args| {
            forward(runtime, target, args)
        });
    }
    let class = runtime.define_class(definition)?;
    Ok(Some(runtime.class_object(class)?.into()))
}

/// 자바로 쓴 리플렉션의 나머지를 `Class`·`Method`·`Constructor`에 덧붙인다.
pub(crate) fn graft(runtime: &mut Runtime) -> Result<()> {
    runtime.graft("Ljava/lang/Class;", "Ldev/meari/runtime/ClassMore;")?;
    runtime.graft(crate::reflect::METHOD, "Ldev/meari/runtime/MethodMore;")?;
    runtime.graft(
        "Ljava/lang/reflect/Constructor;",
        "Ldev/meari/runtime/ConstructorMore;",
    )
}

pub(crate) fn register(runtime: &mut Runtime) {
    const RAW: &str = "[Ljava/lang/Object;";
    runtime.register_intrinsic(
        ANNOTATIONS,
        "ofClass",
        &format!("(Ljava/lang/Class;){RAW}"),
        of_class,
    );
    runtime.register_intrinsic(
        ANNOTATIONS,
        "ofMethod",
        &format!("(Ljava/lang/Object;){RAW}"),
        of_method,
    );
    runtime.register_intrinsic(
        ANNOTATIONS,
        "ofParameters",
        &format!("(Ljava/lang/Object;){RAW}"),
        of_parameters,
    );
    runtime.register_intrinsic(
        ANNOTATIONS,
        "ofField",
        &format!("(Ljava/lang/Class;Ljava/lang/String;){RAW}"),
        of_field,
    );
    runtime.register_intrinsic(
        PROXY,
        "define",
        "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/Class;",
        define_proxy,
    );
    // 생성자를 부르지 않고 그 클래스의 객체를 만든다 (대리 객체에는 생성자가 없다).
    runtime.register_intrinsic(
        PROXY,
        "allocate",
        "(Ljava/lang/Class;)Ljava/lang/Object;",
        |runtime, args| {
            let Some(mirror) = reference(args, 0) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "class == null"));
            };
            let class = class_of_mirror(runtime, mirror)?;
            Ok(Some(runtime.new_object(class)?.into()))
        },
    );
}
