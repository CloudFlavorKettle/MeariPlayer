//! APK 파일을 열고 바이너리 `AndroidManifest.xml`을 읽는다.
//!
//! - [`Apk`]: zip으로서의 APK. 안에 든 파일을 꺼낸다.
//! - [`axml`]: 안드로이드 바이너리 XML 파서.
//! - [`Manifest`]: 매니페스트에서 실행에 필요한 정보만 뽑은 것.
//! - [`Resources`]: 리소스 표. 번호로 글자·색·파일 경로를 찾는다.

pub mod axml;
mod error;
mod manifest;
pub mod resources;

use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

pub use error::{Error, Result};
pub use manifest::{Activity, Manifest};
pub use resources::{ResValue, Resources};

/// `read_file`이 한 번에 풀어 주는 최대 크기. 손상되었거나 악의적인 zip이
/// 메모리를 다 쓰지 못하게 막는다.
const MAX_ENTRY_SIZE: u64 = 1 << 30;

/// 열려 있는 APK 파일.
pub struct Apk<R: Read + Seek> {
    zip: zip::ZipArchive<R>,
}

impl Apk<File> {
    /// 디스크의 APK 파일을 연다.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_reader(File::open(path)?)
    }
}

impl Apk<Cursor<Vec<u8>>> {
    /// 메모리에 있는 APK를 연다.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::from_reader(Cursor::new(bytes))
    }
}

impl<R: Read + Seek> Apk<R> {
    pub fn from_reader(reader: R) -> Result<Self> {
        Ok(Self {
            zip: zip::ZipArchive::new(reader)?,
        })
    }

    /// APK 안의 파일 이름들.
    pub fn file_names(&self) -> impl Iterator<Item = &str> {
        self.zip.file_names()
    }

    /// APK 안의 DEX 파일 이름들을 순서대로: classes.dex, classes2.dex, classes3.dex …
    pub fn dex_file_names(&self) -> Vec<String> {
        let number = |name: &str| -> Option<u32> {
            let digits = name.strip_prefix("classes")?.strip_suffix(".dex")?;
            match digits {
                "" => Some(1),
                _ if digits.bytes().all(|b| b.is_ascii_digit()) => digits.parse().ok(),
                _ => None,
            }
        };
        let mut names: Vec<(u32, &str)> = self
            .file_names()
            .filter_map(|name| Some((number(name)?, name)))
            .collect();
        names.sort();
        names
            .into_iter()
            .map(|(_, name)| name.to_string())
            .collect()
    }

    /// APK 안의 파일 하나를 통째로 읽는다.
    pub fn read_file(&mut self, name: &str) -> Result<Vec<u8>> {
        let entry = match self.zip.by_name(name) {
            Ok(entry) => entry,
            Err(zip::result::ZipError::FileNotFound) => {
                return Err(Error::MissingEntry(name.to_string()))
            }
            Err(e) => return Err(e.into()),
        };
        // 헤더의 크기는 믿지 않고, 실제로 읽는 양을 제한한다.
        let mut data = Vec::new();
        entry.take(MAX_ENTRY_SIZE + 1).read_to_end(&mut data)?;
        if data.len() as u64 > MAX_ENTRY_SIZE {
            return Err(Error::EntryTooLarge(name.to_string()));
        }
        Ok(data)
    }

    /// `AndroidManifest.xml`을 읽어 해석한다.
    pub fn manifest(&mut self) -> Result<Manifest> {
        let bytes = self.read_file("AndroidManifest.xml")?;
        let document = axml::parse(&bytes)?;
        Manifest::from_document(&document)
    }

    /// 리소스 표(`resources.arsc`)를 읽는다. 없는 앱이면 빈 표를 돌려준다.
    pub fn resources(&mut self) -> Result<Resources> {
        match self.read_file("resources.arsc") {
            Ok(bytes) => Resources::parse(&bytes),
            Err(Error::MissingEntry(_)) => Ok(Resources::empty()),
            Err(e) => Err(e),
        }
    }
}
