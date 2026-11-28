//! 소수 판정: 시행 나눗셈, 페르마, 밀러–라빈.
use crate::basic::{mul_mod, pow_mod};

/// 페르마 검사(밑 a). 합성수를 소수로 착각할 수 있다.
pub fn fermat(n: u64, a: u64) -> bool {
    pow_mod(a, n - 1, n) == 1
}

/// 밑 a 에 대한 밀러–라빈 한 라운드.
/// false 면 n 은 확실히 합성수다.
pub fn mr_round(n: u64, a: u64) -> bool {
    // n - 1 = 2^s * d (d 는 홀수)
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    let mut x = pow_mod(a, d, n);
    if x == 1 || x == n - 1 {
        return true;
    }
    for _ in 1..s {
        x = mul_mod(x, x, n);
        if x == n - 1 {
            return true;
        }
    }
    false
}

/// u64 전 범위에서 결정적인 밀러–라빈.
/// 처음 12개 소수를 밑으로 쓰면 n < 3.3 * 10^24 에서
/// 틀리지 않음이 알려져 있다.
pub fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    for p in BASES {
        if n % p == 0 {
            return n == p;
        }
    }
    BASES.iter().all(|&a| mr_round(n, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carmichael_fools_fermat() {
        // 561 = 3 * 11 * 17: 서로소인 모든 밑을 통과한다.
        assert!(fermat(561, 2) && fermat(561, 5));
        assert!(!mr_round(561, 2));
        assert!(!is_prime(561));
    }

    #[test]
    fn strong_pseudoprime() {
        // 3215031751 = 151*751*28351: 밑 2,3,5,7 을 모두
        // 통과하는 가장 작은 강한 의사소수.
        let n = 3_215_031_751;
        assert!([2, 3, 5, 7].iter().all(|&a| mr_round(n, a)));
        assert!(!mr_round(n, 11));
        assert!(!is_prime(n));
    }

    #[test]
    fn known_primes() {
        let small: Vec<u64> = (0..50).filter(|&n| is_prime(n)).collect();
        assert_eq!(
            small,
            [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
        );
        assert!(is_prime((1 << 61) - 1)); // 메르센 소수 M61
        assert!(is_prime(18_446_744_073_709_551_557)); // 2^64-59
        assert!(!is_prime(u64::MAX));
    }
}
