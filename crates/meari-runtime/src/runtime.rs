use std::collections::HashMap;
use std::rc::Rc;

use meari_dex::{access, Dex, EncodedValue};

use crate::class::{parse_method_descriptor, InitState, LoadedDex, NativeFn};
use crate::exec::{Executor, Interpreter};
use crate::heap::Heap;
use crate::java::{self, names};
use crate::{
    ArrayData, Body, Class, ClassId, Element, Error, ErrorKind, Kind, Method, MethodId, Native,
    NativeClass, ObjRef, Object, Result, Value,
};

/// 자바 메서드 호출이 이보다 깊어지면 StackOverflowError를 던진다.
const MAX_FRAMES: usize = 4096;
/// 네이티브 메서드를 거쳐 실행기로 다시 들어가는 깊이의 한도. 이 경로는 Rust 스택을
/// 쓰므로 작게 제한한다.
const MAX_NATIVE_DEPTH: usize = 64;
/// 상위 클래스를 따라 올라가며 준비하는 깊이의 한도.
const MAX_LINK_DEPTH: usize = 1024;
/// 배열 하나가 차지할 수 있는 최대 바이트 수. 넘으면 OutOfMemoryError를 던진다.
const MAX_ARRAY_BYTES: usize = 256 << 20;
/// 배열의 차원 수 한도 (자바 가상 머신 명세).
const MAX_ARRAY_DIMENSIONS: usize = 255;

/// AOSP에서 가져온 자바 기본 부품 (`third_party/aosp-libcore`를 변환한 것).
static CORE_DEX: &[u8] = include_bytes!("../core/core.dex");

thread_local! {
    /// 파싱해 둔 기본 부품. 런타임을 여러 번 만들어도 한 번만 파싱한다.
    static CORE: std::cell::OnceCell<Rc<LoadedDex>> = const { std::cell::OnceCell::new() };
}

fn core_dex() -> Result<Rc<LoadedDex>> {
    CORE.with(|cell| {
        if let Some(loaded) = cell.get() {
            return Ok(loaded.clone());
        }
        let loaded = Rc::new(LoadedDex::new(Dex::parse(CORE_DEX)?)?);
        Ok(cell.get_or_init(|| loaded).clone())
    })
}

/// 화면에 적어 둔 값들: (이름, 종류, 값을 적은 글).
pub type ActivityMeta = Vec<(String, &'static str, String)>;

/// 실행 중인 앱 하나의 세계: 클래스, 객체, 메서드 호출.
pub struct Runtime {
    pub(crate) classes: Vec<Class>,
    methods: Vec<Method>,
    by_descriptor: HashMap<String, ClassId>,
    /// 해석기가 한 번 찾은 것들 (클래스·필드·메서드 번호, 풀어 둔 명령어).
    pub(crate) exec_cache: crate::exec::cache::ExecCache,
    /// DEX에 있지만 아직 쓰인 적이 없어 준비하지 않은 클래스들.
    pending: HashMap<String, (Rc<LoadedDex>, usize)>,
    /// DEX 클래스의 메서드 가운데 런타임이 Rust로 대신 구현하는 것들.
    /// 키는 `Lcls;->name(sig)ret`. 클래스를 준비할 때 본문으로 끼워 넣는다.
    intrinsics: HashMap<String, NativeFn>,
    /// DEX의 클래스에 런타임이 덧붙이는 static 메서드들 (클래스, 이름, 모양, 구현).
    added_statics: Vec<(String, String, String, NativeFn)>,
    /// DEX의 클래스·인터페이스에 덧붙이는 인스턴스 메서드들 (인터페이스에서는 default 메서드가 된다).
    added_defaults: Vec<(String, String, String, NativeFn)>,
    pub(crate) heap: Heap,
    /// 검사용: 기회가 있을 때마다 쓰레기 수집을 한다 (환경 변수 `MEARI_GC_STRESS`가
    /// 있으면 켜진다).
    pub(crate) gc_stress: bool,
    /// 문자열 상수는 내용이 같으면 같은 객체여야 한다.
    pub(crate) interned: HashMap<String, ObjRef>,
    pub(crate) executor: Rc<dyn Executor>,
    /// 지금 실행 중인 자바 메서드의 수 (네이티브 포함).
    pub(crate) frames: usize,
    pub(crate) native_depth: usize,
    pub(crate) link_depth: usize,
    /// 마지막으로 catch 블록이 받은 예외와, 그때까지 지나온 위치들. 같은 예외를 다시
    /// 던지면(finally가 그렇게 한다) 처음 난 자리를 잃지 않도록 이어 붙인다.
    pub(crate) caught: Option<(ObjRef, Vec<String>)>,
    /// 수집이 비운 약한 참조들 가운데 자바 쪽이 아직 가져가지 않은 것 (줄에 세울 것들).
    pub(crate) cleared_references: Vec<ObjRef>,
    /// 약한 참조가 하나라도 만들어졌는가 (없으면 수집 때 찾아보지 않는다).
    pub(crate) has_weak_references: bool,
    /// 화면을 다시 그려야 하는 변화가 있었는가.
    redraw_requested: bool,
    /// 앱이 `System.out`·`System.err`에 쓴 글을 모아 두는 곳. `None`이면 이 프로그램의
    /// 표준 출력·표준 오류로 바로 내보낸다.
    console: Option<Vec<u8>>,
    /// 가상 경로의 연결과 열려 있는 파일들.
    pub(crate) files: crate::files::Files,
    /// 시스템 속성 (`System.getProperty`).
    properties: HashMap<String, String>,
    /// 실행 중인 앱의 패키지 이름. 앱 없이 런타임만 쓰는 경우는 `None`.
    package: Option<String>,
    /// 실행 중인 앱의 리소스 표. 앱 없이 쓰면 비어 있다.
    resources: Rc<meari_apk::Resources>,
    /// 앱 안의 파일(화면 XML, 그림)을 꺼내 주는 것. 앱 없이 쓰면 `None`.
    app_files: Option<Box<dyn AppFiles>>,
    /// 클립보드. 따로 정하지 않으면 이 프로그램 안에서만 기억한다.
    pub(crate) clipboard: Box<dyn crate::android::parts::Clipboard>,
    /// 앱이 내는 소리들.
    pub(crate) audio: crate::audio::Mixer,
    /// 앱이 만든 정규식들.
    pub(crate) regexes: crate::regex::Regexes,
    /// 앱이 열어 둔 데이터베이스들.
    pub(crate) databases: crate::android::db::Databases,
    /// 앱 전체에 하나 있는 객체 (`android.app.Application`). 매니페스트에 클래스가 적혀
    /// 있을 때만 있다.
    pub(crate) application: Option<ObjRef>,
    /// 매니페스트에 적힌 앱의 판 번호와 이름.
    pub(crate) app_version: (i32, Option<String>),
    /// 매니페스트에서 화면(Activity)마다 적어 둔 값들: (클래스 이름, [(이름, 종류, 값)]).
    /// 종류는 "s"(글), "i"(정수), "b"(참·거짓).
    pub(crate) activity_meta: Vec<(String, ActivityMeta)>,
    /// 앱을 켤 때 여는 화면의 클래스 이름.
    pub(crate) launcher_activity: Option<String>,
    /// `View.generateViewId`가 마지막으로 내준 번호.
    pub(crate) next_view_id: i32,
    /// 앱이 띄워 둔 알림들 (띄운 순서대로).
    pub(crate) notifications: Vec<AppNotification>,
    /// 알림이 뜨고 거둬진 일들 가운데 창이 아직 가져가지 않은 것.
    pub(crate) notification_events: Vec<NotificationEvent>,
    /// 앱의 테마가 어두운 바탕인가.
    dark_theme: bool,
    /// 매니페스트에 적힌 테마(스타일 리소스 번호): 앱 전체의 것과, 화면마다 따로 적은 것.
    app_theme: u32,
    activity_themes: Vec<(String, u32)>,
    /// 앱 창 안쪽의 크기. 앱이 화면 크기를 물으면 이것으로 대답한다.
    window_size: (i32, i32),
    /// 받아 주기는 했지만 하는 일이 없는 기능들의 이름. 같은 것은 한 번만 적는다.
    notices: Vec<String>,
    /// 글자의 크기를 재는 잣대. 화면을 처음 그릴 때 창이 준 것을 적어 둔다.
    pub(crate) text_measure: Option<Rc<dyn crate::canvas::TextMeasure>>,
    /// 앱의 이름 (매니페스트의 label). 모르면 비어 있다.
    pub(crate) app_label: String,
    /// 매니페스트에 적힌 자료 창구들: (클래스 이름, 맡은 이름들).
    /// 매니페스트의 자료 창구들: [클래스 이름, 맡은 이름들, 열려 있는가, 잠깐 허락하는가].
    pub(crate) providers: Vec<[String; 4]>,
    notices_taken: usize,
    /// 키보드 입력을 먼저 받는 뷰.
    pub(crate) focused_view: Option<ObjRef>,
    /// 쌓여 있는 화면(Activity)들. 마지막이 지금 보이는 것이다.
    pub(crate) activities: Vec<ObjRef>,
    /// 앱이 열어 달라고 한 화면들: (Intent, 요청 번호. 결과를 바라지 않으면 음수).
    pub(crate) activity_requests: Vec<(ObjRef, i32)>,
    /// 누르고 있는 터치.
    pub(crate) touch: Option<crate::android::screens::Press>,
    /// 떠 있는 대화 상자들. 마지막이 맨 위다.
    pub(crate) dialogs: Vec<crate::android::screens::DialogWindow>,
    /// 잠깐 뜨는 알림(Toast)의 글자.
    pub(crate) toast: Option<String>,
    /// 마지막으로 키를 누른 시각.
    pub(crate) key_down_time: i64,
    /// 자바 스레드들과 시계, main의 할 일 줄.
    pub(crate) threads: crate::threads::Threads,
}

/// 앱 꾸러미(APK) 안의 파일을 이름으로 꺼내 준다.
pub trait AppFiles {
    fn read(&mut self, name: &str) -> Result<Vec<u8>>;

    /// 꾸러미 안의 모든 파일 이름.
    fn names(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<R: std::io::Read + std::io::Seek> AppFiles for meari_apk::Apk<R> {
    fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        Ok(self.read_file(name)?)
    }

    fn names(&self) -> Vec<String> {
        self.file_names().map(str::to_string).collect()
    }
}

/// 처음부터 있는 시스템 속성. 앱이 보는 세계는 안드로이드(리눅스)다.
fn default_properties() -> HashMap<String, String> {
    [
        ("line.separator", "\n"),
        ("file.separator", "/"),
        ("path.separator", ":"),
        ("user.dir", "/"),
        ("file.encoding", "UTF-8"),
        ("os.name", "Linux"),
        ("java.vendor", "Meari"),
        // 안드로이드는 자바 버전을 0이라고 답한다 (없으면 버전을 읽는 라이브러리가 멈춘다).
        ("java.version", "0"),
        ("java.specification.version", "0.9"),
        ("java.vm.name", "Meari"),
        ("java.vm.version", "0"),
        ("os.arch", "x86_64"),
        ("os.version", "6.0"),
        ("java.io.tmpdir", "/data/local/tmp"),
        ("user.home", "/"),
        ("user.name", "root"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect()
}

fn invalid(why: impl Into<String>) -> Error {
    ErrorKind::InvalidCode(why.into()).into()
}

/// 디스크립터를 자바 식 이름으로 (`Ljava/lang/String;` → `java.lang.String`).
/// 배열은 자바의 `Class.getName()`처럼 디스크립터 꼴을 유지한다 (`[I`).
pub(crate) fn binary_name(descriptor: &str) -> String {
    let primitive = match descriptor {
        "Z" => "boolean",
        "B" => "byte",
        "C" => "char",
        "S" => "short",
        "I" => "int",
        "J" => "long",
        "F" => "float",
        "D" => "double",
        "V" => "void",
        _ => "",
    };
    if !primitive.is_empty() {
        return primitive.to_string();
    }
    match descriptor
        .strip_prefix('L')
        .and_then(|d| d.strip_suffix(';'))
    {
        Some(name) => name.replace('/', "."),
        None => descriptor.replace('/', "."),
    }
}

/// 앱이 띄운 알림 하나. 창은 이것을 윈도우의 알림으로 보여 준다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppNotification {
    /// 앱 안에서 이 알림을 가리키는 이름 (꼬리표|번호). 눌렸다고 알릴 때 쓴다.
    pub key: String,
    pub title: String,
    pub text: String,
    /// 앱이 거둘 때까지 떠 있는 알림인가 (서비스가 일하는 동안의 알림 등).
    pub ongoing: bool,
}

/// 알림에 생긴 일.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationEvent {
    /// 새로 떴거나, 같은 이름의 알림이 새 내용으로 바뀌었다.
    Posted(AppNotification),
    /// 거둬졌다 (이름).
    Cancelled(String),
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
            exec_cache: Default::default(),
            pending: HashMap::new(),
            intrinsics: HashMap::new(),
            added_statics: Vec::new(),
            added_defaults: Vec::new(),
            heap: Heap::default(),
            gc_stress: std::env::var_os("MEARI_GC_STRESS").is_some(),
            interned: HashMap::new(),
            executor,
            frames: 0,
            native_depth: 0,
            link_depth: 0,
            caught: None,
            cleared_references: Vec::new(),
            has_weak_references: false,
            redraw_requested: false,
            console: None,
            files: Default::default(),
            properties: default_properties(),
            package: None,
            resources: Rc::new(meari_apk::Resources::empty()),
            app_files: None,
            clipboard: Box::new(crate::android::parts::MemoryClipboard::default()),
            audio: crate::audio::Mixer::default(),
            regexes: Default::default(),
            databases: Default::default(),
            application: None,
            app_version: (0, None),
            activity_meta: Vec::new(),
            launcher_activity: None,
            next_view_id: 0,
            notifications: Vec::new(),
            notification_events: Vec::new(),
            dark_theme: false,
            app_theme: 0,
            activity_themes: Vec::new(),
            window_size: (480, 360),
            notices: Vec::new(),
            text_measure: None,
            app_label: String::new(),
            providers: Vec::new(),
            notices_taken: 0,
            focused_view: None,
            activities: Vec::new(),
            activity_requests: Vec::new(),
            touch: None,
            dialogs: Vec::new(),
            toast: None,
            key_down_time: 0,
            threads: crate::threads::Threads::new(),
        };
        // 그냥 켜면 쓸어 낸 자리를 다시 쓰지 않아, 지워진 객체를 가리키는 잘못이 바로
        // 드러난다. `reuse`로 켜면 자리를 다시 쓰는 평소의 길을 자주 지나가게 한다.
        runtime.heap.quarantine =
            runtime.gc_stress && std::env::var_os("MEARI_GC_STRESS").is_some_and(|v| v != "reuse");
        // AOSP에서 가져온 자바 기본 부품을 먼저 올리고(쓰일 때 준비된다), 그 위에
        // 런타임이 직접 구현하는 클래스들을 등록한다.
        runtime.load_shared_dex(core_dex()?)?;
        java::register(&mut runtime)?;
        crate::intrinsics::register(&mut runtime)?;
        crate::bigint::register(&mut runtime);
        crate::serial::register(&mut runtime);
        crate::regex::register(&mut runtime);
        crate::files::register(&mut runtime)?;
        crate::threads::register(&mut runtime);
        crate::reflect::register(&mut runtime)?;
        crate::annot::register(&mut runtime);
        crate::annot::graft(&mut runtime)?;
        crate::lowlevel::register(&mut runtime);
        Ok(runtime)
    }

    // ---- 클래스 ----

    /// DEX의 클래스들을 등록한다. 각 클래스는 처음 쓰일 때 준비된다.
    pub fn load_dex(&mut self, dex: Dex) -> Result<()> {
        self.load_shared_dex(Rc::new(LoadedDex::new(dex)?))
    }

    /// 앱의 DEX를 등록한다. 앱이 안드로이드(또는 자기의 앞선 DEX)와 같은 이름의 클래스를 담아
    /// 왔으면 폰에서처럼 먼저 있던 것이 이기고 앱의 것은 쓰이지 않는다.
    pub fn load_app_dex(&mut self, dex: Dex) -> Result<()> {
        let loaded = Rc::new(LoadedDex::new(dex)?);
        let mut skipped = 0usize;
        let mut first = String::new();
        for (index, class) in loaded.dex.classes().iter().enumerate() {
            let descriptor = loaded.dex.type_descriptor(class.class).unwrap_or_default();
            if self.by_descriptor.contains_key(descriptor) || self.pending.contains_key(descriptor)
            {
                if skipped == 0 {
                    first = binary_name(descriptor);
                }
                skipped += 1;
                continue;
            }
            self.pending
                .insert(descriptor.to_string(), (loaded.clone(), index));
        }
        if skipped > 0 {
            self.notice(format!(
                "앱이 담아 온 클래스 {skipped}개는 같은 이름이 이미 있어 쓰지 않음 ({first} 등)"
            ));
        }
        Ok(())
    }

    pub(crate) fn load_shared_dex(&mut self, loaded: Rc<LoadedDex>) -> Result<()> {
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
        if self.by_descriptor.contains_key(&definition.descriptor)
            || self.pending.contains_key(&definition.descriptor)
        {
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
        // Rust로 쓴 정적 초기화. 클래스가 처음 쓰일 때 한 번 불린다.
        let mut clinit = None;
        for method in definition.methods {
            let (params, ret) = parse_method_descriptor(&method.descriptor)?;
            let key = format!("{}{}", method.name, method.descriptor);
            if key == "<clinit>()V" {
                clinit = Some(MethodId(self.methods.len() as u32));
            }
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
            source: None,
            descriptor: definition.descriptor,
            superclass,
            interfaces,
            access_flags: definition.access_flags,
            methods,
            fields: HashMap::new(),
            field_defaults,
            transient_fields: Vec::new(),
            field_flags: HashMap::new(),
            static_fields: HashMap::new(),
            statics: Vec::new(),
            clinit,
            init: if clinit.is_some() {
                InitState::NotStarted
            } else {
                InitState::Done
            },
            element: None,
            mirror: None,
        });
        Ok(id)
    }

    /// 디스크립터로 클래스를 찾는다. DEX의 클래스라면 필요할 때 준비하고, 배열
    /// 클래스(`[I`, `[Ljava/lang/String;`)는 필요할 때 만든다.
    pub fn find_class(&mut self, descriptor: &str) -> Result<ClassId> {
        if let Some(&id) = self.by_descriptor.get(descriptor) {
            return Ok(id);
        }
        if descriptor.starts_with('[') {
            return self.define_array_class(descriptor);
        }
        let Some((dex, index)) = self.pending.remove(descriptor) else {
            return Err(ErrorKind::ClassNotFound(descriptor.to_string()).into());
        };
        if self.link_depth >= MAX_LINK_DEPTH {
            return Err(invalid("상위 클래스가 너무 깊게 이어집니다"));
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

    /// 있는 클래스면 준비해서 돌려주고, 없거나 준비하지 못하면 `None`.
    pub(crate) fn lookup_class(&mut self, descriptor: &str) -> Option<ClassId> {
        let known = self.by_descriptor.contains_key(descriptor)
            || self.pending.contains_key(descriptor)
            || descriptor.starts_with('[');
        if !known {
            return None;
        }
        self.find_class(descriptor).ok()
    }

    fn define_array_class(&mut self, descriptor: &str) -> Result<ClassId> {
        let dimensions = descriptor.len() - descriptor.trim_start_matches('[').len();
        if dimensions > MAX_ARRAY_DIMENSIONS {
            return Err(invalid("배열의 차원이 너무 많습니다"));
        }
        // 바깥 차원부터 하나씩 안쪽으로 들어가며 만든다 (재귀 대신 반복).
        let mut element = match &descriptor[dimensions..] {
            "Z" => Element::Boolean,
            "B" => Element::Byte,
            "C" => Element::Char,
            "S" => Element::Short,
            "I" => Element::Int,
            "J" => Element::Long,
            "F" => Element::Float,
            "D" => Element::Double,
            class if class.starts_with('L') => Element::Ref(self.find_class(class)?),
            _ => return Err(ErrorKind::ClassNotFound(descriptor.to_string()).into()),
        };
        let object = self.find_class(names::OBJECT)?;
        let mut id = None;
        for depth in (0..dimensions).rev() {
            let name = &descriptor[depth..];
            let class = match self.by_descriptor.get(name) {
                Some(&existing) => existing,
                None => {
                    let new = ClassId(self.classes.len() as u32);
                    self.by_descriptor.insert(name.to_string(), new);
                    self.classes.push(Class {
                        source: None,
                        descriptor: name.to_string(),
                        superclass: Some(object),
                        interfaces: Vec::new(),
                        access_flags: access::PUBLIC | access::FINAL,
                        methods: HashMap::new(),
                        fields: HashMap::new(),
                        field_defaults: Vec::new(),
                        transient_fields: Vec::new(),
                        field_flags: HashMap::new(),
                        static_fields: HashMap::new(),
                        statics: Vec::new(),
                        clinit: None,
                        init: InitState::Done,
                        element: Some(element),
                        mirror: None,
                    });
                    new
                }
            };
            element = Element::Ref(class);
            id = Some(class);
        }
        id.ok_or_else(|| ErrorKind::ClassNotFound(descriptor.to_string()).into())
    }

    /// DEX의 클래스 하나를 쓸 수 있게 준비한다: 상위 클래스를 찾고, 필드 자리를
    /// 정하고, 메서드를 등록한다. 정적 초기화는 처음 쓰일 때 따로 한다.
    fn link(&mut self, loaded: &Rc<LoadedDex>, index: usize) -> Result<ClassId> {
        let dex = &loaded.dex;
        let definition = &dex.classes()[index];
        let text = |i| dex.string(i).unwrap_or_default();
        let type_of = |i| dex.type_descriptor(i).unwrap_or_default();
        let bad_type =
            |descriptor: &str| invalid(format!("필드 타입이 잘못되었습니다: {descriptor}"));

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
        let mut transient_fields = Vec::new();
        let mut field_flags = HashMap::new();
        for field in definition
            .instance_fields
            .iter()
            .chain(&definition.static_fields)
        {
            let id = &dex.fields()[field.field as usize];
            let key = format!("{}:{}", text(id.name), type_of(id.type_));
            field_flags.insert(key, field.access_flags);
        }
        for field in &definition.instance_fields {
            let id = &dex.fields()[field.field as usize];
            let descriptor = type_of(id.type_);
            let kind = Kind::of(descriptor).ok_or_else(|| bad_type(descriptor))?;
            let key = format!("{}:{descriptor}", text(id.name));
            if field.access_flags & access::TRANSIENT_OR_VARARGS != 0 {
                transient_fields.push(key.clone());
            }
            fields.insert(key, field_defaults.len());
            field_defaults.push(kind.default_value());
        }

        let mut static_fields = HashMap::new();
        let mut statics = Vec::new();
        for (position, field) in definition.static_fields.iter().enumerate() {
            let id = &dex.fields()[field.field as usize];
            let descriptor = type_of(id.type_);
            let kind = Kind::of(descriptor).ok_or_else(|| bad_type(descriptor))?;
            // DEX에 초기값이 적혀 있으면 그것으로, 없으면 0/null로 시작한다.
            let value = match definition.static_values.get(position) {
                None => kind.default_value(),
                Some(&constant) => {
                    let value = match constant {
                        EncodedValue::Byte(v) => Value::Int(v as i32),
                        EncodedValue::Short(v) => Value::Int(v as i32),
                        EncodedValue::Char(v) => Value::Int(v as i32),
                        EncodedValue::Int(v) => Value::Int(v),
                        EncodedValue::Boolean(v) => Value::Int(v as i32),
                        EncodedValue::Long(v) => Value::Long(v),
                        EncodedValue::Float(v) => Value::Float(v),
                        EncodedValue::Double(v) => Value::Double(v),
                        EncodedValue::Null => Value::NULL,
                        EncodedValue::String(s) => self.intern_string(text(s))?.into(),
                        EncodedValue::Type(t) => {
                            let class = self.find_class(type_of(t))?;
                            self.class_object(class)?.into()
                        }
                    };
                    if !kind.matches(value) {
                        return Err(invalid("static 필드의 초기값이 타입과 맞지 않습니다"));
                    }
                    value
                }
            };
            static_fields.insert(format!("{}:{descriptor}", text(id.name)), statics.len());
            statics.push(value);
        }

        // 메서드는 클래스 준비가 실패하지 않는 것이 확인된 뒤에 등록한다.
        let mut new_methods = Vec::new();
        // 위에서 다른 클래스를 준비했을 수 있으므로 번호는 여기서 정한다.
        let class_id = ClassId(self.classes.len() as u32);
        for method in definition
            .direct_methods
            .iter()
            .chain(&definition.virtual_methods)
        {
            let id = &dex.methods()[method.method as usize];
            let descriptor = dex.proto_descriptor(id.proto).unwrap_or_default();
            let (params, ret) = parse_method_descriptor(&descriptor)?;
            let full_name = format!("{}->{}{descriptor}", type_of(id.class), text(id.name));
            let intrinsic = self.intrinsics.get(&full_name).cloned();
            new_methods.push(Method {
                class: class_id,
                name: text(id.name).to_string(),
                descriptor,
                access_flags: method.access_flags,
                params,
                ret,
                body: match (intrinsic, &method.code) {
                    // 런타임이 Rust로 대신 구현하는 메서드 (원래 native이든 아니든).
                    (Some(native), _) => Body::Native(native),
                    (None, Some(code)) => Body::Bytecode {
                        dex: loaded.clone(),
                        code: Rc::new(code.clone()),
                    },
                    (None, None) => Body::None,
                },
            });
        }

        // 이 클래스에 덧붙이기로 한 static 메서드 (DEX에 같은 것이 있으면 DEX의 것이 이긴다).
        let own = type_of(definition.class);
        for (class, name, descriptor, native) in &self.added_statics {
            let exists = new_methods
                .iter()
                .any(|method| method.name == *name && method.descriptor == *descriptor);
            if class != own || exists {
                continue;
            }
            let (params, ret) = parse_method_descriptor(descriptor)?;
            new_methods.push(Method {
                class: class_id,
                name: name.clone(),
                descriptor: descriptor.clone(),
                access_flags: access::PUBLIC | access::STATIC,
                params,
                ret,
                body: Body::Native(native.clone()),
            });
        }

        // 덧붙이기로 한 인스턴스 메서드 (인터페이스의 것은 구현한 클래스들이 물려받는다).
        for (class, name, descriptor, native) in &self.added_defaults {
            let exists = new_methods
                .iter()
                .any(|method| method.name == *name && method.descriptor == *descriptor);
            if class != own || exists {
                continue;
            }
            let (params, ret) = parse_method_descriptor(descriptor)?;
            new_methods.push(Method {
                class: class_id,
                name: name.clone(),
                descriptor: descriptor.clone(),
                access_flags: access::PUBLIC,
                params,
                ret,
                body: Body::Native(native.clone()),
            });
        }

        let mut methods = HashMap::new();
        let mut clinit = None;
        for method in new_methods {
            let key = format!("{}{}", method.name, method.descriptor);
            let id = MethodId(self.methods.len() as u32);
            if key == "<clinit>()V" {
                clinit = Some(id);
            }
            methods.insert(key, id);
            self.methods.push(method);
        }
        let descriptor = type_of(definition.class).to_string();
        self.by_descriptor.insert(descriptor.clone(), class_id);
        self.classes.push(Class {
            source: Some((loaded.clone(), index)),
            descriptor,
            superclass,
            interfaces,
            access_flags: definition.access_flags,
            methods,
            fields,
            field_defaults,
            transient_fields,
            field_flags,
            static_fields,
            statics,
            clinit,
            init: InitState::NotStarted,
            element: None,
            mirror: None,
        });
        Ok(class_id)
    }

    /// 클래스의 정적 초기화(`<clinit>`)를 아직 안 했으면 한다. 상위 클래스가 먼저다.
    /// 객체를 만들거나, static 메서드를 부르거나, static 필드를 쓰기 전에 불린다.
    pub fn ensure_initialized(&mut self, class: ClassId) -> Result<()> {
        match self.class(class).init {
            // 초기화 도중에 자기 자신을 다시 쓰는 것은 허용된다.
            InitState::Done | InitState::InProgress => return Ok(()),
            InitState::Failed => {
                let name = binary_name(&self.class(class).descriptor);
                return Err(self.throw(
                    names::NO_CLASS_DEF_FOUND_ERROR,
                    &format!("Could not initialize class {name}"),
                ));
            }
            InitState::NotStarted => {}
        }
        self.classes[class.0 as usize].init = InitState::InProgress;
        let result = self.run_initializers(class);
        self.classes[class.0 as usize].init = match result {
            Ok(()) => InitState::Done,
            Err(_) => InitState::Failed,
        };
        result
    }

    fn run_initializers(&mut self, class: ClassId) -> Result<()> {
        if let Some(superclass) = self.class(class).superclass {
            self.ensure_initialized(superclass)?;
        }
        let Some(clinit) = self.class(class).clinit else {
            return Ok(());
        };
        let Err(error) = self.invoke(clinit, &[]) else {
            return Ok(());
        };
        // 초기화 블록에서 난 예외는 ExceptionInInitializerError로 감싼다 (Error는 그대로).
        let ErrorKind::Exception { object, .. } = error.kind else {
            return Err(error);
        };
        let error_class = self.find_class(names::ERROR)?;
        if self.is_subclass(self.class_of(object), error_class) {
            return Err(error);
        }
        let class = self.find_class(names::EXCEPTION_IN_INITIALIZER_ERROR)?;
        let wrapper = self.new_object(class)?;
        self.object_mut(wrapper).native = Native::Throwable {
            message: None,
            cause: Some(object),
        };
        let mut wrapped = self.exception(wrapper);
        wrapped.trace = error.trace;
        Err(wrapped)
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

    /// 객체의 클래스에서 실제로 불릴 메서드를 찾는다: 클래스와 상위 클래스들을 먼저
    /// 보고, 없으면 구현한 인터페이스들의 default 메서드를 본다.
    pub fn find_virtual(&self, class: ClassId, key: &str) -> Option<MethodId> {
        if let Some(method) = self.find_method(class, key) {
            if !matches!(self.method(method).body, Body::None) {
                return Some(method);
            }
        }
        let mut current = Some(class);
        while let Some(id) = current {
            let class = self.class(id);
            if let Some(method) = self.find_default(&class.interfaces, key, 0) {
                return Some(method);
            }
            current = class.superclass;
        }
        // 본문 있는 것이 없으면 추상 선언이라도 돌려준다 (호출하면 오류가 난다).
        self.find_method(class, key)
    }

    pub(crate) fn find_default(
        &self,
        interfaces: &[ClassId],
        key: &str,
        depth: usize,
    ) -> Option<MethodId> {
        if depth > MAX_LINK_DEPTH {
            return None;
        }
        interfaces.iter().find_map(|&interface| {
            let class = self.class(interface);
            match class.methods.get(key) {
                Some(&method) if !matches!(self.method(method).body, Body::None) => Some(method),
                _ => self.find_default(&class.interfaces, key, depth + 1),
            }
        })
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

    /// static 필드를 찾는다: 클래스 자신, 구현한 인터페이스들, 상위 클래스 순서.
    /// `(필드가 선언된 클래스, 그 안의 자리)`를 돌려준다.
    pub fn find_static_field(&self, class: ClassId, key: &str) -> Option<(ClassId, usize)> {
        self.find_static_field_in(class, key, 0)
    }

    fn find_static_field_in(
        &self,
        id: ClassId,
        key: &str,
        depth: usize,
    ) -> Option<(ClassId, usize)> {
        if depth > MAX_LINK_DEPTH {
            return None;
        }
        let class = self.class(id);
        if let Some(&slot) = class.static_fields.get(key) {
            return Some((id, slot));
        }
        class
            .interfaces
            .iter()
            .chain(class.superclass.iter())
            .find_map(|&parent| self.find_static_field_in(parent, key, depth + 1))
    }

    /// DEX에 있는 클래스의 메서드 하나를 Rust 구현으로 바꿔 끼운다. 그 클래스가
    /// 준비되기 전에(보통 런타임을 만들 때) 불러야 한다.
    pub fn register_intrinsic(
        &mut self,
        class: &str,
        name: &str,
        descriptor: &str,
        body: impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> + 'static,
    ) {
        self.intrinsics
            .insert(format!("{class}->{name}{descriptor}"), Rc::new(body));
    }

    /// DEX에 있는 클래스에 그 클래스에는 없는 static 메서드를 덧붙인다 (가져온 옛 자바 부품에
    /// 요즘 자바의 메서드를 더할 때 쓴다). 그 클래스가 준비되기 전에 불러야 한다.
    pub(crate) fn add_static_method(
        &mut self,
        class: &str,
        name: &str,
        descriptor: &str,
        body: impl Fn(&mut Runtime, &[Value]) -> Result<Option<Value>> + 'static,
    ) {
        self.added_statics.push((
            class.to_string(),
            name.to_string(),
            descriptor.to_string(),
            Rc::new(body),
        ));
    }

    /// DEX에 있는 클래스·인터페이스에 그쪽에는 없는 메서드를 덧붙이되, 하는 일은 자바로 쓴
    /// static 메서드(`helper` 클래스의 `helper_key`)에 맡긴다. 인스턴스 메서드이면 받는 객체가
    /// 그 static 메서드의 첫 인자가 된다. 가져온 옛 인터페이스(`Map` 등)에 요즘 자바의 default
    /// 메서드를 더할 때 쓴다. 그 클래스가 준비되기 전에 불러야 한다.
    pub(crate) fn forward_method(
        &mut self,
        class: &str,
        name: &str,
        descriptor: &str,
        is_static: bool,
        helper: &'static str,
        helper_key: String,
    ) {
        let body: NativeFn = Rc::new(move |runtime: &mut Runtime, args: &[Value]| {
            runtime.call(helper, &helper_key, args)
        });
        let entry = (
            class.to_string(),
            name.to_string(),
            descriptor.to_string(),
            body,
        );
        if is_static {
            self.added_statics.push(entry);
        } else {
            self.added_defaults.push(entry);
        }
    }

    /// 런타임이 Rust로 구현한 클래스(`target`)에, 자바로 쓴 곁 클래스(`helper`)의 public static
    /// 메서드들을 덧붙인다. 첫 인자가 `target` 타입인 것은 인스턴스 메서드가 되고(받는 객체가 그
    /// 첫 인자), 아닌 것은 static 메서드가 된다. `target`에 이미 있는 메서드는 건드리지 않는다.
    /// 하는 일이 적은 메서드 수백 개를 Rust 대신 자바로 쓸 수 있게 하는 길이다.
    pub(crate) fn graft(&mut self, target: &str, helper: &'static str) -> Result<()> {
        let target_id = self.find_class(target)?;
        let Some((loaded, index)) = self.pending.get(helper).cloned() else {
            return Err(ErrorKind::ClassNotFound(helper.to_string()).into());
        };
        let dex = &loaded.dex;
        let definition = &dex.classes()[index];
        let wanted = access::PUBLIC | access::STATIC;
        for method in &definition.direct_methods {
            if method.access_flags & wanted != wanted {
                continue;
            }
            let id = &dex.methods()[method.method as usize];
            let name = dex.string(id.name).unwrap_or_default().to_string();
            let helper_descriptor = dex.proto_descriptor(id.proto).unwrap_or_default();
            if name.starts_with('<') {
                continue;
            }
            let receiver = format!("({target}");
            let (descriptor, flags) = match helper_descriptor.strip_prefix(&receiver) {
                Some(rest) => (format!("({rest}"), access::PUBLIC),
                None => (helper_descriptor.clone(), wanted),
            };
            let key = format!("{name}{descriptor}");
            if self.class(target_id).methods.contains_key(&key) {
                continue;
            }
            let (params, ret) = parse_method_descriptor(&descriptor)?;
            let helper_key = format!("{name}{helper_descriptor}");
            let body: NativeFn = Rc::new(move |runtime: &mut Runtime, args: &[Value]| {
                runtime.call(helper, &helper_key, args)
            });
            let method_id = MethodId(self.methods.len() as u32);
            self.methods.push(Method {
                class: target_id,
                name,
                descriptor,
                access_flags: flags,
                params,
                ret,
                body: Body::Native(body),
            });
            self.classes[target_id.0 as usize]
                .methods
                .insert(key, method_id);
        }
        self.exec_cache.forget_methods();
        Ok(())
    }

    /// 런타임이 직접 구현하는 클래스에 static 필드를 더한다. `key`는 `name:type`.
    pub(crate) fn add_static_field(&mut self, class: ClassId, key: &str, value: Value) {
        let class = &mut self.classes[class.0 as usize];
        class
            .static_fields
            .insert(key.to_string(), class.statics.len());
        class.statics.push(value);
    }

    /// 앱이 보는 폴더(`/data/data/…` 같은 가상 경로)를 이 컴퓨터의 폴더에 잇는다.
    /// 잇지 않은 경로는 앱에게 없는 파일로 보인다.
    pub fn mount(&mut self, virtual_dir: &str, host: impl Into<std::path::PathBuf>) {
        self.files.mount(virtual_dir, host.into());
    }

    /// 가상 경로에 해당하는 이 컴퓨터의 경로. 이어지지 않은 곳이면 `None`.
    pub fn host_path(&self, virtual_path: &str) -> Option<std::path::PathBuf> {
        self.files.host_path(virtual_path)
    }

    /// 시스템 속성을 정한다 (`System.getProperty`로 읽힌다).
    pub fn set_property(&mut self, key: &str, value: &str) {
        self.properties.insert(key.to_string(), value.to_string());
    }

    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    /// 실행 중인 앱의 패키지 이름을 정한다. 앱의 저장 폴더 경로가 여기서 나온다.
    pub fn set_package(&mut self, package: &str) {
        self.package = Some(package.to_string());
    }

    pub fn package(&self) -> Option<&str> {
        self.package.as_deref()
    }

    /// 실행 중인 앱의 리소스 표를 정한다.
    pub fn set_resources(&mut self, resources: meari_apk::Resources) {
        self.resources = Rc::new(resources);
    }

    pub fn resources(&self) -> Rc<meari_apk::Resources> {
        self.resources.clone()
    }

    /// 앱 안의 파일을 꺼낼 곳을 정한다.
    pub fn set_app_files(&mut self, files: Box<dyn AppFiles>) {
        self.app_files = Some(files);
    }

    /// 앱을 켤 때 여는 화면의 클래스 이름을 알려 준다.
    pub fn set_launcher_activity(&mut self, class_name: &str) {
        self.launcher_activity = Some(class_name.to_string());
    }

    /// 매니페스트에 적힌 화면 하나와 그 화면에 적어 둔 값들을 알려 준다.
    pub fn add_activity_meta(&mut self, class_name: &str, values: ActivityMeta) {
        self.activity_meta.push((class_name.to_string(), values));
    }

    /// 앱의 판 번호와 이름을 정한다 (매니페스트의 versionCode, versionName).
    pub fn set_app_version(&mut self, code: i32, name: Option<String>) {
        self.app_version = (code, name);
    }

    /// 클립보드를 이 컴퓨터의 것과 잇는다 (창을 가진 쪽이 부른다).
    pub fn set_clipboard(&mut self, clipboard: Box<dyn crate::android::parts::Clipboard>) {
        self.clipboard = clipboard;
    }

    /// 앱 안의 모든 파일 이름. 앱 없이 쓰면 비어 있다.
    pub fn app_file_names(&self) -> Vec<String> {
        self.app_files
            .as_ref()
            .map_or(Vec::new(), |files| files.names())
    }

    /// 앱 안의 파일 하나를 읽는다 (`res/layout/main.xml` 등).
    pub fn read_app_file(&mut self, name: &str) -> Result<Vec<u8>> {
        match &mut self.app_files {
            Some(files) => files.read(name),
            None => Err(ErrorKind::Apk(format!(
                "앱 없이 실행 중이라 {name} 파일을 읽을 수 없습니다"
            ))
            .into()),
        }
    }

    /// 앱의 테마가 어두운 바탕인지 정한다. 뷰의 기본 색이 여기서 갈린다.
    pub fn set_dark_theme(&mut self, dark: bool) {
        self.dark_theme = dark;
    }

    pub fn dark_theme(&self) -> bool {
        self.dark_theme
    }

    /// 매니페스트의 테마를 알려 준다. `class_name`이 없으면 앱 전체의 테마다.
    pub fn set_manifest_theme(&mut self, class_name: Option<&str>, style: u32) {
        match class_name {
            Some(name) => self.activity_themes.push((name.to_string(), style)),
            None => self.app_theme = style,
        }
    }

    /// 그 화면(클래스 이름)에 따로 적힌 테마.
    pub(crate) fn activity_theme(&self, class_name: &str) -> Option<u32> {
        self.activity_themes
            .iter()
            .find(|(name, _)| name == class_name)
            .map(|(_, style)| *style)
    }

    /// 앱 전체의 테마 (없으면 0).
    pub(crate) fn app_theme(&self) -> u32 {
        self.app_theme
    }

    /// 앱 창 안쪽의 크기를 알려 둔다.
    pub fn set_window_size(&mut self, width: i32, height: i32) {
        self.window_size = (width, height);
    }

    pub fn window_size(&self) -> (i32, i32) {
        self.window_size
    }

    /// 받아 주기는 했지만 아직 하는 일이 없는 기능을 적어 둔다. 조용히 넘기지 않기
    /// 위한 것으로, 플레이어가 꺼내서 기록에 남긴다. 같은 이름은 한 번만 적는다.
    /// 키보드 입력을 먼저 받는 뷰.
    pub fn focused_view(&self) -> Option<ObjRef> {
        self.focused_view
    }

    pub fn set_focused_view(&mut self, view: Option<ObjRef>) {
        self.focused_view = view;
    }

    pub fn notice(&mut self, what: impl Into<String>) {
        let what = what.into();
        if !self.notices.contains(&what) {
            self.notices.push(what);
        }
    }

    /// 지난번에 꺼낸 뒤로 새로 적힌 것들.
    pub fn take_notices(&mut self) -> Vec<String> {
        let new = self.notices[self.notices_taken..].to_vec();
        self.notices_taken = self.notices.len();
        new
    }

    /// 앱이 `System.out`·`System.err`에 쓰는 글을 화면에 내보내지 않고 모아 둔다 (테스트용).
    pub fn capture_console(&mut self) {
        self.console.get_or_insert_with(Vec::new);
    }

    /// 모아 둔 글을 꺼낸다. `capture_console`을 부르지 않았으면 비어 있다.
    pub fn take_console_output(&mut self) -> Vec<u8> {
        self.console
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// `System.out`(error가 false) 또는 `System.err`에 쓴다. 내보낼 곳이 없어도(콘솔
    /// 없는 창 프로그램 등) 앱은 계속 돌아야 하므로 쓰기 오류는 무시한다.
    pub(crate) fn write_console(&mut self, error: bool, bytes: &[u8]) {
        use std::io::Write;
        match &mut self.console {
            Some(captured) => captured.extend_from_slice(bytes),
            None if error => drop(std::io::stderr().write_all(bytes)),
            None => drop(std::io::stdout().write_all(bytes)),
        }
    }

    pub fn static_field(&self, class: ClassId, slot: usize) -> Value {
        self.class(class).statics[slot]
    }

    pub fn set_static_field(&mut self, class: ClassId, slot: usize, value: Value) {
        self.classes[class.0 as usize].statics[slot] = value;
    }

    /// `class` 타입의 값을 `of` 타입의 자리에 넣을 수 있는가: 같은 클래스이거나,
    /// `of`를 상속·구현하거나, 원소끼리 그런 관계인 배열이다.
    pub fn is_subclass(&self, class: ClassId, of: ClassId) -> bool {
        if class == of {
            return true;
        }
        let key = (class.0, of.0);
        if let Some(&known) = self.exec_cache.subclass.borrow().get(&key) {
            return known;
        }
        let answer = self.is_subclass_uncached(class, of);
        self.exec_cache.subclass.borrow_mut().insert(key, answer);
        answer
    }

    fn is_subclass_uncached(&self, class: ClassId, of: ClassId) -> bool {
        let (info, target) = (self.class(class), self.class(of));
        if let (Some(Element::Ref(a)), Some(Element::Ref(b))) = (info.element, target.element) {
            return self.is_subclass(a, b);
        }
        // 배열은 어떤 것이든 통째로 저장할 수 있고 베낄 수 있다.
        if info.element.is_some()
            && matches!(
                target.descriptor.as_str(),
                "Ljava/io/Serializable;" | "Ljava/lang/Cloneable;"
            )
        {
            return true;
        }
        info.superclass
            .into_iter()
            .chain(info.interfaces.iter().copied())
            .any(|parent| self.is_subclass(parent, of))
    }

    /// 클래스를 나타내는 `java.lang.Class` 객체. 클래스마다 하나다.
    pub fn class_object(&mut self, class: ClassId) -> Result<ObjRef> {
        if let Some(mirror) = self.class(class).mirror {
            return Ok(mirror);
        }
        let class_class = self.find_class(names::CLASS)?;
        let mirror = self.heap.alloc(Object {
            class: class_class,
            fields: Vec::new(),
            native: Native::Class(class),
        });
        self.classes[class.0 as usize].mirror = Some(mirror);
        Ok(mirror)
    }

    // ---- 객체 ----

    /// 필드가 모두 0/null인 새 객체를 만든다. 생성자는 부르지 않는다.
    pub fn new_object(&mut self, class: ClassId) -> Result<ObjRef> {
        let info = self.class(class);
        let abstract_or_interface = info.access_flags & (access::ABSTRACT | access::INTERFACE) != 0;
        if abstract_or_interface || info.element.is_some() {
            let name = binary_name(&info.descriptor);
            return Err(self.throw(names::INSTANTIATION_ERROR, &name));
        }
        self.ensure_initialized(class)?;
        let fields = self.class(class).field_defaults.clone();
        Ok(self.heap.alloc(Object {
            class,
            fields,
            native: Native::None,
        }))
    }

    /// 원소가 모두 0/null인 새 배열을 만든다. `class`는 배열 클래스여야 한다.
    pub fn new_array(&mut self, class: ClassId, length: i32) -> Result<ObjRef> {
        let Some(element) = self.class(class).element else {
            return Err(invalid("배열이 아닌 클래스로 배열을 만들려 했습니다"));
        };
        if length < 0 {
            return Err(self.throw(names::NEGATIVE_ARRAY_SIZE_EXCEPTION, &length.to_string()));
        }
        let length = length as usize;
        let element_bytes = match element {
            Element::Boolean | Element::Byte => 1,
            Element::Char | Element::Short => 2,
            Element::Int | Element::Float => 4,
            Element::Long | Element::Double | Element::Ref(_) => 8,
        };
        if length > MAX_ARRAY_BYTES / element_bytes {
            return Err(self.throw(names::OUT_OF_MEMORY_ERROR, "배열이 너무 큽니다"));
        }
        let data = match element {
            Element::Boolean => ArrayData::Boolean(vec![0; length]),
            Element::Byte => ArrayData::Byte(vec![0; length]),
            Element::Char => ArrayData::Char(vec![0; length]),
            Element::Short => ArrayData::Short(vec![0; length]),
            Element::Int => ArrayData::Int(vec![0; length]),
            Element::Long => ArrayData::Long(vec![0; length]),
            Element::Float => ArrayData::Float(vec![0.0; length]),
            Element::Double => ArrayData::Double(vec![0.0; length]),
            Element::Ref(_) => ArrayData::Ref(vec![None; length]),
        };
        Ok(self.heap.alloc(Object {
            class,
            fields: Vec::new(),
            native: Native::Array(data),
        }))
    }

    /// 배열 객체의 내용. 배열이 아니면 `None`.
    pub fn array(&self, object: ObjRef) -> Option<&ArrayData> {
        match &self.object(object).native {
            Native::Array(data) => Some(data),
            _ => None,
        }
    }

    pub fn array_mut(&mut self, object: ObjRef) -> Option<&mut ArrayData> {
        match &mut self.object_mut(object).native {
            Native::Array(data) => Some(data),
            _ => None,
        }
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
        let class = self.find_class(names::STRING)?;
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

    // ---- 예외 ----

    /// 주어진 클래스의 자바 예외를 만들어, 던질 수 있는 오류로 돌려준다.
    /// 런타임이 스스로 예외를 낼 때 쓴다 (null 사용, 0으로 나누기 등).
    ///
    /// ```ignore
    /// return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "…"));
    /// ```
    pub fn throw(&mut self, class: &str, message: &str) -> Error {
        let created: Result<ObjRef> = (|| {
            let class = self.find_class(class)?;
            let message = self.new_string(message)?;
            Ok(self.heap.alloc(Object {
                class,
                fields: self.class(class).field_defaults.clone(),
                native: Native::Throwable {
                    message: Some(message),
                    cause: None,
                },
            }))
        })();
        match created {
            Ok(object) => self.exception(object),
            Err(error) => error,
        }
    }

    /// catch 블록이 예외를 받았음을 기록한다. `trace`는 그때까지 지나온 위치들.
    pub(crate) fn remember_caught(&mut self, object: ObjRef, trace: Vec<String>) {
        self.caught = Some((object, trace));
    }

    /// 마지막으로 잡힌 예외가 `object`라면 그것이 지나온 위치들.
    pub(crate) fn caught_trace(&self, object: ObjRef) -> Vec<String> {
        match &self.caught {
            Some((caught, trace)) if *caught == object => trace.clone(),
            _ => Vec::new(),
        }
    }

    /// 이미 있는 예외 객체를 던지는 오류로 만든다 (`throw` 명령어).
    pub fn exception(&mut self, object: ObjRef) -> Error {
        // 방금 받았던 예외를 다시 던지는 것이면 처음 난 자리부터 이어 간다.
        let trace = match self.caught.take() {
            Some((caught, trace)) if caught == object => trace,
            _ => Vec::new(),
        };
        let message = match &self.object(object).native {
            Native::Throwable {
                message: Some(message),
                ..
            } => self.string_value(*message),
            // 설명 없이 다른 예외를 감싼 것(초기화 오류 등)은 감싼 예외를 설명으로 보여 준다.
            Native::Throwable {
                message: None,
                cause: Some(cause),
            } => Some(self.describe_cause(*cause, 0)),
            _ => None,
        };
        Error {
            kind: ErrorKind::Exception {
                object,
                class: self.class(self.class_of(object)).descriptor.clone(),
                message,
            },
            trace,
        }
    }

    /// 감싸인 예외를 "원인: 클래스: 설명" 꼴로 적는다 (그 속의 원인도 몇 겹까지).
    fn describe_cause(&self, cause: ObjRef, depth: usize) -> String {
        let name = binary_name(&self.class(self.class_of(cause)).descriptor);
        let (message, inner) = match &self.object(cause).native {
            Native::Throwable { message, cause } => (
                message.and_then(|message| self.string_value(message)),
                *cause,
            ),
            _ => (None, None),
        };
        let mut text = match message {
            Some(message) => format!("원인: {name}: {message}"),
            None => format!("원인: {name}"),
        };
        if let Some(inner) = inner.filter(|&inner| inner != cause && depth < 4) {
            text.push_str(" ← ");
            text.push_str(&self.describe_cause(inner, depth + 1));
        }
        text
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

    /// 호출하기 전의 검사: 인자의 개수와 종류, null인 `this`, 본문의 유무.
    /// static 메서드라면 클래스의 정적 초기화도 여기서 한다.
    pub(crate) fn check_call(&mut self, method: MethodId, args: &[Value]) -> Result<()> {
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
            return Err(invalid(format!(
                "{}에 넘긴 인자가 맞지 않습니다",
                self.method_display(method)
            )));
        }
        if receiver == 1 && args[0] == Value::NULL {
            let what = self.method_display(method);
            return Err(self.throw(names::NULL_POINTER_EXCEPTION, &format!("{what} 호출")));
        }
        if matches!(info.body, Body::None) {
            let what = self.method_display(method);
            if info.access_flags & access::NATIVE != 0 {
                return Err(ErrorKind::Unsupported(format!(
                    "구현되지 않은 네이티브 메서드: {what}"
                ))
                .into());
            }
            return Err(self.throw(names::ABSTRACT_METHOD_ERROR, &what));
        }
        if info.is_static() {
            let class = info.class;
            self.ensure_initialized(class)?;
        }
        Ok(())
    }

    /// 자바 메서드 하나에 들어간다. 너무 깊으면 StackOverflowError.
    pub(crate) fn enter_frame(&mut self) -> Result<()> {
        if self.frames >= MAX_FRAMES {
            return Err(self.throw(names::STACK_OVERFLOW_ERROR, "메서드 호출이 너무 깊습니다"));
        }
        self.frames += 1;
        Ok(())
    }

    pub(crate) fn leave_frame(&mut self) {
        self.frames -= 1;
    }

    /// 메서드를 부른다. 인스턴스 메서드면 `args[0]`이 `this`다.
    pub fn invoke(&mut self, method: MethodId, args: &[Value]) -> Result<Option<Value>> {
        self.check_call(method, args)?;
        let info = self.method(method);
        let ret = info.ret;
        let native = match &info.body {
            Body::Native(body) => Some(body.clone()),
            _ => None,
        };

        if self.native_depth >= MAX_NATIVE_DEPTH {
            return Err(self.throw(names::STACK_OVERFLOW_ERROR, "메서드 호출이 너무 깊습니다"));
        }
        self.enter_frame()?;
        self.native_depth += 1;
        let result = match native {
            Some(body) => body(self, args),
            None => {
                let executor = self.executor.clone();
                executor.execute(self, method, args)
            }
        };
        self.native_depth -= 1;
        self.leave_frame();

        let value = result?;
        let ret_matches = match (ret, value) {
            (None, None) => true,
            (Some(kind), Some(value)) => kind.matches(value),
            _ => false,
        };
        if !ret_matches {
            return Err(invalid(format!(
                "{}의 반환값이 선언과 맞지 않습니다",
                self.method_display(method)
            )));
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
        let method = self.find_virtual(class, key).ok_or_else(|| {
            ErrorKind::MethodNotFound(format!("{}->{key}", self.class(class).descriptor))
        })?;
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(receiver.into());
        all.extend_from_slice(args);
        self.invoke(method, &all)
    }
}
