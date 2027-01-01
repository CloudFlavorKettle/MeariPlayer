use std::fmt;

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
    /// null 객체를 사용했다 (자바의 NullPointerException).
    NullPointer(String),
    /// 객체를 쓸 수 없는 상태에서 썼다 (자바의 IllegalStateException).
    IllegalState(String),
    /// 바이트코드가 규칙에 맞지 않는다 (자바라면 검증기가 걸러 낸다).
    InvalidCode(String),
    /// 메서드 호출이 너무 깊어졌다 (자바의 StackOverflowError).
    StackOverflow,
}

impl Error {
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
            ErrorKind::IllegalState(why) => write!(f, "잘못된 상태: {why}"),
            ErrorKind::ClassNotFound(c) => write!(f, "클래스를 찾을 수 없습니다: {c}"),
            ErrorKind::MethodNotFound(m) => write!(f, "메서드를 찾을 수 없습니다: {m}"),
            ErrorKind::FieldNotFound(x) => write!(f, "필드를 찾을 수 없습니다: {x}"),
            ErrorKind::UnsupportedInstruction(name) => {
                write!(f, "아직 지원하지 않는 명령어입니다: {name}")
            }
            ErrorKind::Unsupported(what) => write!(f, "아직 지원하지 않습니다: {what}"),
            ErrorKind::NullPointer(what) => write!(f, "null 객체를 사용했습니다: {what}"),
            ErrorKind::InvalidCode(why) => write!(f, "잘못된 바이트코드: {why}"),
            ErrorKind::StackOverflow => write!(f, "메서드 호출이 너무 깊어졌습니다"),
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
