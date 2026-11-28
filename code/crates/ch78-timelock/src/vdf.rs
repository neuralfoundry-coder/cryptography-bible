//! RSA 군 위의 Wesolowski·Pietrzak 검증 가능 지연 함수(VDF)
use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::One;
use sha2::{Digest, Sha256};

fn h64(parts: &[&BigUint]) -> u64 {
    let mut h = Sha256::new();
    for p in parts {
        let b = p.to_bytes_be();
        h.update((b.len() as u32).to_be_bytes());
        h.update(b);
    }
    u64::from_be_bytes(h.finalize()[..8].try_into().unwrap())
}

fn mulmod(a: u64, b: u64, m: u64) -> u64 {
    (a as u128 * b as u128 % m as u128) as u64
}

fn powmod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod(r, b, m);
        }
        b = mulmod(b, b, m);
        e >>= 1;
    }
    r
}

/// 64비트 결정적 밀러–라빈
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let bases = [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for &p in &bases {
        if n % p == 0 {
            return n == p;
        }
    }
    let (mut d, mut s) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    'next: for &a in &bases {
        let mut x = powmod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mulmod(x, x, n);
            if x == n - 1 {
                continue 'next;
            }
        }
        return false;
    }
    true
}

/// Fiat–Shamir 도전값: (x, y) 에서 유도한 소수 ℓ
pub fn hash_to_prime(x: &BigUint, y: &BigUint) -> u64 {
    let mut c = h64(&[x, y]) | (1 << 63) | 1;
    while !is_prime(c) {
        c += 2;
    }
    c
}

/// 평가: y = x^(2^t) mod n (순차 제곱 t 번)
pub fn eval(n: &BigUint, x: &BigUint, t: u64) -> BigUint {
    let mut y = x.clone();
    for _ in 0..t {
        y = &y * &y % n;
    }
    y
}

/// Wesolowski 증명 π = x^⌊2^t/ℓ⌋. 원소 하나.
pub fn wes_prove(n: &BigUint, x: &BigUint, y: &BigUint, t: u64) -> BigUint {
    let l = BigUint::from(hash_to_prime(x, y));
    let q = (BigUint::one() << t as usize) / &l;
    x.modpow(&q, n)
}

/// 검증: π^ℓ · x^r == y, r = 2^t mod ℓ. 지수 두 번이면 끝.
pub fn wes_verify(
    n: &BigUint,
    x: &BigUint,
    y: &BigUint,
    t: u64,
    pi: &BigUint,
) -> bool {
    let l = hash_to_prime(x, y);
    let r = powmod(2, t, l);
    let lhs = pi.modpow(&BigUint::from(l), n)
        * x.modpow(&BigUint::from(r), n)
        % n;
    &lhs == y
}

/// Pietrzak 증명: 중간값 μ 를 log t 개 보낸다 (t 는 2의 거듭제곱)
pub fn pie_prove(n: &BigUint, x: &BigUint, t: u64) -> Vec<BigUint> {
    let (mut x, mut t) = (x.clone(), t);
    let mut y = eval(n, &x, t);
    let mut mus = Vec::new();
    while t > 1 {
        t /= 2;
        let mu = eval(n, &x, t); // 학습용: 매번 다시 계산
        let r = BigUint::from(h64(&[&x, &y, &mu]));
        x = x.modpow(&r, n) * &mu % n;
        y = mu.modpow(&r, n) * &y % n;
        mus.push(mu);
    }
    mus
}

pub fn pie_verify(
    n: &BigUint,
    x: &BigUint,
    y: &BigUint,
    t: u64,
    mus: &[BigUint],
) -> bool {
    if !t.is_power_of_two() || mus.len() != t.trailing_zeros() as usize {
        return false;
    }
    let (mut x, mut y) = (x.clone(), y.clone());
    for mu in mus {
        let r = BigUint::from(h64(&[&x, &y, mu]));
        x = x.modpow(&r, n) * mu % n;
        y = mu.modpow(&r, n) * &y % n;
    }
    // 마지막엔 t = 1: y == x^2 를 직접 확인
    y == &x * &x % n
}

/// 입력을 n 과 서로소인 제곱수로 사상 (저차 원소 회피)
pub fn hash_to_group(n: &BigUint, seed: &[u8]) -> BigUint {
    let d = Sha256::digest(seed);
    let x = BigUint::from_bytes_be(&d) % n;
    debug_assert!(x.gcd(n).is_one());
    &x * &x % n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modulus() -> BigUint {
        let one = BigUint::one();
        ((&one << 127usize) - &one) * ((&one << 89usize) - &one)
    }

    #[test]
    fn wesolowski_roundtrip() {
        let n = modulus();
        let x = hash_to_group(&n, b"drand round 42");
        let t = 4096;
        let y = eval(&n, &x, t);
        let pi = wes_prove(&n, &x, &y, t);
        assert!(wes_verify(&n, &x, &y, t, &pi));
        let bad = &y * 2u32 % &n;
        assert!(!wes_verify(&n, &x, &bad, t, &pi));
    }

    #[test]
    fn pietrzak_roundtrip() {
        let n = modulus();
        let x = hash_to_group(&n, b"seed");
        let t = 1024;
        let y = eval(&n, &x, t);
        let mus = pie_prove(&n, &x, t);
        assert_eq!(mus.len(), 10);
        assert!(pie_verify(&n, &x, &y, t, &mus));
        let mut bad = mus.clone();
        bad[3] = &bad[3] * 3u32 % &n;
        assert!(!pie_verify(&n, &x, &y, t, &bad));
    }

    #[test]
    fn miller_rabin() {
        assert!(is_prime((1u64 << 61) - 1));
        assert!(!is_prime(3215031751)); // 강한 유사소수
    }
}
