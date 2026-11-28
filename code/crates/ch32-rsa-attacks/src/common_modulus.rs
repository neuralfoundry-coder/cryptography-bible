//! 공통 모듈 공격: 같은 n, 서로소인 e1, e2 로 같은 m 을 암호화
use crate::keys::modinv;
use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;

/// a^k mod n, k 가 음수면 a^-1 을 쓴다.
fn pow_signed(a: &BigUint, k: &BigInt, n: &BigUint) -> BigUint {
    let (sign, mag) = k.clone().into_parts();
    let base = if sign == Sign::Minus {
        modinv(a, n).expect("c 와 n 이 서로소가 아니면 이미 인수분해")
    } else {
        a.clone()
    };
    base.modpow(&mag, n)
}

pub fn recover(
    n: &BigUint,
    e1: &BigUint,
    c1: &BigUint,
    e2: &BigUint,
    c2: &BigUint,
) -> BigUint {
    let g = BigInt::from(e1.clone()).extended_gcd(&e2.clone().into());
    assert!(g.gcd == BigInt::from(1), "gcd(e1, e2) = 1 이어야 한다");
    // a*e1 + b*e2 = 1 → c1^a * c2^b = m^(a e1 + b e2) = m
    pow_signed(c1, &g.x, n) * pow_signed(c2, &g.y, n) % n
}
