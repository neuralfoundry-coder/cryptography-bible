//! 소수체 GF(p), p = 2^61 - 1 위의 연산, 장난감 DH, 샤미르 분할
pub const P: u64 = (1u64 << 61) - 1;
pub const G: u64 = 3;

pub fn add(a: u64, b: u64) -> u64 {
    ((a as u128 + b as u128) % P as u128) as u64
}

pub fn sub(a: u64, b: u64) -> u64 {
    add(a, P - b % P)
}

pub fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

pub fn pow(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    b %= P;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    r
}

/// 페르마 소정리로 역원: a^(p-2)
pub fn inv(a: u64) -> u64 {
    pow(a, P - 2)
}

/// 장난감 DH 공개키 g^sk (실전은 X25519)
pub fn dh_public(sk: u64) -> u64 {
    pow(G, sk)
}

pub fn dh_shared(sk: u64, peer_pk: u64) -> u64 {
    pow(peer_pk, sk)
}

/// 샤미르 (t, n) 분할: 몫 (x, f(x)), x = 1..=n.
/// coeffs 는 무작위 계수 t-1 개 (호출자가 공급).
pub fn shamir_split(
    secret: u64,
    coeffs: &[u64],
    n: u64,
) -> Vec<(u64, u64)> {
    (1..=n)
        .map(|x| {
            // 호너 방법으로 f(x) 계산
            let mut y = 0;
            for &c in coeffs.iter().rev() {
                y = add(mul(y, x), c);
            }
            (x, add(mul(y, x), secret % P))
        })
        .collect()
}

/// 라그랑주 보간으로 f(0) 복원
pub fn shamir_combine(shares: &[(u64, u64)]) -> u64 {
    let mut s = 0;
    for (i, &(xi, yi)) in shares.iter().enumerate() {
        let (mut num, mut den) = (1, 1);
        for (j, &(xj, _)) in shares.iter().enumerate() {
            if i != j {
                num = mul(num, xj);
                den = mul(den, sub(xj, xi));
            }
        }
        s = add(s, mul(yi, mul(num, inv(den))));
    }
    s
}
