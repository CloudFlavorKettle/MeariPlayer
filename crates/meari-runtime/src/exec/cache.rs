//! 해석기가 한 번 찾은 것을 기억해 두는 곳.
//!
//! 바이트코드는 클래스·필드·메서드·문자열을 DEX의 표 번호로 가리킨다. 번호를 이름으로
//! 풀어 런타임에서 찾는 일은 느리므로(문자열 해시), 찾은 결과를 (DEX, 번호)마다 적어
//! 둔다. 한 번 풀어 본 명령어도 메서드마다 적어 둔다. 런타임마다 따로다: 같은 DEX라도
//! 런타임이 다르면 클래스 번호가 다르다.
//!
//! 적어 둔 것이 틀려질 수 있는 일은 이미 준비된 클래스에 메서드를 덧붙이는 것뿐이고
//! ([`Runtime::graft`](crate::Runtime)), 그때 메서드 쪽을 모두 잊는다.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

use meari_dex::insn::Instruction;

use crate::{ClassId, MethodId, ObjRef};

/// 작은 정수 키를 위한 빠른 해시 (곱하고 돌리기). 키는 런타임 안에서 만든 번호뿐이라
/// 일부러 겹치게 만든 입력을 걱정하지 않아도 된다.
#[derive(Default)]
pub(crate) struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(byte as u64);
        }
    }
    fn write_u32(&mut self, value: u32) {
        self.write_u64(value as u64);
    }
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

pub(crate) type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;

/// 흔하고 단순한 명령어를 지름길로 실행할 수 있게 작게 풀어 둔 것.
#[derive(Clone, Copy)]
pub(crate) struct Quick {
    /// 무엇을 하는가 ([`quick`]의 상수).
    pub(crate) kind: u8,
    /// 원래 명령어 번호.
    pub(crate) op: u8,
    /// 명령어가 차지하는 단위 수.
    pub(crate) size: u8,
    pub(crate) a: u16,
    pub(crate) b: u16,
    pub(crate) c: u16,
    pub(crate) literal: i32,
}

/// [`Quick::kind`]의 값들. 빈틈없이 이어져 있어야 갈라 뛰는 표가 만들어진다.
pub(crate) mod quick {
    pub(crate) const UNKNOWN: u8 = 0;
    /// 지름길이 없다: 보통 길로 간다.
    pub(crate) const SLOW: u8 = 1;
    pub(crate) const MOVE: u8 = 2;
    pub(crate) const MOVE_OBJECT: u8 = 3;
    pub(crate) const CONST: u8 = 4;
    pub(crate) const GOTO: u8 = 5;
    /// if-eq … if-le: `IF + (명령어 번호 - 0x32)`.
    pub(crate) const IF: u8 = 6;
    /// if-eqz … if-lez: `IFZ + (명령어 번호 - 0x38)`.
    pub(crate) const IFZ: u8 = 12;
    /// 정수 셈 vA = vB ∘ vC: `INT + 종류` (0 더하기, 1 빼기, 2 곱하기, 3 and, 4 or, 5 xor,
    /// 6 shl, 7 shr, 8 ushr).
    pub(crate) const INT: u8 = 18;
    /// 상수와 하는 정수 셈 vA = vB ∘ 상수: `INT_LIT + 종류`.
    pub(crate) const INT_LIT: u8 = 27;
    /// vA = 상수 - vB.
    pub(crate) const RSUB: u8 = 36;
    /// 인스턴스 필드 읽고 쓰기 (long·double은 빼고).
    pub(crate) const FIELD: u8 = 37;
    /// move-result, move-result-object.
    pub(crate) const MOVE_RESULT: u8 = 38;
    /// return-void, return, return-object.
    pub(crate) const RETURN: u8 = 39;
    /// invoke-virtual·direct·static·interface (과 /range).
    pub(crate) const INVOKE: u8 = 40;
    /// 배열의 길이, 원소 읽기, 원소 쓰기 (long·double과 객체 쓰기는 빼고).
    pub(crate) const ARRAY: u8 = 41;
    /// static 필드 읽고 쓰기 (long·double은 빼고).
    pub(crate) const STATIC: u8 = 42;
}

impl Quick {
    const EMPTY: Quick = Quick {
        kind: quick::UNKNOWN,
        op: 0,
        size: 0,
        a: 0,
        b: 0,
        c: 0,
        literal: 0,
    };

    /// 명령어를 지름길 모양으로 옮긴다. 지름길이 없거나 칸에 담기지 않으면 `SLOW`.
    fn classify(insn: &Instruction) -> Quick {
        let op = insn.opcode.0;
        // 셈의 종류: int_op의 번호(0 더하기 … 10 ushr)에서 나누기(3)와 나머지(4)를 뺀 것.
        let int_kind = |which: u8| match which {
            0..=2 => Some(which),
            5..=10 => Some(which - 2),
            _ => None,
        };
        let (kind, a, b, c) = match op {
            0x01..=0x03 => (quick::MOVE, insn.a, insn.b, 0),
            0x07..=0x09 => (quick::MOVE_OBJECT, insn.a, insn.b, 0),
            0x0a | 0x0c => (quick::MOVE_RESULT, insn.a, 0, 0),
            0x0e | 0x0f | 0x11 => (quick::RETURN, insn.a, 0, 0),
            0x12..=0x15 => (quick::CONST, insn.a, 0, 0),
            // 인자 레지스터는 작은 모양에 담기지 않는다: 쓸 때 온전한 명령어를 다시 본다.
            0x6e | 0x70..=0x72 | 0x74 | 0x76..=0x78 => (quick::INVOKE, 0, 0, 0),
            0x21 => (quick::ARRAY, insn.a, insn.b, 0),
            0x28..=0x2a => (quick::GOTO, 0, 0, 0),
            0x44 | 0x46..=0x4b | 0x4e..=0x51 => (quick::ARRAY, insn.a, insn.b, insn.c),
            0x60 | 0x62..=0x67 | 0x69..=0x6d => (quick::STATIC, insn.a, insn.b, 0),
            0x32..=0x37 => (quick::IF + (op - 0x32), insn.a, insn.b, 0),
            0x38..=0x3d => (quick::IFZ + (op - 0x38), insn.a, 0, 0),
            0x52 | 0x54..=0x59 | 0x5b..=0x5f => (quick::FIELD, insn.a, insn.b, insn.c),
            0x90..=0x9a => match int_kind(op - 0x90) {
                Some(which) => (quick::INT + which, insn.a, insn.b, insn.c),
                None => (quick::SLOW, 0, 0, 0),
            },
            // vA = vA ∘ vB
            0xb0..=0xba => match int_kind(op - 0xb0) {
                Some(which) => (quick::INT + which, insn.a, insn.a, insn.b),
                None => (quick::SLOW, 0, 0, 0),
            },
            0xd1 | 0xd9 => (quick::RSUB, insn.a, insn.b, 0),
            0xd0..=0xe2 => match int_kind(if op < 0xd8 { op - 0xd0 } else { op - 0xd8 }) {
                Some(which) => (quick::INT_LIT + which, insn.a, insn.b, 0),
                None => (quick::SLOW, 0, 0, 0),
            },
            _ => (quick::SLOW, 0, 0, 0),
        };
        let fits = a <= 0xffff && b <= 0xffff && c <= 0xffff;
        // invoke의 literal 칸은 쓰지 않는다.
        let literal = if kind == quick::INVOKE {
            0
        } else {
            insn.literal
        };
        match i32::try_from(literal) {
            Ok(literal) if fits => Quick {
                kind,
                op,
                size: insn.size() as u8,
                a: a as u16,
                b: b as u16,
                c: c as u16,
                literal,
            },
            _ => Quick {
                kind: quick::SLOW,
                ..Quick::EMPTY
            },
        }
    }
}

/// 메서드 하나의 명령어들을 풀어 둔 것. 실행이 닿은 위치만 그때그때 푼다.
pub(crate) struct Decoded {
    /// 코드의 단위마다: `list`의 몇 번째인가 (아직 풀지 않았으면 `u32::MAX`).
    index: Vec<Cell<u32>>,
    list: RefCell<Vec<Instruction>>,
    /// 코드의 단위마다: 거기서 시작하는 명령어의 지름길 모양.
    quick: Vec<Cell<Quick>>,
    /// 이 메서드가 든 DEX의 기억 자리 번호.
    pub(crate) cache: u32,
}

impl Decoded {
    pub(crate) fn new(units: usize, cache: u32) -> Decoded {
        Decoded {
            cache,
            index: vec![Cell::new(u32::MAX); units],
            list: RefCell::new(Vec::new()),
            quick: vec![Cell::new(Quick::EMPTY); units],
        }
    }

    /// 이 위치의 명령어의 지름길 모양. 코드 밖이거나 풀 수 없으면 `SLOW`다 (보통 길이 오류를 낸다).
    #[inline(always)]
    pub(crate) fn quick(&self, insns: &[u16], pc: usize) -> Quick {
        match self.quick.get(pc) {
            Some(cell) => {
                let known = cell.get();
                if known.kind != quick::UNKNOWN {
                    return known;
                }
                self.classify(insns, pc, cell)
            }
            None => Quick {
                kind: quick::SLOW,
                ..Quick::EMPTY
            },
        }
    }

    #[cold]
    fn classify(&self, insns: &[u16], pc: usize, cell: &Cell<Quick>) -> Quick {
        let found = match Instruction::decode(insns, pc) {
            Ok(insn) => Quick::classify(&insn),
            Err(_) => Quick {
                kind: quick::SLOW,
                ..Quick::EMPTY
            },
        };
        cell.set(found);
        found
    }

    #[inline(always)]
    pub(crate) fn get(&self, insns: &[u16], pc: usize) -> meari_dex::Result<Instruction> {
        if let Some(cell) = self.index.get(pc) {
            if let Some(&insn) = self.list.borrow().get(cell.get() as usize) {
                return Ok(insn);
            }
        }
        self.decode(insns, pc)
    }

    #[cold]
    fn decode(&self, insns: &[u16], pc: usize) -> meari_dex::Result<Instruction> {
        let insn = Instruction::decode(insns, pc)?;
        if let Some(cell) = self.index.get(pc) {
            let mut list = self.list.borrow_mut();
            cell.set(list.len() as u32);
            list.push(insn);
        }
        Ok(insn)
    }
}

/// DEX 하나의 표 번호마다 찾아 둔 것.
#[derive(Default)]
pub(crate) struct DexCache {
    pub(crate) types: Vec<Option<ClassId>>,
    /// 인스턴스 필드: (이름표에 적힌 클래스, 객체 안의 자리).
    pub(crate) fields: Vec<Option<(ClassId, u32)>>,
    /// static 필드: (필드를 가진 클래스, 자리). 그 클래스의 초기화가 끝난 뒤에만 적는다.
    pub(crate) statics: Vec<Option<(ClassId, u32)>>,
    /// invoke-direct·static: (부를 메서드, 이름표에 적힌 클래스).
    pub(crate) direct: Vec<Option<(MethodId, ClassId)>>,
    /// invoke-virtual·interface: (받는 객체의 클래스, 메서드 번호) → 부를 메서드.
    pub(crate) virtuals: FastMap<(u32, u32), MethodId>,
    pub(crate) strings: Vec<Option<ObjRef>>,
}

pub(crate) fn peek<T: Copy>(slots: &[Option<T>], index: u32) -> Option<T> {
    slots.get(index as usize).copied().flatten()
}

pub(crate) fn remember<T: Copy>(slots: &mut Vec<Option<T>>, index: u32, value: T) {
    let index = index as usize;
    if slots.len() <= index {
        slots.resize(index + 1, None);
    }
    slots[index] = Some(value);
}

#[derive(Default)]
pub(crate) struct ExecCache {
    /// DEX의 고유 번호 → `dexes`의 자리 + 1 (0은 아직 없음).
    by_uid: FastMap<usize, u32>,
    pub(crate) dexes: Vec<DexCache>,
    /// 메서드 번호마다 풀어 둔 명령어들.
    decoded: Vec<Option<Rc<Decoded>>>,
    /// 끝난 호출이 쓰던 레지스터 칸들과 인자 목록. 다음 호출이 다시 쓴다 (호출마다 메모리를
    /// 새로 얻지 않게).
    pub(crate) spare_registers: Vec<Vec<super::interp::Slot>>,
    pub(crate) spare_args: Vec<Vec<crate::Value>>,
    /// "A가 B의 하위 타입인가"의 답. 클래스는 준비된 뒤 바뀌지 않는다.
    pub(crate) subclass: RefCell<FastMap<(u32, u32), bool>>,
}

impl ExecCache {
    /// 이 DEX의 기억 자리 번호.
    pub(crate) fn dex(&mut self, uid: usize) -> u32 {
        if let Some(&at) = self.by_uid.get(&uid) {
            return at;
        }
        let at = self.dexes.len() as u32;
        self.dexes.push(DexCache::default());
        self.by_uid.insert(uid, at);
        at
    }

    /// 이 메서드의 풀어 둔 명령어들. `units`는 코드의 단위 수, `uid`는 메서드가 든 DEX의 번호.
    #[inline]
    pub(crate) fn decoded(&mut self, method: MethodId, units: usize, uid: usize) -> Rc<Decoded> {
        if let Some(Some(known)) = self.decoded.get(method.0 as usize) {
            return known.clone();
        }
        self.decode_new(method, units, uid)
    }

    #[cold]
    fn decode_new(&mut self, method: MethodId, units: usize, uid: usize) -> Rc<Decoded> {
        let at = method.0 as usize;
        if self.decoded.len() <= at {
            self.decoded.resize(at + 1, None);
        }
        let decoded = Rc::new(Decoded::new(units, self.dex(uid)));
        self.decoded[at] = Some(decoded.clone());
        decoded
    }

    /// 이미 준비된 클래스의 메서드가 바뀌었다: 메서드를 찾아 둔 것을 모두 잊는다.
    pub(crate) fn forget_methods(&mut self) {
        for dex in &mut self.dexes {
            dex.direct.clear();
            dex.virtuals.clear();
        }
    }
}
