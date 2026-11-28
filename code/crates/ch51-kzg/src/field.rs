//! 소수 q = 2^64 - 2^32 + 1 (Goldilocks) 위 체 연산.
pub const Q: u64 = 0xffff_ffff_0000_0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct F(pub u64);

impl F {
    pub const ZERO: F = F(0);
    pub const ONE: F = F(1);
    pub fn new(x: u64) -> F {
        F(x % Q)
    }
    pub fn add(self, o: F) -> F {
        F(((self.0 as u128 + o.0 as u128) % Q as u128) as u64)
    }
    pub fn sub(self, o: F) -> F {
        F(((self.0 as u128 + Q as u128 - o.0 as u128) % Q as u128) as u64)
    }
    pub fn mul(self, o: F) -> F {
        F(((self.0 as u128 * o.0 as u128) % Q as u128) as u64)
    }
    pub fn neg(self) -> F {
        F::ZERO.sub(self)
    }
    pub fn pow(self, mut e: u64) -> F {
        let (mut b, mut r) = (self, F::ONE);
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(b);
            }
            b = b.mul(b);
            e >>= 1;
        }
        r
    }
    /// 페르마 소정리로 역원: a^(q-2).
    pub fn inv(self) -> F {
        assert!(self.0 != 0, "0의 역원 없음");
        self.pow(Q - 2)
    }
    /// 크기 n(2의 거듭제곱)인 곱셈 부분군의 생성원.
    /// 7은 Goldilocks 곱셈군의 생성원이다.
    pub fn root_of_unity(n: u64) -> F {
        assert!(n.is_power_of_two() && (Q - 1) % n == 0);
        F(7).pow((Q - 1) / n)
    }
}
