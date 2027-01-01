//! 앱 실행 기록. 앱 창(`meariw`)이 적고 관리 창이 읽는다.
//!
//! 기록은 앱마다 파일 하나(`<저장 폴더>/.meari/logs/<패키지>.log`)이고, 앱을 시작할
//! 때마다 새로 쓴다. 한 줄이 사건 하나이며 탭(아래의 ⇥)으로 나뉜다.
//!
//! ```text
//! 0.012 ⇥ i ⇥ 창 띄움 480 × 360          보통 사건
//! 0.041 ⇥ m ⇥ EditText.<init> ⇥ android.widget.EditText   메아리에 없는 기능
//! 0.041 ⇥ x ⇥ 앱이 멈췄어요               오류로 끝남
//! ```

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use meari_runtime::{Error, ErrorKind};

/// 메아리가 자기 파일을 두는 폴더 이름. 패키지 이름은 점으로 시작할 수 없으므로
/// 앱의 폴더와 겹치지 않는다.
pub const META_DIR: &str = ".meari";

/// 기록의 한 줄.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// 앱을 시작한 뒤 지난 시간(초).
    pub time: String,
    pub text: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Info,
    /// 앱이 불렀는데 메아리에 없는 기능. `owner`는 그 기능이 속한 클래스(없으면 빈 글).
    Missing {
        function: String,
        owner: String,
    },
    /// 앱이 오류로 멈췄다.
    Stopped,
}

/// 패키지 이름을 파일 이름으로 써도 되는가.
fn safe(package: &str) -> bool {
    !package.is_empty()
        && package.len() <= 200
        && !package.starts_with('.')
        && package
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

fn file_for(root: &Path, package: &str) -> Option<PathBuf> {
    safe(package).then(|| {
        root.join(META_DIR)
            .join("logs")
            .join(format!("{package}.log"))
    })
}

/// 탭과 줄바꿈은 줄의 모양을 깨므로 빈칸으로 바꾼다.
fn clean(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// 기록을 적는 쪽. 적지 못해도 앱 실행을 막지 않는다 (조용히 건너뛴다).
pub struct Journal {
    file: Option<File>,
    start: Instant,
}

impl Journal {
    /// 아무것도 적지 않는 기록.
    pub fn none() -> Journal {
        Journal {
            file: None,
            start: Instant::now(),
        }
    }

    /// 이 앱의 기록을 새로 시작한다. 전의 기록은 지워진다.
    pub fn start(root: Option<&Path>, package: &str) -> Journal {
        let file = root
            .and_then(|root| file_for(root, package))
            .and_then(|path| {
                fs::create_dir_all(path.parent()?).ok()?;
                File::create(path).ok()
            });
        Journal {
            file,
            start: Instant::now(),
        }
    }

    fn write(&mut self, kind: char, fields: &[&str]) {
        let Some(file) = &mut self.file else { return };
        let mut line = format!("{:.3}\t{kind}", self.start.elapsed().as_secs_f64());
        for field in fields {
            line.push('\t');
            line.push_str(&clean(field));
        }
        line.push('\n');
        let _ = file.write_all(line.as_bytes());
        let _ = file.flush();
    }

    pub fn info(&mut self, text: &str) {
        self.write('i', &[text]);
    }

    /// 앱이 오류로 멈춘 것을 적는다. 메아리에 없는 기능 때문이면 그 이름도 적는다.
    pub fn failure(&mut self, error: &Error) {
        match missing_feature(error) {
            Some((function, owner)) => {
                self.write('m', &[&function, &owner]);
                self.write('x', &["앱이 멈췄어요"]);
            }
            None => self.write('x', &[&format!("앱이 멈췄어요: {error}")]),
        }
    }

    /// 런타임 밖에서 난 오류(창을 만들지 못함 등)로 멈춘 것을 적는다.
    pub fn stopped(&mut self, message: &str) {
        self.write('x', &[&format!("앱이 멈췄어요: {message}")]);
    }
}

/// 이 앱의 마지막 실행 기록. 없으면 빈 목록.
pub fn read(root: Option<&Path>, package: &str) -> Vec<Line> {
    let Some(text) = root
        .and_then(|root| file_for(root, package))
        .and_then(|path| fs::read_to_string(path).ok())
    else {
        return Vec::new();
    };
    text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<Line> {
    let mut fields = line.split('\t');
    let time = fields.next()?.to_string();
    let kind = fields.next()?;
    let first = fields.next()?.to_string();
    let (text, kind) = match kind {
        "i" => (first, Kind::Info),
        "x" => (first, Kind::Stopped),
        "m" => {
            let owner = fields.next().unwrap_or("").to_string();
            (
                format!("대답 못 함: {first}"),
                Kind::Missing {
                    function: first,
                    owner,
                },
            )
        }
        _ => return None,
    };
    Some(Line { time, text, kind })
}

/// `Landroid/widget/EditText;` → `android.widget.EditText`.
fn class_name(descriptor: &str) -> String {
    descriptor
        .strip_prefix('L')
        .and_then(|rest| rest.strip_suffix(';'))
        .unwrap_or(descriptor)
        .replace('/', ".")
}

fn short(class: &str) -> &str {
    class.rsplit('.').next().unwrap_or(class)
}

/// 오류가 "메아리에 아직 없는 기능" 때문이면 (기능 이름, 속한 클래스)를 돌려준다.
pub fn missing_feature(error: &Error) -> Option<(String, String)> {
    match &error.kind {
        ErrorKind::ClassNotFound(descriptor) => {
            let class = class_name(descriptor);
            Some((short(&class).to_string(), class))
        }
        ErrorKind::MethodNotFound(method) | ErrorKind::FieldNotFound(method) => {
            let (owner, member) = method.split_once("->").unwrap_or(("", method));
            let class = class_name(owner);
            // 인자 목록은 떼고 이름만 보여 준다.
            let name = member.split(['(', ':']).next().unwrap_or(member);
            Some((format!("{}.{name}", short(&class)), class))
        }
        ErrorKind::UnsupportedInstruction(name) => {
            Some((name.to_string(), "해석기 명령어".to_string()))
        }
        ErrorKind::Unsupported(what) => Some((what.clone(), String::new())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_features_are_named_for_people() {
        let method: Error = ErrorKind::MethodNotFound(
            "Landroid/widget/EditText;-><init>(Landroid/content/Context;)V".into(),
        )
        .into();
        assert_eq!(
            missing_feature(&method),
            Some(("EditText.<init>".into(), "android.widget.EditText".into()))
        );
        let class: Error = ErrorKind::ClassNotFound("Landroid/os/Vibrator;".into()).into();
        assert_eq!(
            missing_feature(&class),
            Some(("Vibrator".into(), "android.os.Vibrator".into()))
        );
        let broken: Error = ErrorKind::InvalidCode("x".into()).into();
        assert_eq!(missing_feature(&broken), None);
    }

    #[test]
    fn what_is_written_can_be_read_back() {
        let root = std::env::temp_dir().join(format!("meari-journal-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let mut journal = Journal::start(Some(&root), "dev.meari.test");
        journal.info("창 띄움\t480 × 360");
        journal.failure(&ErrorKind::ClassNotFound("Landroid/os/Vibrator;".into()).into());
        drop(journal);

        let lines = read(Some(&root), "dev.meari.test");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "창 띄움 480 × 360");
        assert_eq!(lines[1].text, "대답 못 함: Vibrator");
        assert_eq!(lines[2].kind, Kind::Stopped);
        // 위험한 이름으로는 파일을 만들지 않는다.
        Journal::start(Some(&root), "../밖").info("x");
        assert!(read(Some(&root), "../밖").is_empty());
        assert!(read(Some(&root), "no.such.app").is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
