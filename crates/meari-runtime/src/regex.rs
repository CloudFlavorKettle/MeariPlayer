//! 정규식: `java.util.regex.Pattern`(메아리가 쓴 것)의 네이티브 메서드들.
//!
//! 찾는 일은 `fancy-regex` 크레이트가 한다 (되돌아 보기·앞뒤 살피기까지 된다). 여기서는
//! 자바식 문법을 그 크레이트의 문법으로 옮기고, 자바의 자리(UTF-16 단위)와 크레이트의
//! 자리(UTF-8 바이트)를 바꿔 준다. 자바와 다른 점은 CLAUDE.md에 적어 둔다.

use std::collections::HashMap;
use std::rc::Rc;

use fancy_regex::Regex;

use crate::java::names;
use crate::native::{int, reference};
use crate::{ArrayData, Result, Runtime, Value};

const PATTERN: &str = "Ljava/util/regex/Pattern;";
const SYNTAX_EXCEPTION: &str = "Ljava/util/regex/PatternSyntaxException;";

// `Pattern`의 깃발들.
const CASE_INSENSITIVE: i32 = 2;
const COMMENTS: i32 = 4;
const MULTILINE: i32 = 8;
const LITERAL: i32 = 16;
const DOTALL: i32 = 32;

/// 풀어 둔 정규식을 이 수까지만 들고 있는다. 넘으면 모두 버리고 쓸 때 다시 푼다.
const MOST_COMPILED: usize = 512;

/// 풀어 둔 정규식 하나: 찾기용, 전체 맞추기용(`matches`), 앞머리 맞추기용(`lookingAt`).
struct Compiled {
    find: Regex,
    whole: Regex,
    prefix: Regex,
}

struct Entry {
    source: String,
    flags: i32,
    compiled: Option<Rc<Compiled>>,
}

/// 앱이 만든 정규식들. `Pattern` 객체는 여기의 번호를 쥔다.
#[derive(Default)]
pub(crate) struct Regexes {
    entries: Vec<Entry>,
    by_key: HashMap<(String, i32), usize>,
    compiled: usize,
}

/// 자바식 정규식을 `fancy-regex`의 문법으로 옮긴다.
///
/// 자바에서 `\d`·`\w`·`\s`는 ASCII 글자만 뜻하므로 그렇게 풀어 쓴다. `\Q…\E`는 글자
/// 그대로, `\uXXXX`는 `\x{XXXX}`, `\p{Lower}` 같은 POSIX 이름은 글자 묶음으로 바꾼다.
fn translate(source: &str, flags: i32) -> String {
    let mut out = String::with_capacity(source.len() + 16);
    for (flag, letter) in [
        (CASE_INSENSITIVE, 'i'),
        (MULTILINE, 'm'),
        (DOTALL, 's'),
        (COMMENTS, 'x'),
    ] {
        if flags & flag != 0 && flags & LITERAL == 0 {
            out.push_str("(?");
            out.push(letter);
            out.push(')');
        }
    }
    if flags & LITERAL != 0 {
        if flags & CASE_INSENSITIVE != 0 {
            out.push_str("(?i)");
        }
        out.push_str(&fancy_regex::escape(source));
        return out;
    }
    let chars: Vec<char> = source.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        at += 1;
        if ch != '\\' || at >= chars.len() {
            out.push(ch);
            continue;
        }
        let next = chars[at];
        at += 1;
        match next {
            'Q' => {
                let rest = &chars[at..];
                let end = rest
                    .windows(2)
                    .position(|pair| pair == ['\\', 'E'])
                    .unwrap_or(rest.len());
                let literal: String = rest[..end].iter().collect();
                out.push_str(&fancy_regex::escape(&literal));
                at = (at + end + 2).min(chars.len());
            }
            'd' => out.push_str("[0-9]"),
            'D' => out.push_str("[^0-9]"),
            'w' => out.push_str("[0-9A-Za-z_]"),
            'W' => out.push_str("[^0-9A-Za-z_]"),
            's' => out.push_str("[ \\t\\n\\x0B\\f\\r]"),
            'S' => out.push_str("[^ \\t\\n\\x0B\\f\\r]"),
            'e' => out.push_str("\\x1B"),
            'u' if chars.len() >= at + 4
                && chars[at..at + 4].iter().all(char::is_ascii_hexdigit) =>
            {
                out.push_str("\\x{");
                out.extend(&chars[at..at + 4]);
                out.push('}');
                at += 4;
            }
            'p' | 'P' if chars.get(at) == Some(&'{') => {
                let end = chars[at..].iter().position(|c| *c == '}');
                let name: String = match end {
                    Some(end) => chars[at + 1..at + end].iter().collect(),
                    None => String::new(),
                };
                let set = match name.as_str() {
                    "Lower" => Some("a-z"),
                    "Upper" => Some("A-Z"),
                    "ASCII" => Some("\\x00-\\x7F"),
                    "Alpha" => Some("A-Za-z"),
                    "Digit" => Some("0-9"),
                    "Alnum" => Some("0-9A-Za-z"),
                    "Punct" => Some("!-/:-@\\[-`{-~"),
                    "Graph" => Some("!-~"),
                    "Print" => Some(" -~"),
                    "Blank" => Some(" \\t"),
                    "Cntrl" => Some("\\x00-\\x1F\\x7F"),
                    "XDigit" => Some("0-9A-Fa-f"),
                    "Space" => Some(" \\t\\n\\x0B\\f\\r"),
                    _ => None,
                };
                match (set, end) {
                    (Some(set), Some(end)) => {
                        out.push_str(if next == 'P' { "[^" } else { "[" });
                        out.push_str(set);
                        out.push(']');
                        at += end + 1;
                    }
                    _ => {
                        out.push('\\');
                        out.push(next);
                    }
                }
            }
            other => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}

fn compile(source: &str, flags: i32) -> std::result::Result<Compiled, String> {
    let translated = translate(source, flags);
    let build = |text: String| Regex::new(&text).map_err(|error| error.to_string());
    Ok(Compiled {
        whole: build(format!("\\A(?:{translated})\\z"))?,
        prefix: build(format!("\\A(?:{translated})"))?,
        find: build(translated)?,
    })
}

/// 번호가 가리키는 정규식. 버려 두었으면 다시 푼다.
fn compiled(runtime: &mut Runtime, handle: i32) -> Result<Rc<Compiled>> {
    let regexes = &mut runtime.regexes;
    let entry = usize::try_from(handle)
        .ok()
        .and_then(|at| regexes.entries.get(at));
    let Some(entry) = entry else {
        return Err(runtime.throw(names::ILLEGAL_STATE_EXCEPTION, "모르는 정규식 번호"));
    };
    if let Some(compiled) = &entry.compiled {
        return Ok(compiled.clone());
    }
    let (source, flags) = (entry.source.clone(), entry.flags);
    match compile(&source, flags) {
        Ok(fresh) => {
            let fresh = Rc::new(fresh);
            let regexes = &mut runtime.regexes;
            if regexes.compiled >= MOST_COMPILED {
                for entry in &mut regexes.entries {
                    entry.compiled = None;
                }
                regexes.compiled = 0;
            }
            regexes.entries[handle as usize].compiled = Some(fresh.clone());
            regexes.compiled += 1;
            Ok(fresh)
        }
        Err(message) => Err(runtime.throw(SYNTAX_EXCEPTION, &format!("{message}: {source}"))),
    }
}

fn string_arg(runtime: &mut Runtime, args: &[Value], index: usize) -> Result<Vec<u16>> {
    match reference(args, index).map(|string| runtime.string_units(string).map(<[u16]>::to_vec)) {
        Some(Some(units)) => Ok(units),
        _ => Err(runtime.throw(
            names::NULL_POINTER_EXCEPTION,
            "정규식의 문자열이 null입니다",
        )),
    }
}

/// 찾은 것 하나의 자리들(묶음마다 시작과 끝, 없는 묶음은 -1)을 UTF-16 단위로 `out`에 더한다.
fn push_match(captures: &fancy_regex::Captures<'_, str>, units_at: &[i32], out: &mut Vec<i32>) {
    for group in 0..captures.len() {
        match captures.get(group) {
            Some(found) => {
                out.push(units_at[found.start()]);
                out.push(units_at[found.end()]);
            }
            None => out.extend([-1, -1]),
        }
    }
}

pub(crate) fn register(runtime: &mut Runtime) {
    // compile(정규식, 깃발) → 번호. 문법이 틀리면 PatternSyntaxException.
    runtime.register_intrinsic(
        PATTERN,
        "compile0",
        "(Ljava/lang/String;I)I",
        |runtime, args| {
            let source = String::from_utf16_lossy(&string_arg(runtime, args, 0)?);
            let flags = int(args, 1);
            let key = (source, flags);
            if let Some(handle) = runtime.regexes.by_key.get(&key) {
                return Ok(Some(Value::Int(*handle as i32)));
            }
            let regexes = &mut runtime.regexes;
            let handle = regexes.entries.len();
            regexes.entries.push(Entry {
                source: key.0.clone(),
                flags,
                compiled: None,
            });
            // 문법 검사를 겸해 바로 풀어 본다. 틀렸으면 번호를 도로 물린다.
            if let Err(error) = compiled(runtime, handle as i32) {
                runtime.regexes.entries.pop();
                return Err(error);
            }
            runtime.regexes.by_key.insert(key, handle);
            Ok(Some(Value::Int(handle as i32)))
        },
    );
    runtime.register_intrinsic(PATTERN, "groupCount0", "(I)I", |runtime, args| {
        let compiled = compiled(runtime, int(args, 0))?;
        Ok(Some(Value::Int(compiled.find.captures_len() as i32 - 1)))
    });
    runtime.register_intrinsic(
        PATTERN,
        "groupIndex0",
        "(ILjava/lang/String;)I",
        |runtime, args| {
            let compiled = compiled(runtime, int(args, 0))?;
            let name = String::from_utf16_lossy(&string_arg(runtime, args, 1)?);
            let index = compiled
                .find
                .capture_names()
                .position(|known| known == Some(name.as_str()));
            Ok(Some(Value::Int(index.map_or(-1, |index| index as i32))))
        },
    );
    // scan(번호, 글, 시작 자리, 방식) → 자리들. 방식: 0 = 시작 자리부터 첫 번째 것,
    // 1 = 시작 자리부터 모두, 2 = 글 전체가 맞는가, 3 = 글의 앞머리가 맞는가.
    // 찾은 것마다 묶음 수+1 쌍의 자리가 이어진다. 하나를 찾는 방식에서 없으면 null.
    runtime.register_intrinsic(
        PATTERN,
        "scan0",
        "(ILjava/lang/String;II)[I",
        |runtime, args| {
            let compiled = compiled(runtime, int(args, 0))?;
            let units = string_arg(runtime, args, 1)?;
            let (from, mode) = (int(args, 2).max(0) as usize, int(args, 3));
            // UTF-8 바이트 자리 ↔ UTF-16 단위 자리.
            let text = String::from_utf16_lossy(&units);
            let mut units_at = vec![0i32; text.len() + 1];
            let mut start = text.len();
            let mut seen = 0usize;
            for (byte, ch) in text.char_indices() {
                if seen >= from && start == text.len() {
                    start = byte;
                }
                units_at[byte] = seen as i32;
                seen += ch.len_utf16();
            }
            units_at[text.len()] = seen as i32;
            let mut out = Vec::new();
            let regex = match mode {
                2 => &compiled.whole,
                3 => &compiled.prefix,
                _ => &compiled.find,
            };
            let mut at = if mode >= 2 { 0 } else { start };
            let mut failed = None;
            if from <= units.len() {
                loop {
                    match regex.captures_from_pos(text.as_str(), at) {
                        Ok(Some(captures)) => {
                            push_match(&captures, &units_at, &mut out);
                            let Some(found) = captures.get(0) else { break };
                            if mode != 1 {
                                break;
                            }
                            // 빈 것을 찾았으면 한 글자 건너뛰어 같은 자리를 다시 찾지 않는다.
                            at = found.end();
                            if found.start() == found.end() {
                                match text[at..].chars().next() {
                                    Some(ch) => at += ch.len_utf8(),
                                    None => break,
                                }
                            }
                        }
                        Ok(None) => break,
                        Err(error) => {
                            failed = Some(error.to_string());
                            break;
                        }
                    }
                }
            }
            if let Some(message) = failed {
                // 되돌아가기가 끝없이 이어지는 정규식: 자바라면 아주 오래 걸리거나 스택이 넘친다.
                return Err(runtime.throw(
                    names::ILLEGAL_STATE_EXCEPTION,
                    &format!("정규식이 너무 오래 걸립니다: {message}"),
                ));
            }
            if mode != 1 && out.is_empty() {
                return Ok(Some(Value::NULL));
            }
            let class = runtime.find_class("[I")?;
            let array = runtime.new_array(class, out.len() as i32)?;
            if let Some(ArrayData::Int(slots)) = runtime.array_mut(array) {
                slots.copy_from_slice(&out);
            }
            Ok(Some(array.into()))
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_syntax_is_translated() {
        assert_eq!(translate(r"\d+\w", 0), "[0-9]+[0-9A-Za-z_]");
        assert_eq!(translate(r"\Qa.b\E.", 0), r"a\.b.");
        assert_eq!(
            translate(r"\u00e9\p{Upper}", CASE_INSENSITIVE),
            r"(?i)\x{00e9}[A-Z]"
        );
        assert_eq!(translate("a.b", LITERAL), r"a\.b");
        // 끝이 잘린 것들도 그대로 넘긴다 (틀렸는지는 엔진이 알려 준다).
        for broken in ["\\", "\\Q", "\\u12", "\\p{", "[", "(?"] {
            let _ = compile(broken, 0);
        }
    }
}
