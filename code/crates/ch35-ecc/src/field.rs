//! 작은 소수 p 에 대한 유한체 F_p 산술 (학습용).

/// a + b mod p
pub fn add(a: u64, b: u64, p: u64) -> u64 {
    (a + b) % p
}

/// a - b mod p
pub fn sub(a: u64, b: u64, p: u64) -> u64 {
    (a + p - b % p) % p
}

/// a * b mod p (u128 로 넘침 방지)
pub fn mul(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

/// a^e mod p (제곱-곱셈)
pub fn pow(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1 % p;
    a %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, a, p);
        }
        a = mul(a, a, p);
        e >>= 1;
    }
    r
}

/// 페르마 소정리로 역원: a^(p-2). a = 0 이면 None.
pub fn inv(a: u64, p: u64) -> Option<u64> {
    if a % p == 0 {
        None
    } else {
        Some(pow(a, p - 2, p))
    }
}

/// 르장드르 기호: 1(제곱잉여), p-1(비잉여), 0
pub fn legendre(a: u64, p: u64) -> u64 {
    pow(a, (p - 1) / 2, p)
}
