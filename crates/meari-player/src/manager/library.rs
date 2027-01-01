//! 관리 창이 기억하는 앱 목록과 설정.
//!
//! `<저장 폴더>/.meari/library.txt`에 글로 적어 둔다. 한 줄이 하나이고 탭(아래의 ⇥)으로 나뉜다.
//!
//! ```text
//! size ⇥ 1
//! app ⇥ C:\Users\…\hello.apk ⇥ dev.meari.hello ⇥ Hello Meari
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use meari_apk::axml::Value;
use meari_apk::Apk;

use crate::journal::META_DIR;

/// 앱 창 크기의 선택지: (이름, 너비, 높이).
pub const SIZES: [(&str, i32, i32); 4] = [
    ("기본 480 × 360", 480, 360),
    ("휴대폰 세로 360 × 640", 360, 640),
    ("휴대폰 가로 640 × 360", 640, 360),
    ("태블릿 800 × 1280", 800, 1280),
];

/// 목록에 든 앱 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub package: String,
    pub name: String,
}

#[derive(Debug, Default)]
pub struct Library {
    /// 적어 둘 파일. 저장 폴더를 알 수 없으면 `None`이고, 목록은 기억되지 않는다.
    file: Option<PathBuf>,
    pub apps: Vec<Entry>,
    /// [`SIZES`]에서 고른 것.
    pub size: usize,
}

fn has_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

impl Library {
    /// 적어 둔 목록을 읽는다. 파일이 없거나 읽지 못하면 빈 목록이다.
    pub fn load(root: Option<&Path>) -> Library {
        let file = root.map(|root| root.join(META_DIR).join("library.txt"));
        let mut library = Library {
            file,
            ..Library::default()
        };
        let text = library
            .file
            .as_ref()
            .and_then(|file| fs::read_to_string(file).ok())
            .unwrap_or_default();
        for line in text.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["size", index] => {
                    library.size = index.parse().ok().filter(|&i| i < SIZES.len()).unwrap_or(0);
                }
                ["app", path, package, name] => library.apps.push(Entry {
                    path: PathBuf::from(path),
                    package: package.to_string(),
                    name: name.to_string(),
                }),
                // 모르는 줄은 건너뛴다 (나중 버전이 적은 것일 수 있다).
                _ => {}
            }
        }
        library
    }

    /// 목록 파일이 바뀐 시각. 다른 프로그램(앱 창)이 목록을 고쳤는지 볼 때 쓴다.
    pub fn stamp(&self) -> Option<std::time::SystemTime> {
        fs::metadata(self.file.as_ref()?).ok()?.modified().ok()
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let mut text = format!("size\t{}\n", self.size);
        for app in &self.apps {
            text.push_str(&format!(
                "app\t{}\t{}\t{}\n",
                app.path.display(),
                app.package,
                app.name
            ));
        }
        let write = || -> std::io::Result<()> {
            if let Some(folder) = file.parent() {
                fs::create_dir_all(folder)?;
            }
            fs::write(file, text)
        };
        write().map_err(|e| format!("앱 목록을 저장하지 못했습니다: {e}"))
    }

    /// APK를 목록에 넣고 그 자리를 돌려준다. 같은 앱(패키지)이 이미 있으면 파일
    /// 위치만 새것으로 바꾼다.
    pub fn add(&mut self, path: &Path) -> Result<usize, String> {
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let manifest = Apk::open(path)
            .and_then(|mut apk| apk.manifest())
            .map_err(|e| format!("{file_name}을(를) 읽지 못했습니다.\n\n{e}"))?;
        // 상대 경로로 적어 두면 다른 곳에서 실행했을 때 찾지 못한다.
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let path = PathBuf::from(
            path.to_string_lossy()
                .strip_prefix(r"\\?\")
                .map(str::to_string)
                .unwrap_or_else(|| path.to_string_lossy().into_owned()),
        );
        let name = match &manifest.application_label {
            Some(Value::String(label)) if !label.is_empty() => label.clone(),
            _ => manifest.package.clone(),
        };
        if has_control(&path.to_string_lossy())
            || has_control(&manifest.package)
            || manifest.package.is_empty()
        {
            return Err(format!("{file_name}은(는) 목록에 넣을 수 없는 이름입니다."));
        }
        let entry = Entry {
            path,
            package: manifest.package,
            name: name.chars().filter(|c| !c.is_control()).collect(),
        };
        let index = match self.apps.iter().position(|a| a.package == entry.package) {
            Some(index) => {
                self.apps[index] = entry;
                index
            }
            None => {
                self.apps.push(entry);
                self.apps.len() - 1
            }
        };
        self.save()?;
        Ok(index)
    }

    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index < self.apps.len() {
            self.apps.remove(index);
        }
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELLO: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hello.apk"
    );
    const COUNTER: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/counter.apk"
    );

    #[test]
    fn the_list_is_remembered() {
        let root = std::env::temp_dir().join(format!("meari-library-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        let mut library = Library::load(Some(&root));
        assert!(library.apps.is_empty());
        assert_eq!(library.add(Path::new(HELLO)).unwrap(), 0);
        assert_eq!(library.add(Path::new(COUNTER)).unwrap(), 1);
        // 같은 앱을 다시 넣어도 늘지 않는다.
        assert_eq!(library.add(Path::new(HELLO)).unwrap(), 0);
        library.size = 2;
        library.save().unwrap();

        let again = Library::load(Some(&root));
        assert_eq!(again.apps, library.apps);
        assert_eq!(again.apps[0].name, "Hello Meari");
        assert_eq!(again.apps[1].package, "dev.meari.counter");
        assert!(again.apps[0].path.is_absolute());
        assert_eq!(again.size, 2);

        let mut again = again;
        again.remove(0).unwrap();
        assert_eq!(Library::load(Some(&root)).apps.len(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_file_that_is_not_an_apk_is_refused() {
        let mut library = Library::load(None);
        let error = library.add(Path::new(file!())).unwrap_err();
        assert!(error.contains("읽지 못했습니다"), "{error}");
        assert!(library.apps.is_empty());
    }
}
