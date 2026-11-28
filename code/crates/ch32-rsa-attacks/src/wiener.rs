//! 위너 공격: d < n^(1/4)/3 이면 e/n 의 연분수에서 k/d 가 나온다
use crate::keys::exact_sqrt;
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Zero};

/// e/n 의 연분수 수렴분수 (분자 k, 분모 d) 목록
pub fn convergents(e: &BigUint, n: &BigUint) -> Vec<(BigInt, BigInt)> {
    let (mut a, mut b) = (BigInt::from(e.clone()), BigInt::from(n.clone()));
    let (mut h0, mut h1) = (BigInt::zero(), BigInt::one());
    let (mut k0, mut k1) = (BigInt::one(), BigInt::zero());
    let mut out = Vec::new();
    while !b.is_zero() {
        let (q, r) = a.div_rem(&b);
        let h2 = &q * &h1 + &h0;
        let k2 = &q * &k1 + &k0;
        out.push((h2.clone(), k2.clone()));
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        (a, b) = (b, r);
    }
    out
}

/// 성공하면 (d, p, q)
pub fn attack(
    e: &BigUint,
    n: &BigUint,
) -> Option<(BigInt, BigInt, BigInt)> {
    let (e_i, n_i) = (BigInt::from(e.clone()), BigInt::from(n.clone()));
    for (k, d) in convergents(e, n) {
        if k.is_zero() {
            continue;
        }
        let ed1: BigInt = &e_i * &d - 1u32;
        if !(&ed1 % &k).is_zero() {
            continue;
        }
        let phi = ed1 / &k;
        // p, q 는 x^2 - (n - φ + 1)x + n = 0 의 근
        let s: BigInt = &n_i - &phi + 1u32;
        let disc: BigInt = &s * &s - &n_i * 4u32;
        if let Some(r) = exact_sqrt(&disc) {
            let p: BigInt = (&s + &r) / 2u32;
            let q: BigInt = (&s - &r) / 2u32;
            if &p * &q == n_i {
                return Some((d, p, q));
            }
        }
    }
    None
}
