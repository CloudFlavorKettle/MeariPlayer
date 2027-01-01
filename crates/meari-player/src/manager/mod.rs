//! 메아리 관리 창: 앱 목록을 보여 주고, 앱을 시작하고 끄고, 기록과 설정을 본다.
//!
//! 앱은 관리 창 안에서 돌지 않는다. 앱마다 `meariw`를 따로 띄우고(앱마다 자기 창),
//! 관리 창은 그 프로그램이 살아 있는지와 남긴 기록만 본다.

pub mod library;
pub mod raster;
pub mod view;
#[cfg(windows)]
pub mod window;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::SystemTime;

use crate::journal::{self, Kind};
use library::{Library, SIZES};
use view::{Action, Card, Model, Panel, Picture, Status};

/// 눌린 뒤에 창(윈도우 쪽)이 해 줘야 하는 일.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    None,
    /// 파일 고르기 창을 띄워 APK를 받는다.
    PickFile,
    /// 창 크기를 작은 창(`true`)이나 큰 창으로 바꾼다.
    Resize(bool),
    /// 글을 클립보드에 넣는다.
    Copy(String),
    OpenFolder(PathBuf),
    /// `.apk` 더블클릭 연결을 켜거나 끈다.
    ToggleAssociation,
    /// 이 앱을 시작 메뉴에 넣거나 (들어 있으면) 뺀다.
    TogglePin {
        apk: PathBuf,
        name: String,
        package: String,
    },
    /// 사용자에게 알릴 오류.
    Error(String),
}

pub struct Manager {
    /// 앱의 파일과 메아리의 기록이 있는 폴더.
    root: Option<PathBuf>,
    library: Library,
    stamp: Option<SystemTime>,
    selected: usize,
    panel: Option<Panel>,
    small: bool,
    /// 관리 창이 띄운 앱들 (패키지 이름 → 프로그램).
    running: HashMap<String, Child>,
    /// 앱 창을 띄우는 프로그램 (`meariw`).
    opener: PathBuf,
    pub associated: Option<bool>,
    pub copy_label: Option<String>,
    /// 읽어 둔 앱 아이콘들 (APK 파일 → 그림. 아이콘이 없는 앱은 `None`).
    icons: RefCell<HashMap<PathBuf, Option<Rc<Picture>>>>,
}

impl Manager {
    /// `root`는 저장 폴더, `opener`는 앱 창을 띄우는 프로그램(`meariw`)의 위치.
    pub fn new(root: Option<PathBuf>, opener: PathBuf) -> Manager {
        let library = Library::load(root.as_deref());
        Manager {
            stamp: library.stamp(),
            library,
            root,
            selected: 0,
            panel: None,
            small: false,
            running: HashMap::new(),
            opener,
            associated: None,
            copy_label: None,
            icons: RefCell::new(HashMap::new()),
        }
    }

    /// 앱의 아이콘. 처음 물을 때 APK에서 읽어 두고 다음부터는 읽어 둔 것을 준다.
    fn icon(&self, apk: &Path) -> Option<Rc<Picture>> {
        let mut icons = self.icons.borrow_mut();
        if let Some(known) = icons.get(apk) {
            return known.clone();
        }
        let size = 96;
        let picture = meari_runtime::icon::load(apk, size as i32).map(|icon| {
            Rc::new(Picture {
                size,
                pixels: icon.pixels().to_vec(),
            })
        });
        icons.insert(apk.to_path_buf(), picture.clone());
        picture
    }

    pub fn is_small(&self) -> bool {
        self.small
    }

    fn current(&self) -> Option<&library::Entry> {
        self.library.apps.get(self.selected)
    }

    /// APK를 목록에 넣고 고른다.
    pub fn add(&mut self, path: &Path) -> Result<(), String> {
        self.selected = self.library.add(path)?;
        self.stamp = self.library.stamp();
        self.copy_label = None;
        Ok(())
    }

    /// 화면에 보일 것을 모은다.
    pub fn model(&self) -> Model {
        let root = self.root.as_deref();
        let apps = self
            .library
            .apps
            .iter()
            .map(|app| {
                let status = if self.running.contains_key(&app.package) {
                    Status::Running
                } else {
                    // 마지막 실행이 오류로 끝났는지는 기록에 남아 있다.
                    let log = journal::read(root, &app.package);
                    match log.last().map(|line| &line.kind) {
                        Some(Kind::Stopped) => {
                            Status::Failed(log.iter().rev().find_map(|line| match &line.kind {
                                Kind::Missing { function, .. } => {
                                    Some(function.split('.').next().unwrap_or(function).to_string())
                                }
                                _ => None,
                            }))
                        }
                        _ => Status::Off,
                    }
                };
                Card {
                    name: app.name.clone(),
                    package: app.package.clone(),
                    status,
                    icon: self.icon(&app.path),
                }
            })
            .collect();
        let log = self
            .current()
            .map(|app| journal::read(root, &app.package))
            .unwrap_or_default();
        let mut missing: Vec<(String, String, usize)> = Vec::new();
        for line in &log {
            if let Kind::Missing { function, owner } = &line.kind {
                match missing
                    .iter_mut()
                    .find(|m| m.0 == *function && m.1 == *owner)
                {
                    Some(found) => found.2 += 1,
                    None => missing.push((function.clone(), owner.clone(), 1)),
                }
            }
        }
        missing.sort_by_key(|entry| std::cmp::Reverse(entry.2));
        let has_data = match (root, self.current()) {
            (Some(root), Some(app)) => root.join(&app.package).is_dir(),
            _ => false,
        };
        Model {
            apps,
            selected: self.selected,
            panel: self.panel,
            small: self.small,
            log,
            missing,
            size_label: SIZES[self.library.size].0.to_string(),
            associated: self.associated,
            has_data,
            pinned: self
                .current()
                .and_then(|app| crate::shortcut::is_pinned(&app.name, &app.package)),
            copy_label: self.copy_label.clone(),
        }
    }

    /// 주기적으로 부른다. 화면을 다시 그려야 하면 `true`.
    pub fn tick(&mut self) -> bool {
        let before = self.running.len();
        // 스스로 끝난(창이 닫힌) 앱을 목록에서 뺀다.
        self.running
            .retain(|_, child| matches!(child.try_wait(), Ok(None)));
        let mut changed = self.running.len() != before;
        // 앱 창이 목록을 고쳤으면(더블클릭으로 연 앱) 다시 읽는다.
        let stamp = Library::load(self.root.as_deref()).stamp();
        if stamp != self.stamp {
            let selected = self.current().map(|app| app.package.clone());
            self.library = Library::load(self.root.as_deref());
            self.stamp = stamp;
            self.selected = selected
                .and_then(|package| self.library.apps.iter().position(|a| a.package == package))
                .unwrap_or(0);
            changed = true;
        }
        // 실행 중이거나 기록을 보고 있으면 새 기록이 보이도록 다시 그린다.
        changed || (self.panel.is_some() && !self.running.is_empty())
    }

    /// 고른 앱을 시작한다.
    fn start(&mut self) -> Effect {
        let Some(app) = self.current().cloned() else {
            return Effect::None;
        };
        let (_, width, height) = SIZES[self.library.size];
        let spawned = Command::new(&self.opener)
            .arg("--managed")
            .arg("--size")
            .arg(format!("{width}x{height}"))
            .arg(&app.path)
            .spawn();
        match spawned {
            Ok(child) => {
                self.running.insert(app.package, child);
                Effect::None
            }
            Err(e) => Effect::Error(format!(
                "{}을(를) 시작하지 못했습니다.\n\n{} 실행 실패: {e}",
                app.name,
                self.opener.display()
            )),
        }
    }

    fn stop(&mut self, package: &str) {
        if let Some(mut child) = self.running.remove(package) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// 누른 것을 처리한다.
    pub fn act(&mut self, action: Action) -> Effect {
        match action {
            Action::Select(index) if index < self.library.apps.len() => {
                self.selected = index;
                self.copy_label = None;
            }
            Action::Select(_) | Action::Nothing => {}
            Action::Toggle => {
                let Some(package) = self.current().map(|app| app.package.clone()) else {
                    return Effect::None;
                };
                if self.running.contains_key(&package) {
                    self.stop(&package);
                } else {
                    return self.start();
                }
            }
            Action::AddApp => return Effect::PickFile,
            Action::Open(panel) => self.panel = Some(panel),
            Action::ClosePanel => self.panel = None,
            Action::Small | Action::Large => {
                self.small = action == Action::Small;
                return Effect::Resize(self.small);
            }
            Action::CopyMissing => {
                let text: Vec<String> = self
                    .model()
                    .missing
                    .iter()
                    .map(|(function, owner, count)| format!("{owner} / {function} / {count}번"))
                    .collect();
                return Effect::Copy(text.join("\r\n"));
            }
            Action::CycleSize => {
                self.library.size = (self.library.size + 1) % SIZES.len();
                if let Err(e) = self.library.save() {
                    return Effect::Error(e);
                }
                self.stamp = self.library.stamp();
            }
            Action::ToggleAssociation => return Effect::ToggleAssociation,
            Action::TogglePin => {
                if let Some(app) = self.current() {
                    return Effect::TogglePin {
                        apk: app.path.clone(),
                        name: app.name.clone(),
                        package: app.package.clone(),
                    };
                }
            }
            Action::OpenFolder => {
                if let (Some(root), Some(app)) = (&self.root, self.current()) {
                    return Effect::OpenFolder(root.join(&app.package));
                }
            }
            Action::Remove => {
                if let Some(package) = self.current().map(|app| app.package.clone()) {
                    self.stop(&package);
                    if let Err(e) = self.library.remove(self.selected) {
                        return Effect::Error(e);
                    }
                    self.stamp = self.library.stamp();
                    self.selected = self.selected.min(self.library.apps.len().saturating_sub(1));
                }
            }
        }
        Effect::None
    }
}

impl Drop for Manager {
    /// 관리 창을 닫아도 앱은 계속 돈다. 끝난 것만 거둔다.
    fn drop(&mut self) {
        for child in self.running.values_mut() {
            let _ = child.try_wait();
        }
    }
}
