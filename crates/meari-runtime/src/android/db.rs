//! 데이터베이스: 자바로 쓴 `SQLiteDatabase` 등이 진짜 SQLite(`rusqlite` 크레이트에 담긴 것)에
//! 묻는 창구. 폰에서도 이 부품은 SQLite다.
//!
//! 자바와 주고받는 값의 모양: 없음은 null, 글은 String, 바이트들은 `byte[]`, 정수는 길이 1인
//! `long[]`, 실수는 길이 1인 `double[]`. (런타임 쪽에서 `Long` 같은 상자를 만들지 않으려는 것이다.)

use crate::native::{int, reference};
use crate::{ArrayData, ObjRef, Result, Runtime, Value};
use rusqlite::types::{Value as Sql, ValueRef};
use rusqlite::{Connection, OpenFlags};

const HOST: &str = "Ldev/meari/android/Host;";
const SQLITE_EXCEPTION: &str = "Landroid/database/sqlite/SQLiteException;";
const CONSTRAINT_EXCEPTION: &str = "Landroid/database/sqlite/SQLiteConstraintException;";
const CANT_OPEN_EXCEPTION: &str = "Landroid/database/sqlite/SQLiteCantOpenDatabaseException;";

/// 한꺼번에 열어 둘 수 있는 데이터베이스 수.
const MOST_OPEN: usize = 64;

/// 열려 있는 데이터베이스들. 자바 쪽은 번호(1부터)로 가리킨다.
#[derive(Default)]
pub(crate) struct Databases {
    open: Vec<Option<Connection>>,
}

impl Databases {
    fn insert(&mut self, connection: Connection) -> Option<i32> {
        let index = match self.open.iter().position(Option::is_none) {
            Some(free) => free,
            None if self.open.len() < MOST_OPEN => {
                self.open.push(None);
                self.open.len() - 1
            }
            None => return None,
        };
        self.open[index] = Some(connection);
        Some(index as i32 + 1)
    }

    fn get(&self, handle: i32) -> Option<&Connection> {
        let index = usize::try_from(handle).ok()?.checked_sub(1)?;
        self.open.get(index)?.as_ref()
    }
}

/// SQLite의 오류를 자바 예외로.
fn sql_error(runtime: &mut Runtime, error: &rusqlite::Error) -> crate::Error {
    let class = match error {
        rusqlite::Error::SqliteFailure(failure, _) => match failure.code {
            rusqlite::ErrorCode::ConstraintViolation => CONSTRAINT_EXCEPTION,
            rusqlite::ErrorCode::CannotOpen => CANT_OPEN_EXCEPTION,
            _ => SQLITE_EXCEPTION,
        },
        _ => SQLITE_EXCEPTION,
    };
    runtime.throw(class, &error.to_string())
}

fn closed(runtime: &mut Runtime) -> crate::Error {
    runtime.throw(
        "Ljava/lang/IllegalStateException;",
        "attempt to re-open an already-closed object: SQLiteDatabase",
    )
}

/// 자바가 넘긴 값들(`Object[]`)을 SQLite의 값들로.
fn sql_values(runtime: &mut Runtime, array: Option<ObjRef>) -> Result<Vec<Sql>> {
    let items = match array.and_then(|array| runtime.array(array)) {
        Some(ArrayData::Ref(items)) => items.clone(),
        _ => return Ok(Vec::new()),
    };
    let mut values = Vec::with_capacity(items.len());
    for item in items {
        let Some(item) = item else {
            values.push(Sql::Null);
            continue;
        };
        let value = match runtime.array(item) {
            Some(ArrayData::Long(data)) => Sql::Integer(data.first().copied().unwrap_or(0)),
            Some(ArrayData::Double(data)) => Sql::Real(data.first().copied().unwrap_or(0.0)),
            Some(ArrayData::Byte(data)) => Sql::Blob(data.iter().map(|b| *b as u8).collect()),
            Some(_) => {
                let message = "데이터베이스에 넣을 수 없는 값입니다";
                return Err(runtime.throw("Ljava/lang/IllegalArgumentException;", message));
            }
            None => match runtime.string_value(item) {
                Some(text) => Sql::Text(text),
                None => {
                    let message = "데이터베이스에 넣을 수 없는 값입니다";
                    return Err(runtime.throw("Ljava/lang/IllegalArgumentException;", message));
                }
            },
        };
        values.push(value);
    }
    Ok(values)
}

fn text_arg(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<String> {
    match reference(args, index).and_then(|text| runtime.string_value(text)) {
        Some(text) => Ok(text),
        None => Err(runtime.throw("Ljava/lang/IllegalArgumentException;", "SQL이 null입니다")),
    }
}

/// 명령 하나를 돌린 결과: 칸 이름들과 줄들.
type Rows = (Vec<String>, Vec<Vec<Sql>>);

/// 명령 하나를 준비하고 값을 끼워 끝까지 돌린다.
fn run(connection: &Connection, sql: &str, values: &[Sql]) -> rusqlite::Result<Rows> {
    let mut statement = connection.prepare(sql)?;
    let columns: Vec<String> = statement
        .column_names()
        .map(|name| name.to_string())
        .collect();
    // 값이 모자라면 나머지는 없음(null)이고, 남으면 오류다 (폰과 같다).
    if values.len() > statement.parameter_count() {
        return Err(rusqlite::Error::InvalidParameterCount(
            values.len(),
            statement.parameter_count(),
        ));
    }
    for (at, value) in values.iter().enumerate() {
        statement.raw_bind_parameter(at + 1, value)?;
    }
    let mut found = Vec::new();
    let mut rows = statement.raw_query();
    while let Some(row) = rows.next()? {
        let mut cells = Vec::with_capacity(columns.len());
        for at in 0..columns.len() {
            cells.push(match row.get_ref(at)? {
                ValueRef::Null => Sql::Null,
                ValueRef::Integer(value) => Sql::Integer(value),
                ValueRef::Real(value) => Sql::Real(value),
                ValueRef::Text(bytes) => Sql::Text(String::from_utf8_lossy(bytes).into_owned()),
                ValueRef::Blob(bytes) => Sql::Blob(bytes.to_vec()),
            });
        }
        found.push(cells);
    }
    Ok((columns, found))
}

/// 자바가 준 번호의 데이터베이스에서 명령을 돌린다.
fn run_on(runtime: &mut Runtime, args: &[Value]) -> Result<Rows> {
    let sql = text_arg(runtime, args, 1)?;
    let values = sql_values(runtime, reference(args, 2))?;
    let result = match runtime.databases.get(int(args, 0)) {
        Some(connection) => run(connection, &sql, &values),
        None => return Err(closed(runtime)),
    };
    result.map_err(|error| sql_error(runtime, &error))
}

/// 결과를 자바의 `Object[]`로: 첫 칸은 칸 이름들(`String[]`), 그 뒤는 줄마다 `Object[]`.
fn java_rows(runtime: &mut Runtime, (columns, rows): Rows) -> Result<ObjRef> {
    let objects = runtime.find_class("[Ljava/lang/Object;")?;
    let strings = runtime.find_class("[Ljava/lang/String;")?;
    let longs = runtime.find_class("[J")?;
    let doubles = runtime.find_class("[D")?;
    let bytes = runtime.find_class("[B")?;

    let mut out = Vec::with_capacity(rows.len() + 1);
    let mut names = Vec::with_capacity(columns.len());
    for column in &columns {
        names.push(Some(runtime.new_string(column)?));
    }
    let header = runtime.new_array(strings, names.len() as i32)?;
    set(runtime, header, ArrayData::Ref(names));
    out.push(Some(header));

    for row in rows {
        let mut cells = Vec::with_capacity(row.len());
        for cell in row {
            cells.push(match cell {
                Sql::Null => None,
                Sql::Text(text) => Some(runtime.new_string(&text)?),
                Sql::Integer(value) => {
                    let array = runtime.new_array(longs, 1)?;
                    set(runtime, array, ArrayData::Long(vec![value]));
                    Some(array)
                }
                Sql::Real(value) => {
                    let array = runtime.new_array(doubles, 1)?;
                    set(runtime, array, ArrayData::Double(vec![value]));
                    Some(array)
                }
                Sql::Blob(data) => {
                    let array = runtime.new_array(bytes, data.len() as i32)?;
                    let data = data.into_iter().map(|b| b as i8).collect();
                    set(runtime, array, ArrayData::Byte(data));
                    Some(array)
                }
            });
        }
        let line = runtime.new_array(objects, cells.len() as i32)?;
        set(runtime, line, ArrayData::Ref(cells));
        out.push(Some(line));
    }
    let all = runtime.new_array(objects, out.len() as i32)?;
    set(runtime, all, ArrayData::Ref(out));
    Ok(all)
}

fn set(runtime: &mut Runtime, array: ObjRef, data: ArrayData) {
    if let Some(slot) = runtime.array_mut(array) {
        *slot = data;
    }
}

pub(crate) fn register(runtime: &mut Runtime) {
    // 열기: 앱이 보는 경로(null이면 메모리 안에만 있는 것), 없으면 만들지, 읽기만 할지.
    runtime.register_intrinsic(
        HOST,
        "dbOpen",
        "(Ljava/lang/String;ZZ)I",
        |runtime, args| {
            let path = reference(args, 0).and_then(|path| runtime.string_value(path));
            let (create, read_only) = (int(args, 1) != 0, int(args, 2) != 0);
            let opened = match &path {
                None => Connection::open_in_memory(),
                Some(path) => {
                    let Some(host) = runtime.host_path(path) else {
                        let message = format!("unable to open database file: {path}");
                        return Err(runtime.throw(CANT_OPEN_EXCEPTION, &message));
                    };
                    if create {
                        if let Some(folder) = host.parent() {
                            let _ = std::fs::create_dir_all(folder);
                        }
                    }
                    let mut flags = match read_only {
                        true => OpenFlags::SQLITE_OPEN_READ_ONLY,
                        false => OpenFlags::SQLITE_OPEN_READ_WRITE,
                    };
                    if create && !read_only {
                        flags |= OpenFlags::SQLITE_OPEN_CREATE;
                    }
                    Connection::open_with_flags(host, flags)
                }
            };
            let connection = opened.map_err(|error| sql_error(runtime, &error))?;
            // 폰의 SQLite에 있는 글 비교 방식 둘. 언어별 규칙은 없어서 글자 번호순이다.
            for name in ["LOCALIZED", "UNICODE"] {
                let _ = connection.create_collation(name, |a, b| a.cmp(b));
            }
            match runtime.databases.insert(connection) {
                Some(handle) => Ok(Some(Value::Int(handle))),
                None => {
                    let message = "데이터베이스를 너무 많이 열었습니다";
                    Err(runtime.throw(SQLITE_EXCEPTION, message))
                }
            }
        },
    );
    runtime.register_intrinsic(HOST, "dbClose", "(I)V", |runtime, args| {
        let index = usize::try_from(int(args, 0))
            .ok()
            .and_then(|h| h.checked_sub(1));
        if let Some(slot) = index.and_then(|index| runtime.databases.open.get_mut(index)) {
            *slot = None;
        }
        Ok(None)
    });
    // 돌리고, 바뀐 줄 수를 돌려준다.
    runtime.register_intrinsic(
        HOST,
        "dbExec",
        "(ILjava/lang/String;[Ljava/lang/Object;)I",
        |runtime, args| {
            run_on(runtime, args)?;
            let changed = runtime
                .databases
                .get(int(args, 0))
                .map_or(0, |connection| connection.changes());
            Ok(Some(Value::Int(changed.min(i32::MAX as u64) as i32)))
        },
    );
    runtime.register_intrinsic(HOST, "dbLastInsert", "(I)J", |runtime, args| {
        let id = runtime
            .databases
            .get(int(args, 0))
            .map_or(-1, |connection| connection.last_insert_rowid());
        Ok(Some(Value::Long(id)))
    });
    runtime.register_intrinsic(
        HOST,
        "dbQuery",
        "(ILjava/lang/String;[Ljava/lang/Object;)[Ljava/lang/Object;",
        |runtime, args| {
            let rows = run_on(runtime, args)?;
            Ok(Some(java_rows(runtime, rows)?.into()))
        },
    );
}
