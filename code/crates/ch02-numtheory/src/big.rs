//! 실전 크기: num-bigint 로 2048비트 정수 다루기.
use num_bigint::BigUint;
use num_traits::{One, Zero};

/// BigUint 위의 밀러–라빈(밑 목록을 받는다).
pub fn is_probable_prime(n: &BigUint, bases: &[u32]) -> bool {
    let one = BigUint::one();
    let two = &one + &one;
    if *n < two {
        return false;
    }
    if n % &two == BigUint::zero() {
        return *n == two;
    }
    let n1 = n - &one;
    let s = n1.trailing_zeros().unwrap();
    let d = &n1 >> s;
    'next: for &a in bases {
        let a = BigUint::from(a) % n;
        if a.is_zero() {
            continue;
        }
        let mut x = a.modpow(&d, n);
        if x == one || x == n1 {
            continue;
        }
        for _ in 1..s {
            x = x.modpow(&two, n);
            if x == n1 {
                continue 'next;
            }
        }
        return false;
    }
    true
}

/// RFC 3526 의 2048비트 MODP 군(그룹 14) 소수 p.
pub fn rfc3526_p2048() -> BigUint {
    const HEX: &str = concat!(
        "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD1",
        "29024E088A67CC74020BBEA63B139B22514A08798E3404DD",
        "EF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245",
        "E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED",
        "EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE45B3D",
        "C2007CB8A163BF0598DA48361C55D39A69163FA8FD24CF5F",
        "83655D23DCA3AD961C62F356208552BB9ED529077096966D",
        "670C354E4ABC9804F1746C08CA18217C32905E462E36CE3B",
        "E39E772C180E86039B2783A2EC07A28FB5C55DF06F4C52C9",
        "DE2BCBF6955817183995497CEA956AE515D2261898FA0510",
        "15728E5A8AACAA68FFFFFFFFFFFFFFFF",
    );
    BigUint::parse_bytes(HEX.as_bytes(), 16).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_integer::Integer;

    const B: [u32; 8] = [2, 3, 5, 7, 11, 13, 17, 19];

    #[test]
    fn rfc3526_group14_is_safe_prime() {
        let p = rfc3526_p2048();
        assert_eq!(p.bits(), 2048);
        assert!(is_probable_prime(&p, &B));
        // 안전 소수: q = (p-1)/2 도 소수다.
        let q = (&p - 1u32) >> 1;
        assert!(is_probable_prime(&q, &B));
        // 생성원 g = 2 의 위수는 q (2 는 이차잉여).
        let g = BigUint::from(2u32);
        assert_eq!(g.modpow(&q, &p), BigUint::one());
    }

    #[test]
    fn bigint_gcd_and_fermat() {
        let p = rfc3526_p2048();
        let a = BigUint::from(123_456_789u64);
        assert_eq!(a.gcd(&p), BigUint::one());
        assert_eq!(a.modpow(&(&p - 1u32), &p), BigUint::one());
        // 합성수 p * 3 은 밑 2 에서 바로 걸린다.
        assert!(!is_probable_prime(&(&p * 3u32), &[2]));
    }
}
