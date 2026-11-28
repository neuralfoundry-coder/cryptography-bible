//! 학습용 직접 구현. 모든 연산은 u64/i128 범위.

/// 유클리드 호제법: gcd(a, b) = gcd(b, a mod b).
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// 확장 유클리드: (g, x, y) 를 돌려준다.
/// a*x + b*y = g = gcd(a, b).
pub fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    // 불변식: r0 = a*x0 + b*y0, r1 = a*x1 + b*y1
    let (mut r0, mut r1) = (a, b);
    let (mut x0, mut x1) = (1i128, 0i128);
    let (mut y0, mut y1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (x0, x1) = (x1, x0 - q * x1);
        (y0, y1) = (y1, y0 - q * y1);
    }
    (r0, x0, y0)
}

/// 모듈러 역원 a^(-1) mod m. gcd(a, m) != 1 이면 None.
pub fn mod_inv(a: u64, m: u64) -> Option<u64> {
    let (g, x, _) = egcd(a as i128, m as i128);
    (g == 1).then(|| x.rem_euclid(m as i128) as u64)
}

/// (a * b) mod m. u128 로 넓혀 넘침을 막는다.
pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// 반복 제곱(square-and-multiply)으로 b^e mod m.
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

/// 중국인의 나머지 정리.
/// x = r_i (mod m_i) 를 모두 만족하는 (x, M) 을 찾는다.
/// 법들이 서로소가 아니면 None.
pub fn crt(rs: &[u64], ms: &[u64]) -> Option<(u64, u64)> {
    let mut x: u128 = 0;
    let mut m: u128 = 1;
    for (&ri, &mi) in rs.iter().zip(ms) {
        let mi = mi as u128;
        // x + m*t = ri (mod mi) 를 t 에 대해 푼다.
        let inv = mod_inv((m % mi) as u64, mi as u64)?;
        let diff = (ri as u128 + mi - x % mi) % mi;
        let t = diff * inv as u128 % mi;
        x += m * t;
        m *= mi;
        if m > u64::MAX as u128 {
            return None;
        }
    }
    Some((x as u64, m as u64))
}

/// 오일러 피 함수(소인수분해로 계산).
pub fn phi(mut n: u64) -> u64 {
    let mut r = n;
    let mut p = 2;
    while p * p <= n {
        if n % p == 0 {
            while n % p == 0 {
                n /= p;
            }
            r -= r / p;
        }
        p += 1;
    }
    if n > 1 {
        r -= r / n;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euclid_examples() {
        assert_eq!(gcd(252, 198), 18);
        assert_eq!(gcd(17, 0), 17);
        let (g, x, y) = egcd(240, 46);
        assert_eq!((g, 240 * x + 46 * y), (2, 2));
    }

    #[test]
    fn inverse() {
        assert_eq!(mod_inv(3, 11), Some(4));
        assert_eq!(mod_inv(17, 3120), Some(2753)); // RSA 교과서 예
        assert_eq!(mod_inv(6, 9), None);
    }

    #[test]
    fn fermat_and_euler() {
        // 페르마: a^(p-1) = 1 (mod p)
        assert_eq!(pow_mod(5, 1_000_000_006, 1_000_000_007), 1);
        // 오일러: a^phi(n) = 1 (mod n), gcd(a,n)=1
        assert_eq!(phi(36), 12);
        assert_eq!(pow_mod(7, phi(36), 36), 1);
    }

    #[test]
    fn sunzi_crt() {
        // 손자산경: 3으로 나누면 2, 5로 3, 7로 2 → 23
        assert_eq!(crt(&[2, 3, 2], &[3, 5, 7]), Some((23, 105)));
        assert_eq!(crt(&[1, 2], &[4, 6]), None);
    }
}
