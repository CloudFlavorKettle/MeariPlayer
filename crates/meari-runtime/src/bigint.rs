//! 큰 수 계산: `java.math.BigInt`(메아리가 쓴 것)의 네이티브 메서드들.
//!
//! AOSP의 `BigInteger`·`BigDecimal`은 그대로 가져왔고, 그 밑에서 실제 계산을 하던 OpenSSL
//! 자리를 이 파일이 맡는다 (`num-bigint` 크레이트). 값은 자바와 2의 보수 바이트들(큰 자리가
//! 먼저)로 주고받는다. 답이 없는 계산(0으로 나누기 등)은 null을 돌려주고, 자바 쪽이 예외를
//! 던진다.

use std::hash::BuildHasher;

use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::native::{int, reference};
use crate::{ArrayData, ObjRef, Result, Runtime, Value};

const BIG_INT: &str = "Ljava/math/BigInt;";
/// 거듭제곱의 결과가 이보다 길어질 것 같으면(비트) 계산하지 않는다: 메모리를 다 쓰기 전에
/// 자바 쪽이 `ArithmeticException`을 던지게 한다.
const MAX_BITS: u64 = 1 << 26;

fn number(runtime: &Runtime, args: &[Value], index: usize) -> BigInt {
    let bytes: Vec<u8> = match reference(args, index).and_then(|array| runtime.array(array)) {
        Some(ArrayData::Byte(data)) => data.iter().map(|byte| *byte as u8).collect(),
        _ => Vec::new(),
    };
    BigInt::from_signed_bytes_be(&bytes)
}

fn byte_array(runtime: &mut Runtime, bytes: &[u8]) -> Result<ObjRef> {
    let class = runtime.find_class("[B")?;
    let array = runtime.new_array(class, bytes.len() as i32)?;
    if let Some(ArrayData::Byte(slots)) = runtime.array_mut(array) {
        for (slot, byte) in slots.iter_mut().zip(bytes) {
            *slot = *byte as i8;
        }
    }
    Ok(array)
}

fn answer(runtime: &mut Runtime, value: Option<BigInt>) -> Result<Option<Value>> {
    Ok(Some(match value {
        Some(value) => byte_array(runtime, &value.to_signed_bytes_be())?.into(),
        None => Value::NULL,
    }))
}

/// 밀러-라빈 검사로 소수인지 본다. `rounds`번 통과하면 소수로 본다.
fn probably_prime(candidate: &BigUint, rounds: u32) -> bool {
    const SMALL: [u32; 15] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];
    if *candidate < BigUint::from(2u32) {
        return false;
    }
    for prime in SMALL {
        let prime = BigUint::from(prime);
        if *candidate == prime {
            return true;
        }
        if (candidate % &prime).is_zero() {
            return false;
        }
    }
    let one = BigUint::one();
    let minus_one = candidate - &one;
    let twos = minus_one.trailing_zeros().unwrap_or(0);
    let odd = &minus_one >> twos;
    // 밑은 검사할 수에서 만들어 낸다: 같은 수는 언제나 같은 답을 얻는다.
    let mut seed = candidate
        .iter_u64_digits()
        .fold(0x9E37_79B9_7F4A_7C15u64, |seed, digit| {
            (seed ^ digit).wrapping_mul(0x2545_F491_4F6C_DD1D)
        });
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    'rounds: for round in 0..rounds.max(1) {
        // 처음 몇 번은 작은 소수를 밑으로 쓰고, 그 뒤로는 만들어 낸 수를 쓴다.
        let base = match SMALL.get(round as usize) {
            Some(prime) => BigUint::from(*prime),
            None => {
                let digits: Vec<u64> = (0..candidate.iter_u64_digits().len())
                    .map(|_| next())
                    .collect();
                let mut bytes = Vec::new();
                for digit in digits {
                    bytes.extend_from_slice(&digit.to_le_bytes());
                }
                BigUint::from_bytes_le(&bytes) % (&minus_one - &one) + &one + &one
            }
        };
        let mut power = base.modpow(&odd, candidate);
        if power == one || power == minus_one {
            continue;
        }
        for _ in 1..twos {
            power = (&power * &power) % candidate;
            if power == minus_one {
                continue 'rounds;
            }
        }
        return false;
    }
    true
}

pub(crate) fn register(runtime: &mut Runtime) {
    runtime.register_intrinsic(
        BIG_INT,
        "parse",
        "(Ljava/lang/String;I)[B",
        |runtime, args| {
            let text = reference(args, 0).and_then(|text| runtime.string_value(text));
            let parsed =
                text.and_then(|text| BigInt::parse_bytes(text.as_bytes(), int(args, 1) as u32));
            answer(runtime, parsed)
        },
    );
    runtime.register_intrinsic(
        BIG_INT,
        "format",
        "([BI)Ljava/lang/String;",
        |runtime, args| {
            let value = number(runtime, args, 0);
            let text = match int(args, 1) {
                16 => value.to_str_radix(16).to_uppercase(),
                _ => value.to_str_radix(10),
            };
            Ok(Some(runtime.new_string(&text)?.into()))
        },
    );
    runtime.register_intrinsic(BIG_INT, "binary", "(I[B[B)[B", |runtime, args| {
        let (a, b) = (number(runtime, args, 1), number(runtime, args, 2));
        let result = match int(args, 0) {
            0 => Some(a + b),
            1 => Some(a - b),
            2 => Some(a * b),
            // 몫은 0 쪽으로 버리고, 나머지의 부호는 나뉘는 수를 따른다.
            3 if !b.is_zero() => Some(a / b),
            4 if !b.is_zero() => Some(a % b),
            5 => Some(a.gcd(&b)),
            6 if !b.is_zero() => Some(a.mod_floor(&b.abs())),
            7 => {
                let exponent = b.abs();
                let small = a.magnitude() <= &BigUint::one();
                match exponent.to_u32() {
                    Some(exponent) if small || a.bits() * u64::from(exponent) <= MAX_BITS => {
                        Some(a.pow(exponent))
                    }
                    // 0, 1, -1의 거듭제곱은 지수가 아무리 커도 된다.
                    None if small => Some(match exponent.is_even() || !a.is_negative() {
                        true => a.abs(),
                        false => a,
                    }),
                    _ => None,
                }
            }
            8 => {
                let modulus = b.abs();
                match modulus.is_zero() {
                    true => None,
                    false => a.mod_floor(&modulus).modinv(&modulus),
                }
            }
            _ => None,
        };
        answer(runtime, result)
    });
    runtime.register_intrinsic(BIG_INT, "modPow", "([B[B[B)[B", |runtime, args| {
        let (a, exponent, modulus) = (
            number(runtime, args, 0),
            number(runtime, args, 1),
            number(runtime, args, 2),
        );
        let modulus = modulus.abs();
        let result = match modulus.is_zero() {
            true => None,
            false => Some(a.mod_floor(&modulus).modpow(&exponent.abs(), &modulus)),
        };
        answer(runtime, result)
    });
    runtime.register_intrinsic(BIG_INT, "shifted", "([BI)[B", |runtime, args| {
        let value = number(runtime, args, 0);
        let by = int(args, 1);
        // 부호는 두고 크기만 민다 (오른쪽으로 밀 때 0 쪽으로 버려진다).
        let size = match by >= 0 {
            true if value.bits() + by as u64 > MAX_BITS => return answer(runtime, None),
            true => value.magnitude() << by as usize,
            false => value.magnitude() >> by.unsigned_abs() as usize,
        };
        let sign = if size.is_zero() {
            Sign::NoSign
        } else {
            value.sign()
        };
        answer(runtime, Some(BigInt::from_biguint(sign, size)))
    });
    runtime.register_intrinsic(BIG_INT, "fromMagnitude", "([BZ)[B", |runtime, args| {
        let bytes: Vec<u8> = match reference(args, 0).and_then(|array| runtime.array(array)) {
            Some(ArrayData::Byte(data)) => data.iter().map(|byte| *byte as u8).collect(),
            _ => Vec::new(),
        };
        let sign = if int(args, 1) != 0 {
            Sign::Minus
        } else {
            Sign::Plus
        };
        answer(runtime, Some(BigInt::from_bytes_be(sign, &bytes)))
    });
    runtime.register_intrinsic(BIG_INT, "fromInts", "([IZ)[B", |runtime, args| {
        let digits: Vec<u32> = match reference(args, 0).and_then(|array| runtime.array(array)) {
            Some(ArrayData::Int(data)) => data.iter().map(|digit| *digit as u32).collect(),
            _ => Vec::new(),
        };
        let sign = if int(args, 1) != 0 {
            Sign::Minus
        } else {
            Sign::Plus
        };
        answer(
            runtime,
            Some(BigInt::from_biguint(sign, BigUint::new(digits))),
        )
    });
    runtime.register_intrinsic(BIG_INT, "magnitude", "([B)[B", |runtime, args| {
        let value = number(runtime, args, 0);
        let bytes = match value.is_zero() {
            true => Vec::new(),
            false => value.magnitude().to_bytes_be(),
        };
        Ok(Some(byte_array(runtime, &bytes)?.into()))
    });
    runtime.register_intrinsic(BIG_INT, "intsMagnitude", "([B)[I", |runtime, args| {
        let value = number(runtime, args, 0);
        if value.is_zero() {
            return Ok(Some(Value::NULL));
        }
        let digits = value.magnitude().to_u32_digits();
        let class = runtime.find_class("[I")?;
        let array = runtime.new_array(class, digits.len() as i32)?;
        if let Some(ArrayData::Int(slots)) = runtime.array_mut(array) {
            for (slot, digit) in slots.iter_mut().zip(&digits) {
                *slot = *digit as i32;
            }
        }
        Ok(Some(array.into()))
    });
    // 2의 보수로 적는 데 필요한 비트 수 (부호 비트 빼고): 음수면 (크기 - 1)의 비트 수.
    runtime.register_intrinsic(BIG_INT, "bits", "([B)I", |runtime, args| {
        let value = number(runtime, args, 0);
        let bits = match value.is_negative() {
            true => (value.magnitude() - BigUint::one()).bits(),
            false => value.bits(),
        };
        Ok(Some(Value::Int(bits.min(i32::MAX as u64) as i32)))
    });
    runtime.register_intrinsic(BIG_INT, "magnitudeBit", "([BI)Z", |runtime, args| {
        let value = number(runtime, args, 0);
        let set = int(args, 1) >= 0 && value.magnitude().bit(int(args, 1) as u64);
        Ok(Some(Value::Int(set as i32)))
    });
    runtime.register_intrinsic(BIG_INT, "probablyPrime", "([BI)Z", |runtime, args| {
        let value = number(runtime, args, 0);
        let rounds = (int(args, 1).clamp(1, 256) as u32).div_ceil(2).max(8);
        let prime = !value.is_negative() && probably_prime(value.magnitude(), rounds);
        Ok(Some(Value::Int(prime as i32)))
    });
    runtime.register_intrinsic(BIG_INT, "randomPrime", "(I)[B", |runtime, args| {
        let bits = int(args, 0).clamp(2, 4096) as u64;
        // 난수의 씨앗: 런타임의 시계와 부를 때마다 달라지는 값.
        let mut seed = (runtime.now_nanos() as u64) ^ 0xA076_1D64_78BD_642F;
        seed ^= std::collections::hash_map::RandomState::new().hash_one(bits);
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        loop {
            let mut bytes = Vec::new();
            while (bytes.len() as u64) * 8 < bits {
                bytes.extend_from_slice(&next().to_le_bytes());
            }
            let mut candidate = BigUint::from_bytes_le(&bytes) >> (bytes.len() as u64 * 8 - bits);
            // 맨 윗자리와 맨 아랫자리를 켠다: 길이가 맞고 홀수다 (2비트짜리는 2나 3).
            candidate.set_bit(bits - 1, true);
            if bits > 2 {
                candidate.set_bit(0, true);
            }
            if probably_prime(&candidate, 24) {
                return answer(runtime, Some(BigInt::from(candidate)));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primality_matches_known_numbers() {
        let prime = |text: &str| probably_prime(&text.parse::<BigUint>().unwrap(), 20);
        for known in [
            "2",
            "3",
            "97",
            "7919",
            "2147483647",
            "170141183460469231731687303715884105727",
        ] {
            assert!(prime(known), "{known}");
        }
        // 합성수: 작은 것, 카마이클 수, 큰 소수 둘의 곱.
        for known in [
            "0",
            "1",
            "4",
            "561",
            "41041",
            "4611686014132420609",
            "340282366920938463463374607431768211455",
        ] {
            assert!(!prime(known), "{known}");
        }
    }
}
