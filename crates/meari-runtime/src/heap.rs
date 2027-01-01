use std::num::NonZeroU32;

use crate::android::{ActivityData, ViewData};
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
}

/// 객체들이 사는 곳. 객체는 번호(핸들)로 가리킨다.
/// 아직 쓰레기 수집이 없어서 만든 객체는 계속 남는다.
#[derive(Default)]
pub(crate) struct Heap {
    objects: Vec<Object>,
}

impl Heap {
    pub(crate) fn alloc(&mut self, object: Object) -> ObjRef {
        self.objects.push(object);
        let handle = u32::try_from(self.objects.len()).expect("힙 객체 수가 u32를 넘었습니다");
        ObjRef(NonZeroU32::new(handle).expect("객체를 넣은 직후라 0이 아니다"))
    }

    // 핸들은 alloc만 만들고 객체는 지워지지 않으므로 항상 유효하다.
    pub(crate) fn get(&self, object: ObjRef) -> &Object {
        &self.objects[object.0.get() as usize - 1]
    }

    pub(crate) fn get_mut(&mut self, object: ObjRef) -> &mut Object {
        &mut self.objects[object.0.get() as usize - 1]
    }
}
