//! 앱을 실행하지 않고, 앱이 쓰는 바깥 기능(자바·안드로이드의 클래스, 메서드, 필드)
//! 가운데 메아리에 없는 것을 찾는다.
//!
//! 앱의 DEX에는 코드가 가리키는 클래스·메서드·필드의 이름표가 모두 적혀 있다. 그것을
//! 하나씩 런타임에서 찾아본다. 앱을 실행하면 없는 기능을 처음 만난 곳에서 멈추므로
//! 하나씩만 알 수 있지만, 이 방법은 한꺼번에 알려 준다. 다만:
//! - 앱에 들어 있기만 하고 실제로는 실행되지 않는 코드가 쓰는 것도 센다.
//! - 있는 기능이 제대로 동작하는지는 알 수 없다 (받기만 하고 하는 일이 없는 것 포함).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use meari_dex::access;

use crate::class::LoadedDex;
use crate::runtime::binary_name;
use crate::{Body, ClassId, ErrorKind, MethodId, Runtime};

/// 조사 결과.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Survey {
    /// 앱이 스스로 가진 클래스 수.
    pub app_classes: usize,
    /// 앱이 쓰는 바깥 클래스 수와, 그 가운데 메아리에 없는 것들:
    /// 클래스 이름 → 앱이 그 클래스에서 쓰는 메서드·필드.
    pub outside_classes: usize,
    pub missing_classes: BTreeMap<String, BTreeSet<String>>,
    /// 앱이 쓰는 바깥 메서드·필드 수와, 클래스는 있는데 없는 것들: 클래스 이름 → 이름들.
    pub outside_members: usize,
    pub missing_members: BTreeMap<String, BTreeSet<String>>,
    /// 화면 XML(`res/layout`)에 적힌 뷰 가운데 메아리에 없는 것: 요소 이름 → 그 이름이
    /// 나오는 파일들.
    pub missing_views: BTreeMap<String, BTreeSet<String>>,
    /// 앱에 든 기계어 부품(`lib/…/*.so`). 메아리는 이것을 실행하지 못한다.
    pub native_libraries: Vec<String>,
}

impl Survey {
    /// 없는 메서드·필드의 수 (없는 클래스의 것은 빼고).
    pub fn missing_member_count(&self) -> usize {
        self.missing_members.values().map(BTreeSet::len).sum()
    }

    /// 빠진 것이 하나도 없는가.
    pub fn is_complete(&self) -> bool {
        self.missing_classes.is_empty()
            && self.missing_members.is_empty()
            && self.missing_views.is_empty()
            && self.native_libraries.is_empty()
    }
}

/// 배열이면 원소의 타입으로 벗긴다. 기본 타입(int 등)이면 `None`.
fn class_part(descriptor: &str) -> Option<&str> {
    let element = descriptor.trim_start_matches('[');
    element.starts_with('L').then_some(element)
}

struct Surveyor<'a> {
    runtime: &'a mut Runtime,
    /// 찾아본 클래스들: 있으면 번호, 없으면 없는 클래스의 이름 (자기 자신이거나 부모).
    looked_up: HashMap<String, Result<ClassId, String>>,
}

impl Surveyor<'_> {
    fn class(&mut self, descriptor: &str) -> Result<ClassId, String> {
        if let Some(known) = self.looked_up.get(descriptor) {
            return known.clone();
        }
        let found = match self.runtime.find_class(descriptor) {
            Ok(id) => Ok(id),
            Err(error) => Err(match error.kind {
                ErrorKind::ClassNotFound(name) => name,
                // 다른 까닭으로 준비하지 못한 클래스도 쓸 수 없기는 마찬가지다.
                _ => descriptor.to_string(),
            }),
        };
        self.looked_up.insert(descriptor.to_string(), found.clone());
        found
    }

    /// 클래스와 그 부모들, 구현한 인터페이스들에서 메서드를 찾는다.
    fn method(&self, class: ClassId, key: &str, depth: usize) -> Option<MethodId> {
        if depth > 64 {
            return None;
        }
        let info = self.runtime.class(class);
        if let Some(&method) = info.methods.get(key) {
            return Some(method);
        }
        info.superclass
            .into_iter()
            .chain(info.interfaces.iter().copied())
            .find_map(|parent| self.method(parent, key, depth + 1))
    }

    /// 부를 수 있는 메서드인가: 있고, 기계어로 구현해야 하는데 비어 있는 것이 아니다.
    fn has_method(&self, class: ClassId, key: &str) -> bool {
        match self.method(class, key, 0) {
            Some(method) => {
                let method = self.runtime.method(method);
                !(matches!(method.body, Body::None) && method.access_flags & access::NATIVE != 0)
            }
            None => false,
        }
    }

    /// 이 클래스가 물려받는 첫 바깥(앱의 것이 아닌) 클래스의 이름표.
    fn first_outside(&self, class: ClassId, own: &std::collections::HashSet<String>) -> String {
        let mut current = class;
        for _ in 0..64 {
            let info = self.runtime.class(current);
            if !own.contains(&info.descriptor) {
                break;
            }
            match info.superclass {
                Some(parent) => current = parent,
                None => break,
            }
        }
        self.runtime.class(current).descriptor.clone()
    }

    fn has_field(&self, class: ClassId, key: &str) -> bool {
        self.runtime.find_field(class, key).is_some()
            || self.runtime.find_static_field(class, key).is_some()
    }
}

/// 메서드 이름표 `name(sig)ret`를 읽기 쉽게: `name(인자 타입들)`.
fn method_display(key: &str) -> String {
    let Some((name, rest)) = key.split_once('(') else {
        return key.to_string();
    };
    let (params, _ret) = rest.split_once(')').unwrap_or((rest, ""));
    let mut names = Vec::new();
    let mut chars = params.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let mut end = start + c.len_utf8();
        let mut current = c;
        while current == '[' {
            match chars.next() {
                Some((at, next)) => {
                    current = next;
                    end = at + next.len_utf8();
                }
                None => break,
            }
        }
        if current == 'L' {
            for (at, next) in chars.by_ref() {
                end = at + next.len_utf8();
                if next == ';' {
                    break;
                }
            }
        }
        let descriptor = &params[start..end];
        let depth = descriptor.len() - descriptor.trim_start_matches('[').len();
        let simple = binary_name(descriptor.trim_start_matches('['));
        let simple = simple.rsplit('.').next().unwrap_or(&simple).to_string();
        names.push(format!("{simple}{}", "[]".repeat(depth)));
    }
    format!("{name}({})", names.join(", "))
}

/// 필드 이름표 `name:type`에서 이름만.
fn field_display(key: &str) -> String {
    key.split(':').next().unwrap_or(key).to_string()
}

/// `dexes`를 런타임에 올리고, 그것들이 가리키는 바깥 기능을 모두 찾아본다.
pub(crate) fn survey(runtime: &mut Runtime, dexes: Vec<LoadedDex>) -> crate::Result<Survey> {
    let dexes: Vec<Rc<LoadedDex>> = dexes.into_iter().map(Rc::new).collect();
    let mut own = HashSet::new();
    for loaded in &dexes {
        for class in loaded.dex.classes() {
            own.insert(
                loaded
                    .dex
                    .type_descriptor(class.class)
                    .unwrap_or_default()
                    .to_string(),
            );
        }
        runtime.load_shared_dex(loaded.clone())?;
    }

    let mut survey = Survey {
        app_classes: own.len(),
        ..Survey::default()
    };
    let mut surveyor = Surveyor {
        runtime,
        looked_up: HashMap::new(),
    };
    let mut outside_classes = BTreeSet::new();
    let mut outside_members = BTreeSet::new();

    // 클래스: 앱 자신의 클래스(부모나 인터페이스가 메아리에 없으면 준비할 때 드러난다)와,
    // 코드가 직접 가리키는 타입(만들기, 형변환, 종류 검사, 배열, catch).
    // 이름표에만 있고 실행에는 쓰이지 않는 타입(주석 같은 것)은 보지 않는다.
    for loaded in &dexes {
        let mut used = BTreeSet::new();
        for class in loaded.dex.classes() {
            used.insert(class.class);
            for method in class.direct_methods.iter().chain(&class.virtual_methods) {
                let Some(code) = &method.code else {
                    continue;
                };
                // 깨진 코드는 실행할 때 오류가 된다. 여기서는 읽히는 데까지만 본다.
                for (_, insn) in meari_dex::insn::decode_all(&code.insns).unwrap_or_default() {
                    match insn.opcode.0 {
                        0x1c | 0x1f | 0x22 | 0x24 | 0x25 => used.insert(insn.b),
                        0x20 | 0x23 => used.insert(insn.c),
                        _ => false,
                    };
                }
                for handler in code.tries.iter().flat_map(|item| &item.handlers) {
                    used.insert(handler.type_);
                }
            }
        }
        for index in used {
            let descriptor = loaded.dex.type_descriptor(index).unwrap_or_default();
            let Some(descriptor) = class_part(descriptor) else {
                continue;
            };
            if !own.contains(descriptor) {
                outside_classes.insert(descriptor.to_string());
            }
            if let Err(missing) = surveyor.class(descriptor) {
                if !own.contains(&missing) {
                    outside_classes.insert(missing.clone());
                    let uses = survey
                        .missing_classes
                        .entry(binary_name(&missing))
                        .or_default();
                    if missing != descriptor {
                        uses.insert(format!("({}의 부모)", binary_name(descriptor)));
                    }
                }
            }
        }
    }

    // 메서드와 필드.
    for loaded in &dexes {
        let methods = loaded
            .method_refs
            .iter()
            .map(|method| (&method.class, &method.key, true));
        let fields = loaded
            .field_refs
            .iter()
            .map(|field| (&field.class, &field.key, false));
        for (class, key, is_method) in methods.chain(fields) {
            let Some(descriptor) = class_part(class) else {
                continue;
            };
            // 배열의 메서드(clone 등)는 보지 않는다.
            if class.starts_with('[') {
                continue;
            }
            let display = if is_method {
                method_display(key)
            } else {
                field_display(key)
            };
            // 앱 자신의 클래스를 거쳐 부른 것: 앱에 없으면 물려받은 것이어야 한다
            // (`this.showDialog(…)` 같은 것). 그것이 메아리에 없으면, 앱의 클래스가 물려받는
            // 첫 바깥 클래스의 것으로 적는다.
            if own.contains(descriptor) {
                let Ok(id) = surveyor.class(descriptor) else {
                    continue;
                };
                let found = if is_method {
                    surveyor.has_method(id, key)
                } else {
                    surveyor.has_field(id, key)
                };
                if !found {
                    let outside = surveyor.first_outside(id, &own);
                    outside_members.insert((outside.clone(), key.clone()));
                    survey
                        .missing_members
                        .entry(binary_name(&outside))
                        .or_default()
                        .insert(display);
                }
                continue;
            }
            outside_members.insert((descriptor.to_string(), key.clone()));
            outside_classes.insert(descriptor.to_string());
            match surveyor.class(descriptor) {
                Err(missing) => {
                    survey
                        .missing_classes
                        .entry(binary_name(&missing))
                        .or_default()
                        .insert(display);
                }
                Ok(id) => {
                    let found = if is_method {
                        surveyor.has_method(id, key)
                    } else {
                        surveyor.has_field(id, key)
                    };
                    if !found {
                        survey
                            .missing_members
                            .entry(binary_name(descriptor))
                            .or_default()
                            .insert(display);
                    }
                }
            }
        }
    }
    survey.outside_classes = outside_classes.len();
    survey.outside_members = outside_members.len();
    Ok(survey)
}

/// 화면 XML 하나에서 메아리가 만들 수 없는 요소를 찾아 `survey`에 적는다.
pub(crate) fn survey_layout(
    runtime: &mut Runtime,
    survey: &mut Survey,
    file: &str,
    root: &meari_apk::axml::Element,
) {
    let mut pending = vec![root];
    let mut visited = 0;
    while let Some(element) = pending.pop() {
        // 터무니없이 큰 파일에서 오래 붙잡히지 않게 한다.
        visited += 1;
        if visited > 100_000 {
            return;
        }
        pending.extend(&element.children);
        // 이름에 점이 있으면 앱 자신의 클래스다. 그것이 준비되지 않는 까닭(없는 부모)은
        // 클래스 조사에서 이미 나온다.
        // <requestFocus/>는 뷰가 아니라 "이 뷰가 키 입력을 받는다"는 표시다.
        if element.name.contains('.') || element.name == "requestFocus" {
            continue;
        }
        if crate::android::inflate::find_view_class(runtime, &element.name).is_err() {
            survey
                .missing_views
                .entry(element.name.clone())
                .or_default()
                .insert(file.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_names_are_shortened() {
        assert_eq!(method_display("run()V"), "run()");
        assert_eq!(
            method_display("put(Ljava/lang/String;[I[[Landroid/view/View;J)Z"),
            "put(String, int[], View[][], long)"
        );
        assert_eq!(field_display("SDK_INT:I"), "SDK_INT");
        // 깨진 이름표에서도 멈추지 않는다.
        for broken in ["x(Ljava/lang", "x([[", "x(", "(", "x(한글)V", "이름"] {
            method_display(broken);
        }
        assert_eq!(method_display("이름"), "이름");
    }
}
