//! 트랩도어 순열의 맛보기: 장난감 RSA.
use crate::dh::pow_mod;

/// 확장 유클리드로 e^{-1} mod phi.
pub fn inv_mod(e: u64, phi: u64) -> u64 {
    let (mut r0, mut r1) = (phi as i128, e as i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    assert_eq!(r0, 1, "not invertible");
    t0.rem_euclid(phi as i128) as u64
}

pub struct Trapdoor {
    pub n: u64,
    pub e: u64,
    d: u64, // 트랩도어 (p, q 로부터)
}

impl Trapdoor {
    pub fn new(p: u64, q: u64, e: u64) -> Self {
        let phi = (p - 1) * (q - 1);
        Trapdoor {
            n: p * q,
            e,
            d: inv_mod(e, phi),
        }
    }
    /// 누구나 계산: x^e mod n
    pub fn forward(&self, x: u64) -> u64 {
        pow_mod(x, self.e, self.n)
    }
    /// 트랩도어 소유자만: y^d mod n
    pub fn invert(&self, y: u64) -> u64 {
        pow_mod(y, self.d, self.n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        // p, q 는 32비트 소수
        let t = Trapdoor::new(4_294_967_291, 4_294_967_279, 65_537);
        for x in [2u64, 42, 123_456_789, t.n - 1] {
            assert_eq!(t.invert(t.forward(x)), x);
        }
    }
}
