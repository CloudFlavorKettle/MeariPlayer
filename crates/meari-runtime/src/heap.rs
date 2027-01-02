use std::num::NonZeroU32;

use crate::android::{ActivityData, Edit, Parent, ViewData, Widget};
use crate::{ClassId, ObjRef, Value};

/// 힙에 있는 객체 하나.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub class: ClassId,
    /// 인스턴스 필드 값들. 상위 클래스의 필드가 앞에 온다.
    pub fields: Vec<Value>,
    /// 런타임이 직접 구현하는 클래스의 내부 데이터.
    pub native: Native,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Native {
    None,
    /// `java.lang.String`의 내용. 자바와 같이 UTF-16 단위로 둔다.
    String(Box<[u16]>),
    /// `java.lang.StringBuilder`가 모으고 있는 글자들.
    StringBuilder(Vec<u16>),
    /// 배열의 원소들.
    Array(ArrayData),
    /// `java.lang.Throwable`과 그 하위 클래스의 상태.
    Throwable {
        /// 메시지 문자열 객체.
        message: Option<ObjRef>,
        cause: Option<ObjRef>,
    },
    /// `java.lang.Class` 객체가 나타내는 클래스.
    Class(ClassId),
    /// `java.lang.reflect.Method`가 가리키는 메서드.
    Method(crate::MethodId),
    /// `java.lang.ThreadLocal`이 담은 값들: (스레드 번호, 값). 값을 정한 스레드만 있다.
    ThreadLocal(Vec<(usize, Option<ObjRef>)>),
    /// `java.lang.Enum`의 이름과 순서.
    Enum {
        name: Option<ObjRef>,
        ordinal: i32,
    },
    /// `android.view.View`와 그 하위 클래스의 상태.
    View(Box<ViewData>),
    /// XML 화면의 요소 하나에 적힌 속성들 (`android.util.AttributeSet`).
    Attributes(std::rc::Rc<Vec<meari_apk::axml::Attribute>>),
    /// `android.graphics.Bitmap`이 쥔 그림.
    Pixmap(crate::android::graphics::SharedPixmap),
    /// `android.graphics.Canvas`의 상태.
    Canvas(Box<crate::android::graphics::CanvasState>),
    /// `android.graphics.Path`의 내용.
    Path(Box<crate::android::graphics::PathData>),
    /// `android.app.Activity`의 상태.
    Activity(ActivityData),
    /// `java.lang.ref.Reference`가 가리키는 객체. 수집은 이것을 따라가지 않고, 다른 데서 닿지
    /// 않는 객체이면 비운다 (약한 참조).
    Weak(Option<ObjRef>),
}

/// 배열의 내용. 원소 타입별로 따로 둔다.
#[derive(Debug, Clone, PartialEq)]
pub enum ArrayData {
    Boolean(Vec<u8>),
    Byte(Vec<i8>),
    Char(Vec<u16>),
    Short(Vec<i16>),
    Int(Vec<i32>),
    Long(Vec<i64>),
    Float(Vec<f32>),
    Double(Vec<f64>),
    Ref(Vec<Option<ObjRef>>),
}

impl ArrayData {
    pub fn len(&self) -> usize {
        match self {
            ArrayData::Boolean(v) => v.len(),
            ArrayData::Byte(v) => v.len(),
            ArrayData::Char(v) => v.len(),
            ArrayData::Short(v) => v.len(),
            ArrayData::Int(v) => v.len(),
            ArrayData::Long(v) => v.len(),
            ArrayData::Float(v) => v.len(),
            ArrayData::Double(v) => v.len(),
            ArrayData::Ref(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 원소들이 차지하는 바이트 수.
    fn byte_size(&self) -> usize {
        let each = match self {
            ArrayData::Boolean(_) | ArrayData::Byte(_) => 1,
            ArrayData::Char(_) | ArrayData::Short(_) => 2,
            ArrayData::Int(_) | ArrayData::Float(_) | ArrayData::Ref(_) => 4,
            ArrayData::Long(_) | ArrayData::Double(_) => 8,
        };
        self.len() * each
    }
}

impl Object {
    /// 이 객체가 쥐고 있는 다른 객체들을 하나씩 알려 준다 (쓰레기 수집의 표시 단계).
    pub(crate) fn trace(&self, visit: &mut dyn FnMut(ObjRef)) {
        for field in &self.fields {
            if let Value::Ref(Some(object)) = field {
                visit(*object);
            }
        }
        self.native.trace(visit);
    }

    /// 이 객체가 차지하는 메모리의 어림값(바이트). 언제 수집할지 정하는 데만 쓴다.
    fn size(&self) -> usize {
        let native = match &self.native {
            Native::String(units) => units.len() * 2,
            Native::StringBuilder(units) => units.capacity() * 2,
            Native::Array(data) => data.byte_size(),
            Native::ThreadLocal(values) => values.len() * 16,
            Native::Weak(_) => 8,
            Native::View(_) => 256,
            Native::Canvas(_) | Native::Path(_) => 128,
            // 그림은 여러 객체가 함께 쥘 수 있어 여기서 세지 않는다.
            Native::Pixmap(_) => 64,
            Native::None
            | Native::Throwable { .. }
            | Native::Class(_)
            | Native::Method(_)
            | Native::Enum { .. }
            | Native::Attributes(_)
            | Native::Activity(_) => 0,
        };
        std::mem::size_of::<Object>() + self.fields.len() * std::mem::size_of::<Value>() + native
    }
}

impl Native {
    /// 내부 데이터가 쥐고 있는 객체들을 알려 준다.
    ///
    /// 종류와 필드를 빠짐없이 적는다 (`..`을 쓰지 않는다): 객체를 쥐는 필드를 새로 만들고
    /// 여기에 적지 않으면 컴파일이 되지 않게 하려는 것이다. 빠뜨리면 쓰이고 있는 객체가
    /// 지워진다.
    fn trace(&self, visit: &mut dyn FnMut(ObjRef)) {
        let mut maybe = |object: &Option<ObjRef>| {
            if let Some(object) = object {
                visit(*object);
            }
        };
        match self {
            Native::None
            | Native::String(_)
            | Native::StringBuilder(_)
            | Native::Class(_)
            | Native::Method(_)
            | Native::Attributes(_)
            | Native::Pixmap(_)
            | Native::Canvas(_)
            | Native::Path(_)
            // 약한 참조는 가리키는 객체를 살려 두지 않는다.
            | Native::Weak(_) => {}
            Native::Array(data) => {
                if let ArrayData::Ref(elements) = data {
                    elements.iter().for_each(maybe);
                }
            }
            Native::Throwable { message, cause } => {
                maybe(message);
                maybe(cause);
            }
            Native::ThreadLocal(values) => {
                for (_thread, value) in values {
                    maybe(value);
                }
            }
            Native::Enum { name, ordinal: _ } => maybe(name),
            Native::View(view) => {
                let ViewData {
                    widget,
                    on_click,
                    parent,
                    frame: _,
                    measured: _,
                    id: _,
                    visibility: _,
                    enabled: _,
                    padding: _,
                    background: _,
                    layout: _,
                    custom_draw: _,
                    size_hook: _,
                    scroll_hook: _,
                    pan: _,
                    known_size: _,
                    surface: _,
                    picture: _,
                    context,
                    focusable: _,
                    on_touch,
                    touch_hook: _,
                    scroll: _,
                    slot: _,
                    click_method: _,
                    clickable: _,
                    tag,
                    keyed_tags,
                    min_size: _,
                    measure_hook: _,
                    shape: _,
                    pivot: _,
                    motion: _,
                    animation,
                    animator,
                    layout_hook: _,
                    measure_ask: _,
                    backdrop,
                    backdrop_picture: _,
                    on_long_click,
                    on_key,
                    layout_object,
                    click_hook: _,
                    observer,
                    table: _,
                    on_insets,
                    attached: _,
                } = &**view;
                maybe(observer);
                maybe(animator);
                maybe(animation);
                maybe(on_insets);
                maybe(tag);
                maybe(backdrop);
                maybe(on_long_click);
                maybe(on_key);
                maybe(layout_object);
                for (_, tagged) in keyed_tags {
                    maybe(&Some(*tagged));
                }
                maybe(on_click);
                maybe(context);
                maybe(on_touch);
                match parent {
                    Parent::View(parent) => maybe(&Some(*parent)),
                    Parent::None | Parent::Window => {}
                }
                match widget {
                    Widget::Plain => {}
                    Widget::Text {
                        text: _,
                        button: _,
                        size: _,
                        color: _,
                        gravity: _,
                        lines: _,
                        fixed: _,
                        edit,
                        spans: _,
                        source,
                    } => {
                        maybe(source);
                        if let Some(edit) = edit {
                            let Edit {
                                cursor: _,
                                hint: _,
                                input_type: _,
                                single_line: _,
                                max_length: _,
                                ime_action: _,
                                watchers,
                                on_action,
                                pending_tap: _,
                            } = &**edit;
                            watchers.iter().for_each(|watcher| maybe(&Some(*watcher)));
                            maybe(on_action);
                        }
                    }
                    Widget::Group {
                        kind: _,
                        gravity: _,
                        children,
                    } => children.iter().for_each(|child| maybe(&Some(*child))),
                }
            }
            Native::Activity(activity) => {
                let ActivityData {
                    content,
                    finishing: _,
                    window,
                    intent,
                    request: _,
                    result_code: _,
                    result_data,
                    saved_focus,
                    back_pressed: _,
                    window_focus: _,
                    unstarted: _,
                    menu,
                    dialogs,
                } = activity;
                for (_id, dialog) in dialogs {
                    maybe(&Some(*dialog));
                }
                maybe(menu);
                maybe(content);
                maybe(window);
                maybe(intent);
                maybe(result_data);
                maybe(saved_focus);
            }
        }
    }
}

/// 객체 저장소의 형편. [`crate::Runtime::memory`]가 돌려준다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Memory {
    /// 지금 저장소에 있는 객체 수 (쓰이지 않지만 아직 쓸어 내지 않은 것 포함).
    pub objects: usize,
    /// 그 객체들 크기의 어림값(바이트). 앱이 그린 그림의 점들은 세지 않는다.
    pub bytes: usize,
    /// 지금까지 쓰레기 수집을 한 횟수.
    pub collections: u64,
    /// 지금까지 쓸어 낸 객체 수.
    pub freed: u64,
}

/// 저장소의 자리 하나.
enum Slot {
    Live(Object),
    /// 쓸어 낸 자리. 새 객체가 다시 쓴다.
    Free,
}

/// 수집과 수집 사이에 새로 만들 수 있는 양의 하한: 객체 수와 바이트.
const MIN_OBJECTS_BETWEEN: usize = 50_000;
const MIN_BYTES_BETWEEN: usize = 8 << 20;

/// 객체들이 사는 곳. 객체는 번호(핸들)로 가리킨다.
///
/// 쓰이지 않는 객체는 쓰레기 수집([`crate::Runtime::collect_garbage`])이 쓸어 내고, 그
/// 자리(번호)는 새 객체가 다시 쓴다. 살아 있는 객체의 번호는 바뀌지 않는다.
#[derive(Default)]
pub(crate) struct Heap {
    slots: Vec<Slot>,
    /// 비어 있는 자리들의 번호(0부터).
    free: Vec<u32>,
    live: usize,
    bytes: usize,
    /// 마지막 수집 뒤에 새로 만든 양.
    new_objects: usize,
    new_bytes: usize,
    /// 마지막 수집에서 살아남은 양. 다음 수집의 때를 정한다.
    survivors: usize,
    survivor_bytes: usize,
    collections: u64,
    freed: u64,
    /// 검사용: 쓸어 낸 자리를 다시 쓰지 않는다. 지워진 객체를 누가 아직 가리키고
    /// 있으면(런타임의 잘못) 다른 객체로 잘못 읽히는 대신 그 자리에서 드러난다.
    pub(crate) quarantine: bool,
    /// 앱이 수집을 부탁했다 (`System.gc`).
    requested: bool,
}

impl Heap {
    pub(crate) fn alloc(&mut self, object: Object) -> ObjRef {
        let size = object.size();
        self.live += 1;
        self.bytes += size;
        self.new_objects += 1;
        self.new_bytes += size;
        let index = match self.free.pop() {
            Some(index) => {
                self.slots[index as usize] = Slot::Live(object);
                index
            }
            None => {
                self.slots.push(Slot::Live(object));
                u32::try_from(self.slots.len() - 1).expect("힙 객체 수가 u32를 넘었습니다")
            }
        };
        ObjRef(NonZeroU32::new(index + 1).expect("1을 더했으므로 0이 아니다"))
    }

    // 핸들은 alloc만 만들고, 쓰이는 객체는 쓸어 내지 않으므로 항상 살아 있는 자리를
    // 가리킨다. 아니라면 쓰레기 수집이 쓰이는 객체를 놓친 것이다 (런타임의 잘못).
    pub(crate) fn get(&self, object: ObjRef) -> &Object {
        match &self.slots[object.0.get() as usize - 1] {
            Slot::Live(object) => object,
            Slot::Free => panic!("쓸어 낸 객체(#{})를 읽으려 했습니다", object.0),
        }
    }

    pub(crate) fn get_mut(&mut self, object: ObjRef) -> &mut Object {
        match &mut self.slots[object.0.get() as usize - 1] {
            Slot::Live(object) => object,
            Slot::Free => panic!("쓸어 낸 객체(#{})를 고치려 했습니다", object.0),
        }
    }

    pub(crate) fn memory(&self) -> Memory {
        Memory {
            objects: self.live,
            bytes: self.bytes,
            collections: self.collections,
            freed: self.freed,
        }
    }

    /// 수집할 때가 되었는가: 마지막 수집 뒤에 새로 만든 것이 살아남았던 것만큼
    /// (적어도 정해진 하한만큼) 쌓였을 때.
    pub(crate) fn collection_due(&self) -> bool {
        self.requested
            || self.new_objects >= self.survivors.max(MIN_OBJECTS_BETWEEN)
            || self.new_bytes >= self.survivor_bytes.max(MIN_BYTES_BETWEEN)
    }

    /// 다음 기회에 수집하게 한다.
    pub(crate) fn request_collection(&mut self) {
        self.requested = true;
    }

    /// 살아 있는 객체들의 내부 데이터를 하나씩 고칠 수 있게 내준다.
    pub(crate) fn natives_mut(&mut self) -> impl Iterator<Item = &mut Native> {
        self.slots.iter_mut().filter_map(|slot| match slot {
            Slot::Live(object) => Some(&mut object.native),
            Slot::Free => None,
        })
    }

    /// `roots`에서 닿을 수 있는 객체에 모두 표시한다. 돌려주는 것은 자리마다의 표시.
    pub(crate) fn mark(&self, roots: Vec<ObjRef>) -> Marks {
        let mut marks = Marks(vec![false; self.slots.len()]);
        let mut pending = Vec::new();
        for root in roots {
            if marks.set(root) {
                pending.push(root);
            }
        }
        while let Some(object) = pending.pop() {
            self.get(object).trace(&mut |found| {
                if marks.set(found) {
                    pending.push(found);
                }
            });
        }
        marks
    }

    /// 살아남을 약한 참조 가운데 가리키는 객체가 표시되지 않은 것을 비운다. 비운 참조 객체들을
    /// 돌려준다. 표시한 뒤, 쓸어 내기 전에 부른다.
    pub(crate) fn clear_weak(&mut self, marks: &Marks) -> Vec<ObjRef> {
        let mut cleared = Vec::new();
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let Slot::Live(object) = slot else { continue };
            if !marks.0[index] {
                continue;
            }
            if let Native::Weak(referent) = &mut object.native {
                if referent.is_some_and(|referent| !marks.is_set(referent)) {
                    *referent = None;
                    if let Some(number) = std::num::NonZeroU32::new(index as u32 + 1) {
                        cleared.push(ObjRef(number));
                    }
                }
            }
        }
        cleared
    }

    /// 표시되지 않은 객체를 쓸어 낸다. 쓸어 낸 수를 돌려준다.
    pub(crate) fn sweep(&mut self, marks: &Marks) -> usize {
        let mut freed = 0;
        let mut bytes = 0;
        for (index, slot) in self.slots.iter_mut().enumerate() {
            match slot {
                Slot::Live(object) if marks.0[index] => bytes += object.size(),
                Slot::Live(_) => {
                    *slot = Slot::Free;
                    freed += 1;
                    if !self.quarantine {
                        self.free.push(index as u32);
                    }
                }
                Slot::Free => {}
            }
        }
        self.live -= freed;
        self.bytes = bytes;
        self.survivors = self.live;
        self.survivor_bytes = bytes;
        self.new_objects = 0;
        self.new_bytes = 0;
        self.requested = false;
        self.collections += 1;
        self.freed += freed as u64;
        freed
    }
}

/// 표시 단계의 결과: 자리마다 "닿을 수 있는가".
pub(crate) struct Marks(Vec<bool>);

impl Marks {
    /// 표시한다. 처음 표시한 것이면 `true`.
    fn set(&mut self, object: ObjRef) -> bool {
        let mark = &mut self.0[object.0.get() as usize - 1];
        !std::mem::replace(mark, true)
    }

    pub(crate) fn is_set(&self, object: ObjRef) -> bool {
        self.0[object.0.get() as usize - 1]
    }
}
