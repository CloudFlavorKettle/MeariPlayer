//! 자바 스레드.
//!
//! 진짜 운영체제 스레드를 쓰지 않는다. 자바 스레드마다 멈췄다 이어 갈 수 있는 실행
//! ([`Task`])을 하나씩 두고, 런타임이 한 번에 하나씩 차례로 조금씩 실행한다. 그래서
//! 런타임의 자료(객체, 클래스)를 잠글 필요가 없고, 같은 입력이면 항상 같은 순서로 돈다.
//!
//! - 처음부터 있던 실행(앱의 `onCreate`, 클릭 처리 등)이 자바의 main 스레드다. main은
//!   차례를 기다리지 않는다: 창을 가진 쪽이 부르면 끝날 때까지 돈다.
//! - `Thread.start()`로 만든 스레드는 창을 가진 쪽이 [`Runtime::run_pending`]을 부를 때
//!   차례대로 돈다. 잠들거나(`sleep`), 기다리거나(`join`, `wait`, 잠긴 `synchronized`),
//!   정해진 수의 명령어를 실행하면 차례를 넘긴다.
//! - 차례를 넘길 수 없는 자리에서 기다려야 하면(main이 `join`을 부르거나, 런타임의 부품
//!   안에서 불린 자바 코드가 잠들 때) 그 자리에서 다른 스레드들을 돌리며 기다린다.
//! - 시간은 런타임의 시계로 잰다. 테스트에서는 손으로 돌리는 시계로 바꿔
//!   ([`Runtime::use_manual_clock`]) 정확히 같은 결과를 얻는다.

use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::exec::{Progress, Task};
use crate::java::{ILLEGAL_ARGUMENT_EXCEPTION, ILLEGAL_STATE_EXCEPTION};
use crate::native::{long, reference, this};
use crate::{Error, ErrorKind, ObjRef, Result, Runtime, Value};

pub const THREAD: &str = "Ljava/lang/Thread;";
pub const INTERRUPTED_EXCEPTION: &str = "Ljava/lang/InterruptedException;";
pub const ILLEGAL_MONITOR_STATE_EXCEPTION: &str = "Ljava/lang/IllegalMonitorStateException;";

/// 스레드 하나가 한 차례에 실행하는 명령어 수.
pub(crate) const TURN: u32 = 20_000;
/// 만들 수 있는 스레드 수.
const MAX_THREADS: usize = 1024;
/// 손으로 돌리는 시계에서, 차례를 다 쓰고 넘긴 스레드 하나가 쓴 것으로 치는 시간.
const TURN_COST: i128 = 1_000_000;
const NANOS_PER_MILLI: i128 = 1_000_000;
/// 손으로 돌리는 시계의 달력 시각이 시작하는 때: 2020-01-01 00:00 UTC (밀리초).
const MANUAL_WALL_START: i64 = 1_577_836_800_000;

/// 스레드가 기다리고 있는 것.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Blocker {
    /// 이 시각까지 잔다.
    Sleep { until: i128 },
    /// 다른 스레드가 끝나기를 기다린다.
    Join { target: usize, until: Option<i128> },
    /// 다른 스레드가 쥔 `synchronized`가 풀리기를 기다린다.
    Monitor(ObjRef),
    /// `Object.wait`: 누가 `notify`해 주기를 기다린다. 깨어나면 내려놓았던
    /// `synchronized`를 `count`번 다시 쥔다.
    Wait {
        object: ObjRef,
        until: Option<i128>,
        count: u32,
        notified: bool,
        /// 먼저 기다린 스레드가 먼저 깨어나게 하는 순번.
        order: u64,
    },
}

struct Thread {
    /// 스레드마다 다른 번호. 자리(`list`의 순번)는 끝난 스레드의 것을 다시 쓰지만 이
    /// 번호는 다시 쓰지 않는다. main이 0.
    id: usize,
    /// 자바의 `Thread` 객체. main은 누가 물어볼 때 만든다.
    object: Option<ObjRef>,
    /// 이어 갈 실행. main은 없다. 실행 중에는 잠시 꺼내 둔다.
    task: Option<Box<dyn Task>>,
    finished: bool,
    blocker: Option<Blocker>,
    /// 이 스레드의 자바 호출 깊이 (쉬는 동안 보관).
    frames: usize,
    /// 지금 Rust 스택 위에서 실행 중인가. 실행 중인 스레드는 다시 돌릴 수 없다.
    active: bool,
    /// 이 스레드의 실행이 맨 바깥에서 돌고 있을 때의 네이티브 깊이. 이 깊이에서 부른
    /// 부품만 차례를 넘길 수 있다.
    top_depth: Option<usize>,
    interrupted: bool,
    /// 기다리다가 interrupt로 깨어났다. 깨어나는 자리에서 InterruptedException이 된다.
    woken_by_interrupt: bool,
}

impl Thread {
    fn new(id: usize, object: Option<ObjRef>, task: Option<Box<dyn Task>>) -> Thread {
        Thread {
            id,
            object,
            task,
            finished: false,
            blocker: None,
            frames: 1,
            active: false,
            top_depth: None,
            interrupted: false,
            woken_by_interrupt: false,
        }
    }
}

impl Thread {
    /// 끝났고 자바의 `Thread` 객체도 사라져서, 새 스레드가 다시 써도 되는 자리인가.
    fn is_vacant(&self) -> bool {
        self.finished && self.object.is_none() && self.id != 0
    }
}

// ---- 쓰레기 수집이 쓰는 것 ----

impl Threads {
    /// 지금이 쓰레기 수집을 해도 되는 때인가: main이 아무 자바 코드도 실행하고 있지
    /// 않고, 다른 스레드는 모두 멈춰서 자기 실행(Task)을 제자리에 두고 있을 때.
    pub(crate) fn quiet(&self) -> bool {
        self.current == 0 && self.list.iter().skip(1).all(|thread| !thread.active)
    }

    /// 스레드들이 쥐고 있는 객체를 모두 알려 준다. 끝난 스레드의 `Thread` 객체는 빼고
    /// 알려 준다: 앱이 더 쥐고 있지 않으면 그 스레드의 자리를 비울 수 있다
    /// ([`Threads::release_finished`]).
    pub(crate) fn trace(&self, visit: &mut dyn FnMut(ObjRef)) {
        for thread in &self.list {
            let Thread {
                id: _,
                object,
                task,
                finished,
                blocker,
                frames: _,
                active: _,
                top_depth: _,
                interrupted: _,
                woken_by_interrupt: _,
            } = thread;
            if let (Some(object), false) = (object, finished) {
                visit(*object);
            }
            if let Some(task) = task {
                task.trace(visit);
            }
            match blocker {
                Some(Blocker::Monitor(object)) | Some(Blocker::Wait { object, .. }) => {
                    visit(*object)
                }
                Some(Blocker::Sleep { .. }) | Some(Blocker::Join { .. }) | None => {}
            }
        }
        for object in self.monitors.keys() {
            visit(*object);
        }
        for queued in &self.queue {
            visit(queued.message);
        }
    }

    /// 끝난 스레드 가운데 `Thread` 객체가 살아남지 못한 것의 자리를 비운다.
    pub(crate) fn release_finished(&mut self, marks: &crate::heap::Marks) {
        for thread in &mut self.list {
            if thread.finished && thread.object.is_some_and(|object| !marks.is_set(object)) {
                thread.object = None;
                thread.task = None;
            }
        }
    }

    /// 아직 끝나지 않은 스레드들의 번호.
    pub(crate) fn running_ids(&self) -> Vec<usize> {
        self.list
            .iter()
            .filter(|thread| !thread.finished)
            .map(|thread| thread.id)
            .collect()
    }
}

enum Clock {
    /// 진짜 시간.
    Real,
    /// 손으로 돌리는 시계 (시작한 뒤 흐른 나노초).
    Manual(i128),
}

/// main 스레드의 할 일 줄에 선 쪽지 하나 (`android.os.Message`).
struct Queued {
    when: i128,
    order: u64,
    message: ObjRef,
}

pub(crate) struct Threads {
    /// 0번이 main이다.
    list: Vec<Thread>,
    current: usize,
    /// `synchronized`로 쥔 객체 → (쥔 스레드, 겹쳐 쥔 횟수).
    monitors: HashMap<ObjRef, (usize, u32)>,
    /// 지금 도는 스레드가 이번 차례를 끝내야 한다.
    pause: bool,
    /// 이번 차례에 남은 명령어 수.
    budget: u32,
    clock: Clock,
    started: Instant,
    /// 시작할 때의 달력 시각 (1970년부터의 밀리초).
    wall_start: i64,
    order: u64,
    queue: Vec<Queued>,
    /// 다음에 만들 스레드의 번호.
    next_id: usize,
}

impl Threads {
    pub(crate) fn new() -> Threads {
        let mut main = Thread::new(0, None, None);
        main.active = true;
        Threads {
            list: vec![main],
            current: 0,
            monitors: HashMap::new(),
            pause: false,
            budget: TURN,
            clock: Clock::Real,
            started: Instant::now(),
            wall_start: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as i64),
            order: 0,
            queue: Vec::new(),
            next_id: 1,
        }
    }

    fn next_order(&mut self) -> u64 {
        self.order += 1;
        self.order
    }
}

fn deadlock() -> Error {
    ErrorKind::Unsupported(
        "스레드들이 서로를 기다리며 멈췄습니다 (아무도 깨어날 수 없는 상태)".into(),
    )
    .into()
}

impl Runtime {
    // ---- 시계 ----

    /// 런타임이 시작한 뒤 흐른 시간(나노초). `System.nanoTime`이 이 값이다.
    pub fn now_nanos(&self) -> i128 {
        match self.threads.clock {
            Clock::Real => self.threads.started.elapsed().as_nanos() as i128,
            Clock::Manual(nanos) => nanos,
        }
    }

    /// 달력 시각 (1970년부터의 밀리초). `System.currentTimeMillis`가 이 값이다.
    pub fn wall_millis(&self) -> i64 {
        self.threads.wall_start + (self.now_nanos() / NANOS_PER_MILLI) as i64
    }

    /// 시계를 손으로 돌리는 것으로 바꾼다. 그 뒤로 시간은 [`Runtime::advance`]를 부를
    /// 때와, 모든 스레드가 잠들어 다음 깰 시각으로 건너뛸 때만 흐른다. 달력 시각
    /// (`System.currentTimeMillis`)도 진짜 시각이 아니라 정해진 날(2020년 1월 1일)부터 센다.
    /// 시계가 손으로 돌리는 것인가.
    pub(crate) fn clock_is_manual(&self) -> bool {
        matches!(self.threads.clock, Clock::Manual(_))
    }

    pub fn use_manual_clock(&mut self) {
        if matches!(self.threads.clock, Clock::Real) {
            self.threads.clock = Clock::Manual(self.now_nanos());
            self.threads.wall_start =
                MANUAL_WALL_START - (self.now_nanos() / NANOS_PER_MILLI) as i64;
        }
    }

    /// 손으로 돌리는 시계를 0에서 시작한다. 아직 아무 코드도 돌리지 않은 런타임에서만
    /// 쓴다 (시계가 거꾸로 가면 안 된다). 이렇게 시작하면 앱이 보는 시각이 실행할
    /// 때마다 똑같다.
    pub(crate) fn start_manual_clock(&mut self) {
        self.threads.clock = Clock::Manual(0);
        self.threads.wall_start = MANUAL_WALL_START;
    }

    /// `to` 시각이 될 때까지 쉰다. 진짜 시계에서는 조금만 자고 돌아온다 (부르는 쪽이
    /// 다시 확인한다).
    fn sleep_until(&mut self, to: i128) {
        match &mut self.threads.clock {
            Clock::Manual(nanos) => *nanos = (*nanos).max(to),
            Clock::Real => {
                let left = to - self.now_nanos();
                if left > 0 {
                    std::thread::sleep(Duration::from_nanos(left.min(2_000_000) as u64));
                }
            }
        }
    }

    // ---- 해석기가 쓰는 것 ----

    /// 명령어 하나를 센다. 이번 차례의 몫을 다 썼으면 `true`.
    #[inline]
    /// 이번 차례에 더 실행할 수 있는 명령어 수 (1 이상).
    pub(crate) fn instructions_left(&self) -> u32 {
        self.threads.budget
    }

    /// 명령어 `count`개(`instructions_left` 이하)를 실행했다고 적는다. 차례가 끝났으면 `true`.
    pub(crate) fn count_instructions(&mut self, count: u32) -> bool {
        self.threads.budget -= count;
        if self.threads.budget == 0 {
            self.threads.budget = TURN;
            return true;
        }
        false
    }

    pub(crate) fn count_instruction(&mut self) -> bool {
        self.threads.budget -= 1;
        if self.threads.budget == 0 {
            self.threads.budget = TURN;
            return true;
        }
        false
    }

    /// 몫을 다 쓴 스레드가 차례를 넘긴다.
    pub(crate) fn end_turn(&mut self) {
        if let Clock::Manual(nanos) = &mut self.threads.clock {
            *nanos += TURN_COST;
        }
    }

    /// 방금 부른 부품이 이 스레드를 멈추라고 했는가.
    pub(crate) fn pause_requested(&mut self) -> bool {
        std::mem::take(&mut self.threads.pause)
    }

    /// 기다리다가 interrupt로 깨어난 스레드가 받을 예외.
    pub(crate) fn take_wake_exception(&mut self) -> Option<Error> {
        let current = self.threads.current;
        if std::mem::take(&mut self.threads.list[current].woken_by_interrupt) {
            return Some(self.throw(INTERRUPTED_EXCEPTION, ""));
        }
        None
    }

    /// `synchronized`에 들어간다. 다른 스레드가 쥐고 있으면 `false`.
    pub(crate) fn monitor_enter(&mut self, object: ObjRef) -> bool {
        let me = self.threads.current;
        match self.threads.monitors.get_mut(&object) {
            None => {
                self.threads.monitors.insert(object, (me, 1));
                true
            }
            Some((owner, count)) if *owner == me => {
                *count += 1;
                true
            }
            Some(_) => false,
        }
    }

    pub(crate) fn monitor_exit(&mut self, object: ObjRef) -> Result<()> {
        let me = self.threads.current;
        match self.threads.monitors.get_mut(&object) {
            Some((owner, count)) if *owner == me => {
                *count -= 1;
                if *count == 0 {
                    self.threads.monitors.remove(&object);
                }
                Ok(())
            }
            _ => Err(self.throw(
                ILLEGAL_MONITOR_STATE_EXCEPTION,
                "쥐고 있지 않은 synchronized에서 나가려 했습니다",
            )),
        }
    }

    /// 맨 바깥에서 도는 스레드가, 잠긴 `synchronized`가 풀릴 때까지 차례를 넘긴다.
    pub(crate) fn pause_for_monitor(&mut self, object: ObjRef) {
        let me = self.threads.current;
        self.threads.list[me].blocker = Some(Blocker::Monitor(object));
    }

    /// 차례를 넘길 수 없는 자리에서, 잠긴 `synchronized`가 풀릴 때까지 기다린다.
    pub(crate) fn wait_for_monitor(&mut self, object: ObjRef) -> Result<()> {
        self.wait_here(Blocker::Monitor(object))
    }

    // ---- 기다리기 ----

    /// 지금 도는 스레드가 맨 바깥의 자바 코드에서 곧바로 부른 부품 안에 있는가.
    /// 그렇다면 부품이 돌아간 뒤 해석기가 차례를 넘길 수 있다.
    fn can_pause(&self) -> bool {
        let thread = &self.threads.list[self.threads.current];
        thread
            .top_depth
            .is_some_and(|top| top + 1 == self.native_depth)
    }

    /// 지금 도는 스레드를 `blocker`가 풀릴 때까지 멈춘다. 이 함수를 부른 부품은 곧바로
    /// 돌아가야 한다: 차례를 넘길 수 있는 자리면 부품이 돌아간 뒤에 스레드가 멈추고,
    /// 아니면 이 함수 안에서 다른 스레드들을 돌리며 기다린 뒤 돌아온다.
    fn block(&mut self, blocker: Blocker) -> Result<()> {
        if self.can_pause() {
            let me = self.threads.current;
            self.threads.list[me].blocker = Some(blocker);
            self.threads.pause = true;
            return Ok(());
        }
        self.wait_here(blocker)
    }

    fn wait_here(&mut self, blocker: Blocker) -> Result<()> {
        let me = self.threads.current;
        self.threads.list[me].blocker = Some(blocker);
        loop {
            if self.ready(me) {
                return match self.take_wake_exception() {
                    Some(error) => Err(error),
                    None => Ok(()),
                };
            }
            match self.run_round() {
                Ok(true) => continue,
                Ok(false) => {}
                Err(mut error) => {
                    self.give_up_waiting(me);
                    // 다른 스레드의 자바 예외를 이 스레드의 자바 코드가 제 것인 줄 알고 받지
                    // 못하게 종류를 바꾼다 (받으면 쥐지 않은 잠금을 놓으려다 끝없이 돈다).
                    if let ErrorKind::Exception { class, message, .. } = error.kind {
                        error.kind = ErrorKind::ThreadDied { class, message };
                    }
                    return Err(error);
                }
            }
            // 돌 수 있는 스레드가 없다. 누군가 깰 시각까지 쉰다.
            match self.next_wake() {
                Some(when) => self.sleep_until(when),
                None => {
                    self.give_up_waiting(me);
                    return Err(deadlock());
                }
            }
        }
    }

    /// 기다리다 오류로 그만둘 때: 기다림을 지우고, `wait`로 내려놓았던 잠금은 (남이 쥐고 있지
    /// 않으면) 다시 쥔다. 오류가 지나가는 길의 `synchronized`가 제대로 풀리게.
    fn give_up_waiting(&mut self, index: usize) {
        if let Some(Blocker::Wait { object, count, .. }) = self.threads.list[index].blocker.take() {
            self.threads
                .monitors
                .entry(object)
                .or_insert((index, count));
        }
    }

    /// 스레드가 기다리던 것이 풀렸는가. 풀렸으면 기다림을 끝낸 상태로 만든다.
    fn ready(&mut self, index: usize) -> bool {
        let now = self.now_nanos();
        let threads = &mut self.threads;
        let Some(blocker) = threads.list[index].blocker else {
            return true;
        };
        let interrupted = threads.list[index].interrupted;
        let passed = |until: Option<i128>| until.is_some_and(|until| now >= until);
        let (go, interruptible) = match blocker {
            Blocker::Sleep { until } => (now >= until || interrupted, true),
            Blocker::Join { target, until } => (
                threads.list[target].finished || passed(until) || interrupted,
                true,
            ),
            Blocker::Monitor(object) => (!threads.monitors.contains_key(&object), false),
            Blocker::Wait {
                object,
                until,
                count,
                notified,
                ..
            } => {
                let woken = notified || passed(until) || interrupted;
                // 깨어나도 내려놓았던 synchronized를 다시 쥘 수 있어야 이어 간다.
                if woken && !threads.monitors.contains_key(&object) {
                    threads.monitors.insert(object, (index, count));
                    (true, true)
                } else {
                    (false, true)
                }
            }
        };
        if go {
            let thread = &mut threads.list[index];
            thread.blocker = None;
            if interruptible && interrupted {
                thread.interrupted = false;
                thread.woken_by_interrupt = true;
            }
        }
        go
    }

    /// 돌 수 있는 스레드들을 한 차례씩 돌린다. 하나라도 돌았으면 `true`.
    /// 스레드에서 아무도 받지 않은 오류가 나면 그 오류를 돌려준다 (폰에서는 앱이 죽는다).
    fn run_round(&mut self) -> Result<bool> {
        let mut ran = false;
        for index in 1..self.threads.list.len() {
            let thread = &self.threads.list[index];
            if thread.finished || thread.active || thread.task.is_none() {
                continue;
            }
            if !self.ready(index) {
                continue;
            }
            ran = true;
            self.resume_thread(index)?;
        }
        Ok(ran)
    }

    fn resume_thread(&mut self, index: usize) -> Result<()> {
        let Some(mut task) = self.threads.list[index].task.take() else {
            return Ok(());
        };
        let previous = self.threads.current;
        let saved_frames = std::mem::replace(&mut self.frames, self.threads.list[index].frames);
        let saved_budget = std::mem::replace(&mut self.threads.budget, TURN);
        let saved_pause = std::mem::replace(&mut self.threads.pause, false);
        let depth = self.native_depth;
        {
            let thread = &mut self.threads.list[index];
            thread.active = true;
            thread.top_depth = Some(depth);
        }
        self.threads.current = index;

        let result = task.resume(self);

        self.threads.current = previous;
        self.threads.pause = saved_pause;
        self.threads.budget = saved_budget;
        let frames = std::mem::replace(&mut self.frames, saved_frames);
        let thread = &mut self.threads.list[index];
        thread.active = false;
        thread.top_depth = None;
        thread.frames = frames;
        match result {
            Ok(Progress::Paused) => {
                thread.task = Some(task);
                Ok(())
            }
            Ok(Progress::Done(_)) => {
                self.finish_thread(index);
                Ok(())
            }
            Err(error) => {
                self.finish_thread(index);
                Err(error)
            }
        }
    }

    fn finish_thread(&mut self, index: usize) {
        let thread = &mut self.threads.list[index];
        thread.finished = true;
        thread.blocker = None;
        // 오류로 끝난 스레드가 쥐고 있던 것이 남아 다른 스레드를 막지 않게 한다.
        self.threads
            .monitors
            .retain(|_, (owner, _)| *owner != index);
    }

    /// 기다리는 스레드 가운데 가장 먼저 깰 시각.
    fn next_wake(&self) -> Option<i128> {
        self.threads
            .list
            .iter()
            .filter(|thread| !thread.finished)
            .filter_map(|thread| match thread.blocker? {
                Blocker::Sleep { until } => Some(until),
                Blocker::Join { until, .. } | Blocker::Wait { until, .. } => until,
                Blocker::Monitor(_) => None,
            })
            .min()
    }

    // ---- 창을 가진 쪽이 부르는 것 ----

    /// 밀린 일을 한 바퀴 한다: 때가 된 쪽지들을 main에서 처리하고, 돌 수 있는 스레드를
    /// 한 차례씩 돌린다. 한 일이 있었으면 `true`.
    pub fn run_pending(&mut self) -> Result<bool> {
        self.collect_garbage_if_due();
        // 소리를 가져가는 창이 없으면 지금 시각까지의 소리를 흘려보낸다.
        let now = self.now_nanos();
        self.audio.drain_by_clock(now);
        let mut worked = false;
        // 이번 바퀴를 시작할 때 때가 된 쪽지만 처리한다 (처리 중에 생긴 것은 다음 바퀴).
        let now = self.now_nanos();
        let last = self.threads.order;
        loop {
            let due = self
                .threads
                .queue
                .iter()
                .enumerate()
                .filter(|(_, queued)| queued.when <= now && queued.order <= last)
                .min_by_key(|(_, queued)| (queued.when, queued.order))
                .map(|(index, _)| index);
            let Some(index) = due else {
                break;
            };
            let message = self.threads.queue.remove(index).message;
            worked = true;
            if let Value::Ref(Some(target)) =
                self.get_field(message, "target:Landroid/os/Handler;")?
            {
                self.call_virtual(
                    target,
                    "dispatchMessage(Landroid/os/Message;)V",
                    &[message.into()],
                )?;
            }
        }
        let ran = self.run_round()?;
        // 그동안 앱이 화면을 열거나 닫아 달라고 했으면 해 준다.
        crate::android::screens::settle(self)?;
        Ok(ran || worked)
    }

    /// 다음에 할 일이 생기는 시각. 지금 바로 할 일이 있으면 지금, 기다리는 것이 전혀
    /// 없으면 `None`.
    pub fn next_event(&self) -> Option<i128> {
        let now = self.now_nanos();
        let runnable = self.threads.list.iter().skip(1).any(|thread| {
            !thread.finished
                && match thread.blocker {
                    None => true,
                    // 풀렸는지는 돌려 봐야 안다. 풀렸을 수 있으면 곧 다시 본다.
                    Some(Blocker::Monitor(object)) => !self.threads.monitors.contains_key(&object),
                    Some(Blocker::Join { target, .. }) => self.threads.list[target].finished,
                    Some(Blocker::Wait { notified, .. }) => notified,
                    Some(Blocker::Sleep { .. }) => false,
                }
        });
        if runnable {
            return Some(now);
        }
        let message = self.threads.queue.iter().map(|queued| queued.when).min();
        [self.next_wake(), message].into_iter().flatten().min()
    }

    /// 손으로 돌리는 시계를 `millis`만큼 돌리면서 그동안 할 일을 모두 한다.
    /// 시계가 진짜 시계면 먼저 손으로 돌리는 것으로 바꾼다.
    pub fn advance(&mut self, millis: u64) -> Result<()> {
        self.use_manual_clock();
        let target = self.now_nanos() + i128::from(millis) * NANOS_PER_MILLI;
        loop {
            if self.run_pending()? {
                // 일하느라 시간이 흐른 것으로 친 경우(차례를 다 쓴 스레드)가 있다.
                if self.now_nanos() >= target {
                    return Ok(());
                }
                continue;
            }
            match self.next_event() {
                Some(when) if when <= target => self.sleep_until(when),
                _ => {
                    self.sleep_until(target);
                    return Ok(());
                }
            }
        }
    }

    // ---- 쪽지 줄 (android.os.Handler가 쓴다) ----

    /// 쪽지를 `when_millis`(런타임 시작 뒤의 밀리초)에 처리되게 줄에 세운다.
    pub(crate) fn enqueue_message(&mut self, message: ObjRef, when_millis: i64) {
        let order = self.threads.next_order();
        self.threads.queue.push(Queued {
            when: i128::from(when_millis) * NANOS_PER_MILLI,
            order,
            message,
        });
    }

    /// 줄에 선 쪽지 가운데 `keep`이 거짓인 것을 뺀다.
    pub(crate) fn retain_messages(
        &mut self,
        mut keep: impl FnMut(&Runtime, ObjRef) -> Result<bool>,
    ) -> Result<()> {
        let mut index = 0;
        while index < self.threads.queue.len() {
            let message = self.threads.queue[index].message;
            if keep(self, message)? {
                index += 1;
            } else {
                self.threads.queue.remove(index);
            }
        }
        Ok(())
    }

    pub(crate) fn queued_messages(&self) -> Vec<ObjRef> {
        self.threads.queue.iter().map(|q| q.message).collect()
    }

    /// 지금 도는 스레드가 main인가.
    pub(crate) fn on_main_thread(&self) -> bool {
        self.threads.current == 0
    }

    // ---- java.lang.Thread와 Object.wait/notify ----

    fn thread_index(&self, object: ObjRef) -> Option<usize> {
        self.threads
            .list
            .iter()
            .position(|thread| thread.object == Some(object))
    }

    /// 지금 도는 스레드의 `Thread` 객체. main의 것은 처음 물어볼 때 만든다.
    fn current_thread_object(&mut self) -> Result<ObjRef> {
        let current = self.threads.current;
        if let Some(object) = self.threads.list[current].object {
            return Ok(object);
        }
        let class = self.find_class(THREAD)?;
        let object = self.new_object(class)?;
        // 만드는 도중에 다시 물어봐도 같은 객체가 나오게 먼저 적어 둔다.
        self.threads.list[current].object = Some(object);
        let name = self.new_string("main")?;
        self.call(
            THREAD,
            "<init>(Ljava/lang/String;)V",
            &[object.into(), name.into()],
        )?;
        self.call_virtual(object, "markStarted()V", &[])?;
        Ok(object)
    }

    fn start_thread(&mut self, object: ObjRef) -> Result<()> {
        // 끝났고 아무도 찾지 않는 스레드의 자리가 있으면 다시 쓴다.
        let vacant = self.threads.list.iter().position(Thread::is_vacant);
        if vacant.is_none() && self.threads.list.len() >= MAX_THREADS {
            return Err(self.throw(crate::java::OUT_OF_MEMORY_ERROR, "스레드가 너무 많습니다"));
        }
        let class = self.class_of(object);
        let method = self
            .find_virtual(class, "run()V")
            .ok_or_else(|| ErrorKind::MethodNotFound("java.lang.Thread->run()V".into()))?;
        let executor = self.executor.clone();
        let task = executor.spawn(self, method, &[object.into()])?;
        let id = self.threads.next_id;
        self.threads.next_id += 1;
        let thread = Thread::new(id, Some(object), Some(task));
        match vacant {
            Some(index) => self.threads.list[index] = thread,
            None => self.threads.list.push(thread),
        }
        Ok(())
    }

    /// `millis` 뒤의 시각. 0 이하면 기한 없음.
    fn deadline(&self, millis: i64) -> Option<i128> {
        (millis > 0).then(|| self.now_nanos() + i128::from(millis) * NANOS_PER_MILLI)
    }

    /// 자기가 쥔 `synchronized`인지 확인하고, 겹쳐 쥔 횟수를 돌려준다.
    fn owned_monitor(&mut self, object: ObjRef) -> Result<u32> {
        match self.threads.monitors.get(&object) {
            Some(&(owner, count)) if owner == self.threads.current => Ok(count),
            _ => Err(self.throw(
                ILLEGAL_MONITOR_STATE_EXCEPTION,
                "synchronized로 쥐지 않은 객체입니다",
            )),
        }
    }

    /// `Object.wait(millis)`.
    pub(crate) fn object_wait(&mut self, object: ObjRef, millis: i64) -> Result<()> {
        if millis < 0 {
            return Err(self.throw(ILLEGAL_ARGUMENT_EXCEPTION, "timeout < 0"));
        }
        let count = self.owned_monitor(object)?;
        let me = self.threads.current;
        if std::mem::take(&mut self.threads.list[me].interrupted) {
            return Err(self.throw(INTERRUPTED_EXCEPTION, ""));
        }
        // 쥐고 있던 것을 내려놓고 기다린다. 깨어날 때 다시 쥔다.
        self.threads.monitors.remove(&object);
        let order = self.threads.next_order();
        self.block(Blocker::Wait {
            object,
            until: self.deadline(millis),
            count,
            notified: false,
            order,
        })
    }

    /// `Object.notify`(하나) 또는 `notifyAll`(모두).
    pub(crate) fn object_notify(&mut self, object: ObjRef, all: bool) -> Result<()> {
        self.owned_monitor(object)?;
        let mut waiting: Vec<(u64, usize)> = self
            .threads
            .list
            .iter()
            .enumerate()
            .filter_map(|(index, thread)| match thread.blocker {
                Some(Blocker::Wait {
                    object: waited,
                    notified: false,
                    order,
                    ..
                }) if waited == object => Some((order, index)),
                _ => None,
            })
            .collect();
        waiting.sort_unstable();
        if !all {
            waiting.truncate(1);
        }
        for (_, index) in waiting {
            if let Some(Blocker::Wait { notified, .. }) = &mut self.threads.list[index].blocker {
                *notified = true;
            }
        }
        Ok(())
    }
}

pub(crate) fn register(runtime: &mut Runtime) {
    runtime.register_intrinsic(THREAD, "nStart", "()V", |runtime, args| {
        runtime.start_thread(this(args))?;
        Ok(None)
    });
    runtime.register_intrinsic(
        THREAD,
        "currentThread",
        "()Ljava/lang/Thread;",
        |runtime, _| Ok(Some(runtime.current_thread_object()?.into())),
    );
    runtime.register_intrinsic(THREAD, "nSleep", "(J)V", |runtime, args| {
        let millis = long(args, 0);
        if millis < 0 {
            return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "millis < 0"));
        }
        let me = runtime.threads.current;
        if std::mem::take(&mut runtime.threads.list[me].interrupted) {
            return Err(runtime.throw(INTERRUPTED_EXCEPTION, ""));
        }
        let until = runtime.now_nanos() + i128::from(millis) * NANOS_PER_MILLI;
        runtime.block(Blocker::Sleep { until })?;
        Ok(None)
    });
    runtime.register_intrinsic(THREAD, "yield", "()V", |runtime, _| {
        // 지금 바로 깨어날 잠: 다른 스레드들이 한 차례씩 돈 뒤에 이어 간다.
        let until = runtime.now_nanos();
        if runtime.can_pause() {
            runtime.block(Blocker::Sleep { until })?;
        }
        Ok(None)
    });
    runtime.register_intrinsic(THREAD, "nJoin", "(J)V", |runtime, args| {
        let millis = long(args, 1);
        if millis < 0 {
            return Err(runtime.throw(ILLEGAL_ARGUMENT_EXCEPTION, "millis < 0"));
        }
        let me = runtime.threads.current;
        // 시작하지 않았거나 이미 끝난 스레드는 기다릴 것이 없다.
        let Some(target) = runtime.thread_index(this(args)) else {
            return Ok(None);
        };
        if target == me {
            if millis == 0 {
                return Err(runtime.throw(
                    ILLEGAL_STATE_EXCEPTION,
                    "스레드가 자기 자신이 끝나기를 기다립니다",
                ));
            }
            let until = runtime.now_nanos() + i128::from(millis) * NANOS_PER_MILLI;
            runtime.block(Blocker::Sleep { until })?;
            return Ok(None);
        }
        if std::mem::take(&mut runtime.threads.list[me].interrupted) {
            return Err(runtime.throw(INTERRUPTED_EXCEPTION, ""));
        }
        let until = runtime.deadline(millis);
        runtime.block(Blocker::Join { target, until })?;
        Ok(None)
    });
    runtime.register_intrinsic(THREAD, "isAlive", "()Z", |runtime, args| {
        let alive = runtime
            .thread_index(this(args))
            .is_some_and(|index| !runtime.threads.list[index].finished);
        Ok(Some(Value::Int(alive as i32)))
    });
    runtime.register_intrinsic(THREAD, "interrupt", "()V", |runtime, args| {
        if let Some(index) = runtime.thread_index(this(args)) {
            runtime.threads.list[index].interrupted = true;
        }
        Ok(None)
    });
    runtime.register_intrinsic(THREAD, "isInterrupted", "()Z", |runtime, args| {
        let flag = runtime
            .thread_index(this(args))
            .is_some_and(|index| runtime.threads.list[index].interrupted);
        Ok(Some(Value::Int(flag as i32)))
    });
    runtime.register_intrinsic(THREAD, "interrupted", "()Z", |runtime, _| {
        let me = runtime.threads.current;
        let flag = std::mem::take(&mut runtime.threads.list[me].interrupted);
        Ok(Some(Value::Int(flag as i32)))
    });
    runtime.register_intrinsic(
        THREAD,
        "holdsLock",
        "(Ljava/lang/Object;)Z",
        |runtime, args| {
            let held = reference(args, 0).is_some_and(|object| {
                runtime
                    .threads
                    .monitors
                    .get(&object)
                    .is_some_and(|&(owner, _)| owner == runtime.threads.current)
            });
            Ok(Some(Value::Int(held as i32)))
        },
    );
    runtime.register_intrinsic(THREAD, "nIndex", "()I", |runtime, args| {
        // ThreadLocal처럼 스레드마다 따로 두는 값의 열쇠로 쓴다.
        let index = runtime.thread_index(this(args)).unwrap_or(0);
        Ok(Some(Value::Int(index as i32)))
    });
}

impl Runtime {
    /// 지금 도는 스레드의 번호 (main이 0). 스레드마다 다르고 다시 쓰이지 않는다.
    pub(crate) fn current_thread(&self) -> usize {
        self.threads.list[self.threads.current].id
    }
}
