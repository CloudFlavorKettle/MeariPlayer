//! Dalvik 명령어 디코더.
//!
//! 메서드의 코드는 16비트 단위의 나열이다. 명령어 하나는 1~5단위를 차지하고,
//! 첫 단위의 아래 8비트가 명령어 번호다. 나머지 비트에 레지스터 번호, 상수,
//! 표 번호(문자열·타입·필드·메서드), 분기 거리가 형식에 따라 담긴다.

mod table;

use crate::{Error, Result};

/// 명령어 번호. 이름은 [`Opcode::name`]으로 얻는다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Opcode(pub u8);

impl Opcode {
    /// smali에서 쓰는 이름 (예: `invoke-virtual`).
    pub fn name(self) -> &'static str {
        table::OPCODES[self.0 as usize].0
    }

    pub fn format(self) -> Format {
        table::OPCODES[self.0 as usize].1
    }
}

impl std::fmt::Debug for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}({:#04x})", self.name(), self.0)
    }
}

/// 명령어 형식. 이름은 AOSP 문서의 표기를 따른다: 첫 숫자는 차지하는 단위 수,
/// 둘째 숫자는 레지스터 수, 글자는 나머지 내용의 종류
/// (x 없음, n·s·i·l·h·b 상수, t 분기, c 표 번호, r 레지스터 범위).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    F10x,
    F12x,
    F11n,
    F11x,
    F10t,
    F20t,
    F22x,
    F21t,
    F21s,
    F21h,
    F21c,
    F23x,
    F22b,
    F22t,
    F22s,
    F22c,
    F30t,
    F32x,
    F31i,
    F31t,
    F31c,
    F35c,
    F3rc,
    F45cc,
    F4rcc,
    F51l,
}

impl Format {
    /// 이 형식의 명령어가 차지하는 16비트 단위 수.
    pub fn size(self) -> usize {
        use Format::*;
        match self {
            F10x | F12x | F11n | F11x | F10t => 1,
            F20t | F22x | F21t | F21s | F21h | F21c | F23x | F22b | F22t | F22s | F22c => 2,
            F30t | F32x | F31i | F31t | F31c | F35c | F3rc => 3,
            F45cc | F4rcc => 4,
            F51l => 5,
        }
    }
}

/// 디코드된 명령어 하나. 어느 칸에 무엇이 담기는지는 형식마다 다르다.
///
/// | 형식 | `a` | `b` | `c` | `literal` |
/// |---|---|---|---|---|
/// | 12x, 22x, 32x | vA | vB | | |
/// | 11x | vA | | | |
/// | 11n, 21s, 31i, 51l, 21h | vA | | | 상수 |
/// | 10t, 20t, 30t | | | | 분기 거리 |
/// | 21t, 31t | vA | | | 분기 거리 |
/// | 22t | vA | vB | | 분기 거리 |
/// | 21c, 31c | vA | 표 번호 | | |
/// | 22c | vA | vB | 표 번호 | |
/// | 23x | vA | vB | vC | |
/// | 22b, 22s | vA | vB | | 상수 |
/// | 35c | 인자 수 | 표 번호 | | (`args`에 레지스터들) |
/// | 3rc | 인자 수 | 표 번호 | 첫 레지스터 | |
///
/// 45cc와 4rcc는 35c, 3rc와 같고 `literal`에 둘째 표 번호가 담긴다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub opcode: Opcode,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    /// 부호 확장된 상수 또는 분기 거리(16비트 단위, 이 명령어의 시작 기준).
    pub literal: i64,
    /// 35c 형식의 인자 레지스터들. 앞에서부터 `a`개만 유효하다.
    pub args: [u8; 5],
}

impl Instruction {
    /// `insns[pc]`에서 시작하는 명령어를 디코드한다.
    pub fn decode(insns: &[u16], pc: usize) -> Result<Instruction> {
        let unit = |i: usize| -> Result<u32> {
            pc.checked_add(i)
                .and_then(|at| insns.get(at))
                .map(|&u| u as u32)
                .ok_or_else(|| {
                    Error::Invalid(format!("명령어가 코드 끝을 넘어갑니다 (위치 {pc:#06x})"))
                })
        };
        let first = unit(0)?;
        let opcode = Opcode(first as u8);
        // 첫 단위의 위 8비트: 통째로(AA) 쓰거나 4비트씩(B|A) 나눠 쓴다.
        let aa = first >> 8;
        let (nibble_a, nibble_b) = (aa & 0xF, aa >> 4);
        let sext16 = |u: u32| u as u16 as i16 as i64;
        let wide = |lo: u32, hi: u32| lo | (hi << 16);

        let mut insn = Instruction {
            opcode,
            a: 0,
            b: 0,
            c: 0,
            literal: 0,
            args: [0; 5],
        };
        use Format::*;
        match opcode.format() {
            F10x => {}
            F12x => (insn.a, insn.b) = (nibble_a, nibble_b),
            F11n => {
                insn.a = nibble_a;
                // 4비트 부호 확장.
                insn.literal = ((nibble_b as i8) << 4 >> 4) as i64;
            }
            F11x => insn.a = aa,
            F10t => insn.literal = aa as u8 as i8 as i64,
            F20t => insn.literal = sext16(unit(1)?),
            F22x => (insn.a, insn.b) = (aa, unit(1)?),
            F21t | F21s => (insn.a, insn.literal) = (aa, sext16(unit(1)?)),
            F21h => {
                insn.a = aa;
                // const/high16은 위 16비트, const-wide/high16은 64비트 중 위 16비트.
                let shift = if opcode.0 == 0x19 { 48 } else { 16 };
                insn.literal = sext16(unit(1)?) << shift;
            }
            F21c => (insn.a, insn.b) = (aa, unit(1)?),
            F23x => {
                let bc = unit(1)?;
                (insn.a, insn.b, insn.c) = (aa, bc & 0xFF, bc >> 8);
            }
            F22b => {
                let bc = unit(1)?;
                (insn.a, insn.b) = (aa, bc & 0xFF);
                insn.literal = (bc >> 8) as u8 as i8 as i64;
            }
            F22t | F22s => {
                (insn.a, insn.b) = (nibble_a, nibble_b);
                insn.literal = sext16(unit(1)?);
            }
            F22c => (insn.a, insn.b, insn.c) = (nibble_a, nibble_b, unit(1)?),
            F30t => insn.literal = wide(unit(1)?, unit(2)?) as i32 as i64,
            F32x => (insn.a, insn.b) = (unit(1)?, unit(2)?),
            F31i | F31t => {
                insn.a = aa;
                insn.literal = wide(unit(1)?, unit(2)?) as i32 as i64;
            }
            F31c => (insn.a, insn.b) = (aa, wide(unit(1)?, unit(2)?)),
            F35c | F45cc => {
                // A|G|op BBBB F|E|D|C: 인자 수 A, 레지스터 C D E F G.
                let regs = unit(2)?;
                (insn.a, insn.b) = (nibble_b, unit(1)?);
                insn.args = [
                    (regs & 0xF) as u8,
                    ((regs >> 4) & 0xF) as u8,
                    ((regs >> 8) & 0xF) as u8,
                    (regs >> 12) as u8,
                    nibble_a as u8,
                ];
                if insn.a > 5 {
                    return Err(Error::Invalid(format!(
                        "인자 수가 5를 넘습니다 (위치 {pc:#06x})"
                    )));
                }
                if opcode.format() == F45cc {
                    insn.literal = unit(3)? as i64;
                }
            }
            F3rc | F4rcc => {
                (insn.a, insn.b, insn.c) = (aa, unit(1)?, unit(2)?);
                if opcode.format() == F4rcc {
                    insn.literal = unit(3)? as i64;
                }
            }
            F51l => {
                insn.a = aa;
                let lo = wide(unit(1)?, unit(2)?) as u64;
                let hi = wide(unit(3)?, unit(4)?) as u64;
                insn.literal = (lo | (hi << 32)) as i64;
            }
        }
        Ok(insn)
    }

    /// 이 명령어가 차지하는 16비트 단위 수.
    pub fn size(&self) -> usize {
        self.opcode.format().size()
    }

    /// 35c/3rc 형식(invoke 등)의 인자 레지스터 번호들.
    pub fn arg_registers(&self) -> impl Iterator<Item = u32> + '_ {
        let ranged = matches!(self.opcode.format(), Format::F3rc | Format::F4rcc);
        (0..self.a).map(move |i| {
            if ranged {
                self.c + i
            } else {
                self.args[i as usize] as u32
            }
        })
    }
}

/// 코드 안에 명령어 대신 놓이는 데이터 덩어리(switch 표, 배열 초기값)의 크기.
/// `insns[pc]`가 그런 덩어리의 시작이 아니면 `None`.
fn payload_size(insns: &[u16], pc: usize) -> Option<usize> {
    let count = |i: usize| insns.get(pc + i).map(|&u| u as usize);
    match insns.get(pc)? {
        0x0100 => Some(count(1)? * 2 + 4),
        0x0200 => Some(count(1)? * 4 + 2),
        0x0300 => {
            let width = count(1)?;
            let length = count(2)? | (count(3)? << 16);
            Some(width.checked_mul(length)?.div_ceil(2) + 4)
        }
        _ => None,
    }
}

/// 코드를 처음부터 끝까지 차례로 디코드한다. `(위치, 명령어)`를 돌려주며,
/// 데이터 덩어리는 건너뛴다.
pub fn decode_all(insns: &[u16]) -> Result<Vec<(usize, Instruction)>> {
    let mut out = Vec::new();
    let mut pc = 0;
    while pc < insns.len() {
        if let Some(size) = payload_size(insns, pc) {
            pc = pc
                .checked_add(size)
                .filter(|&end| end <= insns.len())
                .ok_or_else(|| {
                    Error::Invalid(format!(
                        "데이터 덩어리가 코드 끝을 넘어갑니다 (위치 {pc:#06x})"
                    ))
                })?;
            continue;
        }
        let insn = Instruction::decode(insns, pc)?;
        out.push((pc, insn));
        pc += insn.size();
    }
    Ok(out)
}

fn payload_error(pc: usize) -> Error {
    Error::Invalid(format!(
        "명령어의 데이터 덩어리가 잘못되었습니다 (위치 {pc:#06x})"
    ))
}

fn i32_at(insns: &[u16], at: usize) -> Option<i32> {
    let (lo, hi) = (*insns.get(at)? as u32, *insns.get(at + 1)? as u32);
    Some((lo | (hi << 16)) as i32)
}

/// switch 명령어의 표를 `(값, 분기 거리)` 목록으로 읽는다. `pc`는 표의 위치.
/// packed-switch(연속된 값)와 sparse-switch(흩어진 값) 둘 다 받는다.
pub fn switch_table(insns: &[u16], pc: usize) -> Result<Vec<(i32, i32)>> {
    let bad = || payload_error(pc);
    let size = payload_size(insns, pc).ok_or_else(bad)?;
    let end = pc
        .checked_add(size)
        .filter(|&end| end <= insns.len())
        .ok_or_else(bad)?;
    let body = &insns[pc..end];
    let count = body[1] as usize;
    let value = |at: usize| i32_at(body, at).ok_or_else(bad);
    (0..count)
        .map(|i| match body[0] {
            0x0100 => Ok((value(2)?.wrapping_add(i as i32), value(4 + i * 2)?)),
            0x0200 => Ok((value(2 + i * 2)?, value(2 + count * 2 + i * 2)?)),
            _ => Err(bad()),
        })
        .collect()
}

/// fill-array-data 명령어의 데이터를 읽는다. `pc`는 데이터의 위치.
/// `(원소 하나의 바이트 수, 원소들의 바이트)`를 돌려준다.
pub fn array_data(insns: &[u16], pc: usize) -> Result<(usize, Vec<u8>)> {
    let bad = || payload_error(pc);
    if insns.get(pc) != Some(&0x0300) {
        return Err(bad());
    }
    let size = payload_size(insns, pc).ok_or_else(bad)?;
    let end = pc
        .checked_add(size)
        .filter(|&end| end <= insns.len())
        .ok_or_else(bad)?;
    let body = &insns[pc..end];
    let width = body[1] as usize;
    let count = body[2] as usize | ((body[3] as usize) << 16);
    if !matches!(width, 1 | 2 | 4 | 8) {
        return Err(bad());
    }
    let mut bytes: Vec<u8> = body[4..]
        .iter()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    bytes.truncate(width * count);
    Ok((width, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(units: &[u16]) -> Instruction {
        Instruction::decode(units, 0).unwrap()
    }

    #[test]
    fn opcode_names_and_sizes() {
        assert_eq!(Opcode(0x00).name(), "nop");
        assert_eq!(Opcode(0x6e).name(), "invoke-virtual");
        assert_eq!(Opcode(0xd8).name(), "add-int/lit8");
        assert_eq!(Opcode(0xe2).name(), "ushr-int/lit8");
        assert_eq!(Opcode(0x3e).name(), "unused-3e");
        assert_eq!(Opcode(0x18).format().size(), 5);
    }

    #[test]
    fn decodes_const4_with_negative_literal() {
        // const/4 v1, -1  →  B=0xF, A=1, op=0x12
        let insn = decode(&[0xF112]);
        assert_eq!(
            (insn.opcode.name(), insn.a, insn.literal),
            ("const/4", 1, -1)
        );
        assert_eq!(decode(&[0x7012]).literal, 7);
    }

    #[test]
    fn decodes_two_register_and_field_forms() {
        // iget v0, v2, field@5  →  B=2, A=0, op=0x52
        let insn = decode(&[0x2052, 0x0005]);
        assert_eq!((insn.a, insn.b, insn.c), (0, 2, 5));
        // add-int/lit8 v1, v0, #-3
        let insn = decode(&[0x01d8, 0xFD00]);
        assert_eq!((insn.a, insn.b, insn.literal), (1, 0, -3));
    }

    #[test]
    fn decodes_invoke_arguments() {
        // invoke-virtual {v1, v2, v3}, method@0x10
        let insn = decode(&[0x306e, 0x0010, 0x0321]);
        assert_eq!((insn.a, insn.b), (3, 0x10));
        assert_eq!(insn.arg_registers().collect::<Vec<_>>(), [1, 2, 3]);
        // 인자 5개: G는 첫 단위에 있다.
        let insn = decode(&[0x5971, 0x0001, 0x4321]);
        assert_eq!(insn.arg_registers().collect::<Vec<_>>(), [1, 2, 3, 4, 9]);
        // invoke-static/range {v10 .. v12}
        let insn = decode(&[0x0377, 0x0002, 0x000a]);
        assert_eq!(insn.arg_registers().collect::<Vec<_>>(), [10, 11, 12]);
    }

    #[test]
    fn decodes_wide_constants_and_branches() {
        assert_eq!(decode(&[0x0014, 0x5678, 0x1234]).literal, 0x1234_5678);
        assert_eq!(decode(&[0x0015, 0x3f80]).literal, 0x3f80_0000);
        assert_eq!(decode(&[0x0019, 0x8000]).literal, i64::MIN);
        assert_eq!(
            decode(&[0x0018, 0x0001, 0x0000, 0x0000, 0x8000]).literal,
            i64::MIN + 1
        );
        assert_eq!(decode(&[0xFE28]).literal, -2); // goto -2
        assert_eq!(decode(&[0x0038, 0xFFFB]).literal, -5); // if-eqz v0, -5
    }

    #[test]
    fn truncated_instruction_is_an_error() {
        assert!(Instruction::decode(&[0x0014, 0x5678], 0).is_err());
        assert!(Instruction::decode(&[], 0).is_err());
    }

    #[test]
    fn switch_tables_are_read() {
        // packed: 첫 값 10, 분기 거리 5, 6, 7
        let packed = [0x0100, 3, 10, 0, 5, 0, 6, 0, 7, 0];
        assert_eq!(
            switch_table(&packed, 0).unwrap(),
            [(10, 5), (11, 6), (12, 7)]
        );
        // sparse: 값 -1, 100 → 분기 거리 8, 9
        let sparse = [0x0200, 2, 0xFFFF, 0xFFFF, 100, 0, 8, 0, 9, 0];
        assert_eq!(switch_table(&sparse, 0).unwrap(), [(-1, 8), (100, 9)]);
        assert!(switch_table(&packed[..7], 0).is_err());
        assert!(switch_table(&[0x0000], 0).is_err());
    }

    #[test]
    fn array_data_is_read() {
        // 2바이트 원소 3개: 1, 2, 3
        let shorts = [0x0300, 2, 3, 0, 1, 2, 3];
        assert_eq!(array_data(&shorts, 0).unwrap(), (2, vec![1, 0, 2, 0, 3, 0]));
        // 1바이트 원소 3개는 2단위(4바이트)에 담기고 남는 바이트는 버린다.
        let bytes = [0x0300, 1, 3, 0, 0x0201, 0x0003];
        assert_eq!(array_data(&bytes, 0).unwrap(), (1, vec![1, 2, 3]));
        assert!(array_data(&shorts[..5], 0).is_err());
        assert!(array_data(&[0x0300, 3, 1, 0, 0, 0], 0).is_err());
    }

    #[test]
    fn decode_all_skips_payloads() {
        // nop; packed-switch-payload(항목 1개 = 6단위); return-void
        let code = [0x0000, 0x0100, 0x0001, 0, 0, 0, 0, 0x000e];
        let names: Vec<_> = decode_all(&code)
            .unwrap()
            .iter()
            .map(|(pc, i)| (*pc, i.opcode.name()))
            .collect();
        assert_eq!(names, [(0, "nop"), (7, "return-void")]);
    }
}
