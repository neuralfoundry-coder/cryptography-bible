//! 계수 표현 다항식: c[0] + c[1] X + ...
use crate::field::F;

#[derive(Clone, Debug, PartialEq)]
pub struct Poly(pub Vec<F>);

impl Poly {
    pub fn from_u64(v: &[u64]) -> Poly {
        Poly(v.iter().map(|&x| F::new(x)).collect()).trim()
    }
    fn trim(mut self) -> Poly {
        while self.0.last() == Some(&F::ZERO) {
            self.0.pop();
        }
        self
    }
    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }
    /// 호너 방법으로 p(x) 계산.
    pub fn eval(&self, x: F) -> F {
        self.0
            .iter()
            .rev()
            .fold(F::ZERO, |acc, &c| acc.mul(x).add(c))
    }
    pub fn add(&self, o: &Poly) -> Poly {
        let n = self.0.len().max(o.0.len());
        let g = |p: &Poly, i| p.0.get(i).copied().unwrap_or(F::ZERO);
        Poly((0..n).map(|i| g(self, i).add(g(o, i))).collect()).trim()
    }
    pub fn scale(&self, k: F) -> Poly {
        Poly(self.0.iter().map(|c| c.mul(k)).collect()).trim()
    }
    pub fn mul(&self, o: &Poly) -> Poly {
        if self.0.is_empty() || o.0.is_empty() {
            return Poly(vec![]);
        }
        let mut r = vec![F::ZERO; self.0.len() + o.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in o.0.iter().enumerate() {
                r[i + j] = r[i + j].add(a.mul(*b));
            }
        }
        Poly(r).trim()
    }
    /// (p(X) - p(z)) / (X - z) 를 합성 나눗셈으로 구한다.
    /// 나머지(= p(z))도 함께 돌려준다.
    pub fn div_linear(&self, z: F) -> (Poly, F) {
        if self.0.is_empty() {
            return (Poly(vec![]), F::ZERO);
        }
        let n = self.0.len();
        let mut q = vec![F::ZERO; n - 1];
        let mut acc = F::ZERO;
        for i in (0..n).rev() {
            acc = acc.mul(z).add(self.0[i]);
            if i > 0 {
                q[i - 1] = acc;
            }
        }
        (Poly(q).trim(), acc)
    }
    /// 점 (x_i, y_i) 를 지나는 라그랑주 보간.
    pub fn interpolate(xs: &[F], ys: &[F]) -> Poly {
        let mut res = Poly(vec![]);
        for i in 0..xs.len() {
            let mut li = Poly(vec![F::ONE]);
            let mut den = F::ONE;
            for j in 0..xs.len() {
                if i != j {
                    li = li.mul(&Poly(vec![xs[j].neg(), F::ONE]));
                    den = den.mul(xs[i].sub(xs[j]));
                }
            }
            res = res.add(&li.scale(ys[i].mul(den.inv())));
        }
        res
    }
}
