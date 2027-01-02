use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use meari_apk::Apk;
use meari_dex::Dex;

use crate::android::screens::{self, Touch};
use crate::android::{self, ui};
use crate::canvas::{Canvas, Color, Rect};
use crate::{ErrorKind, ObjRef, Result, Runtime};

/// 실행 중인 앱 하나. 창을 가진 쪽(플레이어)은 이것만 다루면 된다:
/// 그릴 때 [`App::render`], 클릭이 오면 [`App::click`].
pub struct App {
    runtime: Runtime,
    package: String,
    title: String,
}

/// 앱들의 파일을 두는 폴더. 앱마다 그 안에 패키지 이름의 폴더를 갖는다.
///
/// 윈도우에서는 `%LOCALAPPDATA%\Meari`, 그 밖에서는 `$XDG_DATA_HOME/meari`
/// (없으면 `~/.local/share/meari`)이다. 환경 변수 `MEARI_DATA_DIR`이 있으면 그것을 쓴다.
pub fn default_data_root() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    if let Some(dir) = var("MEARI_DATA_DIR") {
        return Some(PathBuf::from(dir));
    }
    if cfg!(windows) {
        return var("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Meari"));
    }
    match var("XDG_DATA_HOME") {
        Some(dir) => Some(PathBuf::from(dir).join("meari")),
        None => var("HOME").map(|home| PathBuf::from(home).join(".local/share/meari")),
    }
}

/// 패키지 이름을 폴더 이름으로 써도 안전한가 (`com.example.app` 꼴).
fn package_is_safe(package: &str) -> bool {
    package.len() <= 200
        && package.split('.').all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// 앞으로 여는 앱이 처음에 보게 될 창 크기. (0, 0)이면 기본 크기다.
static FIRST_WINDOW_SIZE: std::sync::Mutex<(i32, i32)> = std::sync::Mutex::new((0, 0));

/// 앞으로 여는 앱의 창 크기를 미리 알려 둔다 (창 안쪽의 너비와 높이). 앱은 첫 화면을 만들 때
/// 이미 이 크기를 본다. 알려 두지 않으면 480×360이다. 앱을 열기 전에 부른다.
pub fn set_first_window_size(width: i32, height: i32) {
    if let Ok(mut size) = FIRST_WINDOW_SIZE.lock() {
        *size = (width.max(0), height.max(0));
    }
}

/// 이 앱을 띄울 창의 크기: 앱이 가로로만(또는 세로로만) 보이기를 바라는데 `size`가 그 반대로
/// 길면 너비와 높이를 바꾼 것. 앱 파일을 읽지 못하면 `size` 그대로다.
pub fn window_size_for(path: impl AsRef<Path>, size: (i32, i32)) -> (i32, i32) {
    Apk::open(path)
        .and_then(|mut apk| apk.manifest())
        .map_or(size, |manifest| manifest.window_size(size))
}

fn first_window_size() -> (i32, i32) {
    match FIRST_WINDOW_SIZE.lock().map(|size| *size) {
        Ok((width, height)) if width > 0 && height > 0 => (width, height),
        _ => (480, 360),
    }
}

impl App {
    /// APK 파일을 열어 시작 Activity를 만들고 `onCreate`까지 실행한다.
    /// 앱의 파일은 [`default_data_root`] 아래에 둔다.
    pub fn open(path: impl AsRef<Path>) -> Result<App> {
        Self::from_apk(Apk::open(path)?)
    }

    /// [`App::open`]과 같지만 앱의 파일을 둘 폴더를 직접 정한다. `None`이면 앱은
    /// 파일을 저장할 수 없다.
    pub fn open_in(path: impl AsRef<Path>, data_root: Option<&Path>) -> Result<App> {
        Self::from_apk_in(Apk::open(path)?, data_root)
    }

    /// [`App::open_in`]과 같지만 시계를 처음부터 손으로 돌리는 것으로 한다: 시간은
    /// [`App::advance`]를 부를 때만 흐른다. 같은 순서로 부르면 항상 같은 결과가 나오므로
    /// 테스트와 `meari run --wait`가 쓴다.
    pub fn open_with_manual_clock(path: impl AsRef<Path>, data_root: Option<&Path>) -> Result<App> {
        Self::start(Apk::open(path)?, data_root, true)
    }

    /// 앱을 실행하지 않고, 앱이 쓰는 기능 가운데 메아리에 없는 것을 찾는다.
    pub fn survey(path: impl AsRef<Path>) -> Result<crate::Survey> {
        let mut apk = Apk::open(path)?;
        let mut runtime = Runtime::new()?;
        android::register(&mut runtime)?;
        let mut dexes = Vec::new();
        for name in apk.dex_file_names() {
            dexes.push(crate::class::LoadedDex::new(Dex::parse(
                &apk.read_file(&name)?,
            )?)?);
        }
        let mut survey = crate::survey::survey(&mut runtime, dexes)?;
        // 화면 XML에 적힌 뷰들. 읽을 수 없는 파일은 건너뛴다 (실행할 때 오류가 된다).
        let layouts: Vec<String> = apk
            .file_names()
            .filter(|name| name.starts_with("res/layout") && name.ends_with(".xml"))
            .map(str::to_string)
            .collect();
        for name in layouts {
            let Ok(document) = apk
                .read_file(&name)
                .and_then(|data| meari_apk::axml::parse(&data))
            else {
                continue;
            };
            crate::survey::survey_layout(&mut runtime, &mut survey, &name, &document.root);
        }
        survey.native_libraries = apk
            .file_names()
            .filter(|name| name.starts_with("lib/") && name.ends_with(".so"))
            .map(str::to_string)
            .collect();
        survey.native_libraries.sort();
        Ok(survey)
    }

    pub fn from_apk<R: Read + Seek + 'static>(apk: Apk<R>) -> Result<App> {
        Self::from_apk_in(apk, default_data_root().as_deref())
    }

    pub fn from_apk_in<R: Read + Seek + 'static>(
        apk: Apk<R>,
        data_root: Option<&Path>,
    ) -> Result<App> {
        Self::start(apk, data_root, false)
    }

    fn start<R: Read + Seek + 'static>(
        mut apk: Apk<R>,
        data_root: Option<&Path>,
        manual_clock: bool,
    ) -> Result<App> {
        let manifest = apk.manifest()?;
        let resources = apk.resources()?;
        let title = manifest
            .label(&resources)
            .unwrap_or_else(|| manifest.package.clone());
        let launcher = manifest.launcher_activity().ok_or_else(|| {
            ErrorKind::Apk("시작 Activity(MAIN + LAUNCHER)를 찾지 못했습니다".into())
        })?;
        let descriptor = format!("L{};", launcher.class_name.replace('.', "/"));

        let mut runtime = Runtime::new()?;
        if manual_clock {
            runtime.start_manual_clock();
        }
        android::register(&mut runtime)?;
        // 앱이 보는 `/data/data/<패키지>`를 이 컴퓨터의 폴더에 잇는다. 폴더는 앱이
        // 처음 파일을 쓸 때 생긴다. 패키지 이름이 폴더 이름으로 위험하면 잇지 않는다.
        runtime.set_package(&manifest.package);
        runtime.set_app_version(
            manifest.version_code.unwrap_or(0),
            manifest.version_name.clone(),
        );
        // 창의 크기를 화면을 만들기 전에 알려 둔다: 앱이 onCreate에서 화면 크기를 묻고,
        // 화면 방향별로 따로 둔 화면 파일(layout-port 등)도 이때 골라진다.
        let (width, height) = first_window_size();
        runtime.set_window_size(width, height);
        let mut resources = resources;
        resources.set_portrait(height > width);
        runtime.set_resources(resources);
        runtime.set_launcher_activity(&launcher.class_name);
        // 매니페스트의 이름 붙은 값들을 자바에 내줄 모양(이름, 종류, 글)으로 바꾼다.
        let convert = |runtime: &Runtime, meta: &[(String, meari_apk::axml::Value)]| {
            meta.iter()
                .filter_map(|(name, value)| {
                    use meari_apk::axml::Value as Xml;
                    let (kind, text) = match value {
                        Xml::String(text) => ("s", text.clone()),
                        Xml::Int(number) => ("i", number.to_string()),
                        Xml::Bool(flag) => ("b", flag.to_string()),
                        // 리소스를 가리키면 글이면 글로, 아니면 번호 그대로.
                        Xml::Reference(id) => match runtime.resources().resolve(*id) {
                            Some(meari_apk::resources::ResValue::String(text)) => {
                                ("s", text.clone())
                            }
                            _ => ("i", (*id as i32).to_string()),
                        },
                        Xml::Other { .. } => return None,
                    };
                    Some((name.clone(), kind, text))
                })
                .collect::<Vec<_>>()
        };
        for (name, meta) in &manifest.component_meta {
            let values = convert(&runtime, meta);
            runtime.add_activity_meta(name, values);
        }
        for activity in &manifest.activities {
            let values = convert(&runtime, &activity.meta_data);
            runtime.add_activity_meta(&activity.class_name, values);
            if let Some(meari_apk::axml::Value::Reference(style)) = activity.theme {
                runtime.set_manifest_theme(Some(&activity.class_name), style);
            }
        }
        if let Some(meari_apk::axml::Value::Reference(style)) = manifest.application_theme {
            runtime.set_manifest_theme(None, style);
        }
        runtime.app_label = title.clone();
        runtime.providers = manifest
            .providers
            .iter()
            .map(|provider| {
                [
                    provider.class_name.clone(),
                    provider.authorities.clone(),
                    provider.exported.to_string(),
                    provider.grant_uri_permissions.to_string(),
                ]
            })
            .collect();
        let virtual_dir = android::data_dir(&manifest.package);
        if let Some(root) = data_root.filter(|_| package_is_safe(&manifest.package)) {
            let host = root.join(&manifest.package);
            runtime.mount(&virtual_dir, &host);
            runtime.mount(&format!("/data/user/0/{}", manifest.package), &host);
            // 공유 저장소(폰의 "내 파일")는 앱마다 따로 둔다: 앱 폴더 안의 sdcard 폴더.
            // 앱은 이 컴퓨터의 다른 파일도, 다른 앱의 파일도 보지 못한다.
            for shared in android::SHARED_STORAGE_PATHS {
                runtime.mount(shared, host.join("sdcard"));
            }
        }
        runtime.set_property("java.io.tmpdir", &format!("{virtual_dir}/cache"));
        let dex_names = apk.dex_file_names();
        if dex_names.is_empty() {
            return Err(ErrorKind::Apk("APK 안에 classes.dex가 없습니다".into()).into());
        }
        for name in dex_names {
            runtime.load_app_dex(Dex::parse(&apk.read_file(&name)?)?)?;
        }

        // 테마가 어두운 바탕인지 본다. Activity에 따로 없으면 앱 전체의 테마.
        let theme = launcher
            .theme
            .as_ref()
            .or(manifest.application_theme.as_ref());
        runtime.set_dark_theme(android::theme_is_dark(&runtime.resources(), theme));
        runtime.set_app_files(Box::new(apk));

        let class = runtime.find_class(&descriptor)?;
        let activity_class = runtime.find_class(android::ACTIVITY)?;
        if !runtime.is_subclass(class, activity_class) {
            return Err(ErrorKind::Apk(format!(
                "시작 Activity {}가 android.app.Activity를 상속하지 않습니다",
                launcher.class_name
            ))
            .into());
        }
        // 폰의 차례: 앱 객체를 만들고 → 매니페스트의 자료 창구들을 만들어 열고 → 앱의 onCreate.
        let application = manifest
            .application_class
            .as_ref()
            .map(|name| format!("L{};", name.replace('.', "/")));
        android::parts::start_application(&mut runtime, application.as_deref())?;
        screens::launch(&mut runtime, &descriptor)?;
        screens::settle(&mut runtime)?;

        Ok(App {
            runtime,
            package: manifest.package,
            title,
        })
    }

    /// 앱의 클립보드를 이 컴퓨터의 것과 잇는다 (창을 가진 쪽이 부른다). 잇지 않으면 이
    /// 앱 안에서만 기억한다.
    pub fn set_clipboard(&mut self, clipboard: Box<dyn crate::android::parts::Clipboard>) {
        self.runtime.set_clipboard(clipboard);
    }

    /// 창 제목으로 쓸 앱 이름.
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn package(&self) -> &str {
        &self.package
    }

    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    /// 지금 보이는 화면의 뿌리 뷰.
    fn content(&self) -> Result<Option<ObjRef>> {
        match screens::top(&self.runtime) {
            Some(activity) => Ok(android::activity(&self.runtime, activity)?.content),
            None => Ok(None),
        }
    }

    /// 화면을 `width`×`height` 크기로 배치하고 그린다.
    pub fn render(&mut self, canvas: &mut dyn Canvas, width: i32, height: i32) -> Result<()> {
        self.runtime.take_redraw_request();
        self.runtime.set_window_size(width, height);
        screens::settle_focus(&mut self.runtime)?;
        match self.content()? {
            Some(root) => ui::render(&mut self.runtime, root, canvas, width, height)?,
            // setContentView를 부르지 않은 앱은 빈 화면이다.
            None => canvas.fill_rect(Rect::new(0, 0, width, height), Color::WHITE),
        }
        // 대화 상자와 잠깐 뜨는 알림은 화면 위에 덧그린다.
        ui::render_overlays(&mut self.runtime, canvas, width, height)
    }

    /// 마지막으로 그린 화면의 `(x, y)`를 클릭한다 (눌렀다 뗀다). 앱이 처리했으면 `true`.
    pub fn click(&mut self, x: i32, y: i32) -> Result<bool> {
        let pressed = self.touch(Touch::Down, x, y)?;
        let released = self.touch(Touch::Up, x, y)?;
        Ok(pressed || released)
    }

    /// 마우스(터치)를 누르고, 움직이고, 뗀 것을 앱에 전한다. 앱이 처리했으면 `true`.
    /// 터치를 직접 다루는 뷰가 없는 자리에서는 뗄 때 클릭이 된다.
    pub fn touch(&mut self, action: Touch, x: i32, y: i32) -> Result<bool> {
        let handled = screens::touch(&mut self.runtime, action, x, y);
        self.runtime.collect_garbage_if_due();
        handled
    }

    /// 마우스 휠을 굴린 것을 전한다. `(x, y)` 아래에 밀 수 있는 것(ScrollView)이 있으면
    /// `amount` 픽셀만큼 밀고 `true`.
    pub fn wheel(&mut self, x: i32, y: i32, amount: i32) -> Result<bool> {
        screens::wheel(&mut self.runtime, x, y, amount)
    }

    /// 키보드로 친 글자를 전한다 (한글처럼 조합해서 만든 글자도). 키 입력을 받는 뷰가
    /// 입력창이면 커서 자리에 들어가고 `true`. 지우기·방향키·Enter는 [`App::key`]로 보낸다.
    pub fn text(&mut self, typed: &str) -> Result<bool> {
        screens::text(&mut self.runtime, typed)
    }

    /// `(x, y)`를 길게 누른 것을 앱에 전한다 (창에서는 마우스 오른쪽 단추). 앱이 처리했으면
    /// `true`.
    pub fn long_click(&mut self, x: i32, y: i32) -> Result<bool> {
        let handled = screens::long_click(&mut self.runtime, x, y);
        self.runtime.collect_garbage_if_due();
        handled
    }

    /// 키를 누르거나(`down`) 뗀 것을 앱에 전한다. `code`는 안드로이드의 키 번호
    /// ([`keys`] 참고), `repeat`는 누르고 있어서 되풀이된 횟수. 앱이 처리했으면 `true`.
    pub fn key(&mut self, down: bool, code: i32, repeat: i32) -> Result<bool> {
        let handled = screens::key(&mut self.runtime, down, code, repeat);
        self.runtime.collect_garbage_if_due();
        handled
    }

    /// 쓰레기 수집을 지금 한다 (보통은 런타임이 알아서 한다). 쓸어 낸 객체 수.
    pub fn collect_garbage(&mut self) -> Option<usize> {
        self.runtime.collect_garbage()
    }

    /// 앱의 객체들이 차지하는 메모리의 형편 (객체 수, 쓰레기 수집 횟수 등).
    pub fn memory(&self) -> crate::Memory {
        self.runtime.memory()
    }

    /// 밀린 일을 한 바퀴 한다: 앱이 main 스레드에 맡긴 일 가운데 때가 된 것을 처리하고,
    /// 앱의 스레드들을 한 차례씩 돌린다. 창을 가진 쪽이 짧은 간격으로 계속 부른다.
    /// 한 일이 있었으면 `true`.
    pub fn tick(&mut self) -> Result<bool> {
        self.runtime.run_pending()
    }

    /// 앱이 지금 소리를 내고 있는가. 창은 이것이 참인 동안 [`App::mix_audio`]로 소리를
    /// 가져가 스피커에 보낸다.
    pub fn audio_active(&self) -> bool {
        self.runtime.audio.active()
    }

    /// 창이 소리를 가져가기로 했는지 알린다. 가져가지 않으면(기본) 소리는 런타임의 시계에
    /// 맞춰 스스로 흘러가 끝난다.
    pub fn set_audio_output(&mut self, connected: bool) {
        self.runtime.audio.set_pulled(connected);
    }

    /// 다음 소리를 `out`에 채운다: 44.1kHz([`crate::audio::OUTPUT_RATE`]), 왼쪽·오른쪽이
    /// 번갈아 든 16비트 점들. 소리가 조금이라도 들었으면 `true`.
    pub fn mix_audio(&mut self, out: &mut [i16]) -> bool {
        self.runtime.audio.mix(out)
    }

    /// 지금까지 소리가 난 길이(틀 수)와 가장 컸던 값. 테스트가 소리가 났는지 볼 때 쓴다.
    pub fn audio_heard(&mut self) -> (u64, i16) {
        let now = self.runtime.now_nanos();
        self.runtime.audio.drain_by_clock(now);
        self.runtime.audio.heard()
    }

    /// 다음에 [`App::tick`]을 불러야 할 때까지 남은 시간(밀리초). 지금 바로면 0,
    /// 기다리는 일이 전혀 없으면 `None`.
    pub fn next_tick_in(&self) -> Option<u64> {
        let when = self.runtime.next_event()?;
        let left = (when - self.runtime.now_nanos()).max(0);
        Some(((left + 999_999) / 1_000_000) as u64)
    }

    /// 시계를 손으로 돌린다: `millis`만큼 시간이 흐른 것으로 하고 그동안 할 일을 모두
    /// 한다. 한 번 부르면 그 뒤로 시간은 이 함수로만 흐른다 (테스트와 `--wait`용).
    /// 처음부터 그렇게 하려면 [`App::open_with_manual_clock`]으로 연다.
    pub fn advance(&mut self, millis: u64) -> Result<()> {
        self.runtime.advance(millis)
    }

    /// 앱이 스스로 끝났는가 (마지막 화면이 `finish`를 불렀거나 뒤로 가기로 닫혔다).
    pub fn wants_to_close(&self) -> bool {
        screens::top(&self.runtime).is_none()
    }

    /// 앱을 닫는다: 폰에서처럼 `onPause` → `onStop` → `onDestroy`를 부르고, 떠 있는 서비스도
    /// 끝낸다.
    pub fn close(&mut self) -> Result<()> {
        screens::shut_down(&mut self.runtime)?;
        self.runtime
            .call("Ldev/meari/android/Components;", "shutdown()V", &[])?;
        Ok(())
    }

    /// 앱이 지금 띄워 둔 알림들 (띄운 순서대로).
    pub fn notifications(&self) -> &[crate::AppNotification] {
        &self.runtime.notifications
    }

    /// 알림이 뜨고 거둬진 일들. 지난번에 꺼낸 뒤로 생긴 것만 돌려준다.
    pub fn take_notification_events(&mut self) -> Vec<crate::NotificationEvent> {
        std::mem::take(&mut self.runtime.notification_events)
    }

    /// 사용자가 알림을 눌렀다: 알림에 적어 둔 일(화면 열기 등)을 한다.
    pub fn notification_clicked(&mut self, key: &str) -> Result<()> {
        let key = self.runtime.new_string(key)?;
        self.runtime.call(
            "Landroid/app/NotificationManager;",
            "clicked(Ljava/lang/String;)V",
            &[key.into()],
        )?;
        self.runtime.run_pending()?;
        Ok(())
    }

    /// 앱이 부른 것 가운데 받아 주기만 하고 아직 하는 일이 없는 기능들의 이름.
    /// 지난번에 꺼낸 뒤로 새로 생긴 것만 돌려준다.
    pub fn take_notices(&mut self) -> Vec<String> {
        self.runtime.take_notices()
    }

    /// 마지막으로 그린 뒤 화면이 바뀌어 다시 그려야 하는가.
    pub fn needs_redraw(&self) -> bool {
        self.runtime.redraw_requested()
    }
}

/// 안드로이드의 키 번호 (`KeyEvent.KEYCODE_*`) 가운데 창이 보내는 것들.
pub mod keys {
    pub const BACK: i32 = 4;
    /// 숫자 0. 1~9는 이 뒤로 차례로 이어진다.
    pub const DIGIT_0: i32 = 7;
    pub const DPAD_UP: i32 = 19;
    pub const DPAD_DOWN: i32 = 20;
    pub const DPAD_LEFT: i32 = 21;
    pub const DPAD_RIGHT: i32 = 22;
    /// 글자 A. B~Z는 이 뒤로 차례로 이어진다.
    pub const A: i32 = 29;
    pub const TAB: i32 = 61;
    pub const SPACE: i32 = 62;
    pub const ENTER: i32 = 66;
    /// 커서 앞의 글자 지우기 (Backspace).
    pub const DEL: i32 = 67;
    pub const MENU: i32 = 82;
    /// 커서 뒤의 글자 지우기 (Delete).
    pub const FORWARD_DEL: i32 = 112;
    pub const MOVE_HOME: i32 = 122;
    pub const MOVE_END: i32 = 123;
}
