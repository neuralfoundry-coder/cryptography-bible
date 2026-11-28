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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn classic_textbook_example() {
        // p=61, q=53, e=17: 널리 인용되는 손 계산 예
        let sk = from_primes(
            BigUint::from(61u32),
            BigUint::from(53u32),
            BigUint::from(17u32),
        )
        .unwrap();
        assert_eq!(sk.n, BigUint::from(3233u32));
        // λ(3233) = lcm(60, 52) = 780 이므로 d = 413
        assert_eq!(sk.d, BigUint::from(413u32));
        let c = encrypt(&sk.public(), &BigUint::from(65u32));
        assert_eq!(c, BigUint::from(2790u32));
        assert_eq!(decrypt(&sk, &c), BigUint::from(65u32));
        assert_eq!(decrypt_crt(&sk, &c), BigUint::from(65u32));
    }

    #[test]
    fn random_1024_bit_key() {
        let mut rng = StdRng::seed_from_u64(31);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let m = BigUint::from(0xC0FFEEu32) << 500u32;
        let c = encrypt(&pk, &m);
        assert_eq!(decrypt(&sk, &c), m);
        assert_eq!(decrypt_crt(&sk, &c), m);
        // e*d ≡ 1 (mod λ(n))
        let lam = (&sk.p - 1u32).lcm(&(&sk.q - 1u32));
        assert!((&sk.e * &sk.d % lam).is_one());
    }

    #[test]
    fn multiplicative_homomorphism() {
        let mut rng = StdRng::seed_from_u64(7);
        let sk = generate(512, &mut rng);
        let pk = sk.public();
        let (a, b) = (BigUint::from(12345u32), BigUint::from(678u32));
        let ca = encrypt(&pk, &a);
        let cb = encrypt(&pk, &b);
        let prod = ca * cb % &pk.n;
        assert_eq!(decrypt(&sk, &prod), a * b);
    }
}
