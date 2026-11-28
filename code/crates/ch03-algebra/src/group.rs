//! 곱셈군 Z_p^* 와 덧셈군 Z_n 의 기본 연산.

/// (a * b) mod m, 128비트 중간값으로 넘침 방지.
pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// 제곱-곱하기(square-and-multiply) 거듭제곱.
pub fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

/// n 의 서로 다른 소인수 (작은 n 용 시행 나눗셈).
pub fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut fs = Vec::new();
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            fs.push(d);
            while n % d == 0 {
                n /= d;
            }
        }
        d += 1;
    }
    if n > 1 {
        fs.push(n);
    }
    fs
}

/// Z_p^* 에서 g 의 위수. 군의 위수 p-1 의
/// 약수만 시험한다(라그랑주 정리).
pub fn order(g: u64, p: u64) -> u64 {
    let mut ord = p - 1;
    for q in prime_factors(p - 1) {
        while ord % q == 0 && pow_mod(g, ord / q, p) == 1 {
            ord /= q;
        }
    }
    ord
}

/// g 가 Z_p^* 의 생성원인지 판정.
/// 모든 소인수 q 에 대해 g^((p-1)/q) != 1.
pub fn is_generator(g: u64, p: u64) -> bool {
    g % p != 0
        && prime_factors(p - 1)
            .iter()
            .all(|&q| pow_mod(g, (p - 1) / q, p) != 1)
}

/// 가장 작은 생성원.
pub fn smallest_generator(p: u64) -> u64 {
    (2..p).find(|&g| is_generator(g, p)).unwrap()
}

/// g 가 생성하는 부분군 <g> 의 원소(정렬).
pub fn subgroup(g: u64, p: u64) -> Vec<u64> {
    let mut v = vec![1];
    let mut x = g % p;
    while x != 1 {
        v.push(x);
        x = mul_mod(x, g, p);
    }
    v.sort();
    v
}

/// 오일러 피 함수.
pub fn phi(n: u64) -> u64 {
    prime_factors(n).iter().fold(n, |acc, &q| acc / q * (q - 1))
}

/// 안전 소수 p = 2q+1 에서 위수 q 의
/// 부분군(이차잉여군) 생성원: h^2.
pub fn qr_generator(h: u64, p: u64) -> u64 {
    mul_mod(h, h, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_group_z13() {
        // Z_13^* 의 위수는 12, 생성원은 2, 6, 7, 11.
        let gens: Vec<u64> =
            (1..13).filter(|&g| is_generator(g, 13)).collect();
        assert_eq!(gens, vec![2, 6, 7, 11]);
        assert_eq!(gens.len() as u64, phi(12));
        assert_eq!(order(3, 13), 3);
        assert_eq!(subgroup(3, 13), vec![1, 3, 9]);
    }

    #[test]
    fn lagrange_divides() {
        let p = 101;
        for g in 1..p {
            assert_eq!((p - 1) % order(g, p), 0);
        }
    }

    #[test]
    fn count_elements_of_each_order() {
        // 위수 d 인 원소는 정확히 phi(d) 개.
        let p = 61;
        for d in 1..p {
            if (p - 1) % d != 0 {
                continue;
            }
            let c = (1..p).filter(|&g| order(g, p) == d).count();
            assert_eq!(c as u64, phi(d));
        }
    }

    #[test]
    fn safe_prime_subgroup() {
        // p = 23 = 2*11 + 1.
        let g = qr_generator(5, 23);
        assert_eq!(order(g, 23), 11);
        assert_eq!(subgroup(g, 23).len(), 11);
    }

    #[test]
    fn known_generators() {
        // RFC 3526 등에서 쓰는 소수는 크다;
        // 여기선 2^31-1 의 원시근 7 을 확인.
        assert!(is_generator(7, 2_147_483_647));
        assert_eq!(smallest_generator(2_147_483_647), 7);
        assert_eq!(smallest_generator(998_244_353), 3);
    }
}
