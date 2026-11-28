//! 골디락스 소수체 F_p, p = 2^64 - 2^32 + 1
use std::ops::{Add, Mul, Neg, Sub};

pub const P: u64 = 0xFFFF_FFFF_0000_0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct F(pub u64);

impl F {
    pub const ZERO: F = F(0);
    pub const ONE: F = F(1);

    pub fn new(v: u64) -> F {
        F(v % P)
    }

    /// 음수 상수용: F::from_i64(-5)
    pub fn from_i64(v: i64) -> F {
        if v < 0 {
            -F::new(v.unsigned_abs())
        } else {
            F::new(v as u64)
        }
    }

    pub fn pow(self, mut e: u64) -> F {
        let (mut b, mut r) = (self, F::ONE);
        while e > 0 {
            if e & 1 == 1 {
                r = r * b;
            }
            b = b * b;
            e >>= 1;
        }
        r
    }

    /// 페르마 역원. 0 의 역원은 없다.
    pub fn inv(self) -> F {
        assert!(self.0 != 0, "0 은 역원이 없다");
        self.pow(P - 2)
    }

    pub fn random<R: rand::Rng>(rng: &mut R) -> F {
        F(rng.gen_range(0..P))
    }
}

impl Add for F {
    type Output = F;
    fn add(self, o: F) -> F {
        F(((self.0 as u128 + o.0 as u128) % P as u128) as u64)
    }
}

impl Neg for F {
    type Output = F;
    fn neg(self) -> F {
        if self.0 == 0 {
            self
        } else {
            F(P - self.0)
        }
    }
}

impl Sub for F {
    type Output = F;
    fn sub(self, o: F) -> F {
        self + (-o)
    }
}

impl Mul for F {
    type Output = F;
    fn mul(self, o: F) -> F {
        F(((self.0 as u128 * o.0 as u128) % P as u128) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_laws() {
        let a = F::new(1234567890123);
        assert_eq!(a * a.inv(), F::ONE);
        assert_eq!(a - a, F::ZERO);
        assert_eq!(F::from_i64(-1) + F::ONE, F::ZERO);
        // p-1 = 2^32 · (2^32 - 1): 2^32 차 단위근이 있다
        assert_eq!(F::new(7).pow(P - 1), F::ONE);
    }
}
