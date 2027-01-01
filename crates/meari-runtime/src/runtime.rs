use std::collections::HashMap;
use std::rc::Rc;

use meari_dex::{access, Dex};

use crate::class::{parse_method_descriptor, LoadedDex};
use crate::exec::{Executor, Interpreter};
use crate::heap::Heap;
use crate::{
    java, Body, Class, ClassId, Error, ErrorKind, Kind, Method, MethodId, Native, NativeClass,
    ObjRef, Object, Result, Value,
};

/// 메서드 호출이 이보다 깊어지면 오류로 멈춘다. 해석기는 자바 호출마다 Rust 스택을
/// 쓰므로, Rust 스택이 넘치기 전에 막아야 한다.
const MAX_CALL_DEPTH: usize = 256;
/// 상위 클래스를 따라 올라가며 준비하는 깊이의 한도.
const MAX_LINK_DEPTH: usize = 1024;

/// 실행 중인 앱 하나의 세계: 클래스, 객체, 메서드 호출.
pub struct Runtime {
    classes: Vec<Class>,
    methods: Vec<Method>,
    by_descriptor: HashMap<String, ClassId>,
    /// DEX에 있지만 아직 쓰인 적이 없어 준비하지 않은 클래스들.
    pending: HashMap<String, (Rc<LoadedDex>, usize)>,
    heap: Heap,
    /// 문자열 상수는 내용이 같으면 같은 객체여야 한다.
    interned: HashMap<String, ObjRef>,
    executor: Rc<dyn Executor>,
    call_depth: usize,
    link_depth: usize,
    /// 화면을 다시 그려야 하는 변화가 있었는가.
    redraw_requested: bool,
}

impl Runtime {
    /// 해석기를 실행기로 쓰는 런타임을 만든다.
    pub fn new() -> Result<Runtime> {
        Self::with_executor(Rc::new(Interpreter))
    }

    pub fn with_executor(executor: Rc<dyn Executor>) -> Result<Runtime> {
        let mut runtime = Runtime {
            classes: Vec::new(),
            methods: Vec::new(),
            by_descriptor: HashMap::new(),
            pending: HashMap::new(),
            heap: Heap::default(),
            interned: HashMap::new(),
            executor,
            call_depth: 0,
            link_depth: 0,
            redraw_requested: false,
        };
        java::register(&mut runtime)?;
        Ok(runtime)
    }

    // ---- 클래스 ----

    /// DEX의 클래스들을 등록한다. 각 클래스는 처음 쓰일 때 준비된다.
    pub fn load_dex(&mut self, dex: Dex) -> Result<()> {
        let loaded = Rc::new(LoadedDex::new(dex)?);
        for (index, class) in loaded.dex.classes().iter().enumerate() {
            let descriptor = loaded.dex.type_descriptor(class.class).unwrap_or_default();
            if self.by_descriptor.contains_key(descriptor) || self.pending.contains_key(descriptor)
            {
                return Err(ErrorKind::Unsupported(format!(
                    "같은 이름의 클래스가 이미 있습니다: {descriptor}"
                ))
                .into());
            }
            self.pending
                .insert(descriptor.to_string(), (loaded.clone(), index));
        }
        Ok(())
    }

    /// 런타임이 직접 구현하는 클래스를 등록한다. 상위 클래스와 인터페이스는 먼저
    /// 등록되어 있어야 한다.
    pub fn define_class(&mut self, definition: NativeClass) -> Result<ClassId> {
        if self.by_descriptor.contains_key(&definition.descriptor) {
            return Err(ErrorKind::Unsupported(format!(
                "같은 이름의 클래스가 이미 있습니다: {}",
                definition.descriptor
            ))
            .into());
        }
        let superclass = match &definition.superclass {
            Some(descriptor) => Some(self.find_class(descriptor)?),
            None => None,
        };
        let interfaces = definition
            .interfaces
            .iter()
            .map(|descriptor| self.find_class(descriptor))
            .collect::<Result<Vec<_>>>()?;

        let id = ClassId(self.classes.len() as u32);
        let mut methods = HashMap::new();
        for method in definition.methods {
            let (params, ret) = parse_method_descriptor(&method.descriptor)?;
            let key = format!("{}{}", method.name, method.descriptor);
            methods.insert(key, MethodId(self.methods.len() as u32));
            self.methods.push(Method {
                class: id,
                name: method.name,
                descriptor: method.descriptor,
                access_flags: method.access_flags,
                params,
                ret,
                body: method.body.map_or(Body::None, Body::Native),
            });
        }
        let field_defaults = superclass
            .map(|s| self.class(s).field_defaults.clone())
            .unwrap_or_default();
        self.by_descriptor.insert(definition.descriptor.clone(), id);
        self.classes.push(Class {
            descriptor: definition.descriptor,
            superclass,
            interfaces,
            access_flags: definition.access_flags,
            methods,
            fields: HashMap::new(),
            field_defaults,
        });
        Ok(id)
    }

    /// 디스크립터로 클래스를 찾는다. DEX의 클래스라면 필요할 때 준비한다.
    pub fn find_class(&mut self, descriptor: &str) -> Result<ClassId> {
        if let Some(&id) = self.by_descriptor.get(descriptor) {
            return Ok(id);
        }
        let Some((dex, index)) = self.pending.remove(descriptor) else {
            return Err(ErrorKind::ClassNotFound(descriptor.to_string()).into());
        };
        if self.link_depth >= MAX_LINK_DEPTH {
            return Err(ErrorKind::InvalidCode("상위 클래스가 너무 깊게 이어집니다".into()).into());
        }
        self.link_depth += 1;
        let result = self.link(&dex, index);
        self.link_depth -= 1;
        if result.is_err() {
            // 다음에 다시 시도할 수 있게 돌려놓는다.
            self.pending.insert(descriptor.to_string(), (dex, index));
        }
        result.map_err(|e: Error| e.at(format!("{descriptor} 클래스를 준비하는 중")))
    }

    /// DEX의 클래스 하나를 쓸 수 있게 준비한다: 상위 클래스를 찾고, 필드 자리를
    /// 정하고, 메서드를 등록한다.
    fn link(&mut self, loaded: &Rc<LoadedDex>, index: usize) -> Result<ClassId> {
        let dex = &loaded.dex;
        let definition = &dex.classes()[index];
        let text = |i| dex.string(i).unwrap_or_default();
        let type_of = |i| dex.type_descriptor(i).unwrap_or_default();

        let superclass = match definition.superclass {
            Some(t) => Some(self.find_class(type_of(t))?),
            None => None,
        };
        let interfaces = definition
            .interfaces
            .iter()
            .map(|&t| self.find_class(type_of(t)))
            .collect::<Result<Vec<_>>>()?;

        let mut field_defaults = superclass
            .map(|s| self.class(s).field_defaults.clone())
            .unwrap_or_default();
        let mut fields = HashMap::new();
        for field in &definition.instance_fields {
            let id = &dex.fields()[field.field as usize];
            let kind = Kind::of(type_of(id.type_)).ok_or_else(|| {
                ErrorKind::InvalidCode(format!("필드 타입이 잘못되었습니다: {}", type_of(id.type_)))
            })?;
            fields.insert(
                format!("{}:{}", text(id.name), type_of(id.type_)),
                field_defaults.len(),
            );
            field_defaults.push(kind.default_value());
        }

        // 메서드는 클래스 준비가 실패하지 않는 것이 확인된 뒤에 등록한다.
        let mut new_methods = Vec::new();
        let class_id = ClassId(self.classes.len() as u32);
        for method in definition
            .direct_methods
            .iter()
            .chain(&definition.virtual_methods)
        {
            let id = &dex.methods()[method.method as usize];
            let name = text(id.name);
            if name == "<clinit>" {
                return Err(ErrorKind::Unsupported(format!(
                    "정적 초기화 블록(<clinit>): {}",
                    type_of(definition.class)
                ))
                .into());
            }
            let descriptor = dex.proto_descriptor(id.proto).unwrap_or_default();
            let (params, ret) = parse_method_descriptor(&descriptor)?;
            new_methods.push(Method {
                class: class_id,
                name: name.to_string(),
                descriptor,
                access_flags: method.access_flags,
                params,
                ret,
                body: match &method.code {
                    Some(code) => Body::Bytecode {
                        dex: loaded.clone(),
                        code: Rc::new(code.clone()),
                    },
                    None => Body::None,
                },
            });
        }

        let mut methods = HashMap::new();
        for method in new_methods {
            let key = format!("{}{}", method.name, method.descriptor);
            methods.insert(key, MethodId(self.methods.len() as u32));
            self.methods.push(method);
        }
        let descriptor = type_of(definition.class).to_string();
        self.by_descriptor.insert(descriptor.clone(), class_id);
        self.classes.push(Class {
            descriptor,
            superclass,
            interfaces,
            access_flags: definition.access_flags,
            methods,
            fields,
            field_defaults,
        });
        Ok(class_id)
    }

    pub fn class(&self, id: ClassId) -> &Class {
        &self.classes[id.0 as usize]
    }

    pub fn method(&self, id: MethodId) -> &Method {
        &self.methods[id.0 as usize]
    }

    /// 메서드를 `Lcls;->name(sig)ret` 꼴로 적는다.
    pub fn method_display(&self, id: MethodId) -> String {
        let method = self.method(id);
        format!(
            "{}->{}{}",
            self.class(method.class).descriptor,
            method.name,
            method.descriptor
        )
    }

    /// `class`와 그 상위 클래스들에서 메서드를 찾는다. `key`는 `name(sig)ret`.
    pub fn find_method(&self, class: ClassId, key: &str) -> Option<MethodId> {
        let mut current = Some(class);
        while let Some(id) = current {
            let class = self.class(id);
            if let Some(&method) = class.methods.get(key) {
                return Some(method);
            }
            current = class.superclass;
        }
        None
    }

    /// `class`와 그 상위 클래스들에서 인스턴스 필드의 자리를 찾는다. `key`는 `name:type`.
    pub fn find_field(&self, class: ClassId, key: &str) -> Option<usize> {
        let mut current = Some(class);
        while let Some(id) = current {
            let class = self.class(id);
            if let Some(&slot) = class.fields.get(key) {
                return Some(slot);
            }
            current = class.superclass;
        }
        None
    }

    /// `class`가 `of`이거나, `of`를 상속·구현하는가.
    pub fn is_subclass(&self, class: ClassId, of: ClassId) -> bool {
        if class == of {
            return true;
        }
        let class = self.class(class);
        class
            .superclass
            .into_iter()
            .chain(class.interfaces.iter().copied())
            .any(|parent| self.is_subclass(parent, of))
    }

    // ---- 객체 ----

    /// 필드가 모두 0/null인 새 객체를 만든다. 생성자는 부르지 않는다.
    pub fn new_object(&mut self, class: ClassId) -> Result<ObjRef> {
        let info = self.class(class);
        if info.access_flags & (access::ABSTRACT | access::INTERFACE) != 0 {
            return Err(ErrorKind::InvalidCode(format!(
                "추상 클래스나 인터페이스는 객체로 만들 수 없습니다: {}",
                info.descriptor
            ))
            .into());
        }
        let fields = info.field_defaults.clone();
        Ok(self.heap.alloc(Object {
            class,
            fields,
            native: Native::None,
        }))
    }

    pub fn object(&self, object: ObjRef) -> &Object {
        self.heap.get(object)
    }

    pub fn object_mut(&mut self, object: ObjRef) -> &mut Object {
        self.heap.get_mut(object)
    }

    pub fn class_of(&self, object: ObjRef) -> ClassId {
        self.object(object).class
    }

    /// 객체의 필드를 이름으로 읽는다. `key`는 `name:type`.
    pub fn get_field(&self, object: ObjRef, key: &str) -> Result<Value> {
        let class = self.class_of(object);
        let slot = self.find_field(class, key).ok_or_else(|| {
            ErrorKind::FieldNotFound(format!("{}->{key}", self.class(class).descriptor))
        })?;
        Ok(self.object(object).fields[slot])
    }

    /// 새 문자열 객체를 만든다.
    pub fn new_string(&mut self, text: &str) -> Result<ObjRef> {
        self.new_string_utf16(text.encode_utf16().collect())
    }

    /// UTF-16 단위들로 새 문자열 객체를 만든다.
    pub fn new_string_utf16(&mut self, units: Vec<u16>) -> Result<ObjRef> {
        let class = self.find_class(java::STRING)?;
        Ok(self.heap.alloc(Object {
            class,
            fields: Vec::new(),
            native: Native::String(units.into()),
        }))
    }

    /// 문자열 상수용: 내용이 같으면 항상 같은 객체를 돌려준다.
    pub fn intern_string(&mut self, text: &str) -> Result<ObjRef> {
        if let Some(&object) = self.interned.get(text) {
            return Ok(object);
        }
        let object = self.new_string(text)?;
        self.interned.insert(text.to_string(), object);
        Ok(object)
    }

    /// 문자열 객체의 내용을 UTF-16 단위로. 문자열이 아니면 `None`.
    pub fn string_units(&self, object: ObjRef) -> Option<&[u16]> {
        match &self.object(object).native {
            Native::String(units) => Some(units),
            _ => None,
        }
    }

    /// 문자열 객체의 내용. 문자열이 아니면 `None`.
    pub fn string_value(&self, object: ObjRef) -> Option<String> {
        self.string_units(object).map(String::from_utf16_lossy)
    }

    // ---- 화면 ----

    /// 화면에 보이는 것이 바뀌었음을 알린다 (안드로이드의 `invalidate`).
    pub fn request_redraw(&mut self) {
        self.redraw_requested = true;
    }

    /// 다시 그리기 요청이 있는가.
    pub fn redraw_requested(&self) -> bool {
        self.redraw_requested
    }

    /// 다시 그리기 요청이 있었는지 확인하고 지운다.
    pub fn take_redraw_request(&mut self) -> bool {
        std::mem::take(&mut self.redraw_requested)
    }

    // ---- 호출 ----

    /// 메서드를 부른다. 인스턴스 메서드면 `args[0]`이 `this`다.
    pub fn invoke(&mut self, method: MethodId, args: &[Value]) -> Result<Option<Value>> {
        let info = self.method(method);
        let receiver = usize::from(!info.is_static());
        let kinds_match = args.len() == info.params.len() + receiver
            && args[..receiver].iter().all(|v| matches!(v, Value::Ref(_)))
            && info
                .params
                .iter()
                .zip(&args[receiver..])
                .all(|(kind, &value)| kind.matches(value));
        if !kinds_match {
            return Err(ErrorKind::InvalidCode(format!(
                "{}에 넘긴 인자가 맞지 않습니다",
                self.method_display(method)
            ))
            .into());
        }
        if receiver == 1 && args[0] == Value::NULL {
            return Err(
                ErrorKind::NullPointer(format!("{} 호출", self.method_display(method))).into(),
            );
        }
        let ret = info.ret;
        let native = match &info.body {
            Body::Native(body) => Some(body.clone()),
            Body::Bytecode { .. } => None,
            Body::None => {
                let why = if info.access_flags & access::NATIVE != 0 {
                    "네이티브 코드(.so)로 구현된 메서드"
                } else {
                    "본문이 없는 추상 메서드 호출"
                };
                return Err(ErrorKind::Unsupported(format!(
                    "{why}: {}",
                    self.method_display(method)
                ))
                .into());
            }
        };

        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(ErrorKind::StackOverflow.into());
        }
        self.call_depth += 1;
        let result = match native {
            Some(body) => body(self, args),
            None => {
                let executor = self.executor.clone();
                executor.execute(self, method, args)
            }
        };
        self.call_depth -= 1;

        let value = result?;
        let ret_matches = match (ret, value) {
            (None, None) => true,
            (Some(kind), Some(value)) => kind.matches(value),
            _ => false,
        };
        if !ret_matches {
            return Err(ErrorKind::InvalidCode(format!(
                "{}의 반환값이 선언과 맞지 않습니다",
                self.method_display(method)
            ))
            .into());
        }
        Ok(value)
    }

    /// 클래스 이름과 메서드 키(`name(sig)ret`)로 찾아 부른다. 생성자와 static
    /// 메서드용.
    pub fn call(&mut self, class: &str, key: &str, args: &[Value]) -> Result<Option<Value>> {
        let class_id = self.find_class(class)?;
        let method = self
            .find_method(class_id, key)
            .ok_or_else(|| ErrorKind::MethodNotFound(format!("{class}->{key}")))?;
        self.invoke(method, args)
    }

    /// 객체의 실제 클래스에서 메서드를 찾아 부른다 (재정의된 메서드가 불린다).
    /// `args`에는 `this`를 넣지 않는다.
    pub fn call_virtual(
        &mut self,
        receiver: ObjRef,
        key: &str,
        args: &[Value],
    ) -> Result<Option<Value>> {
        let class = self.class_of(receiver);
        let method = self.find_method(class, key).ok_or_else(|| {
            ErrorKind::MethodNotFound(format!("{}->{key}", self.class(class).descriptor))
        })?;
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(receiver.into());
        all.extend_from_slice(args);
        self.invoke(method, &all)
    }
}
