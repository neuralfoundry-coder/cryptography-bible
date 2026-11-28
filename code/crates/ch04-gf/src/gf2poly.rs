//! GF(2)[x] 다항식을 u64 비트로 표현(비트 i = x^i).

pub fn deg(a: u64) -> i32 {
    63 - a.leading_zeros() as i32
}

/// 캐리 없는 곱셈 (결과 차수 < 64 가정).
pub fn clmul(a: u64, b: u64) -> u64 {
    let mut r = 0;
    for i in 0..64 {
        if (b >> i) & 1 == 1 {
            r ^= a << i;
        }
    }
    r
}

pub fn rem(mut a: u64, m: u64) -> u64 {
    let dm = deg(m);
    while a != 0 && deg(a) >= dm {
        a ^= m << (deg(a) - dm);
    }
    a
}

pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, rem(a, b));
    }
    a
}

/// (a * b) mod m.
pub fn mulmod(a: u64, b: u64, m: u64) -> u64 {
    let mut r = 0;
    let mut a = rem(a, m);
    let mut b = b;
    while b != 0 {
        if b & 1 == 1 {
            r ^= a;
        }
        a = rem(a << 1, m);
        b >>= 1;
    }
    r
}

/// 벤–오르(Ben-Or) 기약성 판정 (deg f <= 31).
/// 모든 i <= n/2 에 대해
/// gcd(x^(2^i) - x, f) = 1 이면 기약.
pub fn is_irreducible(f: u64) -> bool {
    let n = deg(f);
    if n < 1 {
        return false;
    }
    let mut xp = 0b10; // x
    for _ in 0..n / 2 {
        xp = mulmod(xp, xp, f); // x^(2^i)
        if gcd(f, xp ^ 0b10) != 1 {
            return false;
        }
    }
    true
}

/// 차수 n 기약다항식 개수(전수 세기).
pub fn count_irreducible(n: i32) -> usize {
    (1u64 << n..1u64 << (n + 1))
        .filter(|&f| is_irreducible(f))
        .count()
}

/// GHASH 의 GF(2^128) 곱셈 (NIST SP 800-38D
/// 알고리즘 1, 비트 반전 규약).
pub fn gf128_mul(x: u128, y: u128) -> u128 {
    const R: u128 = 0xe1 << 120;
    let mut z = 0u128;
    let mut v = y;
    for i in 0..128 {
        if (x >> (127 - i)) & 1 == 1 {
            z ^= v;
        }
        let lsb = v & 1;
        v >>= 1;
        if lsb == 1 {
            v ^= R;
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_modulus_irreducible() {
        assert!(is_irreducible(0x11b));
        // x^8+1 = (x+1)^8 은 기약 아님
        assert!(!is_irreducible(0x101));
    }

    #[test]
    fn necklace_counts() {
        // 차수 n 의 기약다항식 수(OEIS A001037)
        let want = [2, 1, 2, 3, 6, 9, 18, 30, 56, 99];
        for (i, &w) in want.iter().enumerate() {
            assert_eq!(count_irreducible(i as i32 + 1), w);
        }
    }

    #[test]
    fn clmul_basic() {
        // (x+1)^2 = x^2+1 in GF(2)[x]
        assert_eq!(clmul(0b11, 0b11), 0b101);
    }

    #[test]
    fn gf128_identity_and_ghash() {
        let one = 1u128 << 127; // 비트 반전 규약의 1
        let h = 0x66e94bd4ef8a2c3b884cfa59ca342b2e;
        assert_eq!(gf128_mul(h, one), h);
        assert_eq!(gf128_mul(one, h), h);
        // GCM 시험 사례 2: C 한 블록, A 없음.
        let c = 0x0388dace60b6a392f328c2b971b2fe78u128;
        let len = 128u128; // len(A)=0, len(C)=128
        let x1 = gf128_mul(c, h);
        let x2 = gf128_mul(x1 ^ len, h);
        // 태그 T = GHASH ^ E(K, Y0) 에서 역산한 값.
        let t = 0xab6e47d42cec13bdf53a67b21257bddfu128;
        let ey0 = 0x58e2fccefa7e3061367f1d57a4e7455au128;
        assert_eq!(x2, t ^ ey0);
    }
}
