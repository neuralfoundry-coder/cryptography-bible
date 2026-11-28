//! F_p 위 다항식. 계수는 낮은 차수부터 저장한다.
use crate::field::F;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly(pub Vec<F>);

impl Poly {
    pub fn zero() -> Poly {
        Poly(vec![])
    }

    /// 끝의 0 계수를 지워 표준형으로
    pub fn trim(mut self) -> Poly {
        while self.0.last() == Some(&F::ZERO) {
            self.0.pop();
        }
        self
    }

    pub fn degree(&self) -> Option<usize> {
        let t = self.clone().trim();
        t.0.len().checked_sub(1)
    }

    /// 호너 방법으로 값 계산
    pub fn eval(&self, x: F) -> F {
        self.0.iter().rev().fold(F::ZERO, |acc, &c| acc * x + c)
    }

    pub fn add(&self, o: &Poly) -> Poly {
        let n = self.0.len().max(o.0.len());
        let g = |p: &Poly, i| p.0.get(i).copied().unwrap_or_default();
        Poly((0..n).map(|i| g(self, i) + g(o, i)).collect()).trim()
    }

    pub fn scale(&self, k: F) -> Poly {
        Poly(self.0.iter().map(|&c| c * k).collect()).trim()
    }

    pub fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.scale(-F::ONE))
    }

    pub fn mul(&self, o: &Poly) -> Poly {
        if self.0.is_empty() || o.0.is_empty() {
            return Poly::zero();
        }
        let mut r = vec![F::ZERO; self.0.len() + o.0.len() - 1];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in o.0.iter().enumerate() {
                r[i + j] = r[i + j] + a * b;
            }
        }
        Poly(r).trim()
    }

    /// 긴 나눗셈: (몫, 나머지)
    pub fn div_rem(&self, d: &Poly) -> (Poly, Poly) {
        let d = d.clone().trim();
        let dd = d.degree().expect("0 으로 나눌 수 없다");
        let lead_inv = d.0[dd].inv();
        let mut r = self.clone().trim();
        let n = r.0.len().saturating_sub(dd);
        let mut q = vec![F::ZERO; n];
        while let Some(rd) = r.degree() {
            if rd < dd {
                break;
            }
            let k = r.0[rd] * lead_inv;
            q[rd - dd] = k;
            for (i, &c) in d.0.iter().enumerate() {
                let j = rd - dd + i;
                r.0[j] = r.0[j] - k * c;
            }
            r = r.trim();
        }
        (Poly(q).trim(), r)
    }

    /// 라그랑주 보간: 점 (xs[i], ys[i]) 를 지나는
    /// 차수 < n 인 유일한 다항식
    pub fn interpolate(xs: &[F], ys: &[F]) -> Poly {
        let mut acc = Poly::zero();
        for (i, (&xi, &yi)) in xs.iter().zip(ys).enumerate() {
            let mut li = Poly(vec![F::ONE]);
            let mut den = F::ONE;
            for (j, &xj) in xs.iter().enumerate() {
                if i != j {
                    li = li.mul(&Poly(vec![-xj, F::ONE]));
                    den = den * (xi - xj);
                }
            }
            acc = acc.add(&li.scale(yi * den.inv()));
        }
        acc
    }

    /// 소거 다항식 Z(X) = (X - x_1)…(X - x_m)
    pub fn vanishing(xs: &[F]) -> Poly {
        xs.iter().fold(Poly(vec![F::ONE]), |acc, &x| {
            acc.mul(&Poly(vec![-x, F::ONE]))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(v: i64) -> F {
        F::from_i64(v)
    }

    #[test]
    fn interpolation_hits_points() {
        let xs = [f(1), f(2), f(3), f(4)];
        let ys = [f(0), f(-1), f(5), f(9)];
        let p = Poly::interpolate(&xs, &ys);
        for (x, y) in xs.iter().zip(ys) {
            assert_eq!(p.eval(*x), y);
        }
        assert!(p.degree().unwrap() <= 3);
    }

    #[test]
    fn division_roundtrip() {
        let a = Poly(vec![f(5), f(-3), f(0), f(2), f(7)]);
        let b = Poly(vec![f(1), f(1), f(1)]);
        let (q, r) = a.div_rem(&b);
        assert_eq!(q.mul(&b).add(&r), a);
        assert!(r.degree().unwrap_or(0) < 2);
    }
}
