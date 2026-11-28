//! RFC 7748 5절의 X25519 를 그대로 옮긴 학습용 구현.
//! 큰 정수(num-bigint)를 쓰므로 상수 시간이 아니다.
use num_bigint::BigUint;

fn prime() -> BigUint {
    // p = 2^255 - 19
    (BigUint::from(1u8) << 255) - 19u8
}

/// 스칼라 클램핑: 하위 3비트 0, 최상위 비트 0, 254번 비트 1
pub fn clamp(k: [u8; 32]) -> [u8; 32] {
    let mut k = k;
    k[0] &= 248;
    k[31] &= 127;
    k[31] |= 64;
    k
}

/// u 좌표 디코드: 리틀엔디언, 최상위 비트 무시
fn decode_u(u: &[u8; 32]) -> BigUint {
    let mut u = *u;
    u[31] &= 127;
    BigUint::from_bytes_le(&u) % prime()
}

fn encode_u(x: &BigUint) -> [u8; 32] {
    let mut out = [0u8; 32];
    let b = x.to_bytes_le();
    out[..b.len()].copy_from_slice(&b);
    out
}

/// X25519(k, u): x 좌표만으로 하는 몽고메리 래더
pub fn x25519(k: [u8; 32], u: [u8; 32]) -> [u8; 32] {
    let p = prime();
    let k = BigUint::from_bytes_le(&clamp(k));
    let x1 = decode_u(&u);
    let a24 = BigUint::from(121665u32); // (A - 2) / 4
    let one = BigUint::from(1u8);
    let (mut x2, mut z2) = (one.clone(), BigUint::ZERO);
    let (mut x3, mut z3) = (x1.clone(), one);
    let mut swap = false;
    let sub = |a: &BigUint, b: &BigUint| (a + &p - b) % &p;
    for t in (0..255).rev() {
        let bit = k.bit(t);
        // 조건부 교환 (실전에서는 상수 시간 cswap)
        if swap ^ bit {
            std::mem::swap(&mut x2, &mut x3);
            std::mem::swap(&mut z2, &mut z3);
        }
        swap = bit;
        let a = (&x2 + &z2) % &p;
        let aa = &a * &a % &p;
        let b = sub(&x2, &z2);
        let bb = &b * &b % &p;
        let e = sub(&aa, &bb);
        let c = (&x3 + &z3) % &p;
        let d = sub(&x3, &z3);
        let da = &d * &a % &p;
        let cb = &c * &b % &p;
        let s = (&da + &cb) % &p;
        x3 = &s * &s % &p;
        let dif = sub(&da, &cb);
        z3 = &x1 * (&dif * &dif % &p) % &p;
        x2 = &aa * &bb % &p;
        z2 = &e * ((&aa + &a24 * &e) % &p) % &p;
    }
    if swap {
        std::mem::swap(&mut x2, &mut x3);
        std::mem::swap(&mut z2, &mut z3);
    }
    // x2 / z2 = x2 * z2^(p-2)
    let zi = z2.modpow(&(&p - 2u8), &p);
    encode_u(&(x2 * zi % &p))
}

/// 기준점 u = 9
pub const BASE: [u8; 32] = {
    let mut b = [0u8; 32];
    b[0] = 9;
    b
};

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc7748_vector1() {
        let k = hex!(
            "a546e36bf0527c9d3b16154b82465edd"
            "62144c0ac1fc5a18506a2244ba449ac4"
        );
        let u = hex!(
            "e6db6867583030db3594c1a424b15f7c"
            "726624ec26b3353b10a903a6d0ab1c4c"
        );
        let out = hex!(
            "c3da55379de9c6908e94ea4df28d084f"
            "32eccf03491c71f754b4075577a28552"
        );
        assert_eq!(x25519(k, u), out);
    }

    #[test]
    fn rfc7748_vector2() {
        // u 의 최상위 비트가 1: 디코더가 무시해야 한다
        let k = hex!(
            "4b66e9d4d1b4673c5ad22691957d6af5"
            "c11b6421e0ea01d42ca4169e7918ba0d"
        );
        let u = hex!(
            "e5210f12786811d3f4b7959d0538ae2c"
            "31dbe7106fc03c3efc4cd549c715a493"
        );
        let out = hex!(
            "95cbde9476e8907d7aade45cb4b873f8"
            "8b595a68799fa152e6f8f7647aac7957"
        );
        assert_eq!(x25519(k, u), out);
    }

    #[test]
    fn rfc7748_iterated() {
        // k = u = 9 에서 시작해 k <- X25519(k, u), u <- 옛 k
        let (mut k, mut u) = (BASE, BASE);
        for i in 1..=1000 {
            let r = x25519(k, u);
            u = k;
            k = r;
            if i == 1 {
                assert_eq!(
                    k,
                    hex!(
                        "422c8e7a6227d7bca1350b3e2bb7279f"
                        "7897b87bb6854b783c60e80311ae3079"
                    )
                );
            }
        }
        assert_eq!(
            k,
            hex!(
                "684cf59ba83309552800ef566f2f4d3c"
                "1c3887c49360e3875f2eb94d99532c51"
            )
        );
    }

    #[test]
    fn matches_dalek() {
        let a = hex!(
            "5dab087e624a8a4b79e17f8b83800ee6"
            "6f3bb1292618b6fd1c2f8b27ff88e0eb"
        );
        let mine = x25519(a, BASE);
        let (dalek, _) = crate::real::x25519_dh(a, BASE);
        assert_eq!(mine, dalek);
    }

    #[test]
    fn low_order_point_gives_zero() {
        // u = 0 은 위수 4 이하 점: 결과가 전부 0
        let k = [0x42u8; 32];
        assert_eq!(x25519(k, [0u8; 32]), [0u8; 32]);
    }
}
