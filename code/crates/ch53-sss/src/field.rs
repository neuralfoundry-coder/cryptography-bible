//! 소수체 Z_q 와 안전 소수 p = 2q + 1 의 위수 q 부분군.

/// 비밀과 몫이 사는 체의 위수 q (61비트 소수).
pub const Q: u64 = 2_305_843_009_213_688_669;
/// 안전 소수 p = 2q + 1. 커밋은 Z_p^* 에서 계산한다.
pub const P: u64 = 4_611_686_018_427_377_339;
/// 위수 q 부분군의 생성원 (제곱수 4 = 2^2).
pub const G: u64 = 4;

pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

pub fn add_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 + b as u128) % m as u128) as u64
}

pub fn sub_mod(a: u64, b: u64, m: u64) -> u64 {
    add_mod(a, m - b % m, m)
}

pub fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

/// 페르마 소정리로 구하는 역원: a^(m-2) mod m.
pub fn inv_mod(a: u64, m: u64) -> u64 {
    assert!(a % m != 0, "0 에는 역원이 없다");
    pow_mod(a, m - 2, m)
}
