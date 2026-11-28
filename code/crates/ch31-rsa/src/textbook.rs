//! 교과서 RSA: 키 생성, 암복호, CRT 가속 (패딩 없음 — 실전 금지)
use crate::prime::gen_prime;
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::One;
use rand::Rng;

#[derive(Clone, Debug)]
pub struct PublicKey {
    pub n: BigUint,
    pub e: BigUint,
}

#[derive(Clone, Debug)]
pub struct PrivateKey {
    pub n: BigUint,
    pub e: BigUint,
    pub d: BigUint,
    pub p: BigUint,
    pub q: BigUint,
    pub dp: BigUint,   // d mod (p-1)
    pub dq: BigUint,   // d mod (q-1)
    pub qinv: BigUint, // q^-1 mod p
}

impl PrivateKey {
    pub fn public(&self) -> PublicKey {
        PublicKey {
            n: self.n.clone(),
            e: self.e.clone(),
        }
    }
}

/// 확장 유클리드로 a^-1 mod m 을 구한다.
pub fn mod_inverse(a: &BigUint, m: &BigUint) -> Option<BigUint> {
    let (a, m) = (BigInt::from(a.clone()), BigInt::from(m.clone()));
    let g = a.extended_gcd(&m);
    if !g.gcd.is_one() {
        return None;
    }
    let x = g.x.mod_floor(&m);
    let (_, mag) = x.into_parts();
    Some(mag)
}

/// 주어진 p, q, e 로 개인키의 모든 성분을 계산한다.
pub fn from_primes(
    p: BigUint,
    q: BigUint,
    e: BigUint,
) -> Option<PrivateKey> {
    let (p, q) = if p > q { (p, q) } else { (q, p) };
    let (p1, q1) = (&p - 1u32, &q - 1u32);
    let lambda = p1.lcm(&q1); // 카마이클 함수 λ(n)
    let d = mod_inverse(&e, &lambda)?;
    let qinv = mod_inverse(&q, &p)?;
    Some(PrivateKey {
        n: &p * &q,
        dp: &d % &p1,
        dq: &d % &q1,
        e,
        d,
        p,
        q,
        qinv,
    })
}

pub fn generate<R: Rng>(bits: u64, rng: &mut R) -> PrivateKey {
    let e = BigUint::from(65_537u32);
    loop {
        let p = gen_prime(bits / 2, rng);
        let q = gen_prime(bits - bits / 2, rng);
        if p == q {
            continue;
        }
        if let Some(sk) = from_primes(p, q, e.clone()) {
            assert_eq!(sk.n.bits(), bits);
            return sk;
        }
    }
}

pub fn encrypt(pk: &PublicKey, m: &BigUint) -> BigUint {
    assert!(m < &pk.n, "평문은 n 보다 작아야 한다");
    m.modpow(&pk.e, &pk.n)
}

pub fn decrypt(sk: &PrivateKey, c: &BigUint) -> BigUint {
    c.modpow(&sk.d, &sk.n)
}

/// 가너(Garner) 공식으로 CRT 복호: 약 4배 빠르다.
pub fn decrypt_crt(sk: &PrivateKey, c: &BigUint) -> BigUint {
    let m1 = c.modpow(&sk.dp, &sk.p);
    let m2 = c.modpow(&sk.dq, &sk.q);
    let diff = (&m1 + &sk.p - (&m2 % &sk.p)) % &sk.p;
    let h = (&sk.qinv * diff) % &sk.p;
    m2 + h * &sk.q
}

/// 패딩 없는 서명 s = m^d — 위조에 취약 (32장)
pub fn sign_raw(sk: &PrivateKey, m: &BigUint) -> BigUint {
    decrypt_crt(sk, m)
}

pub fn verify_raw(pk: &PublicKey, m: &BigUint, s: &BigUint) -> bool {
    s < &pk.n && &s.modpow(&pk.e, &pk.n) == m
}
