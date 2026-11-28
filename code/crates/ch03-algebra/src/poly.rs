//! 소수 p 위의 다항식환 Z_p[x].
//! 계수는 낮은 차수부터: [a0, a1, a2, ...].

use crate::group::{mul_mod, pow_mod};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly {
    pub c: Vec<u64>,
    pub p: u64,
}

impl Poly {
    pub fn new(mut c: Vec<u64>, p: u64) -> Self {
        for x in c.iter_mut() {
            *x %= p;
        }
        let mut f = Poly { c, p };
        f.trim();
        f
    }

    fn trim(&mut self) {
        while self.c.last() == Some(&0) {
            self.c.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        self.c.is_empty()
    }

    /// 차수. 영다항식은 None.
    pub fn deg(&self) -> Option<usize> {
        self.c.len().checked_sub(1)
    }

    pub fn add(&self, o: &Poly) -> Poly {
        let n = self.c.len().max(o.c.len());
        let v = (0..n)
            .map(|i| {
                let a = *self.c.get(i).unwrap_or(&0);
                let b = *o.c.get(i).unwrap_or(&0);
                (a + b) % self.p
            })
            .collect();
        Poly::new(v, self.p)
    }

    pub fn neg(&self) -> Poly {
        let v = self.c.iter().map(|&a| (self.p - a) % self.p);
        Poly::new(v.collect(), self.p)
    }

    pub fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Poly) -> Poly {
        if self.is_zero() || o.is_zero() {
            return Poly::new(vec![], self.p);
        }
        let mut v = vec![0u64; self.c.len() + o.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() {
            for (j, &b) in o.c.iter().enumerate() {
                v[i + j] = (v[i + j] + mul_mod(a, b, self.p)) % self.p;
            }
        }
        Poly::new(v, self.p)
    }

    /// 나눗셈 정리: self = q * d + r, deg r < deg d.
    pub fn divrem(&self, d: &Poly) -> (Poly, Poly) {
        let p = self.p;
        let dd = d.deg().expect("0 으로 나눌 수 없다");
        let inv = pow_mod(d.c[dd], p - 2, p);
        let mut r = self.c.clone();
        let n = r.len().saturating_sub(dd);
        let mut q = vec![0u64; n];
        for k in (0..n).rev() {
            let t = mul_mod(r[k + dd], inv, p);
            q[k] = t;
            for (j, &b) in d.c.iter().enumerate() {
                let s = mul_mod(t, b, p);
                r[k + j] = (r[k + j] + p - s) % p;
            }
        }
        (Poly::new(q, p), Poly::new(r, p))
    }

    /// 최고차 계수를 1 로 맞춘다.
    pub fn monic(&self) -> Poly {
        match self.c.last() {
            None => self.clone(),
            Some(&lc) => {
                let inv = pow_mod(lc, self.p - 2, self.p);
                let v = self.c.iter().map(|&a| mul_mod(a, inv, self.p));
                Poly::new(v.collect(), self.p)
            }
        }
    }

    /// 유클리드 호제법으로 구한 모닉 최대공약수.
    pub fn gcd(&self, o: &Poly) -> Poly {
        let (mut a, mut b) = (self.clone(), o.clone());
        while !b.is_zero() {
            let r = a.divrem(&b).1;
            a = b;
            b = r;
        }
        a.monic()
    }

    /// 호너 법으로 x 에서 값 계산.
    pub fn eval(&self, x: u64) -> u64 {
        self.c
            .iter()
            .rev()
            .fold(0, |acc, &a| (mul_mod(acc, x, self.p) + a) % self.p)
    }

    /// 근의 개수(전수 조사, 작은 p 용).
    pub fn roots(&self) -> Vec<u64> {
        (0..self.p).filter(|&x| self.eval(x) == 0).collect()
    }
}

/// 이데알 (f, g) 는 주 이데알 (gcd(f, g)) 와 같다.
/// h 가 그 이데알에 속하는지 판정.
pub fn in_ideal(h: &Poly, f: &Poly, g: &Poly) -> bool {
    let d = f.gcd(g);
    h.divrem(&d).1.is_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p7(c: &[u64]) -> Poly {
        Poly::new(c.to_vec(), 7)
    }

    #[test]
    fn ring_laws() {
        let a = p7(&[1, 2, 3]);
        let b = p7(&[6, 0, 1, 4]);
        let c = p7(&[2, 5]);
        assert_eq!(a.mul(&b), b.mul(&a));
        let l = a.mul(&b.add(&c));
        let r = a.mul(&b).add(&a.mul(&c));
        assert_eq!(l, r);
        assert!(a.sub(&a).is_zero());
    }

    #[test]
    fn division_theorem() {
        let f = p7(&[3, 1, 4, 1, 5, 2]);
        let d = p7(&[1, 0, 3]);
        let (q, r) = f.divrem(&d);
        assert_eq!(q.mul(&d).add(&r), f);
        assert!(r.deg() < d.deg());
    }

    #[test]
    fn gcd_and_ideal() {
        // f = (x-1)(x-2), g = (x-1)(x-3) mod 7
        let x1 = p7(&[6, 1]);
        let f2 = x1.mul(&p7(&[5, 1]));
        let g = x1.mul(&p7(&[4, 1]));
        assert_eq!(f2.gcd(&g), x1);
        assert!(in_ideal(&x1.mul(&p7(&[3, 3])), &f2, &g));
        assert!(!in_ideal(&p7(&[1]), &f2, &g));
    }

    #[test]
    fn roots_bound() {
        // 체 위의 n 차 다항식은 근이 n 개 이하.
        let f = p7(&[6, 0, 0, 0, 0, 0, 1]); // x^6 - 1
        assert_eq!(f.roots(), vec![1, 2, 3, 4, 5, 6]);
        let g = p7(&[1, 0, 1]); // x^2 + 1: 7 ≡ 3 mod 4
        assert!(g.roots().is_empty());
    }

    #[test]
    fn zn_not_field() {
        // Z_8[x] 에서 x^2 - 1 은 근이 4 개(1,3,5,7).
        let f = Poly::new(vec![7, 0, 1], 8);
        assert_eq!(f.roots(), vec![1, 3, 5, 7]);
    }
}
