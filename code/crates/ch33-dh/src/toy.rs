//! 작은 안전 소수 군에서의 교과서 DH
use crate::arith::pow_mod;

/// p = 2q + 1, g 는 위수 q 인 원소
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub p: u64,
    pub q: u64,
    pub g: u64,
}

impl Group {
    /// 안전 소수에서 4 = 2^2 는 이차잉여라 위수가 q 다.
    pub fn from_safe_prime(p: u64, q: u64) -> Self {
        assert_eq!(p, 2 * q + 1);
        Group { p, q, g: 4 }
    }

    pub fn public(&self, x: u64) -> u64 {
        pow_mod(self.g, x, self.p)
    }

    pub fn shared(&self, x: u64, peer: u64) -> u64 {
        pow_mod(peer, x, self.p)
    }

    /// 상대 공개값 검증: 2 ≤ y ≤ p-2, y^q = 1
    pub fn validate(&self, y: u64) -> bool {
        y >= 2 && y <= self.p - 2 && pow_mod(y, self.q, self.p) == 1
    }
}
