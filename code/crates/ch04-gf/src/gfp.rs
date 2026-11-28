//! 소수체 GF(p) 의 원소.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fp<const P: u64>(pub u64);

impl<const P: u64> Fp<P> {
    pub fn new(x: u64) -> Self {
        Fp(x % P)
    }
    pub fn add(self, o: Self) -> Self {
        Fp((self.0 + o.0) % P)
    }
    pub fn sub(self, o: Self) -> Self {
        Fp((self.0 + P - o.0) % P)
    }
    pub fn mul(self, o: Self) -> Self {
        Fp(((self.0 as u128 * o.0 as u128) % P as u128) as u64)
    }
    pub fn pow(self, mut e: u64) -> Self {
        let (mut b, mut r) = (self, Fp(1));
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(b);
            }
            b = b.mul(b);
            e >>= 1;
        }
        r
    }
    /// 페르마 소정리: a^(p-2) = a^(-1).
    pub fn inv_fermat(self) -> Option<Self> {
        (self.0 != 0).then(|| self.pow(P - 2))
    }
    /// 확장 유클리드 호제법으로 구한 역원.
    pub fn inv_euclid(self) -> Option<Self> {
        let (mut r0, mut r1) = (P as i128, self.0 as i128);
        let (mut t0, mut t1) = (0i128, 1i128);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (t0, t1) = (t1, t0 - q * t1);
        }
        (r0 == 1).then(|| Fp(t0.rem_euclid(P as i128) as u64))
    }
}

/// 몽고메리 곱셈(R = 2^32, 홀수 q < 2^31).
pub struct Montgomery {
    pub q: u32,
    qinv_neg: u32, // -q^(-1) mod 2^32
    r2: u32,       // R^2 mod q
}

impl Montgomery {
    pub fn new(q: u32) -> Self {
        // 뉴턴 반복으로 q^(-1) mod 2^32
        let mut inv: u32 = 1;
        for _ in 0..5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(q.wrapping_mul(inv)));
        }
        let r = (1u64 << 32) % q as u64;
        let r2 = (r * r % q as u64) as u32;
        Montgomery {
            q,
            qinv_neg: inv.wrapping_neg(),
            r2,
        }
    }
    /// REDC: t * R^(-1) mod q (t < q*R).
    pub fn redc(&self, t: u64) -> u32 {
        let m = (t as u32).wrapping_mul(self.qinv_neg);
        let u = ((t + m as u64 * self.q as u64) >> 32) as u32;
        if u >= self.q {
            u - self.q
        } else {
            u
        }
    }
    pub fn to_mont(&self, a: u32) -> u32 {
        self.redc(a as u64 * self.r2 as u64)
    }
    pub fn from_mont(&self, a: u32) -> u32 {
        self.redc(a as u64)
    }
    pub fn mul(&self, a: u32, b: u32) -> u32 {
        self.redc(a as u64 * b as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type F = Fp<65537>;

    #[test]
    fn inverses_agree() {
        for x in [1u64, 2, 3, 1234, 65536] {
            let a = F::new(x);
            let i = a.inv_fermat().unwrap();
            assert_eq!(Some(i), a.inv_euclid());
            assert_eq!(a.mul(i), F::new(1));
        }
        assert_eq!(F::new(0).inv_fermat(), None);
    }

    #[test]
    fn fermat_little() {
        let a = F::new(12345);
        assert_eq!(a.pow(65536), F::new(1));
    }

    #[test]
    fn montgomery_matches() {
        let m = Montgomery::new(3329);
        for (a, b) in [(1u32, 1u32), (17, 3328), (1234, 2345)] {
            let am = m.to_mont(a);
            let bm = m.to_mont(b);
            let c = m.from_mont(m.mul(am, bm));
            assert_eq!(c as u64, a as u64 * b as u64 % 3329);
        }
    }
}
