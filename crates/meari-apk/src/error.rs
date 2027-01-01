use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Zip(zip::result::ZipError),
    /// APK 안에 있어야 할 파일이 없다.
    MissingEntry(String),
    /// 파일이 너무 커서 읽지 않았다.
    EntryTooLarge(String),
    /// 바이너리 XML이 깨졌거나 지원하지 않는 형태다.
    Axml(String),
    /// XML은 읽었지만 매니페스트로서 필요한 내용이 없다.
    Manifest(String),
    /// 리소스 표(resources.arsc)가 깨졌거나 지원하지 않는 형태다.
    Resources(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "파일을 읽지 못했습니다: {e}"),
            Error::Zip(e) => write!(f, "APK(zip)를 열지 못했습니다: {e}"),
            Error::MissingEntry(name) => write!(f, "APK 안에 {name} 파일이 없습니다"),
            Error::EntryTooLarge(name) => write!(f, "APK 안의 {name} 파일이 너무 큽니다"),
            Error::Axml(msg) => write!(f, "바이너리 XML 오류: {msg}"),
            Error::Manifest(msg) => write!(f, "매니페스트 오류: {msg}"),
            Error::Resources(msg) => write!(f, "리소스 표 오류: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::Zip(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<zip::result::ZipError> for Error {
    fn from(e: zip::result::ZipError) -> Self {
        Error::Zip(e)
    }
}
