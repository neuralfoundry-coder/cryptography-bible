//! u64 모듈러 산술 (u128 중간값 사용)

pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// 제곱-곱셈(square-and-multiply) 거듭제곱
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

/// 확장 유클리드로 역원을 구한다.
pub fn inv_mod(a: u64, m: u64) -> Option<u64> {
    let (mut r0, mut r1) = (a as i128 % m as i128, m as i128);
    let (mut s0, mut s1) = (1i128, 0i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
    }
    if r0 != 1 {
        return None;
    }
    Some(s0.rem_euclid(m as i128) as u64)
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
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    'outer: for &a in &bases {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'outer;
            }
        }
        return false;
    }
    true
}

/// start 이상에서 첫 안전 소수 p = 2q + 1 을 찾는다.
pub fn next_safe_prime(start: u64) -> (u64, u64) {
    let mut q = (start / 2) | 1;
    loop {
        if is_prime(q) && is_prime(2 * q + 1) {
            return (2 * q + 1, q);
        }
        q += 2;
    }
}

/// 서로소인 법들에 대한 중국인의 나머지 정리
pub fn crt(rs: &[u64], ms: &[u64]) -> (u64, u64) {
    let (mut x, mut m) = (0u64, 1u64);
    for (&r, &mi) in rs.iter().zip(ms) {
        // x + m*t ≡ r (mod mi)
        let diff = (r + mi - x % mi) % mi;
        let t = mul_mod(diff, inv_mod(m % mi, mi).unwrap(), mi);
        x += m * t;
        m *= mi;
    }
    (x, m)
}
