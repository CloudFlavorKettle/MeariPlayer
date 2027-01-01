use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use meari_apk::Apk;
use meari_dex::Dex;

use crate::android::{self, ui};
use crate::canvas::{Canvas, Color, Rect};
use crate::{ErrorKind, ObjRef, Result, Runtime, Value};

/// 실행 중인 앱 하나. 창을 가진 쪽(플레이어)은 이것만 다루면 된다:
/// 그릴 때 [`App::render`], 클릭이 오면 [`App::click`].
pub struct App {
    runtime: Runtime,
    activity: ObjRef,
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

    pub fn from_apk<R: Read + Seek + 'static>(apk: Apk<R>) -> Result<App> {
        Self::from_apk_in(apk, default_data_root().as_deref())
    }

    pub fn from_apk_in<R: Read + Seek + 'static>(
        mut apk: Apk<R>,
        data_root: Option<&Path>,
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
        android::register(&mut runtime)?;
        // 앱이 보는 `/data/data/<패키지>`를 이 컴퓨터의 폴더에 잇는다. 폴더는 앱이
        // 처음 파일을 쓸 때 생긴다. 패키지 이름이 폴더 이름으로 위험하면 잇지 않는다.
        runtime.set_package(&manifest.package);
        runtime.set_resources(resources);
        let virtual_dir = android::data_dir(&manifest.package);
        if let Some(root) = data_root.filter(|_| package_is_safe(&manifest.package)) {
            let host = root.join(&manifest.package);
            runtime.mount(&virtual_dir, &host);
            runtime.mount(&format!("/data/user/0/{}", manifest.package), &host);
        }
        runtime.set_property("java.io.tmpdir", &format!("{virtual_dir}/cache"));
        let dex_names = apk.dex_file_names();
        if dex_names.is_empty() {
            return Err(ErrorKind::Apk("APK 안에 classes.dex가 없습니다".into()).into());
        }
        for name in dex_names {
            runtime.load_dex(Dex::parse(&apk.read_file(&name)?)?)?;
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
        let activity = runtime.new_object(class)?;
        runtime.call(&descriptor, "<init>()V", &[activity.into()])?;
        runtime.call_virtual(activity, "onCreate(Landroid/os/Bundle;)V", &[Value::NULL])?;

        Ok(App {
            runtime,
            activity,
            package: manifest.package,
            title,
        })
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

    fn content(&self) -> Result<Option<ObjRef>> {
        Ok(android::activity(&self.runtime, self.activity)?.content)
    }

    /// 화면을 `width`×`height` 크기로 배치하고 그린다.
    pub fn render(&mut self, canvas: &mut dyn Canvas, width: i32, height: i32) -> Result<()> {
        self.runtime.take_redraw_request();
        self.runtime.set_window_size(width, height);
        match self.content()? {
            Some(root) => ui::render(&mut self.runtime, root, canvas, width, height),
            // setContentView를 부르지 않은 앱은 빈 화면이다.
            None => {
                canvas.fill_rect(Rect::new(0, 0, width, height), Color::WHITE);
                Ok(())
            }
        }
    }

    /// 마지막으로 그린 화면의 `(x, y)`를 클릭한다. 클릭을 처리한 뷰가 있었으면 `true`.
    pub fn click(&mut self, x: i32, y: i32) -> Result<bool> {
        match self.content()? {
            Some(root) => ui::click(&mut self.runtime, root, x, y),
            None => Ok(false),
        }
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
