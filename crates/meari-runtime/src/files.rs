//! 파일: 앱이 보는 안드로이드식 경로를 이 컴퓨터의 폴더로 잇고, 파일을 읽고 쓴다.
//!
//! 앱은 폰에서처럼 `/data/data/<패키지>/files/메모.txt` 같은 경로를 본다. 런타임은
//! 그런 경로(가상 경로) 가운데 연결해 둔 곳([`Runtime::mount`])만 실제 폴더로 바꿔
//! 준다. 연결되지 않은 경로는 없는 파일로 보이고, 쓸 수 없다. `..`으로 연결된 폴더
//! 밖으로 나갈 수 없도록 경로는 먼저 정리한 뒤에 바꾼다.
//!
//! `java.io.File`은 AOSP의 것을 그대로 쓰고, 운영체제에 묻는 메서드들만 여기의 Rust
//! 구현으로 바꿔 끼운다. 파일 내용을 읽고 쓰는 `FileInputStream`·`FileOutputStream`은
//! 메아리가 자바로 쓴 것이고(`core/java`), 그 밑바닥인 `HostFiles`의 네이티브
//! 메서드가 여기에 있다.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use crate::java::names;
use crate::native::{int, long, reference, this};
use crate::{ArrayData, ObjRef, Result, Runtime, Value};

const FILE: &str = "Ljava/io/File;";
const HOST_FILES: &str = "Ldev/meari/runtime/HostFiles;";
const IO_EXCEPTION: &str = "Ljava/io/IOException;";
const FILE_NOT_FOUND: &str = "Ljava/io/FileNotFoundException;";

/// 런타임이 갖는 파일 쪽 상태.
#[derive(Default)]
pub(crate) struct Files {
    /// 가상 경로(조각들)와 그것이 이어지는 실제 폴더.
    mounts: Vec<(Vec<String>, PathBuf)>,
    /// 열려 있는 파일들. 자바 쪽은 (번호 + 1)을 핸들로 갖는다.
    open: Vec<Option<fs::File>>,
}

/// 가상 경로를 조각으로 나누고 `.`과 `..`을 정리한다. 상대 경로는 `/` 기준이다.
fn components(path: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name.to_string()),
        }
    }
    parts
}

/// 윈도우에서도 리눅스에서도 문제없는 파일 이름인가.
fn portable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name
            .chars()
            .any(|c| c.is_control() || "\\:*?\"<>|".contains(c))
}

impl Files {
    pub(crate) fn mount(&mut self, virtual_dir: &str, host: PathBuf) {
        let prefix = components(virtual_dir);
        self.mounts.retain(|(existing, _)| *existing != prefix);
        self.mounts.push((prefix, host));
    }

    /// 가상 경로에 해당하는 실제 경로. 연결되지 않은 곳이면 `None`.
    pub(crate) fn host_path(&self, path: &str) -> Option<PathBuf> {
        let parts = components(path);
        let (prefix, host) = self
            .mounts
            .iter()
            .filter(|(prefix, _)| parts.starts_with(prefix))
            .max_by_key(|(prefix, _)| prefix.len())?;
        let rest = &parts[prefix.len()..];
        if !rest.iter().all(|name| portable_name(name)) {
            return None;
        }
        Some(rest.iter().fold(host.clone(), |path, name| path.join(name)))
    }

    fn file(&mut self, handle: i32) -> Option<&mut fs::File> {
        let index = usize::try_from(handle).ok()?.checked_sub(1)?;
        self.open.get_mut(index)?.as_mut()
    }

    fn insert(&mut self, file: fs::File) -> i32 {
        let index = match self.open.iter().position(Option::is_none) {
            Some(free) => {
                self.open[free] = Some(file);
                free
            }
            None => {
                self.open.push(Some(file));
                self.open.len() - 1
            }
        };
        index as i32 + 1
    }
}

/// 오류를 안드로이드가 적는 꼴로 (`ENOENT (No such file or directory)`).
fn describe(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::NotFound => "ENOENT (No such file or directory)".into(),
        io::ErrorKind::PermissionDenied => "EACCES (Permission denied)".into(),
        io::ErrorKind::AlreadyExists => "EEXIST (File exists)".into(),
        io::ErrorKind::IsADirectory => "EISDIR (Is a directory)".into(),
        io::ErrorKind::NotADirectory => "ENOTDIR (Not a directory)".into(),
        io::ErrorKind::DirectoryNotEmpty => "ENOTEMPTY (Directory not empty)".into(),
        _ => format!("EIO ({error})"),
    }
}

/// `index`번째 인자인 문자열. null이면 NullPointerException.
fn text(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<String> {
    match reference(args, index).and_then(|string| runtime.string_value(string)) {
        Some(text) => Ok(text),
        None => Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "path == null")),
    }
}

/// `File` 객체가 가리키는 가상 경로.
fn path_of(runtime: &Runtime, file: ObjRef) -> Result<String> {
    match runtime.get_field(file, "path:Ljava/lang/String;")? {
        Value::Ref(Some(path)) => Ok(runtime.string_value(path).unwrap_or_default()),
        _ => Ok(String::new()),
    }
}

/// `File` 객체가 가리키는 실제 경로. 연결되지 않은 곳이면 `None`.
fn host_of(runtime: &Runtime, file: ObjRef) -> Result<Option<PathBuf>> {
    Ok(runtime.files.host_path(&path_of(runtime, file)?))
}

fn boolean(value: bool) -> Result<Option<Value>> {
    Ok(Some(Value::Int(value as i32)))
}

/// 주어진 가상 경로의 `java.io.File` 객체를 만든다.
pub(crate) fn new_file(runtime: &mut Runtime, path: &str) -> Result<ObjRef> {
    let class = runtime.find_class(FILE)?;
    let file = runtime.new_object(class)?;
    let path = runtime.new_string(path)?;
    runtime.call(
        FILE,
        "<init>(Ljava/lang/String;)V",
        &[file.into(), path.into()],
    )?;
    Ok(file)
}

/// 읽기용·쓰기용·이어 쓰기용.
const MODE_READ: i32 = 0;
const MODE_APPEND: i32 = 2;

/// 파일을 열어 핸들을 돌려준다. 실패하면 FileNotFoundException (자바의 규칙이다).
pub(crate) fn open(runtime: &mut Runtime, path: &str, mode: i32) -> Result<i32> {
    let opened = match runtime.files.host_path(path) {
        // 연결되지 않은 곳: 읽을 것이 없고, 쓸 수도 없다.
        None if mode == MODE_READ => Err(io::ErrorKind::NotFound.into()),
        None => Err(io::ErrorKind::PermissionDenied.into()),
        Some(host) if host.is_dir() => Err(io::ErrorKind::IsADirectory.into()),
        Some(host) if mode == MODE_READ => fs::File::open(host),
        Some(host) => fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(mode == MODE_APPEND)
            .truncate(mode != MODE_APPEND)
            .open(host),
    };
    match opened {
        Ok(file) => Ok(runtime.files.insert(file)),
        Err(error) => {
            let message = format!("{path}: open failed: {}", describe(&error));
            Err(runtime.throw(FILE_NOT_FOUND, &message))
        }
    }
}

fn io_error(runtime: &mut Runtime, what: &str, error: &io::Error) -> crate::Error {
    runtime.throw(IO_EXCEPTION, &format!("{what} failed: {}", describe(error)))
}

fn closed(runtime: &mut Runtime) -> crate::Error {
    runtime.throw(IO_EXCEPTION, "Stream is closed")
}

/// 배열의 `[offset, offset + count)`가 범위 안인지 확인한다.
fn region(runtime: &mut Runtime, length: usize, offset: i32, count: i32) -> Result<(usize, usize)> {
    if offset < 0 || count < 0 || offset as usize + count as usize > length {
        let message = format!("length={length}; regionStart={offset}; regionLength={count}");
        return Err(runtime.throw(names::ARRAY_INDEX_OUT_OF_BOUNDS_EXCEPTION, &message));
    }
    Ok((offset as usize, offset as usize + count as usize))
}

pub(crate) fn register(runtime: &mut Runtime) -> Result<()> {
    // ---- java.io.File: 운영체제에 묻는 메서드들 ----
    // 있는가, 읽을 수 있는가, 쓸 수 있는가, 실행할(폴더라면 들어갈) 수 있는가.
    type Check = fn(&fs::Metadata) -> bool;
    let checks: [(&str, Check); 4] = [
        ("exists", |_| true),
        ("canRead", |_| true),
        ("canWrite", |metadata| !metadata.permissions().readonly()),
        ("canExecute", fs::Metadata::is_dir),
    ];
    for (name, check) in checks {
        runtime.register_intrinsic(FILE, name, "()Z", move |runtime, args| {
            let metadata = host_of(runtime, this(args))?.and_then(|host| fs::metadata(host).ok());
            boolean(metadata.is_some_and(|metadata| check(&metadata)))
        });
    }
    runtime.register_intrinsic(FILE, "isDirectory", "()Z", |runtime, args| {
        boolean(host_of(runtime, this(args))?.is_some_and(|host| host.is_dir()))
    });
    runtime.register_intrinsic(FILE, "isFile", "()Z", |runtime, args| {
        boolean(host_of(runtime, this(args))?.is_some_and(|host| host.is_file()))
    });
    // 남은 자리: 이 컴퓨터의 디스크를 묻지 않고 StatFs와 같은 고정된 수를 답한다 (모두 64GB,
    // 남은 것 32GB). 앱이 볼 수 없는 경로는 0이다.
    for (name, bytes) in [
        ("getTotalSpace", 64i64 << 30),
        ("getFreeSpace", 32i64 << 30),
        ("getUsableSpace", 32i64 << 30),
    ] {
        runtime.register_intrinsic(FILE, name, "()J", move |runtime, args| {
            let known = host_of(runtime, this(args))?.is_some();
            Ok(Some(Value::Long(if known { bytes } else { 0 })))
        });
    }
    runtime.register_intrinsic(FILE, "length", "()J", |runtime, args| {
        let length = host_of(runtime, this(args))?
            .and_then(|host| fs::metadata(host).ok())
            .map_or(0, |metadata| metadata.len() as i64);
        Ok(Some(Value::Long(length)))
    });
    // 마지막으로 고친 때 (1970년부터의 밀리초). 모르면 0.
    runtime.register_intrinsic(FILE, "lastModified", "()J", |runtime, args| {
        let millis = host_of(runtime, this(args))?
            .and_then(|host| fs::metadata(host).ok())
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_millis() as i64);
        Ok(Some(Value::Long(millis)))
    });
    runtime.register_intrinsic(
        FILE,
        "setLastModifiedImpl",
        "(Ljava/lang/String;J)Z",
        |runtime, args| {
            let path = text(runtime, args, 0)?;
            let time = std::time::UNIX_EPOCH
                + std::time::Duration::from_millis(long(args, 1).max(0) as u64);
            let done = runtime
                .files
                .host_path(&path)
                .and_then(|host| fs::OpenOptions::new().write(true).open(host).ok())
                .is_some_and(|file| file.set_modified(time).is_ok());
            boolean(done)
        },
    );
    // 권한 바꾸기. 윈도우에는 같은 개념이 없으므로, 파일이 있으면 된 것으로 한다.
    for name in ["setReadable", "setWritable", "setExecutable"] {
        runtime.register_intrinsic(FILE, name, "(ZZ)Z", |runtime, args| {
            boolean(host_of(runtime, this(args))?.is_some_and(|host| host.exists()))
        });
    }
    // 파일 또는 빈 폴더를 지운다.
    runtime.register_intrinsic(FILE, "delete", "()Z", |runtime, args| {
        let Some(host) = host_of(runtime, this(args))? else {
            return boolean(false);
        };
        let removed = if host.is_dir() {
            fs::remove_dir(host)
        } else {
            fs::remove_file(host)
        };
        boolean(removed.is_ok())
    });
    runtime.register_intrinsic(FILE, "mkdir", "()Z", |runtime, args| {
        boolean(host_of(runtime, this(args))?.is_some_and(|host| fs::create_dir(host).is_ok()))
    });
    // 필요한 상위 폴더까지 만든다. 이미 폴더가 있으면 인자의 값을 돌려준다.
    runtime.register_intrinsic(FILE, "mkdirs", "(Z)Z", |runtime, args| {
        let Some(host) = host_of(runtime, this(args))? else {
            return boolean(false);
        };
        if host.exists() {
            return boolean(host.is_dir() && int(args, 1) != 0);
        }
        boolean(fs::create_dir_all(host).is_ok())
    });
    // 없을 때만 빈 파일을 만든다. 이미 있으면 false.
    runtime.register_intrinsic(FILE, "createNewFile", "()Z", |runtime, args| {
        let path = path_of(runtime, this(args))?;
        let created = match runtime.files.host_path(&path) {
            Some(host) => fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(host)
                .map(drop),
            None => Err(io::ErrorKind::PermissionDenied.into()),
        };
        match created {
            Ok(()) => boolean(true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => boolean(false),
            Err(error) => {
                let message = format!("open failed: {}", describe(&error));
                Err(runtime.throw(IO_EXCEPTION, &message))
            }
        }
    });
    runtime.register_intrinsic(FILE, "renameTo", "(Ljava/io/File;)Z", |runtime, args| {
        let Some(target) = reference(args, 1) else {
            return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "renameTo(null)"));
        };
        let (from, to) = (host_of(runtime, this(args))?, host_of(runtime, target)?);
        match (from, to) {
            (Some(from), Some(to)) => boolean(fs::rename(from, to).is_ok()),
            _ => boolean(false),
        }
    });
    // 폴더 안의 이름들. 폴더가 아니거나 읽을 수 없으면 null.
    runtime.register_intrinsic(
        FILE,
        "listImpl",
        "(Ljava/lang/String;)[Ljava/lang/String;",
        |runtime, args| {
            let path = text(runtime, args, 0)?;
            let entries = runtime
                .files
                .host_path(&path)
                .and_then(|host| fs::read_dir(host).ok());
            let Some(entries) = entries else {
                return Ok(Some(Value::NULL));
            };
            let mut names: Vec<String> = entries
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect();
            // 순서는 운영체제마다 다르므로 이름순으로 맞춘다.
            names.sort();
            let class = runtime.find_class("[Ljava/lang/String;")?;
            let array = runtime.new_array(class, names.len() as i32)?;
            for (at, name) in names.iter().enumerate() {
                let name = runtime.new_string(name)?;
                if let Some(ArrayData::Ref(values)) = runtime.array_mut(array) {
                    values[at] = Some(name);
                }
            }
            Ok(Some(array.into()))
        },
    );
    // 경로에서 `.`과 `..`을 없앤다. (심볼릭 링크는 따라가지 않는다.)
    runtime.register_intrinsic(
        FILE,
        "canonicalizePath",
        "(Ljava/lang/String;)Ljava/lang/String;",
        |runtime, args| {
            let path = text(runtime, args, 0)?;
            let clean = format!("/{}", components(&path).join("/"));
            Ok(Some(runtime.new_string(&clean)?.into()))
        },
    );

    // ---- HostFiles: 열린 파일을 읽고 쓰는 밑바닥 ----
    runtime.register_intrinsic(
        HOST_FILES,
        "open",
        "(Ljava/lang/String;I)I",
        |runtime, args| {
            let path = text(runtime, args, 0)?;
            Ok(Some(Value::Int(open(runtime, &path, int(args, 1))?)))
        },
    );
    // 읽은 바이트 수. 파일 끝이면 -1.
    runtime.register_intrinsic(HOST_FILES, "read", "(I[BII)I", |runtime, args| {
        let length = match reference(args, 1).map(|array| runtime.array(array)) {
            Some(Some(ArrayData::Byte(bytes))) => bytes.len(),
            _ => return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "buffer == null")),
        };
        let (start, end) = region(runtime, length, int(args, 2), int(args, 3))?;
        let mut buffer = vec![0u8; end - start];
        let Some(file) = runtime.files.file(int(args, 0)) else {
            return Err(closed(runtime));
        };
        let count = match file.read(&mut buffer) {
            Ok(count) => count,
            Err(error) => return Err(io_error(runtime, "read", &error)),
        };
        if count == 0 && end > start {
            return Ok(Some(Value::Int(-1)));
        }
        if let Some(Some(ArrayData::Byte(bytes))) =
            reference(args, 1).map(|array| runtime.array_mut(array))
        {
            for (place, byte) in bytes[start..start + count].iter_mut().zip(&buffer) {
                *place = *byte as i8;
            }
        }
        Ok(Some(Value::Int(count as i32)))
    });
    runtime.register_intrinsic(HOST_FILES, "write", "(I[BII)V", |runtime, args| {
        let bytes: Vec<u8> = match reference(args, 1).map(|array| runtime.array(array)) {
            Some(Some(ArrayData::Byte(bytes))) => bytes.iter().map(|&b| b as u8).collect(),
            _ => return Err(runtime.throw(names::NULL_POINTER_EXCEPTION, "buffer == null")),
        };
        let (start, end) = region(runtime, bytes.len(), int(args, 2), int(args, 3))?;
        let Some(file) = runtime.files.file(int(args, 0)) else {
            return Err(closed(runtime));
        };
        match file.write_all(&bytes[start..end]) {
            Ok(()) => Ok(None),
            Err(error) => Err(io_error(runtime, "write", &error)),
        }
    });
    // 남은 바이트 수.
    fn remaining(file: &mut fs::File) -> io::Result<u64> {
        let position = file.stream_position()?;
        Ok(file.metadata()?.len().saturating_sub(position))
    }
    // 안드로이드처럼 파일 끝을 넘어서도 건너뛴다 (그 뒤의 읽기는 끝을 알린다).
    runtime.register_intrinsic(HOST_FILES, "skip", "(IJ)J", |runtime, args| {
        let Some(file) = runtime.files.file(int(args, 0)) else {
            return Err(closed(runtime));
        };
        let count = long(args, 1).max(0);
        match file.seek(SeekFrom::Current(count)) {
            Ok(_) => Ok(Some(Value::Long(count))),
            Err(error) => Err(io_error(runtime, "skip", &error)),
        }
    });
    runtime.register_intrinsic(HOST_FILES, "available", "(I)I", |runtime, args| {
        let Some(file) = runtime.files.file(int(args, 0)) else {
            return Err(closed(runtime));
        };
        match remaining(file) {
            Ok(left) => Ok(Some(Value::Int(left.min(i32::MAX as u64) as i32))),
            Err(error) => Err(io_error(runtime, "available", &error)),
        }
    });
    // 쓴 내용을 디스크까지 내려보낸다.
    runtime.register_intrinsic(HOST_FILES, "sync", "(I)V", |runtime, args| {
        let Some(file) = runtime.files.file(int(args, 0)) else {
            return Err(closed(runtime));
        };
        match file.sync_all() {
            Ok(()) => Ok(None),
            Err(error) => Err(io_error(runtime, "sync", &error)),
        }
    });
    // 이미 닫힌 핸들을 또 닫아도 괜찮다.
    runtime.register_intrinsic(HOST_FILES, "close", "(I)V", |runtime, args| {
        let index = usize::try_from(int(args, 0))
            .ok()
            .and_then(|h| h.checked_sub(1));
        if let Some(slot) = index.and_then(|index| runtime.files.open.get_mut(index)) {
            *slot = None;
        }
        Ok(None)
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_paths_map_into_the_mounted_folder_only() {
        let mut files = Files::default();
        files.mount("/data/data/app", PathBuf::from("/host/app"));
        let host = |path: &str| files.host_path(path);
        assert_eq!(
            host("/data/data/app/files/a.txt"),
            Some("/host/app/files/a.txt".into())
        );
        assert_eq!(host("/data/data/app"), Some("/host/app".into()));
        assert_eq!(host("/data/data/app/./x/../y"), Some("/host/app/y".into()));
        // 밖으로 나가는 경로, 다른 앱, 연결 안 된 곳.
        assert_eq!(host("/data/data/app/../other/secret"), None);
        assert_eq!(host("/data/data/app/../../../etc/passwd"), None);
        assert_eq!(host("/data/data/application/x"), None);
        assert_eq!(host("/sdcard/x"), None);
        // 윈도우에서 다른 뜻이 되는 이름.
        assert_eq!(host("/data/data/app/c:evil"), None);
        assert_eq!(host("/data/data/app/a\\..\\..\\b"), None);
        assert_eq!(host("/data/data/app/trailing."), None);
    }
}
