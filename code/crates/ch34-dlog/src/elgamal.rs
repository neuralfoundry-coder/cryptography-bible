//! ElGamal 암호 (1985)와 지수 ElGamal
use crate::arith::{inv_mod, mul_mod, pow_mod};
use crate::bsgs::bsgs;

#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub p: u64,
    pub q: u64, // g 의 위수
    pub g: u64,
}

pub type Ct = (u64, u64);

pub fn keygen(pp: &Params, x: u64) -> u64 {
    pow_mod(pp.g, x, pp.p)
}

/// m ∈ <g> 를 일회용 난수 k 로 암호화: (g^k, m·y^k)
pub fn encrypt(pp: &Params, y: u64, m: u64, k: u64) -> Ct {
    let c1 = pow_mod(pp.g, k, pp.p);
    let c2 = mul_mod(m, pow_mod(y, k, pp.p), pp.p);
    (c1, c2)
}

/// m = c2 / c1^x
pub fn decrypt(pp: &Params, x: u64, (c1, c2): Ct) -> u64 {
    let s = pow_mod(c1, x, pp.p);
    mul_mod(c2, inv_mod(s, pp.p).unwrap(), pp.p)
}

/// 곱셈 준동형: E(m1)·E(m2) = E(m1·m2)
pub fn mul_ct(pp: &Params, a: Ct, b: Ct) -> Ct {
    (mul_mod(a.0, b.0, pp.p), mul_mod(a.1, b.1, pp.p))
}

/// 지수 ElGamal: 작은 정수 v 를 g^v 로 올려 암호화
pub fn encrypt_exp(pp: &Params, y: u64, v: u64, k: u64) -> Ct {
    encrypt(pp, y, pow_mod(pp.g, v, pp.p), k)
}

/// 복호화 후 BSGS 로 v < bound 를 되찾는다.
pub fn decrypt_exp(pp: &Params, x: u64, c: Ct, bound: u64) -> Option<u64> {
    bsgs(pp.g, decrypt(pp, x, c), bound, pp.p)
}

/// k 를 재사용한 두 암호문과 m1 을 알면 m2 가 드러난다.
pub fn reuse_attack(pp: &Params, c1: Ct, m1: u64, c2: Ct) -> u64 {
    // c2.1 / c1.1 = m2 / m1
    let ratio = mul_mod(c2.1, inv_mod(c1.1, pp.p).unwrap(), pp.p);
    mul_mod(ratio, m1, pp.p)
}
