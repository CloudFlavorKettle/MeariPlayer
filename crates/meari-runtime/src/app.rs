use std::io::{Read, Seek};
use std::path::Path;

use meari_apk::axml::Value as XmlValue;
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

impl App {
    /// APK 파일을 열어 시작 Activity를 만들고 `onCreate`까지 실행한다.
    pub fn open(path: impl AsRef<Path>) -> Result<App> {
        Self::from_apk(Apk::open(path)?)
    }

    pub fn from_apk<R: Read + Seek>(mut apk: Apk<R>) -> Result<App> {
        let manifest = apk.manifest()?;
        let launcher = manifest.launcher_activity().ok_or_else(|| {
            ErrorKind::Apk("시작 Activity(MAIN + LAUNCHER)를 찾지 못했습니다".into())
        })?;
        let descriptor = format!("L{};", launcher.class_name.replace('.', "/"));

        let mut runtime = Runtime::new()?;
        android::register(&mut runtime)?;
        let dex_names = apk.dex_file_names();
        if dex_names.is_empty() {
            return Err(ErrorKind::Apk("APK 안에 classes.dex가 없습니다".into()).into());
        }
        for name in dex_names {
            runtime.load_dex(Dex::parse(&apk.read_file(&name)?)?)?;
        }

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

        // 앱 이름이 리소스 참조면 아직 풀 수 없으므로 패키지 이름을 쓴다.
        let title = match &manifest.application_label {
            Some(XmlValue::String(label)) if !label.is_empty() => label.clone(),
            _ => manifest.package.clone(),
        };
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

    /// 마지막으로 그린 뒤 화면이 바뀌어 다시 그려야 하는가.
    pub fn needs_redraw(&self) -> bool {
        self.runtime.redraw_requested()
    }
}
