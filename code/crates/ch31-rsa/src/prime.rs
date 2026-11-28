//! 밀러–라빈 소수 판정과 RSA용 소수 생성
use num_bigint::{BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::{One, Zero};
use rand::Rng;

const SMALL: [u32; 15] =
    [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];

/// 밀러–라빈: `rounds` 번 무작위 증인으로 검사한다.
pub fn is_probable_prime<R: Rng>(
    n: &BigUint,
    rounds: usize,
    rng: &mut R,
) -> bool {
    let two = BigUint::from(2u32);
    if *n < two {
        return false;
    }
    if *n == two {
        return true;
    }
    if n.is_even() {
        return false;
    }
    // 작은 소수로 먼저 걸러 낸다 (대부분 여기서 탈락).
    for &p in SMALL.iter() {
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
    let d = &n1 >> s; // n - 1 = 2^s * d
    'witness: for _ in 0..rounds {
        let a = rng.gen_biguint_range(&two, &n1);
        let mut x = a.modpow(&d, n);
        if x.is_one() || x == n1 {
            continue;
        }
        for _ in 1..s {
            x = &x * &x % n;
            if x == n1 {
                continue 'witness;
            }
        }
        return false; // a 는 합성수의 증인
    }
    true
}

/// 최상위 두 비트를 1로 세워 p*q 가 정확히 2*bits 비트가 되게 한다.
pub fn gen_prime<R: Rng>(bits: u64, rng: &mut R) -> BigUint {
    loop {
        let mut p = rng.gen_biguint(bits);
        p.set_bit(bits - 1, true);
        p.set_bit(bits - 2, true);
        p.set_bit(0, true);
        if is_probable_prime(&p, 40, rng) {
            return p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn known_primes_and_carmichael() {
        let mut rng = StdRng::seed_from_u64(1);
        // 2^127 - 1 은 메르센 소수
        let m127 = (BigUint::one() << 127u32) - 1u32;
        assert!(is_probable_prime(&m127, 20, &mut rng));
        // 561 = 3*11*17 카마이클 수, 페르마 판정은 속는다
        let c = BigUint::from(561u32);
        assert!(!is_probable_prime(&c, 20, &mut rng));
        let big_c = BigUint::from(3_215_031_751u64); // 강한 유사소수
        assert!(!is_probable_prime(&big_c, 20, &mut rng));
    }

    #[test]
    fn generated_prime_has_exact_bits() {
        let mut rng = StdRng::seed_from_u64(2);
        let p = gen_prime(256, &mut rng);
        assert_eq!(p.bits(), 256);
    }
}
