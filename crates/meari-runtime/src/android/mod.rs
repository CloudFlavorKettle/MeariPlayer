//! 안드로이드 API의 네이티브 구현.
//!
//! 테스트 앱에 필요한 것부터 최소한으로 채운다. 여기에 없는 클래스나 메서드를
//! 앱이 쓰면 `ClassNotFound`·`MethodNotFound` 오류에 이름이 담겨 나온다.
//!
//! 뷰의 상태([`ViewData`])는 자바 객체의 네이티브 데이터에 들어 있고, 배치와
//! 그리기는 [`ui`]가 맡는다.

pub(crate) mod db;
pub(crate) mod edit;
pub mod graphics;
mod html;
pub mod inflate;
pub mod parts;
pub mod screens;
mod shaped;
mod sound;
pub mod ui;
mod views;
mod xml;

use crate::canvas::{Rect, Size};
use crate::java::{ILLEGAL_STATE_EXCEPTION, NULL_POINTER_EXCEPTION, OBJECT};
use crate::native::{int, reference, this};
use crate::{ErrorKind, Native, NativeClass, ObjRef, Result, Runtime, Value};

pub const CONTEXT: &str = "Landroid/content/Context;";
pub const ACTIVITY: &str = "Landroid/app/Activity;";
pub const RESOURCES: &str = "Landroid/content/res/Resources;";
pub const RESOURCES_NOT_FOUND: &str = "Landroid/content/res/Resources$NotFoundException;";
pub const BUNDLE: &str = "Landroid/os/Bundle;";
pub const VIEW: &str = "Landroid/view/View;";
pub const ON_CLICK_LISTENER: &str = "Landroid/view/View$OnClickListener;";
pub const VIEW_GROUP: &str = "Landroid/view/ViewGroup;";
pub const LINEAR_LAYOUT: &str = "Landroid/widget/LinearLayout;";
pub const FRAME_LAYOUT: &str = "Landroid/widget/FrameLayout;";
pub const RELATIVE_LAYOUT: &str = "Landroid/widget/RelativeLayout;";
pub const SCROLL_VIEW: &str = "Landroid/widget/ScrollView;";
pub const HORIZONTAL_SCROLL_VIEW: &str = "Landroid/widget/HorizontalScrollView;";
pub const GRID_LAYOUT: &str = "Landroid/widget/GridLayout;";
pub const TABLE_LAYOUT: &str = "Landroid/widget/TableLayout;";
pub const TABLE_ROW: &str = "Landroid/widget/TableRow;";
pub const ATTRIBUTE_SET: &str = "Landroid/util/AttributeSet;";
pub const TEXT_VIEW: &str = "Landroid/widget/TextView;";
pub const BUTTON: &str = "Landroid/widget/Button;";
pub const EDIT_TEXT: &str = "Landroid/widget/EditText;";

/// `android.app.Activity`의 상태.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActivityData {
    /// `setContentView`로 지정한 화면의 뿌리 뷰.
    pub content: Option<ObjRef>,
    /// 앱이 `finish()`를 불렀다.
    pub finishing: bool,
    /// `getWindow()`가 내준 객체.
    pub window: Option<ObjRef>,
    /// 이 화면을 열 때 쓴 Intent (`getIntent`). 첫 화면은 없다.
    pub intent: Option<ObjRef>,
    /// `startActivityForResult`의 요청 번호. 결과를 바라지 않고 열었으면 음수.
    pub request: i32,
    /// `setResult`로 정한 결과.
    pub result_code: i32,
    pub result_data: Option<ObjRef>,
    /// 다른 화면에 가려지는 동안 기억해 두는 키보드 초점.
    pub saved_focus: Option<ObjRef>,
    /// 뒤로 가기 키를 이 화면의 기본 동작이 받아 두었다 (뗄 때 닫는다).
    pub back_pressed: bool,
    /// `showDialog(번호)`로 만들어 둔 대화 상자들: (번호, Dialog).
    pub dialogs: Vec<(i32, ObjRef)>,
    /// 옵션 메뉴 (`onCreateOptionsMenu`로 채운 것). 처음 열 때 만든다.
    pub menu: Option<ObjRef>,
    /// 이 화면이 입력을 받고 있다고 앱에 알려 두었다 (`onWindowFocusChanged(true)`).
    pub window_focus: bool,
    /// `onCreate` 안에서 스스로 닫혔다: 폰에서처럼 시작·보임·가려짐·멈춤 없이 바로 없어진다.
    pub unstarted: bool,
}

/// `android.view.View`의 상태.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewData {
    pub widget: Widget,
    /// `setOnClickListener`로 등록한 처리기.
    pub on_click: Option<ObjRef>,
    pub parent: Parent,
    /// 마지막 배치에서 정해진 창 안의 자리.
    pub frame: Rect,
    /// 마지막 측정에서 정해진 크기.
    pub measured: Size,
    /// `android:id`. 없으면 -1.
    pub id: i32,
    pub visibility: Visibility,
    pub enabled: bool,
    /// 안쪽 여백 (왼쪽, 위, 오른쪽, 아래). `None`이면 뷰 종류의 기본값.
    pub padding: Option<[i32; 4]>,
    /// 바탕색 (`0xAARRGGBB`).
    pub background: Option<u32>,
    /// 부모에게 바라는 크기와 자리. `None`이면 부모 종류의 기본값.
    pub layout: Option<LayoutParams>,
    /// 앱의 클래스가 `onDraw`를 재정의했는가 (자기 모습을 직접 그리는 뷰).
    pub custom_draw: bool,
    /// 앱의 클래스가 `onSizeChanged`를 재정의했는가.
    pub size_hook: bool,
    /// 앱의 클래스가 `computeScroll`을 재정의했는가 (그릴 때마다 부른다: 미는 움직임을 잇는다).
    pub scroll_hook: bool,
    /// 앱이 `scrollTo`로 내용을 민 만큼 (가로, 세로). 앱이 직접 놓는 자식들이 그만큼 옮겨진다.
    pub pan: (i32, i32),
    /// 마지막으로 뷰에 알려 준 크기.
    pub known_size: (i32, i32),
    /// SurfaceView의 그릴 곳.
    pub surface: Option<graphics::Surface>,
    /// `onDraw`가 마지막으로 그린 그림.
    pub picture: Option<graphics::SharedPixmap>,
    /// 뷰를 만들 때 받은 Context (보통 Activity).
    pub context: Option<ObjRef>,
    /// 키보드 입력을 받을 수 있는가 (`setFocusable`).
    pub focusable: bool,
    /// `setOnTouchListener`로 받은 것.
    pub on_touch: Option<ObjRef>,
    /// 앱의 클래스가 `onTouchEvent`를 재정의했다.
    pub touch_hook: bool,
    /// 클래스가 `performClick`을 재정의했다 (켜고 끄는 단추 등): 처리기가 없어도 누를 수
    /// 있고, 누르면 그 메서드를 부른다.
    pub click_hook: bool,
    /// ScrollView가 내용을 위로(가로로 미는 것은 왼쪽으로) 밀어 올린 만큼 (픽셀).
    pub scroll: i32,
    /// RelativeLayout 안에서 측정 때 정해진 자리 (부모의 안쪽 왼쪽 위 기준).
    pub slot: (i32, i32),
    /// XML의 `android:onClick`: 눌리면 부를, 화면(Activity)의 메서드 이름.
    pub click_method: Option<String>,
    /// 눌릴 수 있는가 (`setClickable`). 꺼 두면 클릭 처리기가 있어도 부르지 않는다.
    pub clickable: bool,
    /// 앱이 뷰에 달아 둔 꼬리표 (`setTag`).
    pub tag: Option<ObjRef>,
    /// 번호를 붙여 달아 둔 꼬리표들 (`setTag(int, Object)`).
    pub keyed_tags: Vec<(i32, ObjRef)>,
    /// 내용이 없어도 차지하는 크기 (`setMinimumWidth`·`setMinimumHeight`).
    pub min_size: (i32, i32),
    /// 앱의 클래스가 `onMeasure`를 재정의했다 (크기를 스스로 정하는 뷰).
    pub measure_hook: bool,
    /// 앱이 정한 모양 값: 비침(1이 다 보임), 옮긴 만큼(가로, 세로), 늘인 배수(가로, 세로),
    /// 돌린 각도(시계 방향). 그릴 때와 눌린 자리를 찾을 때 쓴다 (`ui::shape_of`).
    pub shape: [f32; 6],
    /// 늘이고 돌릴 때의 가운데 (뷰의 왼쪽 위에서 잰다). 없으면 뷰의 한가운데.
    pub pivot: Option<(f32, f32)>,
    /// 옛 방식의 움직임(`Animation`)이 지금 걸어 둔 것: 비침과, 뷰의 왼쪽 위를 원점으로 한
    /// 변환. 뷰의 자리와 모양 값은 그대로 두고 그릴 때만 덧입힌다.
    pub motion: Option<(f32, [f32; 6])>,
    /// 지금 이 뷰에서 돌고 있는(또는 맡겨 둔) 옛 방식의 움직임.
    pub animation: Option<ObjRef>,
    /// `animate()`가 내준 것. 뷰마다 하나다.
    pub animator: Option<ObjRef>,
    /// 앱의 클래스가 `onLayout`을 재정의했는가. 그러면 자리를 잡을 때마다 부른다.
    pub layout_hook: bool,
    /// 지금 돌고 있는 `onMeasure`가 알려 온 것.
    pub measure_ask: Option<MeasureAsk>,
    /// 바탕으로 그릴 것 (`Drawable`). 색 하나뿐인 바탕은 `background`에 둔다.
    pub backdrop: Option<ObjRef>,
    /// `backdrop`이 마지막으로 그린 그림.
    pub backdrop_picture: Option<graphics::SharedPixmap>,
    /// 길게 눌렸을 때 알릴 것 (`setOnLongClickListener`).
    pub on_long_click: Option<ObjRef>,
    /// 키가 눌렸을 때 먼저 알릴 것 (`setOnKeyListener`).
    pub on_key: Option<ObjRef>,
    /// 앱이 코드로 준 `LayoutParams` 객체. 있으면 `layout` 대신 이 객체의 값을 본다.
    pub layout_object: Option<ObjRef>,
    /// 이 뷰의 `ViewTreeObserver` (앱이 달라고 했을 때 만든다). 화면을 그릴 때마다 부른다.
    pub observer: Option<ObjRef>,
    /// 표(`TableLayout`)이거나 표의 줄(`TableRow`)이면 그 상태.
    pub table: Option<Box<Table>>,
    /// 창 가장자리를 알려 달라고 맡긴 것 (`setOnApplyWindowInsetsListener`).
    pub on_insets: Option<ObjRef>,
    /// 화면에 붙었다고 뷰에 알렸는가 (`onAttachedToWindow`). 떼어 낼 때 알리고 끈다.
    pub attached: bool,
}

/// 런타임과 자바로 쓴 부품이 뷰에 달아 두는 것들의 번호. 번호 붙인 꼬리표(`setTag(int, Object)`)의
/// 자리를 빌린다: 앱의 번호(`0x7f…`)나 안드로이드의 번호(`0x01…`)와 겹치지 않는다.
pub(crate) const TAG_TRANSFORMATION: i32 = 0x00AE_0002;
/// 자리가 바뀔 때 알릴 것들 (`addOnLayoutChangeListener`). 자바의 `ViewMore`가 만든다.
pub(crate) const TAG_LAYOUT_WATCH: i32 = 0x00AE_0003;
const VIEW_MORE: &str = "Landroid/view/ViewMore;";

/// 이 뷰 아래에서 아직 "화면에 붙었다"는 알림을 받지 못한 뷰들에 알린다 (`onAttachedToWindow`와
/// 맡겨 둔 `OnAttachStateChangeListener`). 화면을 재고 놓기 전에 부른다.
pub(crate) fn announce_attached(runtime: &mut Runtime, root: ObjRef) -> Result<()> {
    let mut fresh = Vec::new();
    let mut pending = vec![root];
    while let Some(object) = pending.pop() {
        let data = view_mut(runtime, object)?;
        if !data.attached {
            data.attached = true;
            fresh.push(object);
        }
        if let Widget::Group { children, .. } = &data.widget {
            pending.extend(children.iter().copied());
        }
        if fresh.len() > 100_000 {
            break;
        }
    }
    for object in fresh {
        runtime.call(
            VIEW_MORE,
            "attached(Landroid/view/View;)V",
            &[object.into()],
        )?;
    }
    Ok(())
}

/// 화면에서 떼어 낸 뷰와 그 아래의 뷰들에 알린다 (`onDetachedFromWindow`).
pub(crate) fn announce_detached(runtime: &mut Runtime, root: ObjRef) -> Result<()> {
    let mut gone = Vec::new();
    let mut pending = vec![root];
    while let Some(object) = pending.pop() {
        let Ok(data) = view_mut(runtime, object) else {
            continue;
        };
        if data.attached {
            data.attached = false;
            gone.push(object);
        }
        if let Widget::Group { children, .. } = &data.widget {
            pending.extend(children.iter().copied());
        }
    }
    for object in gone {
        runtime.call(
            VIEW_MORE,
            "detached(Landroid/view/View;)V",
            &[object.into()],
        )?;
    }
    Ok(())
}

/// 뷰에 달아 둔 것을 번호로 찾는다.
pub(crate) fn extra(runtime: &Runtime, object: ObjRef, key: i32) -> Result<Option<ObjRef>> {
    Ok(view(runtime, object)?
        .keyed_tags
        .iter()
        .find(|(other, _)| *other == key)
        .map(|(_, value)| *value))
}

/// 뷰에 번호를 붙여 달아 둔다. `None`이면 뗀다.
pub(crate) fn set_extra(
    runtime: &mut Runtime,
    object: ObjRef,
    key: i32,
    value: Option<ObjRef>,
) -> Result<()> {
    let tags = &mut view_mut(runtime, object)?.keyed_tags;
    tags.retain(|(other, _)| *other != key);
    if let Some(value) = value {
        tags.push((key, value));
    }
    Ok(())
}

/// `View.VISIBLE`(0), `INVISIBLE`(4), `GONE`(8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Visible,
    /// 보이지 않지만 자리는 차지한다.
    Invisible,
    /// 보이지 않고 자리도 차지하지 않는다.
    Gone,
}

/// 가로나 세로 한쪽의 바라는 크기.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dim {
    /// 부모만큼 (`match_parent`).
    Match,
    /// 내용만큼 (`wrap_content`).
    Wrap,
    Exact(i32),
}

/// 뷰가 부모에게 바라는 것 (`layout_` 속성들).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutParams {
    pub width: Dim,
    pub height: Dim,
    /// 남는 자리를 나눠 갖는 비율 (`layout_weight`).
    pub weight: f32,
    /// 바깥 여백 (왼쪽, 위, 오른쪽, 아래).
    pub margin: [i32; 4],
    /// 부모 안에서의 정렬 (`layout_gravity`). 0이면 정하지 않음.
    pub gravity: i32,
    /// RelativeLayout의 규칙들. 자리는 [`RULE_LEFT_OF`] 등이고, 값은 기준이 되는 뷰의
    /// 번호(부모 기준 규칙은 참이면 -1). 0이면 규칙 없음.
    pub rules: [i32; RULE_COUNT],
    /// GridLayout 안에서의 칸: 줄, 칸, 차지하는 줄 수, 차지하는 칸 수. 줄·칸은 정하지
    /// 않았으면 [`CELL_AUTO`].
    pub cell: [i32; 4],
}

// RelativeLayout의 규칙 번호 (`RelativeLayout.LEFT_OF` 등과 같은 값).
pub const RULE_LEFT_OF: usize = 0;
pub const RULE_RIGHT_OF: usize = 1;
pub const RULE_ABOVE: usize = 2;
pub const RULE_BELOW: usize = 3;
pub const RULE_ALIGN_LEFT: usize = 5;
pub const RULE_ALIGN_TOP: usize = 6;
pub const RULE_ALIGN_RIGHT: usize = 7;
pub const RULE_ALIGN_BOTTOM: usize = 8;
pub const RULE_PARENT_LEFT: usize = 9;
pub const RULE_PARENT_TOP: usize = 10;
pub const RULE_PARENT_RIGHT: usize = 11;
pub const RULE_PARENT_BOTTOM: usize = 12;
pub const RULE_CENTER: usize = 13;
pub const RULE_CENTER_HORIZONTAL: usize = 14;
pub const RULE_CENTER_VERTICAL: usize = 15;
pub const RULE_COUNT: usize = 16;

impl LayoutParams {
    pub fn new(width: Dim, height: Dim) -> LayoutParams {
        LayoutParams {
            width,
            height,
            weight: 0.0,
            margin: [0; 4],
            gravity: 0,
            rules: [0; RULE_COUNT],
            cell: [CELL_AUTO, CELL_AUTO, 1, 1],
        }
    }
}

/// 뷰의 종류와 종류별 상태.
#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    /// 아무것도 그리지 않는 기본 뷰.
    Plain,
    /// TextView. `button`이면 Button.
    Text {
        text: String,
        button: bool,
        /// 글자 높이(픽셀). `None`이면 기본 크기.
        size: Option<i32>,
        /// 글자색 (`0xAARRGGBB`). `None`이면 테마의 색.
        color: Option<u32>,
        /// 글자의 정렬. 0이면 종류의 기본값 (TextView는 왼쪽 위, Button은 가운데).
        gravity: i32,
        /// 줄 수를 고정한다 (`android:lines`).
        lines: Option<i32>,
        /// 내용과 상관없이 정해 둔 너비와 높이 (`android:width`, `android:height`).
        fixed: (Option<i32>, Option<i32>),
        /// 입력창(EditText)이면 그 상태.
        edit: Option<Box<Edit>>,
        /// 글의 일부에만 붙은 꾸밈들 (붙인 순서대로. 뒤의 것이 앞의 것을 덮는다).
        spans: Vec<TextSpan>,
        /// 앱이 `setText`로 준 꾸밈 붙은 글 객체. `getText`가 그대로 돌려준다.
        source: Option<ObjRef>,
    },
    /// 자식을 담는 뷰.
    Group {
        kind: GroupKind,
        /// 자식들의 정렬 (`android:gravity`).
        gravity: i32,
        children: Vec<ObjRef>,
    },
}

/// 표와 표의 줄의 상태. 표는 줄들의 칸 너비를 맞추고, 줄은 표가 정해 준 너비대로 칸을 놓는다.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
    /// 줄(`TableRow`)인가. 아니면 표(`TableLayout`)다.
    pub row: bool,
    /// 남는 자리를 나눠 받는 칸들 (`stretchColumns`).
    pub stretch: Columns,
    /// 자리가 모자랄 때 줄어드는 칸들 (`shrinkColumns`).
    pub shrink: Columns,
    /// 줄: 표가 정해 준 칸마다의 너비 (바깥 여백 포함). 표 밖에 놓인 줄이면 비어 있다.
    pub widths: Vec<i32>,
}

/// 칸 번호들 (0부터). `all`이면 모든 칸.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Columns {
    pub all: bool,
    pub list: Vec<usize>,
}

impl Columns {
    /// XML에 적는 모양("1,4", "*")을 읽는다. 알 수 없는 조각은 버린다.
    pub fn parse(text: &str) -> Columns {
        let mut columns = Columns::default();
        for part in text.split(',') {
            match part.trim() {
                "*" => columns.all = true,
                number => columns.list.extend(number.parse::<usize>().ok()),
            }
        }
        columns
    }

    pub fn contains(&self, column: usize) -> bool {
        self.all || self.list.contains(&column)
    }

    pub fn set(&mut self, column: usize, on: bool) {
        self.list.retain(|&listed| listed != column);
        if on {
            self.list.push(column);
        }
    }
}

/// 글의 일부에 붙은 꾸밈 하나. 자리는 글자(유니코드 문자) 수로 센다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextSpan {
    pub start: usize,
    pub end: usize,
    pub style: SpanStyle,
}

/// 메아리가 그릴 줄 아는 꾸밈.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpanStyle {
    /// 글자색 (`0xAARRGGBB`).
    Color(u32),
    /// 글자 뒤의 바탕색.
    Background(u32),
    /// 글자 크기를 몇 배로.
    RelativeSize(f32),
    /// 글자 크기(픽셀).
    AbsoluteSize(i32),
    Underline,
    Strike,
}

/// 입력창(EditText)의 상태. 글자 자체는 `Widget::Text`의 `text`에 있다.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Edit {
    /// 커서의 자리: 이 수만큼의 글자 뒤 (0이면 맨 앞).
    pub cursor: usize,
    /// 비어 있을 때 흐리게 보여 주는 안내 글 (`android:hint`).
    pub hint: String,
    /// 받는 글자의 종류 (`android:inputType`. `InputType`의 값).
    pub input_type: i32,
    /// 한 줄짜리인가. 아니면 Enter가 줄을 바꾸고, 너비를 넘는 글은 접힌다.
    pub single_line: bool,
    /// 넣을 수 있는 글자 수 (`android:maxLength`).
    pub max_length: Option<usize>,
    /// Enter를 눌렀을 때 앱에 알릴 동작 번호 (`android:imeOptions`의 동작 부분).
    pub ime_action: i32,
    /// 글자가 바뀔 때 알려 줄 것들 (`TextWatcher`).
    pub watchers: Vec<ObjRef>,
    /// Enter를 눌렀을 때 알려 줄 것 (`OnEditorActionListener`).
    pub on_action: Option<ObjRef>,
    /// 눌린 자리. 다음에 그릴 때 이 자리로 커서를 옮긴다.
    pub pending_tap: Option<(i32, i32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupKind {
    /// 자식들을 한 줄로 늘어놓는다 (LinearLayout, TableLayout, TableRow).
    Linear { vertical: bool },
    /// 자식들을 겹쳐 놓는다 (FrameLayout).
    Frame,
    /// 자식들을 서로, 또는 부모의 가장자리에 맞춰 놓는다 (RelativeLayout).
    Relative,
    /// 자식 하나를 밀어 가며 보여 준다 (ScrollView는 세로로, HorizontalScrollView는 가로로).
    /// `fill`이면 내용이 보이는 곳보다 작을 때 보이는 곳만큼 늘인다 (`fillViewport`).
    Scroll { horizontal: bool, fill: bool },
    /// 자식들을 격자의 칸에 놓는다 (GridLayout). `columns`·`rows`는 0이면 정하지 않은
    /// 것이고, `vertical`이면 위에서 아래로 먼저 채운다.
    Grid {
        columns: i32,
        rows: i32,
        vertical: bool,
    },
    /// 앱이 직접 놓는다 (앱의 클래스가 `ViewGroup`을 바로 물려받은 것). 자식의 크기는 앱의
    /// `onMeasure`가 `child.measure()`로, 자리는 앱의 `onLayout`이 `child.layout()`으로 정한다.
    Custom,
}

/// 격자에서 줄·칸 번호를 정하지 않았다는 뜻 (`GridLayout.UNDEFINED`).
pub const CELL_AUTO: i32 = i32::MIN;

/// 앱의 `onMeasure`가 크기를 정한 방법.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureAsk {
    /// `super.onMeasure(w, h)`를 불렀고, 그 자리에서 쟀다 (크기는 `measured`에 있다).
    Done,
    /// `setMeasuredDimension(w, h)`: 이 크기다. `children`은 자식들을 이미 쟀는가
    /// (앞서 `super.onMeasure`를 불렀는가).
    Set {
        width: i32,
        height: i32,
        children: bool,
    },
}

impl Widget {
    pub fn text(button: bool) -> Widget {
        Widget::Text {
            text: String::new(),
            button,
            size: None,
            color: None,
            gravity: 0,
            lines: None,
            fixed: (None, None),
            edit: None,
            spans: Vec::new(),
            source: None,
        }
    }

    /// 입력창 (EditText).
    pub fn edit_text() -> Widget {
        let mut widget = Widget::text(false);
        if let Widget::Text { edit, .. } = &mut widget {
            *edit = Some(Box::default());
        }
        widget
    }

    pub fn group(kind: GroupKind) -> Widget {
        Widget::Group {
            kind,
            gravity: 0,
            children: Vec::new(),
        }
    }
}

/// 뷰가 어디에 붙어 있는가. 뷰는 한 곳에만 붙을 수 있다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Parent {
    None,
    View(ObjRef),
    /// Activity의 화면 뿌리.
    Window,
}

impl ViewData {
    pub(crate) fn new(widget: Widget) -> Box<ViewData> {
        Box::new(ViewData {
            widget,
            on_click: None,
            parent: Parent::None,
            frame: Rect::default(),
            measured: Size::default(),
            id: -1,
            visibility: Visibility::Visible,
            enabled: true,
            padding: None,
            background: None,
            layout: None,
            custom_draw: false,
            size_hook: false,
            scroll_hook: false,
            pan: (0, 0),
            known_size: (0, 0),
            surface: None,
            picture: None,
            context: None,
            focusable: false,
            on_touch: None,
            touch_hook: false,
            click_hook: false,
            scroll: 0,
            slot: (0, 0),
            click_method: None,
            clickable: true,
            tag: None,
            keyed_tags: Vec::new(),
            min_size: (0, 0),
            measure_hook: false,
            shape: [1.0, 0.0, 0.0, 1.0, 1.0, 0.0],
            animator: None,
            pivot: None,
            motion: None,
            animation: None,
            layout_hook: false,
            measure_ask: None,
            backdrop: None,
            backdrop_picture: None,
            on_long_click: None,
            on_key: None,
            layout_object: None,
            observer: None,
            attached: false,
            table: None,
            on_insets: None,
        })
    }
}

/// 객체의 뷰 상태. 뷰가 아니거나 생성자를 거치지 않았으면 오류.
impl ViewData {
    /// 눌렀을 때 할 일이 있는가.
    pub fn takes_click(&self) -> bool {
        self.clickable
            && (self.on_click.is_some() || self.click_method.is_some() || self.click_hook)
    }
}

pub fn view(runtime: &Runtime, object: ObjRef) -> Result<&ViewData> {
    match &runtime.object(object).native {
        Native::View(data) => Ok(data),
        _ => Err(not_a_view()),
    }
}

pub fn view_mut(runtime: &mut Runtime, object: ObjRef) -> Result<&mut ViewData> {
    match &mut runtime.object_mut(object).native {
        Native::View(data) => Ok(data),
        _ => Err(not_a_view()),
    }
}

fn not_a_view() -> crate::Error {
    ErrorKind::InvalidCode("뷰가 아니거나 생성자를 거치지 않은 객체를 뷰로 썼습니다".into()).into()
}

/// 객체의 Activity 상태.
pub fn activity(runtime: &Runtime, object: ObjRef) -> Result<&ActivityData> {
    match &runtime.object(object).native {
        Native::Activity(data) => Ok(data),
        _ => Err(ErrorKind::InvalidCode(
            "Activity가 아니거나 생성자를 거치지 않은 객체를 Activity로 썼습니다".into(),
        )
        .into()),
    }
}

/// 자식 뷰를 부모에 붙일 수 있는지 확인하고 붙었다고 표시한다.
pub(crate) fn attach(runtime: &mut Runtime, child: ObjRef, parent: Parent) -> Result<()> {
    if parent == Parent::View(child) {
        return Err(runtime.throw(ILLEGAL_STATE_EXCEPTION, "뷰를 자기 자신에 넣을 수 없습니다"));
    }
    if view(runtime, child)?.parent != Parent::None {
        return Err(runtime.throw(
            ILLEGAL_STATE_EXCEPTION,
            "이미 다른 곳에 붙어 있는 뷰입니다. 먼저 원래 부모에서 떼어야 합니다",
        ));
    }
    view_mut(runtime, child)?.parent = parent;
    Ok(())
}

/// `Context.MODE_APPEND`: 파일을 비우지 않고 이어 쓴다.
const MODE_APPEND: i32 = 0x8000;

/// 실행 중인 앱의 패키지 이름.
fn package(runtime: &mut Runtime) -> Result<String> {
    match runtime.package() {
        Some(package) => Ok(package.to_string()),
        None => Err(runtime.throw(
            ILLEGAL_STATE_EXCEPTION,
            "앱 없이 만든 Context에는 패키지 이름과 저장 폴더가 없습니다",
        )),
    }
}

/// 앱이 보는 자기 데이터 폴더 (`/data/data/<패키지>`).
pub fn data_dir(package: &str) -> String {
    format!("/data/data/{package}")
}

/// 앱 데이터 폴더 안의 폴더를 (없으면 만들고) `java.io.File`로 돌려준다.
fn app_dir(runtime: &mut Runtime, name: &str) -> Result<Option<Value>> {
    let path = format!("{}/{name}", data_dir(&package(runtime)?));
    // 저장 폴더가 이 컴퓨터에 이어져 있지 않으면 만들 수 없다. 그래도 경로는 돌려준다.
    if let Some(host) = runtime.host_path(&path) {
        let _ = std::fs::create_dir_all(host);
    }
    Ok(Some(crate::files::new_file(runtime, &path)?.into()))
}

/// 앱이 공유 저장소(폰의 "내 파일")를 부르는 경로들. 첫째가 대표 경로다.
pub const SHARED_STORAGE_PATHS: &[&str] = &[
    "/storage/emulated/0",
    "/sdcard",
    "/mnt/sdcard",
    "/storage/self/primary",
];

/// 공유 저장소 안의 폴더(`sub`가 비었으면 저장소 자체)를 만들고 그 `java.io.File`을 돌려준다.
/// 저장소가 이 컴퓨터에 이어져 있지 않으면(저장 폴더 없이 연 앱) 폰에 저장소가 없을 때처럼
/// null이다.
pub(crate) fn shared_dir(runtime: &mut Runtime, sub: &str, asked: &str) -> Result<Option<Value>> {
    let root = SHARED_STORAGE_PATHS[0];
    let path = if sub.is_empty() {
        root.to_string()
    } else {
        format!("{root}/{sub}")
    };
    let Some(host) = runtime.host_path(&path) else {
        runtime.notice(format!("{asked} (공유 저장소 없음)"));
        return Ok(Some(Value::NULL));
    };
    let _ = std::fs::create_dir_all(host);
    Ok(Some(crate::files::new_file(runtime, &path)?.into()))
}

/// `openFileInput` 등에 준 파일 이름. 폴더 구분자가 들어 있으면 안 된다.
fn file_name(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<String> {
    let Some(name) = reference(args, index).and_then(|name| runtime.string_value(name)) else {
        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "파일 이름이 null입니다"));
    };
    if name.contains('/') {
        let message = format!("File {name} contains a path separator");
        return Err(runtime.throw("Ljava/lang/IllegalArgumentException;", &message));
    }
    Ok(name)
}

/// 앱의 `databases` 폴더 안에 있는 데이터베이스 파일의 `java.io.File`.
fn database_file(runtime: &mut Runtime, args: &[Value]) -> Result<Value> {
    // 폰에서처럼 "/"로 시작하는 이름은 파일의 온전한 경로다 (앱 폴더 안이어야 열린다).
    if let Some(path) = reference(args, 1).and_then(|name| runtime.string_value(name)) {
        if path.starts_with('/') {
            return Ok(crate::files::new_file(runtime, &path)?.into());
        }
    }
    let name = file_name(runtime, args, 1)?;
    app_dir(runtime, "databases")?;
    let path = format!("{}/databases/{name}", data_dir(&package(runtime)?));
    Ok(crate::files::new_file(runtime, &path)?.into())
}

/// `Context.openOrCreateDatabase(이름, 방식, …)`.
fn open_database(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let file = database_file(runtime, args)?;
    runtime.call(
        "Landroid/database/sqlite/SQLiteDatabase;",
        concat!(
            "openOrCreateDatabase(Ljava/io/File;",
            "Landroid/database/sqlite/SQLiteDatabase$CursorFactory;)",
            "Landroid/database/sqlite/SQLiteDatabase;"
        ),
        &[file, Value::NULL],
    )
}

/// 앱의 `files` 폴더 안에 있는 파일의 `java.io.File`.
fn app_file(runtime: &mut Runtime, name: &str) -> Result<Value> {
    app_dir(runtime, "files")?;
    let path = format!("{}/files/{name}", data_dir(&package(runtime)?));
    Ok(crate::files::new_file(runtime, &path)?.into())
}

/// 파일 스트림 객체를 만들어 생성자를 부른다.
fn stream(
    runtime: &mut Runtime,
    class: &str,
    constructor: &str,
    args: &[Value],
) -> Result<Option<Value>> {
    let id = runtime.find_class(class)?;
    let object = runtime.new_object(id)?;
    let mut all = vec![Value::from(object)];
    all.extend_from_slice(args);
    runtime.call(class, &format!("<init>{constructor}"), &all)?;
    Ok(Some(object.into()))
}

/// 이름으로 설정 저장소를 연다 (자바로 쓴 `SharedPreferencesImpl`).
fn shared_preferences(runtime: &mut Runtime, name: &str) -> Result<Option<Value>> {
    let name = runtime.new_string(name)?;
    runtime.call(
        "Ldev/meari/android/SharedPreferencesImpl;",
        "open(Ljava/lang/String;)Landroid/content/SharedPreferences;",
        &[name.into()],
    )
}

/// `android.util.Log`: 앱의 기록을 이 프로그램의 표준 오류로 내보낸다.
fn log_class() -> NativeClass {
    // 기록은 가리지 않고 모두 내보내지만, "이 꼬리표를 자세히 적을까"라는 물음에는 아니라고 답한다.
    let mut class = NativeClass::new("Landroid/util/Log;", Some(OBJECT)).static_method(
        "isLoggable",
        "(Ljava/lang/String;I)Z",
        |_, _| Ok(Some(Value::Int(0))),
    );
    class = class
        .static_method(
            "println",
            "(ILjava/lang/String;Ljava/lang/String;)I",
            |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
                let text = |runtime: &Runtime, index: usize| {
                    reference(args, index)
                        .and_then(|text| runtime.string_value(text))
                        .unwrap_or_else(|| "null".to_string())
                };
                let letter = match int(args, 0) {
                    2 => 'V',
                    3 => 'D',
                    4 => 'I',
                    5 => 'W',
                    6 => 'E',
                    _ => 'A',
                };
                let line = format!("{letter}/{}: {}\n", text(runtime, 1), text(runtime, 2));
                runtime.write_console(true, line.as_bytes());
                Ok(Some(Value::Int(line.len() as i32)))
            },
        )
        .static_method(
            "getStackTraceString",
            "(Ljava/lang/Throwable;)Ljava/lang/String;",
            |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
                let mut shown = String::new();
                if let Some(error) = reference(args, 0) {
                    let key = "toString()Ljava/lang/String;";
                    if let Some(Value::Ref(Some(text))) = runtime.call_virtual(error, key, &[])? {
                        shown = runtime.string_value(text).unwrap_or_default();
                    }
                    for place in runtime.caught_trace(error) {
                        shown.push_str("\n\tat ");
                        shown.push_str(&place);
                    }
                }
                Ok(Some(runtime.new_string(&shown)?.into()))
            },
        );
    // 글 없이 예외만 넘기는 꼴.
    for (name, letter) in [("w", 'W'), ("wtf", 'E')] {
        class = class.static_method(
            name,
            "(Ljava/lang/String;Ljava/lang/Throwable;)I",
            move |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
                let tag = reference(args, 0)
                    .and_then(|text| runtime.string_value(text))
                    .unwrap_or_else(|| "null".to_string());
                let mut shown = "null".to_string();
                if let Some(error) = reference(args, 1) {
                    let key = "toString()Ljava/lang/String;";
                    if let Some(Value::Ref(Some(text))) = runtime.call_virtual(error, key, &[])? {
                        shown = runtime.string_value(text).unwrap_or_default();
                    }
                }
                let line = format!("{letter}/{tag}: {shown}\n");
                runtime.write_console(true, line.as_bytes());
                Ok(Some(Value::Int(line.len() as i32)))
            },
        );
    }
    let levels = [
        ("v", 'V'),
        ("d", 'D'),
        ("i", 'I'),
        ("w", 'W'),
        ("e", 'E'),
        ("wtf", 'E'),
    ];
    for (name, letter) in levels {
        let write = move |runtime: &mut Runtime, args: &[Value]| -> Result<Option<Value>> {
            let text = |runtime: &Runtime, index: usize| {
                reference(args, index)
                    .and_then(|text| runtime.string_value(text))
                    .unwrap_or_else(|| "null".to_string())
            };
            let mut line = format!("{letter}/{}: {}", text(runtime, 0), text(runtime, 1));
            // 예외가 함께 오면 그 내용도 적는다.
            if let Some(Some(error)) = args.get(2).map(|_| reference(args, 2)) {
                let key = "toString()Ljava/lang/String;";
                if let Some(Value::Ref(Some(shown))) = runtime.call_virtual(error, key, &[])? {
                    line = format!(
                        "{line}\n{}",
                        runtime.string_value(shown).unwrap_or_default()
                    );
                }
                // 방금 잡힌 예외라면 지나온 자리도 안다.
                for place in runtime.caught_trace(error) {
                    line.push_str("\n\tat ");
                    line.push_str(&place);
                }
            }
            line.push('\n');
            let length = line.len() as i32;
            runtime.write_console(true, line.as_bytes());
            Ok(Some(Value::Int(length)))
        };
        class = class
            .static_method(name, "(Ljava/lang/String;Ljava/lang/String;)I", write)
            .static_method(
                name,
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)I",
                write,
            );
    }
    class
}

const APP_HOOKS: &str = "Ldev/meari/android/AppHooks;";

/// 화면의 기본 생명주기 메서드: 앱 전체에 걸어 둔 지켜보는 것들에 알린다.
fn lifecycle_hook(runtime: &mut Runtime, args: &[Value], what: i32) -> Result<Option<Value>> {
    let key = "dispatch(Landroid/app/Activity;I)V";
    runtime.call(APP_HOOKS, key, &[args[0], Value::Int(what)])?;
    Ok(None)
}

/// 자바로 쓴 안드로이드 부품이 런타임에 묻는 것들 (`dev.meari.android.Host`).
fn register_host(runtime: &mut Runtime) {
    const HOST: &str = "Ldev/meari/android/Host;";
    runtime.register_intrinsic(
        HOST,
        "setWindowContent",
        "(Landroid/view/Window;Landroid/view/View;)V",
        |runtime, args| {
            let (Some(window), Some(content)) = (reference(args, 0), reference(args, 1)) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "setContentView(null)"));
            };
            match window_owner(runtime, Some(window)) {
                Some(owner) => set_content(runtime, owner, content),
                None => Ok(None),
            }
        },
    );
    runtime.register_intrinsic(
        HOST,
        "decorView",
        "(Landroid/view/Window;)Landroid/view/View;",
        |runtime, args| {
            // 그 창을 가진 화면의 것이다: 맨 위 화면의 것을 주면, 밑에 깔린 화면의 부품이 맨 위
            // 화면의 뷰를 제 것인 줄 알고 가져간다.
            let Some(owner) = window_owner(runtime, reference(args, 0)) else {
                return Ok(Some(Value::NULL));
            };
            // 아직 화면을 정하지 않았으면 null: 자바 쪽이 화면을 담는 틀을 만들어 쓴다.
            Ok(Some(Value::Ref(activity(runtime, owner)?.content)))
        },
    );
    runtime.register_intrinsic(
        HOST,
        "contentFrame",
        "(Landroid/view/Window;)Landroid/view/View;",
        |runtime, args| match window_owner(runtime, reference(args, 0)) {
            Some(owner) => Ok(Some(Value::Ref(content_frame(runtime, owner)?))),
            None => Ok(Some(Value::NULL)),
        },
    );
    runtime.register_intrinsic(
        HOST,
        "newInstance",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        |runtime, args| {
            let name = reference(args, 0)
                .and_then(|name| runtime.string_value(name))
                .unwrap_or_default();
            let descriptor = format!("L{};", name.replace('.', "/"));
            let class = match runtime.find_class(&descriptor) {
                Ok(class) => class,
                Err(error) if matches!(error.kind, ErrorKind::ClassNotFound(_)) => {
                    let message = format!("Unable to instantiate {name}: class not found");
                    return Err(
                        runtime.throw("Landroid/app/Fragment$InstantiationException;", &message)
                    );
                }
                Err(error) => return Err(error),
            };
            let object = runtime.new_object(class)?;
            runtime.call(&descriptor, "<init>()V", &[object.into()])?;
            Ok(Some(object.into()))
        },
    );
    runtime.register_intrinsic(HOST, "windowWidth", "()I", |runtime, _| {
        Ok(Some(Value::Int(runtime.window_size().0)))
    });
    runtime.register_intrinsic(HOST, "windowHeight", "()I", |runtime, _| {
        Ok(Some(Value::Int(runtime.window_size().1)))
    });
    runtime.register_intrinsic(HOST, "notice", "(Ljava/lang/String;)V", |runtime, args| {
        if let Some(what) = reference(args, 0).and_then(|what| runtime.string_value(what)) {
            runtime.notice(what);
        }
        Ok(None)
    });
    // 옛 방식의 움직임이 박자마다 거는 모양: [비침, a, b, c, d, e, f].
    runtime.register_intrinsic(
        HOST,
        "setMotion",
        "(Landroid/view/View;[F)V",
        |runtime, args| {
            let (Some(target), Some(shape)) = (reference(args, 0), reference(args, 1)) else {
                return Ok(None);
            };
            let motion = match runtime.array_mut(shape) {
                Some(crate::ArrayData::Float(slots)) if slots.len() >= 7 => {
                    let matrix: [f32; 6] = std::array::from_fn(|index| slots[index + 1]);
                    (slots[0], matrix)
                }
                _ => return Ok(None),
            };
            let sound = motion.0.is_finite() && motion.1.iter().all(|value| value.is_finite());
            let data = view_mut(runtime, target)?;
            let wanted = sound.then_some(motion);
            if data.motion != wanted {
                data.motion = wanted;
                runtime.request_redraw();
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "clearMotion",
        "(Landroid/view/View;)V",
        |runtime, args| {
            if let Some(target) = reference(args, 0) {
                let data = view_mut(runtime, target)?;
                if data.motion.take().is_some() {
                    runtime.request_redraw();
                }
            }
            Ok(None)
        },
    );
    runtime.register_intrinsic(HOST, "uptimeMillis", "()J", |runtime, _| {
        Ok(Some(Value::Long((runtime.now_nanos() / 1_000_000) as i64)))
    });
    runtime.register_intrinsic(HOST, "onMainThread", "()Z", |runtime, _| {
        Ok(Some(Value::Int(runtime.on_main_thread() as i32)))
    });
    runtime.register_intrinsic(
        HOST,
        "enqueue",
        "(Landroid/os/Message;J)V",
        |runtime, args| {
            let Some(message) = reference(args, 0) else {
                return Err(runtime.throw(NULL_POINTER_EXCEPTION, "message == null"));
            };
            runtime.enqueue_message(message, crate::native::long(args, 1));
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "removeMessages",
        "(Landroid/os/Handler;ILjava/lang/Object;Ljava/lang/Runnable;I)V",
        |runtime, args| {
            let (handler, what) = (reference(args, 0), int(args, 1));
            let (token, callback, how) = (reference(args, 2), reference(args, 3), int(args, 4));
            runtime.retain_messages(|runtime, message| {
                let field = |key: &str| runtime.get_field(message, key);
                if field("target:Landroid/os/Handler;")? != Value::Ref(handler) {
                    return Ok(true);
                }
                let posted = field("callback:Ljava/lang/Runnable;")?;
                let matches = match how {
                    0 => posted == Value::NULL && field("what:I")? == Value::Int(what),
                    1 => posted == Value::Ref(callback),
                    _ => true,
                };
                let token_matches =
                    token.is_none() || field("obj:Ljava/lang/Object;")? == Value::Ref(token);
                Ok(!(matches && token_matches))
            })?;
            Ok(None)
        },
    );
    runtime.register_intrinsic(
        HOST,
        "hasMessages",
        "(Landroid/os/Handler;I)Z",
        |runtime, args| {
            let (handler, what) = (reference(args, 0), int(args, 1));
            for message in runtime.queued_messages() {
                if runtime.get_field(message, "target:Landroid/os/Handler;")? == Value::Ref(handler)
                    && runtime.get_field(message, "callback:Ljava/lang/Runnable;")? == Value::NULL
                    && runtime.get_field(message, "what:I")? == Value::Int(what)
                {
                    return Ok(Some(Value::Int(1)));
                }
            }
            Ok(Some(Value::Int(0)))
        },
    );
    runtime.register_intrinsic(HOST, "dataDir", "()Ljava/lang/String;", |runtime, _| {
        let dir = data_dir(&package(runtime)?);
        Ok(Some(runtime.new_string(&dir)?.into()))
    });
}

/// 안드로이드에 들어 있는 밝은 테마들의 번호 (`android.R.style`에서 이름에 Light가 든
/// 테마). 여기에 없는 테마는 어두운 바탕이다.
const LIGHT_THEMES: &[u32] = &[
    0x0103000c, 0x0103000d, 0x0103000e, 0x0103005a, 0x01030062, 0x0103006e, 0x01030073, 0x01030074,
    0x01030075, 0x01030076, 0x01030079, 0x0103007a, 0x0103007c, 0x010300f0, 0x010300f1, 0x01030119,
    0x0103012b, 0x0103012c, 0x0103012d, 0x01030132, 0x01030133, 0x01030134, 0x01030135, 0x01030138,
    0x01030139, 0x0103013b, 0x0103013f, 0x010301de, 0x010301e0, 0x010301e2, 0x010301e4, 0x01030237,
    0x01030238, 0x01030239, 0x0103023a, 0x0103023b, 0x0103023c, 0x0103023d, 0x0103023e, 0x0103023f,
    0x01030240, 0x01030241, 0x01030242, 0x01030243, 0x01030244, 0x01030245, 0x01030246, 0x0103024a,
    0x010302d2, 0x010302d5,
];

/// 테마가 정하는 창 바탕색의 속성들: `android:windowBackground`, `android:colorBackground`.
const WINDOW_BACKGROUND_ATTRS: [u32; 2] = [0x0101_0054, 0x0101_0031];

/// 스타일에 적힌 창 바탕색 (색이거나 색을 가리키는 것일 때만).
fn style_window_color(
    resources: &meari_apk::Resources,
    items: &[(u32, meari_apk::ResValue)],
) -> Option<u32> {
    WINDOW_BACKGROUND_ATTRS.iter().find_map(|attr| {
        let (_, value) = items.iter().find(|(name, _)| name == attr)?;
        match value {
            meari_apk::ResValue::Color(color) => Some(*color),
            meari_apk::ResValue::Reference(id) => match resources.resolve(*id) {
                Some(meari_apk::ResValue::Color(color)) => Some(*color),
                _ => None,
            },
            _ => None,
        }
    })
}

/// 매니페스트의 테마가 어두운 바탕인가. 앱의 스타일이면 물려받은 스타일을 따라
/// 올라가 안드로이드의 테마를 찾는다. 가는 길에 앱의 스타일이 창 바탕색을 정해 두었으면 그
/// 색이 어두운지로 답한다 (어두운 테마를 물려받고 바탕만 희게 한 앱의 글자가 희지 않게).
/// 테마를 정하지 않은 앱은 밝은 바탕으로 둔다 (폰에서는 안드로이드 버전에 따라 다르다).
pub fn theme_is_dark(
    resources: &meari_apk::Resources,
    theme: Option<&meari_apk::axml::Value>,
) -> bool {
    let Some(meari_apk::axml::Value::Reference(mut id)) = theme.cloned() else {
        return false;
    };
    for _ in 0..16 {
        // 안드로이드 자체의 리소스는 번호가 0x01로 시작한다.
        if id >> 24 == 0x01 {
            return !LIGHT_THEMES.contains(&id);
        }
        match resources.get(id) {
            Some(meari_apk::ResValue::Bag { parent, items }) => {
                if let Some(color) = style_window_color(resources, items) {
                    // 비치는 바탕은 무엇이 비칠지 몰라 따지지 않는다.
                    if color >> 24 == 0xFF {
                        let (r, g, b) = (color >> 16 & 0xFF, color >> 8 & 0xFF, color & 0xFF);
                        let dark = (r * 299 + g * 587 + b * 114) / 1000 < 128;
                        return dark;
                    }
                }
                if *parent == 0 {
                    return false;
                }
                id = *parent;
            }
            Some(meari_apk::ResValue::Reference(next)) => id = *next,
            _ => return false,
        }
    }
    false
}

/// 리소스 번호로 값을 찾는다. 없으면 폰에서처럼 `Resources.NotFoundException`.
pub(crate) fn resource(runtime: &mut Runtime, id: i32) -> Result<meari_apk::ResValue> {
    let resources = runtime.resources();
    match resources.resolve(id as u32) {
        Some(value) => Ok(value.clone()),
        None => {
            let message = format!("Resource ID #0x{:x}", id as u32);
            Err(runtime.throw(RESOURCES_NOT_FOUND, &message))
        }
    }
}

/// 리소스가 기대한 종류가 아닐 때.
pub(crate) fn wrong_resource(runtime: &mut Runtime, id: i32, wanted: &str) -> crate::Error {
    let message = format!(
        "Resource ID #0x{:x} ({})은(는) {wanted}이(가) 아닙니다",
        id as u32,
        runtime.resources().describe(id as u32)
    );
    runtime.throw(RESOURCES_NOT_FOUND, &message)
}

/// `getString(int)`·`getText(int)`: 글자 리소스.
fn resource_string(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
    let id = int(args, 1);
    match resource(runtime, id)? {
        meari_apk::ResValue::String(text) => Ok(Some(runtime.new_string(&text)?.into())),
        // 글자가 아닌 값(숫자, 참·거짓, 색)도 폰에서처럼 글자로 바꿔 준다.
        other => match coerce_to_string(&other) {
            Some(text) => Ok(Some(runtime.new_string(&text)?.into())),
            None => Err(wrong_resource(runtime, id, "글자")),
        },
    }
}

/// 글자가 아닌 리소스 값을 폰이 하는 것처럼 글자로 적는다.
pub(crate) fn coerce_to_string(value: &meari_apk::ResValue) -> Option<String> {
    use meari_apk::ResValue;
    Some(match value {
        ResValue::String(text) => text.clone(),
        ResValue::Int(number) => number.to_string(),
        ResValue::Bool(flag) => flag.to_string(),
        ResValue::Float(number) => {
            if number.fract() == 0.0 && number.abs() < 1e15 {
                format!("{number:.1}")
            } else {
                number.to_string()
            }
        }
        ResValue::Color(color) => format!("#{color:08x}"),
        _ => return None,
    })
}

/// 안드로이드 클래스들을 런타임에 등록한다.
pub fn register(runtime: &mut Runtime) -> Result<()> {
    register_host(runtime);
    screens::register_host(runtime);
    parts::register_host(runtime);
    xml::register(runtime);
    graphics::register(runtime);
    runtime.define_class(log_class())?;
    runtime.define_class(NativeClass::new(
        RESOURCES_NOT_FOUND,
        Some(crate::java::RUNTIME_EXCEPTION),
    ))?;
    runtime.define_class(
        NativeClass::new(RESOURCES, Some(OBJECT))
            .with(parts::resources_methods)
            // 앱이 Resources를 물려받아 감싸는 경우 (AppCompat 등): 메아리의 리소스는 앱에
            // 하나뿐이라, 어떻게 만들든 같은 것을 본다.
            .method(
                "<init>",
                "(Landroid/content/res/AssetManager;Landroid/util/DisplayMetrics;Landroid/content/res/Configuration;)V",
                |_, _| Ok(None),
            )
            // 앱 안의 XML을 앱이 직접 읽어 간다 (화면·움직임 XML도 같은 길이다).
            .method(
                "getXml",
                "(I)Landroid/content/res/XmlResourceParser;",
                xml::open_parser,
            )
            .method(
                "getLayout",
                "(I)Landroid/content/res/XmlResourceParser;",
                xml::open_parser,
            )
            .method(
                "getAnimation",
                "(I)Landroid/content/res/XmlResourceParser;",
                xml::open_parser,
            )
            // 테마 없이 속성 묶음에서만 값을 꺼낸다.
            .method(
                "obtainAttributes",
                "(Landroid/util/AttributeSet;[I)Landroid/content/res/TypedArray;",
                |runtime, args| {
                    // 테마 없이 XML의 값만 읽는다. 값 묶음이 리소스를 찾을 때 쓸 Context로는
                    // 맨 위 화면(없으면 앱)을 준다.
                    let context = screens::top(runtime).or(runtime.application);
                    parts::styled_attributes(
                        runtime,
                        context,
                        &[],
                        reference(args, 1),
                        0,
                        0,
                        reference(args, 2),
                    )
                },
            )
            // 빈 테마 하나. 폰에서처럼 Resources 안에 든 클래스라, 만들 때 이 Resources를 받는다.
            .method(
                "newTheme",
                "()Landroid/content/res/Resources$Theme;",
                |runtime, args| {
                    const THEME: &str = "Landroid/content/res/Resources$Theme;";
                    let class = runtime.find_class(THEME)?;
                    let theme = runtime.new_object(class)?;
                    runtime.call(
                        THEME,
                        "<init>(Landroid/content/res/Resources;)V",
                        &[theme.into(), this(args).into()],
                    )?;
                    Ok(Some(theme.into()))
                },
            )
            .method(
                "getDisplayMetrics",
                "()Landroid/util/DisplayMetrics;",
                |runtime, _| {
                    runtime.call(
                        "Ldev/meari/android/Host;",
                        "displayMetrics()Landroid/util/DisplayMetrics;",
                        &[],
                    )
                },
            )
            .method("getString", "(I)Ljava/lang/String;", resource_string)
            .method("getText", "(I)Ljava/lang/CharSequence;", resource_string)
            .method("getColor", "(I)I", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Color(color) => Ok(Some(Value::Int(color as i32))),
                    _ => parts::default_color(runtime, id),
                }
            })
            // 테마에 따라 달라지는 색은 아직 없다: 테마는 보지 않는다.
            .method(
                "getColor",
                "(ILandroid/content/res/Resources$Theme;)I",
                |runtime, args| {
                    let id = int(args, 1);
                    match resource(runtime, id)? {
                        meari_apk::ResValue::Color(color) => Ok(Some(Value::Int(color as i32))),
                        _ => parts::default_color(runtime, id),
                    }
                },
            )
            .method(
                "getStringArray",
                "(I)[Ljava/lang/String;",
                |runtime, args| {
                    let id = int(args, 1);
                    let resources = runtime.resources();
                    match resources.get(id as u32) {
                        Some(meari_apk::ResValue::Bag { items, .. }) => {
                            let texts = inflate::bag_texts(runtime, items);
                            Ok(Some(string_array(runtime, &texts)?.into()))
                        }
                        Some(_) => Err(wrong_resource(runtime, id, "글자 배열")),
                        None => {
                            let message = format!("Resource ID #0x{:x}", id as u32);
                            Err(runtime.throw(RESOURCES_NOT_FOUND, &message))
                        }
                    }
                },
            )
            .method("getInteger", "(I)I", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Int(number) => Ok(Some(Value::Int(number))),
                    _ => Err(wrong_resource(runtime, id, "정수")),
                }
            })
            .method("getBoolean", "(I)Z", |runtime, args| {
                let id = int(args, 1);
                match resource(runtime, id)? {
                    meari_apk::ResValue::Bool(flag) => Ok(Some(Value::Int(flag as i32))),
                    _ => Err(wrong_resource(runtime, id, "참·거짓")),
                }
            }),
    )?;
    runtime.define_class(
        NativeClass::new(CONTEXT, Some(OBJECT))
            .with(screens::context_methods)
            .with(parts::context_methods)
            .method("getString", "(I)Ljava/lang/String;", resource_string)
            .method("getText", "(I)Ljava/lang/CharSequence;", resource_string)
            .method(
                "getResources",
                "()Landroid/content/res/Resources;",
                |runtime, _| {
                    let class = runtime.find_class(RESOURCES)?;
                    Ok(Some(runtime.new_object(class)?.into()))
                },
            )
            .method("getPackageName", "()Ljava/lang/String;", |runtime, _| {
                let package = package(runtime)?;
                Ok(Some(runtime.new_string(&package)?.into()))
            })
            // 앱의 저장 폴더들. 폰에서처럼, 부르면 폴더가 없을 때 만들어 준다.
            .method("getFilesDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "files")
            })
            .method("getCacheDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "cache")
            })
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
            .method("getNoBackupFilesDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "no_backup")
            })
            .method("getCodeCacheDir", "()Ljava/io/File;", |runtime, _| {
                app_dir(runtime, "code_cache")
            })
            .method(
                "getDir",
                "(Ljava/lang/String;I)Ljava/io/File;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    app_dir(runtime, &format!("app_{name}"))
                },
            )
            .method(
                "openFileInput",
                "(Ljava/lang/String;)Ljava/io/FileInputStream;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    let file = app_file(runtime, &name)?;
                    stream(
                        runtime,
                        "Ljava/io/FileInputStream;",
                        "(Ljava/io/File;)V",
                        &[file],
                    )
                },
            )
            .method(
                "openFileOutput",
                "(Ljava/lang/String;I)Ljava/io/FileOutputStream;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    let file = app_file(runtime, &name)?;
                    let append = Value::Int((int(args, 2) & MODE_APPEND != 0) as i32);
                    stream(
                        runtime,
                        "Ljava/io/FileOutputStream;",
                        "(Ljava/io/File;Z)V",
                        &[file, append],
                    )
                },
            )
            .method(
                "getFileStreamPath",
                "(Ljava/lang/String;)Ljava/io/File;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    Ok(Some(app_file(runtime, &name)?))
                },
            )
            // Context를 감싼 Context는 없다. 자기 자신이 바탕이다.
            .method(
                "getBaseContext",
                "()Landroid/content/Context;",
                |_, args| Ok(Some(args[0])),
            )
            .method(
                "getSharedPreferences",
                "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
                |runtime, args| {
                    let name = file_name(runtime, args, 1)?;
                    shared_preferences(runtime, &name)
                },
            )
            // 종류(클래스)로 찾는 꼴: 이름으로 바꿔 위의 것을 부른다.
            .method(
                "getSystemService",
                "(Ljava/lang/Class;)Ljava/lang/Object;",
                |runtime, args| {
                    let Some(mirror) = reference(args, 1) else {
                        return Ok(Some(Value::NULL));
                    };
                    let class = crate::java::class_of_mirror(runtime, mirror)?;
                    let descriptor = runtime.class(class).descriptor.clone();
                    let name = match descriptor.as_str() {
                        "Landroid/view/WindowManager;" => "window",
                        "Landroid/view/LayoutInflater;" => "layout_inflater",
                        "Landroid/content/ClipboardManager;" => "clipboard",
                        "Landroid/media/AudioManager;" => "audio",
                        "Landroid/os/Vibrator;" => "vibrator",
                        "Landroid/app/NotificationManager;" => "notification",
                        "Landroid/app/AlarmManager;" => "alarm",
                        "Landroid/os/PowerManager;" => "power",
                        "Landroid/app/ActivityManager;" => "activity",
                        "Landroid/app/KeyguardManager;" => "keyguard",
                        "Landroid/net/ConnectivityManager;" => "connectivity",
                        "Landroid/location/LocationManager;" => "location",
                        "Landroid/app/SearchManager;" => "search",
                        "Landroid/telephony/TelephonyManager;" => "phone",
                        "Landroid/view/accessibility/AccessibilityManager;" => "accessibility",
                        "Landroid/hardware/SensorManager;" => "sensor",
                        "Landroid/view/inputmethod/InputMethodManager;" => "input_method",
                        "Landroid/app/UiModeManager;" => "uimode",
                        "Landroid/app/AppOpsManager;" => "appops",
                        "Landroid/net/wifi/WifiManager;" => "wifi",
                        "Landroid/bluetooth/BluetoothManager;" => "bluetooth",
                        "Landroid/hardware/usb/UsbManager;" => "usb",
                        "Landroid/os/UserManager;" => "user",
                        "Landroid/companion/CompanionDeviceManager;" => "companiondevice",
                        "Landroid/app/job/JobScheduler;" => "jobscheduler",
                        "Landroid/app/admin/DevicePolicyManager;" => "device_policy",
                        "Landroid/hardware/fingerprint/FingerprintManager;" => "fingerprint",
                        "Landroid/view/textclassifier/TextClassificationManager;" => {
                            "textclassification"
                        }
                        _ => {
                            let name = crate::runtime::binary_name(&descriptor);
                            runtime.notice(format!("Context.getSystemService({name}.class)"));
                            return Ok(Some(Value::NULL));
                        }
                    };
                    let name = runtime.new_string(name)?;
                    runtime.call_virtual(
                        this(args),
                        "getSystemService(Ljava/lang/String;)Ljava/lang/Object;",
                        &[name.into()],
                    )
                },
            )
            .method(
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                |runtime, args| {
                    let name = reference(args, 1)
                        .and_then(|name| runtime.string_value(name))
                        .unwrap_or_default();
                    match name.as_str() {
                        "window" => new_plain(runtime, "Ldev/meari/android/WindowManagerImpl;"),
                        "sensor" => new_plain(runtime, "Landroid/hardware/SensorManager;"),
                        "input_method" => {
                            new_plain(runtime, "Landroid/view/inputmethod/InputMethodManager;")
                        }
                        _ => {
                            let made = runtime.call(
                                "Ldev/meari/android/Host;",
                                "service(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/Object;",
                                &[args[0], args[1]],
                            )?;
                            // 없는 서비스는 폰에서도 null이다. 어떤 것을 찾았는지는 적어 둔다.
                            if matches!(made, Some(Value::Ref(None))) {
                                runtime.notice(format!("Context.getSystemService(\"{name}\")"));
                            }
                            Ok(made)
                        }
                    }
                },
            )
            .method("deleteFile", "(Ljava/lang/String;)Z", |runtime, args| {
                let name = file_name(runtime, args, 1)?;
                let file = app_file(runtime, &name)?;
                let Value::Ref(Some(file)) = file else {
                    return Ok(Some(Value::Int(0)));
                };
                runtime.call_virtual(file, "delete()Z", &[])
            })
            .method("fileList", "()[Ljava/lang/String;", |runtime, _| {
                let Some(Value::Ref(Some(dir))) = app_dir(runtime, "files")? else {
                    return Ok(Some(Value::NULL));
                };
                runtime.call_virtual(dir, "list()[Ljava/lang/String;", &[])
            })
            // 데이터베이스: 폰에서처럼 앱 폴더의 databases 안에 둔다.
            .method(
                "getDatabasePath",
                "(Ljava/lang/String;)Ljava/io/File;",
                |runtime, args| Ok(Some(database_file(runtime, args)?)),
            )
            .method(
                "openOrCreateDatabase",
                concat!(
                    "(Ljava/lang/String;ILandroid/database/sqlite/SQLiteDatabase$CursorFactory;)",
                    "Landroid/database/sqlite/SQLiteDatabase;"
                ),
                open_database,
            )
            .method(
                "openOrCreateDatabase",
                concat!(
                    "(Ljava/lang/String;ILandroid/database/sqlite/SQLiteDatabase$CursorFactory;",
                    "Landroid/database/DatabaseErrorHandler;)",
                    "Landroid/database/sqlite/SQLiteDatabase;"
                ),
                open_database,
            )
            .method("deleteDatabase", "(Ljava/lang/String;)Z", |runtime, args| {
                let file = database_file(runtime, args)?;
                runtime.call(
                    "Landroid/database/sqlite/SQLiteDatabase;",
                    "deleteDatabase(Ljava/io/File;)Z",
                    &[file],
                )
            })
            .method("databaseList", "()[Ljava/lang/String;", |runtime, _| {
                let Some(Value::Ref(Some(dir))) = app_dir(runtime, "databases")? else {
                    return Ok(Some(Value::NULL));
                };
                runtime.call_virtual(dir, "list()[Ljava/lang/String;", &[])
            }),
    )?;

    // 다른 Context를 감싼 Context (서비스의 부모). 메아리의 Context는 어느 것이나 같은 일을
    // 하므로 감싼 것에 일을 넘기지는 않는다. 무엇을 감쌌는지만 기억한다 (자바 쪽의 표에):
    // 감싼 것의 테마를 물려받는 껍데기(ContextThemeWrapper)가 그것을 묻는다.
    fn remember_base(runtime: &mut Runtime, args: &[Value]) -> Result<Option<Value>> {
        if reference(args, 1).is_some() {
            runtime.call(
                "Ldev/meari/android/Themes;",
                "wrap(Landroid/content/Context;Landroid/content/Context;)V",
                &[args[0], args[1]],
            )?;
        }
        Ok(None)
    }
    runtime.define_class(
        NativeClass::new("Landroid/content/ContextWrapper;", Some(CONTEXT))
            .method("<init>", "(Landroid/content/Context;)V", remember_base)
            .method(
                "attachBaseContext",
                "(Landroid/content/Context;)V",
                remember_base,
            )
            .method(
                "getBaseContext",
                "()Landroid/content/Context;",
                |runtime, args| {
                    let base = runtime.call(
                        "Ldev/meari/android/Themes;",
                        "base(Landroid/content/Context;)Landroid/content/Context;",
                        &[args[0]],
                    )?;
                    match base {
                        Some(Value::Ref(Some(base))) => Ok(Some(base.into())),
                        _ => Ok(Some(parts::application(runtime)?.into())),
                    }
                },
            ),
    )?;

    // 앱 전체에 하나 있는 객체. 앱이 물려받아 onCreate에서 준비할 것을 준비한다.
    runtime.define_class(
        NativeClass::new("Landroid/app/Application;", Some(CONTEXT))
            .method("<init>", "()V", |_, _| Ok(None))
            .method("onCreate", "()V", |_, _| Ok(None))
            .method("onTerminate", "()V", |_, _| Ok(None))
            .method("onLowMemory", "()V", |_, _| Ok(None))
            .method("onTrimMemory", "(I)V", |_, _| Ok(None))
            .method(
                "onConfigurationChanged",
                "(Landroid/content/res/Configuration;)V",
                |_, _| Ok(None),
            )
            // 화면들의 생명주기를 지켜보는 것. 화면의 기본 생명주기 메서드가 알린다.
            .method(
                "registerActivityLifecycleCallbacks",
                "(Landroid/app/Application$ActivityLifecycleCallbacks;)V",
                |runtime, args| {
                    runtime.call(APP_HOOKS, "add(Ljava/lang/Object;)V", &[args[1]])?;
                    Ok(None)
                },
            )
            .method(
                "unregisterActivityLifecycleCallbacks",
                "(Landroid/app/Application$ActivityLifecycleCallbacks;)V",
                |runtime, args| {
                    runtime.call(APP_HOOKS, "remove(Ljava/lang/Object;)V", &[args[1]])?;
                    Ok(None)
                },
            ),
    )?;
    runtime.define_class(
        // 폰에서처럼 화면은 "다른 Context를 감싼 Context"다: 앱의 부품이 감싼 것을 벗겨 가며
        // 화면을 찾는다 (벗기면 앱 전체의 Context가 나온다).
        // 폰에서처럼 그 사이에 ContextThemeWrapper(자바로 쓴 것)가 있다.
        NativeClass::new(ACTIVITY, Some("Landroid/view/ContextThemeWrapper;"))
            .implements("Landroid/view/Window$Callback;")
            .implements("Landroid/view/LayoutInflater$Factory2;")
            // 화면 XML의 요소를 화면이 직접 만들 기회 (조각 부품이 재정의한다).
            .method(
                "onCreateView",
                concat!(
                    "(Landroid/view/View;Ljava/lang/String;Landroid/content/Context;",
                    "Landroid/util/AttributeSet;)Landroid/view/View;"
                ),
                |runtime, args| {
                    let key = concat!(
                        "onCreateView(Ljava/lang/String;Landroid/content/Context;",
                        "Landroid/util/AttributeSet;)Landroid/view/View;"
                    );
                    runtime.call_virtual(this(args), key, &[args[2], args[3], args[4]])
                },
            )
            .method(
                "onCreateView",
                concat!(
                    "(Ljava/lang/String;Landroid/content/Context;",
                    "Landroid/util/AttributeSet;)Landroid/view/View;"
                ),
                |_, _| Ok(Some(Value::NULL)),
            )
            .with(screens::activity_methods)
            .with(parts::activity_methods)
            .method("<init>", "()V", |runtime, args| {
                runtime.object_mut(this(args)).native = Native::Activity(ActivityData {
                    request: -1,
                    ..ActivityData::default()
                });
                Ok(None)
            })
            // 생명주기: 켜질 때 onCreate → onStart → onResume, 닫힐 때 onPause → onStop →
            // onDestroy 순서로 불린다. 앱이 재정의한다. 기본 구현은 폰에서처럼 앱 전체에 걸어 둔
            // 지켜보는 것(`ActivityLifecycleCallbacks`)에 알린다.
            .method("onCreate", "(Landroid/os/Bundle;)V", |runtime, args| {
                lifecycle_hook(runtime, args, 0)
            })
            .method("onStart", "()V", |runtime, args| {
                lifecycle_hook(runtime, args, 1)
            })
            .method("onRestart", "()V", |_, _| Ok(None))
            .method("onResume", "()V", |runtime, args| {
                lifecycle_hook(runtime, args, 2)
            })
            .method("onPostCreate", "(Landroid/os/Bundle;)V", |_, _| Ok(None))
            .method("onPostResume", "()V", |_, _| Ok(None))
            .method("onPause", "()V", |runtime, args| {
                lifecycle_hook(runtime, args, 3)
            })
            .method("onStop", "()V", |runtime, args| {
                lifecycle_hook(runtime, args, 4)
            })
            .method("onDestroy", "()V", |runtime, args| {
                lifecycle_hook(runtime, args, 5)
            })
            .method("isChild", "()Z", |_, _| Ok(Some(Value::Int(0))))
            .method("onSaveInstanceState", "(Landroid/os/Bundle;)V", |_, _| {
                Ok(None)
            })
            .method(
                "onRestoreInstanceState",
                "(Landroid/os/Bundle;)V",
                |_, _| Ok(None),
            )
            .method("onWindowFocusChanged", "(Z)V", |_, _| Ok(None))
            .method(
                "runOnUiThread",
                "(Ljava/lang/Runnable;)V",
                |runtime, args| {
                    runtime.call(
                        "Ldev/meari/android/Host;",
                        "runOnMain(Ljava/lang/Runnable;)V",
                        &[args[1]],
                    )
                },
            )
            .method("getWindow", "()Landroid/view/Window;", |runtime, args| {
                if let Some(window) = activity(runtime, this(args))?.window {
                    return Ok(Some(window.into()));
                }
                let window = new_plain(runtime, "Landroid/view/Window;")?;
                // 창에 일어난 일을 받는 것은 처음에 이 화면이다.
                if let Some(Value::Ref(Some(made))) = window {
                    runtime.call_virtual(
                        made,
                        "setCallback(Landroid/view/Window$Callback;)V",
                        &[this(args).into()],
                    )?;
                    runtime.call_virtual(made, "own(Ljava/lang/Object;)V", &[this(args).into()])?;
                }
                if let (Native::Activity(data), Some(Value::Ref(window))) =
                    (&mut runtime.object_mut(this(args)).native, window)
                {
                    data.window = window;
                }
                Ok(window)
            })
            // 앱이 스스로 끝내 달라고 한다. 창을 가진 쪽이 보고 닫는다.
            .method("finish", "()V", |runtime, args| {
                if let Native::Activity(data) = &mut runtime.object_mut(this(args)).native {
                    data.finishing = true;
                }
                Ok(None)
            })
            .method("isInMultiWindowMode", "()Z", |_, _| Ok(Some(Value::Int(0))))
            .method("isInPictureInPictureMode", "()Z", |_, _| {
                Ok(Some(Value::Int(0)))
            })
            .method("isFinishing", "()Z", |runtime, args| {
                Ok(Some(Value::Int(
                    activity(runtime, this(args))?.finishing as i32,
                )))
            })
            // 이 Activity만의 설정 저장소. 이름은 Activity 클래스의 짧은 이름이다.
            .method(
                "getPreferences",
                "(I)Landroid/content/SharedPreferences;",
                |runtime, args| {
                    let class = runtime.class_of(this(args));
                    let name = crate::runtime::binary_name(&runtime.class(class).descriptor);
                    let short = name.rsplit('.').next().unwrap_or(&name).to_string();
                    shared_preferences(runtime, &short)
                },
            )
            // 창의 제목 줄 같은 꾸밈은 윈도우의 것이라 앱이 바꿀 수 없다. 받아 주기만 한다.
            .method("requestWindowFeature", "(I)Z", |_, _| {
                Ok(Some(Value::Int(1)))
            })
            .method(
                "setContentView",
                "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                |runtime, args| {
                    let Some(content) = reference(args, 1) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "setContentView(null)"));
                    };
                    set_content(runtime, this(args), content)
                },
            )
            .method(
                "setContentView",
                "(Landroid/view/View;)V",
                |runtime, args| {
                    let Some(content) = reference(args, 1) else {
                        return Err(runtime.throw(NULL_POINTER_EXCEPTION, "setContentView(null)"));
                    };
                    set_content(runtime, this(args), content)
                },
            )
            .method("setContentView", "(I)V", |runtime, args| {
                let content = inflate::inflate(runtime, this(args), int(args, 1) as u32, None)?;
                set_content(runtime, this(args), content)
            })
            .method("findViewById", "(I)Landroid/view/View;", |runtime, args| {
                let found = match activity(runtime, this(args))?.content {
                    Some(root) => ui::find_by_id(runtime, root, int(args, 1))?,
                    None => None,
                };
                // 화면을 담는 틀은 없으면 만든다. 앱이 가져온 부품(AppCompat)이 그 번호를 자기
                // 뷰에 옮겨 달았으면 그 뷰가 찾아진다.
                if found.is_none() && int(args, 1) == CONTENT_FRAME_ID {
                    return Ok(Some(Value::Ref(content_frame(runtime, this(args))?)));
                }
                // 화면 위쪽의 띠도 앱이 찾을 때 만든다.
                if found.is_none() && int(args, 1) == ACTION_BAR_ID {
                    return Ok(Some(Value::Ref(Some(action_bar(runtime, this(args))?))));
                }
                Ok(Some(Value::Ref(found)))
            }),
    )?;
    views::register(runtime)?;
    // 자바로 쓴 곁 클래스의 메서드들을 Rust로 구현한 클래스에 덧붙인다 (`Runtime::graft`).
    for (target, helper) in [
        ("Landroid/view/View;", "Landroid/view/ViewMore;"),
        ("Landroid/view/ViewGroup;", "Landroid/view/ViewGroupMore;"),
        ("Landroid/widget/TextView;", "Landroid/widget/TextViewMore;"),
        ("Landroid/app/Activity;", "Landroid/app/ActivityMore;"),
        ("Landroid/content/Context;", "Landroid/content/ContextMore;"),
        (
            "Landroid/content/res/Resources;",
            "Landroid/content/res/ResourcesMore;",
        ),
    ] {
        runtime.graft(target, helper)?;
    }
    Ok(())
}

/// 글자들로 `String[]`을 만든다.
pub(crate) fn string_array(runtime: &mut Runtime, texts: &[String]) -> Result<ObjRef> {
    let class = runtime.find_class("[Ljava/lang/String;")?;
    let array = runtime.new_array(class, texts.len() as i32)?;
    for (at, text) in texts.iter().enumerate() {
        let text = runtime.new_string(text)?;
        if let Some(crate::ArrayData::Ref(values)) = runtime.array_mut(array) {
            values[at] = Some(text);
        }
    }
    Ok(array)
}

/// 인자 없는 생성자로 객체를 만든다.
pub(crate) fn new_plain(runtime: &mut Runtime, class: &str) -> Result<Option<Value>> {
    let id = runtime.find_class(class)?;
    let object = runtime.new_object(id)?;
    runtime.call(class, "<init>()V", &[object.into()])?;
    Ok(Some(object.into()))
}

/// 이 창을 가진 화면. 찾지 못하면 맨 위 화면.
fn window_owner(runtime: &Runtime, window: Option<ObjRef>) -> Option<ObjRef> {
    let owner =
        window.and_then(
            |window| match runtime.get_field(window, "owner:Ljava/lang/Object;") {
                Ok(Value::Ref(owner)) => owner,
                _ => None,
            },
        );
    owner
        .filter(|&owner| activity(runtime, owner).is_ok())
        .or_else(|| screens::top(runtime))
}

/// 화면을 담는 틀의 번호 (`android.R.id.content`).
const CONTENT_FRAME_ID: i32 = 0x0102_0002;
/// 화면 위쪽의 띠의 번호. 폰에서는 숨겨진 번호라 앱이 이름("android:id/action_bar")으로
/// 찾는다. 이 수는 메아리만의 것이다.
pub(crate) const ACTION_BAR_ID: i32 = 0x0102_0fe0;
/// 띠와 화면을 담는 틀을 함께 담는 뷰의 번호 (메아리만의 것).
const DECOR_ID: i32 = 0x0102_0fe1;

/// 화면에 이미 있는, 화면을 담는 틀.
fn frame_in(runtime: &Runtime, content: ObjRef) -> Result<Option<ObjRef>> {
    Ok(match view(runtime, content)?.id {
        CONTENT_FRAME_ID => Some(content),
        DECOR_ID => ui::find_by_id(runtime, content, CONTENT_FRAME_ID)?,
        _ => None,
    })
}

/// 화면 위쪽의 띠 (`android.widget.Toolbar`). 메아리의 화면에는 평소에 띠가 없고, 앱이 띠를
/// 뷰로 찾을 때 처음 만든다: 띠와 화면을 담는 틀을 위아래로 담는 뷰가 화면의 뿌리가 된다.
fn action_bar(runtime: &mut Runtime, activity_object: ObjRef) -> Result<ObjRef> {
    if let Some(content) = activity(runtime, activity_object)?.content {
        if view(runtime, content)?.id == DECOR_ID {
            if let Some(bar) = ui::find_by_id(runtime, content, ACTION_BAR_ID)? {
                return Ok(bar);
            }
        }
    }
    let Some(frame) = content_frame(runtime, activity_object)? else {
        return Err(ErrorKind::Unsupported("화면을 담는 틀".into()).into());
    };
    const DECOR: &str = "Landroid/widget/LinearLayout;";
    const BAR: &str = "Landroid/widget/Toolbar;";
    const PARAMS: &str = "Landroid/widget/LinearLayout$LayoutParams;";
    const ADD: &str = "addView(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V";
    let context = Value::from(activity_object);
    let class = runtime.find_class(DECOR)?;
    let decor = runtime.new_object(class)?;
    // 만든 것은 곧바로 화면에 걸린다: 그 사이에 쓰레기 수집이 돌 틈은 없다.
    runtime.call(
        DECOR,
        "<init>(Landroid/content/Context;)V",
        &[decor.into(), context],
    )?;
    runtime.call_virtual(decor, "setOrientation(I)V", &[Value::Int(1)])?;
    view_mut(runtime, decor)?.id = DECOR_ID;
    let class = runtime.find_class(BAR)?;
    let bar = runtime.new_object(class)?;
    runtime.call(
        BAR,
        "<init>(Landroid/content/Context;)V",
        &[bar.into(), context],
    )?;
    view_mut(runtime, bar)?.id = ACTION_BAR_ID;
    runtime.call_virtual(bar, "asActionBar(Landroid/app/Activity;)V", &[context])?;
    let class = runtime.find_class(PARAMS)?;
    for (child, height, weight) in [(bar, -2, 0.0), (frame, 0, 1.0)] {
        let params = runtime.new_object(class)?;
        runtime.call(
            PARAMS,
            "<init>(IIF)V",
            &[
                params.into(),
                Value::Int(-1),
                Value::Int(height),
                Value::Float(weight),
            ],
        )?;
        view_mut(runtime, child)?.parent = Parent::None;
        runtime.call_virtual(decor, ADD, &[child.into(), params.into()])?;
    }
    attach(runtime, decor, Parent::Window)?;
    if let Native::Activity(data) = &mut runtime.object_mut(activity_object).native {
        data.content = Some(decor);
    }
    runtime.request_redraw();
    Ok(bar)
}

/// 뷰를 화면을 담는 틀에 꽉 차게 넣는다.
fn put_in_frame(runtime: &mut Runtime, frame: ObjRef, content: ObjRef) -> Result<Option<Value>> {
    const PARAMS: &str = "Landroid/widget/FrameLayout$LayoutParams;";
    let class = runtime.find_class(PARAMS)?;
    let params = runtime.new_object(class)?;
    runtime.call(
        PARAMS,
        "<init>(II)V",
        &[params.into(), Value::Int(-1), Value::Int(-1)],
    )?;
    runtime.call_virtual(
        frame,
        "addView(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
        &[content.into(), params.into()],
    )?;
    runtime.request_redraw();
    Ok(None)
}

/// 화면을 담는 틀 (`findViewById(android.R.id.content)`). 폰에서는 화면마다 언제나 있는
/// `FrameLayout`이다. 메아리는 앱이 찾을 때 처음 만들어 지금의 화면을 그 안으로 옮긴다
/// (찾지 않는 앱의 화면은 틀 없이 그대로다).
fn content_frame(runtime: &mut Runtime, activity_object: ObjRef) -> Result<Option<ObjRef>> {
    let content = activity(runtime, activity_object)?.content;
    if let Some(content) = content {
        if let Some(frame) = frame_in(runtime, content)? {
            return Ok(Some(frame));
        }
    }
    const FRAME: &str = "Landroid/widget/FrameLayout;";
    let class = runtime.find_class(FRAME)?;
    let frame = runtime.new_object(class)?;
    // 틀은 곧바로 화면에 걸린다: 그 사이에 쓰레기 수집이 돌 틈은 없다 (조용한 때에만 돈다).
    runtime.call(
        FRAME,
        "<init>(Landroid/content/Context;)V",
        &[frame.into(), activity_object.into()],
    )?;
    view_mut(runtime, frame)?.id = CONTENT_FRAME_ID;
    if let Some(content) = content {
        view_mut(runtime, content)?.parent = Parent::None;
    }
    attach(runtime, frame, Parent::Window)?;
    if let Native::Activity(data) = &mut runtime.object_mut(activity_object).native {
        data.content = Some(frame);
    }
    if let Some(content) = content {
        put_in_frame(runtime, frame, content)?;
    }
    runtime.request_redraw();
    Ok(Some(frame))
}

/// Activity의 화면을 이 뷰로 바꾼다.
fn set_content(
    runtime: &mut Runtime,
    activity_object: ObjRef,
    content: ObjRef,
) -> Result<Option<Value>> {
    // 화면을 담는 틀이 있으면 그 안의 것만 바꾼다.
    if let Some(root) = activity(runtime, activity_object)?.content {
        if let Some(frame) = frame_in(runtime, root)?.filter(|&frame| frame != content) {
            runtime.call_virtual(frame, "removeAllViews()V", &[])?;
            return put_in_frame(runtime, frame, content);
        }
    }
    attach(runtime, content, Parent::Window)?;
    if let Native::Activity(data) = &mut runtime.object_mut(activity_object).native {
        // 전에 있던 화면은 떼어 낸다.
        if let Some(old) = data.content.replace(content) {
            view_mut(runtime, old)?.parent = Parent::None;
        }
    }
    runtime.request_redraw();
    Ok(None)
}
