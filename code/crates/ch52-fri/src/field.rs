//! Goldilocks 소수 q = 2^64 - 2^32 + 1.
pub const Q: u64 = 0xffff_ffff_0000_0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub fn inv(self) -> F {
        assert!(self.0 != 0);
        self.pow(Q - 2)
    }
    pub fn root_of_unity(n: u64) -> F {
        assert!(n.is_power_of_two());
        F(7).pow((Q - 1) / n)
    }
    pub fn to_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }
}

/// 계수 c 의 다항식을 크기 n 부분군 위에서 평가한다
/// (학습용 O(n·d); 실전은 NTT).
pub fn evaluate_on_domain(c: &[F], n: usize) -> Vec<F> {
    let w = F::root_of_unity(n as u64);
    let mut x = F::ONE;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(c.iter().rev().fold(F::ZERO, |a, &k| a.mul(x).add(k)));
        x = x.mul(w);
    }
    out
}
