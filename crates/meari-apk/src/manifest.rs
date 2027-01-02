use crate::axml::{Document, Element, Value};
use crate::{Error, Result};

// 프레임워크 속성 ID (android.R.attr). 이름이 지워진 매니페스트에서도 찾을 수 있다.
const ATTR_THEME: u32 = 0x0101_0000;
const ATTR_LABEL: u32 = 0x0101_0001;
const ATTR_ICON: u32 = 0x0101_0002;
const ATTR_NAME: u32 = 0x0101_0003;
const ATTR_AUTHORITIES: u32 = 0x0101_0018;
const ATTR_EXPORTED: u32 = 0x0101_0010;
const ATTR_GRANT_URI_PERMISSIONS: u32 = 0x0101_001b;
const ATTR_SCREEN_ORIENTATION: u32 = 0x0101_001e;
const ATTR_VALUE: u32 = 0x0101_0024;
const ATTR_RESOURCE: u32 = 0x0101_0025;
const ATTR_TARGET_ACTIVITY: u32 = 0x0101_0202;
const ATTR_MIN_SDK_VERSION: u32 = 0x0101_020c;
const ATTR_VERSION_CODE: u32 = 0x0101_021b;
const ATTR_VERSION_NAME: u32 = 0x0101_021c;
const ATTR_TARGET_SDK_VERSION: u32 = 0x0101_0270;

const ACTION_MAIN: &str = "android.intent.action.MAIN";
const CATEGORY_LAUNCHER: &str = "android.intent.category.LAUNCHER";

/// `AndroidManifest.xml`에서 실행에 필요한 정보.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    pub package: String,
    pub version_code: Option<i32>,
    pub version_name: Option<String>,
    pub min_sdk_version: Option<i32>,
    pub target_sdk_version: Option<i32>,
    /// 앱 이름. 보통 문자열이거나 리소스 참조다.
    pub application_label: Option<Value>,
    /// 앱 아이콘 (`<application android:icon>`). 보통 그림 리소스를 가리킨다.
    pub application_icon: Option<Value>,
    /// `<application android:theme>`. 보통 스타일 리소스를 가리킨다.
    pub application_theme: Option<Value>,
    /// 앱 전체에 하나 있는 객체의 클래스 (`<application android:name>`). 완전한 이름.
    pub application_class: Option<String>,
    pub activities: Vec<Activity>,
    /// 앱이 자료를 내주는 창구(`<provider>`)들.
    pub providers: Vec<Provider>,
    /// 화면이 아닌 부품들(`<provider>`, `<service>`, `<receiver>`)과 앱 전체(`<application>`.
    /// 이름은 `"<application>"`)에 적어 둔 이름 붙은 값들: (클래스 이름, 값들).
    pub component_meta: Vec<(String, Vec<(String, Value)>)>,
}

/// 앱이 자료를 내주는 창구 (`<provider>`).
#[derive(Debug, Clone, PartialEq)]
pub struct Provider {
    /// 패키지까지 포함한 클래스 이름.
    pub class_name: String,
    /// 맡은 이름들 (`android:authorities`. `;`로 나뉜다).
    pub authorities: String,
    /// 다른 앱에 열려 있는가 (`android:exported`).
    pub exported: bool,
    /// 주소마다 잠깐 허락해 줄 수 있는가 (`android:grantUriPermissions`).
    pub grant_uri_permissions: bool,
}

/// 요소 안의 `<meta-data>`들: (이름, 값 또는 가리키는 리소스).
fn meta_data_of(element: &Element) -> Vec<(String, Value)> {
    element
        .children_named("meta-data")
        .filter_map(|meta| {
            let name = meta.android_attr(ATTR_NAME, "name")?.as_str()?;
            let value = meta
                .android_attr(ATTR_VALUE, "value")
                .or_else(|| meta.android_attr(ATTR_RESOURCE, "resource"))?;
            Some((name.to_string(), value.clone()))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Activity {
    /// 패키지까지 포함한 클래스 이름 (예: `dev.meari.hello.HelloActivity`).
    pub class_name: String,
    /// 런처에서 시작할 수 있는 Activity인가 (MAIN + LAUNCHER 인텐트 필터).
    pub is_launcher: bool,
    /// 이 Activity만의 테마 (`android:theme`).
    pub theme: Option<Value>,
    /// 이 Activity에 적어 둔 이름 붙은 값들 (`<meta-data android:name=… android:value=…>`).
    pub meta_data: Vec<(String, Value)>,
    /// 이 화면이 바라는 방향 (`android:screenOrientation`): 가로로만이면 `Some(true)`,
    /// 세로로만이면 `Some(false)`, 상관없으면 `None`.
    pub landscape: Option<bool>,
}

impl Manifest {
    pub fn from_document(document: &Document) -> Result<Manifest> {
        let root = &document.root;
        if root.name != "manifest" {
            return Err(Error::Manifest(format!(
                "루트 요소가 <manifest>가 아니라 <{}>입니다",
                root.name
            )));
        }
        let package = root
            .attr("package")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Manifest("<manifest>에 package 속성이 없습니다".into()))?
            .to_string();

        let uses_sdk = root.children_named("uses-sdk").next();
        let sdk = |id, name| {
            uses_sdk
                .and_then(|e| e.android_attr(id, name))
                .and_then(Value::as_int)
        };

        let application = root.children_named("application").next();
        let mut activities = Vec::new();
        for element in application.iter().flat_map(|app| &app.children) {
            // activity-alias는 다른 Activity를 가리키는 별명이라, 실제 클래스는 targetActivity다.
            let class_attr = match element.name.as_str() {
                "activity" => element.android_attr(ATTR_NAME, "name"),
                "activity-alias" => element.android_attr(ATTR_TARGET_ACTIVITY, "targetActivity"),
                _ => continue,
            };
            let Some(name) = class_attr.and_then(Value::as_str) else {
                return Err(Error::Manifest(format!(
                    "<{}>에 클래스 이름이 없습니다",
                    element.name
                )));
            };
            activities.push(Activity {
                class_name: resolve_class_name(&package, name),
                is_launcher: is_launcher(element),
                theme: element.android_attr(ATTR_THEME, "theme").cloned(),
                landscape: match element
                    .android_attr(ATTR_SCREEN_ORIENTATION, "screenOrientation")
                    .and_then(Value::as_int)
                {
                    // landscape, sensorLandscape, reverseLandscape, userLandscape
                    Some(0 | 6 | 8 | 11) => Some(true),
                    // portrait, sensorPortrait, reversePortrait, userPortrait
                    Some(1 | 7 | 9 | 12) => Some(false),
                    _ => None,
                },
                meta_data: meta_data_of(element),
            });
        }

        let providers = application
            .iter()
            .flat_map(|app| app.children_named("provider"))
            .filter_map(|element| {
                let name = element.android_attr(ATTR_NAME, "name")?.as_str()?;
                let authorities = element
                    .android_attr(ATTR_AUTHORITIES, "authorities")?
                    .as_str()?;
                let flag = |id, name| {
                    element
                        .android_attr(id, name)
                        .is_some_and(|value| matches!(value, Value::Bool(true)))
                };
                Some(Provider {
                    class_name: resolve_class_name(&package, name),
                    authorities: authorities.to_string(),
                    exported: flag(ATTR_EXPORTED, "exported"),
                    grant_uri_permissions: flag(ATTR_GRANT_URI_PERMISSIONS, "grantUriPermissions"),
                })
            })
            .collect();
        let mut component_meta: Vec<(String, Vec<(String, Value)>)> = Vec::new();
        for app in application.iter() {
            component_meta.push(("<application>".to_string(), meta_data_of(app)));
            for kind in ["provider", "service", "receiver"] {
                for element in app.children_named(kind) {
                    let Some(name) = element
                        .android_attr(ATTR_NAME, "name")
                        .and_then(Value::as_str)
                    else {
                        continue;
                    };
                    component_meta
                        .push((resolve_class_name(&package, name), meta_data_of(element)));
                }
            }
        }

        Ok(Manifest {
            providers,
            component_meta,
            version_code: root
                .android_attr(ATTR_VERSION_CODE, "versionCode")
                .and_then(Value::as_int),
            version_name: root
                .android_attr(ATTR_VERSION_NAME, "versionName")
                .and_then(Value::as_str)
                .map(str::to_string),
            min_sdk_version: sdk(ATTR_MIN_SDK_VERSION, "minSdkVersion"),
            target_sdk_version: sdk(ATTR_TARGET_SDK_VERSION, "targetSdkVersion"),
            application_label: application
                .and_then(|app| app.android_attr(ATTR_LABEL, "label"))
                .cloned(),
            application_icon: application
                .and_then(|app| app.android_attr(ATTR_ICON, "icon"))
                .cloned(),
            application_theme: application
                .and_then(|app| app.android_attr(ATTR_THEME, "theme"))
                .cloned(),
            application_class: application
                .and_then(|app| app.android_attr(ATTR_NAME, "name"))
                .and_then(Value::as_str)
                .map(|name| resolve_class_name(&package, name)),
            activities,
            package,
        })
    }

    /// 사용자에게 보여 줄 앱 이름. 리소스를 가리키면 표에서 찾는다. 이름이 없거나 찾지
    /// 못하면 `None`.
    pub fn label(&self, resources: &crate::Resources) -> Option<String> {
        let label = match self.application_label.as_ref()? {
            Value::String(label) => label.clone(),
            Value::Reference(id) => resources.string(*id)?.to_string(),
            _ => return None,
        };
        (!label.is_empty()).then_some(label)
    }

    /// 앱을 실행하면 처음 띄울 Activity. 런처 Activity가 여럿이면 먼저 나온 것.
    pub fn launcher_activity(&self) -> Option<&Activity> {
        self.activities.iter().find(|a| a.is_launcher)
    }

    /// 앱의 창 크기: 시작 화면이 가로로만(또는 세로로만) 보이기를 바라는데 `size`가 그 반대로
    /// 길면 너비와 높이를 바꾼다 (폰을 돌려 잡는 것과 같다).
    pub fn window_size(&self, size: (i32, i32)) -> (i32, i32) {
        let (width, height) = size;
        match self.launcher_activity().and_then(|a| a.landscape) {
            Some(true) if height > width => (height, width),
            Some(false) if width > height => (height, width),
            _ => size,
        }
    }
}

/// 매니페스트의 클래스 이름을 완전한 이름으로 바꾼다.
/// `.Foo` → `패키지.Foo`, `Foo` → `패키지.Foo`, `a.b.Foo`는 그대로.
fn resolve_class_name(package: &str, name: &str) -> String {
    if name.starts_with('.') {
        format!("{package}{name}")
    } else if !name.contains('.') {
        format!("{package}.{name}")
    } else {
        name.to_string()
    }
}

fn is_launcher(activity: &Element) -> bool {
    let has = |filter: &Element, tag: &str, wanted: &str| {
        filter
            .children_named(tag)
            .any(|e| e.android_attr(ATTR_NAME, "name").and_then(Value::as_str) == Some(wanted))
    };
    activity
        .children_named("intent-filter")
        .any(|f| has(f, "action", ACTION_MAIN) && has(f, "category", CATEGORY_LAUNCHER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_names_are_resolved_against_the_package() {
        assert_eq!(resolve_class_name("a.b", ".Main"), "a.b.Main");
        assert_eq!(resolve_class_name("a.b", "Main"), "a.b.Main");
        assert_eq!(resolve_class_name("a.b", "c.d.Main"), "c.d.Main");
        assert_eq!(resolve_class_name("a.b", ".ui.Main"), "a.b.ui.Main");
    }
}
