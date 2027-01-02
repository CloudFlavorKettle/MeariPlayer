use std::fmt;

use crate::ObjRef;

pub type Result<T> = std::result::Result<T, Error>;

/// 실행 중에 생긴 오류와, 그때 실행 중이던 메서드들.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub kind: ErrorKind,
    /// 오류가 난 곳부터 바깥쪽 순서로, 실행 중이던 바이트코드 위치.
    pub trace: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorKind {
    Dex(meari_dex::Error),
    /// APK를 열거나 읽지 못했다. 값은 설명.
    Apk(String),
    /// 클래스가 앱에도 런타임에도 없다. 값은 디스크립터.
    ClassNotFound(String),
    /// 메서드가 없다. 런타임이 아직 구현하지 않은 API일 수 있다.
    /// 값은 `Lcls;->name(sig)ret` 꼴.
    MethodNotFound(String),
    /// 필드가 없다. 값은 `Lcls;->name:type` 꼴.
    FieldNotFound(String),
    /// 해석기가 아직 지원하지 않는 명령어. 값은 명령어 이름.
    UnsupportedInstruction(&'static str),
    /// 그 밖에 아직 지원하지 않는 기능.
    Unsupported(String),
    /// 자바 예외가 던져졌고 아무도 받지 않았다. 바이트코드의 try/catch로 받을 수
    /// 있는 것은 이 종류뿐이다. 나머지 종류는 런타임 자체의 한계나 잘못된 입력이라
    /// 앱이 받지 못하고 실행이 멈춘다.
    Exception {
        /// 던져진 예외 객체.
        object: ObjRef,
        /// 예외의 클래스 디스크립터 (예: `Ljava/lang/NullPointerException;`).
        class: String,
        message: Option<String>,
    },
    /// 다른 스레드에서 자바 예외가 났고 아무도 받지 않았다 (폰에서는 앱이 죽는다). 그 스레드를
    /// 기다리던 쪽에 이 모양으로 전해진다: 기다리던 쪽의 자바 코드가 제 예외인 줄 알고 받지
    /// 못하게 `Exception`과 종류를 달리한다.
    ThreadDied {
        /// 예외의 클래스 디스크립터.
        class: String,
        message: Option<String>,
    },
    /// 바이트코드가 규칙에 맞지 않는다 (자바라면 검증기가 걸러 낸다).
    InvalidCode(String),
}

impl Error {
    /// 이 오류가 주어진 클래스의 자바 예외인가 (하위 클래스는 치지 않는다).
    pub fn is_exception(&self, class_descriptor: &str) -> bool {
        matches!(&self.kind, ErrorKind::Exception { class, .. } if class == class_descriptor)
    }

    /// 자바 예외라면 그 메시지.
    pub fn exception_message(&self) -> Option<&str> {
        match &self.kind {
            ErrorKind::Exception { message, .. } => message.as_deref(),
            _ => None,
        }
    }

    /// 오류가 지나온 위치를 하나 덧붙인다.
    pub(crate) fn at(mut self, location: String) -> Self {
        self.trace.push(location);
        self
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Self {
        Error {
            kind,
            trace: Vec::new(),
        }
    }
}

impl From<meari_dex::Error> for Error {
    fn from(e: meari_dex::Error) -> Self {
        ErrorKind::Dex(e).into()
    }
}

impl From<meari_apk::Error> for Error {
    fn from(e: meari_apk::Error) -> Self {
        ErrorKind::Apk(e.to_string()).into()
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::Dex(e) => write!(f, "{e}"),
            ErrorKind::Apk(e) => write!(f, "{e}"),
            ErrorKind::ClassNotFound(c) => write!(f, "클래스를 찾을 수 없습니다: {c}"),
            ErrorKind::MethodNotFound(m) => write!(f, "메서드를 찾을 수 없습니다: {m}"),
            ErrorKind::FieldNotFound(x) => write!(f, "필드를 찾을 수 없습니다: {x}"),
            ErrorKind::UnsupportedInstruction(name) => {
                write!(f, "아직 지원하지 않는 명령어입니다: {name}")
            }
            ErrorKind::Unsupported(what) => write!(f, "아직 지원하지 않습니다: {what}"),
            ErrorKind::Exception { class, message, .. } => {
                let name = class
                    .trim_start_matches('L')
                    .trim_end_matches(';')
                    .replace('/', ".");
                match message {
                    Some(message) => write!(f, "자바 예외 {name}: {message}"),
                    None => write!(f, "자바 예외 {name}"),
                }
            }
            ErrorKind::ThreadDied { class, message } => {
                let name = class
                    .trim_start_matches('L')
                    .trim_end_matches(';')
                    .replace('/', ".");
                match message {
                    Some(message) => write!(f, "다른 스레드의 자바 예외 {name}: {message}"),
                    None => write!(f, "다른 스레드의 자바 예외 {name}"),
                }
            }
            ErrorKind::InvalidCode(why) => write!(f, "잘못된 바이트코드: {why}"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind)?;
        for location in &self.trace {
            write!(f, "\n    위치: {location}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
