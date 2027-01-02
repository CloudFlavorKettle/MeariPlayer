//! 쓰레기 수집: 더 쓰이지 않는 객체를 찾아 지운다.
//!
//! 방식은 "표시하고 쓸어 내기"다. 앱이 닿을 수 있는 출발점(뿌리)에서 시작해 객체가
//! 쥐고 있는 객체를 따라가며 표시하고, 표시되지 않은 객체를 지운다. 객체는 자리를
//! 옮기지 않으므로 번호(핸들)는 그대로다.
//!
//! 수집은 "조용한 때"에만 한다: main 스레드가 아무 자바 코드도 실행하고 있지 않고, 다른
//! 스레드는 모두 멈춰 있을 때. 그때는 객체를 쥔 곳이 모두 런타임의 자료 안에 있어서
//! 빠짐없이 찾을 수 있다. 런타임의 Rust 코드가 지역 변수로 잠깐 쥐고 있는 객체는 찾을
//! 길이 없으므로, 그런 코드가 돌고 있는 동안에는 수집하지 않는다.
//!
//! 뿌리:
//! - 클래스의 static 필드와 `Class` 객체
//! - 문자열 상수들
//! - 쌓여 있는 화면(Activity), 열어 달라고 한 화면, 키보드 초점, 누르고 있는 터치
//! - 스레드: 멈춰 있는 실행의 지역 변수, `Thread` 객체, 쥐고 있거나 기다리는
//!   `synchronized`, main의 할 일 줄에 선 쪽지
//! - 마지막으로 잡힌 예외

use crate::heap::{Memory, Native};
use crate::{ObjRef, Runtime, Value};

impl Runtime {
    /// 객체 저장소의 형편.
    pub fn memory(&self) -> Memory {
        self.heap.memory()
    }

    /// 지금이 수집해도 되는 때인가.
    fn quiet(&self) -> bool {
        self.frames == 0 && self.native_depth == 0 && self.link_depth == 0 && self.threads.quiet()
    }

    /// 새로 만든 객체가 충분히 쌓였으면 쓰레기 수집을 한다. 조용한 때가 아니면 하지 않는다.
    ///
    /// 런타임 밖의 코드가 [`ObjRef`]를 쥐고 있다면, 그 객체가 뿌리에서 닿지 않는 한 이
    /// 함수(와 이것을 부르는 [`Runtime::run_pending`]) 뒤에는 쓸 수 없다.
    pub fn collect_garbage_if_due(&mut self) {
        if self.gc_stress || self.heap.collection_due() {
            self.collect_garbage();
        }
    }

    /// 쓰레기 수집을 한다. 쓸어 낸 객체 수를 돌려준다. 조용한 때가 아니면 하지 않고
    /// `None`을 돌려준다.
    pub fn collect_garbage(&mut self) -> Option<usize> {
        if !self.quiet() {
            return None;
        }
        // 끝난 스레드의 ThreadLocal 값은 아무도 다시 읽을 수 없다. 먼저 치운다.
        let running = self.threads.running_ids();
        for native in self.heap.natives_mut() {
            if let Native::ThreadLocal(values) = native {
                values.retain(|(thread, _)| running.contains(thread));
            }
        }

        let marks = self.heap.mark(self.roots());
        if self.has_weak_references {
            let cleared = self.heap.clear_weak(&marks);
            self.cleared_references.extend(cleared);
        }
        self.threads.release_finished(&marks);
        Some(self.heap.sweep(&marks))
    }

    /// 쓰레기 수집의 출발점들.
    fn roots(&self) -> Vec<ObjRef> {
        let mut roots = Vec::new();
        let mut visit = |object: ObjRef| roots.push(object);
        for class in &self.classes {
            for value in &class.statics {
                if let Value::Ref(Some(object)) = value {
                    visit(*object);
                }
            }
            if let Some(mirror) = class.mirror {
                visit(mirror);
            }
        }
        self.interned.values().for_each(|object| visit(*object));
        self.cleared_references
            .iter()
            .for_each(|object| visit(*object));
        if let Some((object, _)) = self.caught {
            visit(object);
        }
        if let Some(view) = self.focused_view {
            visit(view);
        }
        if let Some(application) = self.application {
            visit(application);
        }
        self.activities.iter().for_each(|object| visit(*object));
        for (intent, _) in &self.activity_requests {
            visit(*intent);
        }
        if let Some(press) = &self.touch {
            let crate::android::screens::Press {
                target,
                down_time: _,
                start: _,
                last: _,
                sideways: _,
                scroller,
                scrolling: _,
                outside: _,
            } = press;
            target.iter().chain(scroller).for_each(|view| visit(*view));
        }
        for window in &self.dialogs {
            let crate::android::screens::DialogWindow {
                dialog,
                view,
                owner,
            } = window;
            visit(*dialog);
            visit(*view);
            owner.iter().for_each(|owner| visit(*owner));
        }
        self.threads.trace(&mut visit);
        roots
    }
}
