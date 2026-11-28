//! 공격 시연용 최소 RSA 도구 (31장 구현의 축약판)
use num_bigint::{BigInt, BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::{One, Zero};
use rand::Rng;

pub fn is_prime<R: Rng>(n: &BigUint, rng: &mut R) -> bool {
    let two = BigUint::from(2u32);
    if *n < two {
        return false;
    }
    for p in [2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let p = BigUint::from(p);
        if *n == p {
            return true;
        }
        if (n % &p).is_zero() {
            return false;
        }
    }
    let n1 = n - 1u32;
    let s = n1.trailing_zeros().unwrap();
    let d = &n1 >> s;
    'w: for _ in 0..32 {
        let a = rng.gen_biguint_range(&two, &n1);
        let mut x = a.modpow(&d, n);
        if x.is_one() || x == n1 {
            continue;
        }
        for _ in 1..s {
            x = &x * &x % n;
            if x == n1 {
                continue 'w;
            }
        }
        return false;
    }
    true
}

/// `ok(p)` 를 만족하는 bits 비트 소수
pub fn prime_where<R: Rng>(
    bits: u64,
    rng: &mut R,
    ok: impl Fn(&BigUint) -> bool,
) -> BigUint {
    loop {
        let mut p = rng.gen_biguint(bits);
        p.set_bit(bits - 1, true);
        p.set_bit(bits - 2, true);
        p.set_bit(0, true);
        if ok(&p) && is_prime(&p, rng) {
            return p;
        }
    }
}

pub fn modinv(a: &BigUint, m: &BigUint) -> Option<BigUint> {
    let (a, m) = (BigInt::from(a.clone()), BigInt::from(m.clone()));
    let g = a.extended_gcd(&m);
    if !g.gcd.is_one() {
        return None;
    }
    g.x.mod_floor(&m).to_biguint()
}

#[derive(Clone, Debug)]
pub struct Key {
    pub n: BigUint,
    pub e: BigUint,
    pub d: BigUint,
    pub p: BigUint,
    pub q: BigUint,
}

/// 지수 e 로 bits 비트 키를 만든다 (gcd(e, φ) = 1 보장).
pub fn keygen<R: Rng>(bits: u64, e: u32, rng: &mut R) -> Key {
    let e = BigUint::from(e);
    let coprime = |p: &BigUint| (p - 1u32).gcd(&e).is_one();
    loop {
        let p = prime_where(bits / 2, rng, coprime);
        let q = prime_where(bits / 2, rng, coprime);
        if p == q {
            continue;
        }
        let phi = (&p - 1u32) * (&q - 1u32);
        let d = modinv(&e, &phi).unwrap();
        return Key {
            n: &p * &q,
            e,
            d,
            p,
            q,
        };
    }
}

/// 정수 제곱근이 정확하면 Some
pub fn exact_sqrt(x: &BigInt) -> Option<BigInt> {
    if x.sign() == num_bigint::Sign::Minus {
        return None;
    }
    let r = x.sqrt();
    (&r * &r == *x).then_some(r)
}
