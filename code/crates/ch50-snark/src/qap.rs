//! R1CS → QAP: 열마다 라그랑주 보간
use crate::field::F;
use crate::poly::Poly;
use crate::r1cs::R1cs;

pub struct Qap {
    /// 변수 j 의 다항식 A_j, B_j, C_j
    pub a: Vec<Poly>,
    pub b: Vec<Poly>,
    pub c: Vec<Poly>,
    /// Z(X) = (X-1)(X-2)…(X-m)
    pub z: Poly,
    pub n_pub: usize,
}

impl Qap {
    /// 제약 i 를 점 X = i+1 에 대응시킨다
    pub fn from_r1cs(r: &R1cs) -> Qap {
        let m = r.cons.len();
        let xs: Vec<F> = (1..=m as u64).map(F::new).collect();
        let col = |sel: fn(&crate::r1cs::Constraint) -> &Vec<F>| {
            (0..r.n_vars)
                .map(|j| {
                    let ys: Vec<F> =
                        r.cons.iter().map(|k| sel(k)[j]).collect();
                    Poly::interpolate(&xs, &ys)
                })
                .collect::<Vec<_>>()
        };
        Qap {
            a: col(|k| &k.a),
            b: col(|k| &k.b),
            c: col(|k| &k.c),
            z: Poly::vanishing(&xs),
            n_pub: r.n_pub,
        }
    }

    /// Σ w_j P_j(X)
    pub fn combine(ps: &[Poly], w: &[F]) -> Poly {
        ps.iter()
            .zip(w)
            .fold(Poly::zero(), |acc, (p, &wj)| acc.add(&p.scale(wj)))
    }

    /// 증명자의 핵심: H = (A·B - C) / Z.
    /// 나머지가 0 이 아니면 증인이 틀린 것이다.
    pub fn quotient(&self, w: &[F]) -> Option<Poly> {
        let a = Self::combine(&self.a, w);
        let b = Self::combine(&self.b, w);
        let c = Self::combine(&self.c, w);
        let p = a.mul(&b).sub(&c);
        let (h, rem) = p.div_rem(&self.z);
        rem.0.is_empty().then_some(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::r1cs::{cubic, cubic_witness};

    #[test]
    fn good_witness_divides() {
        let q = Qap::from_r1cs(&cubic());
        let w = cubic_witness(F::new(3));
        let h = q.quotient(&w).expect("Z 가 나눠야 한다");
        // deg(A·B - C) ≤ 2(m-1) = 6, deg Z = 4 → deg H ≤ 2
        assert!(h.degree().unwrap() <= 2);
    }

    #[test]
    fn bad_witness_does_not_divide() {
        let q = Qap::from_r1cs(&cubic());
        let mut w = cubic_witness(F::new(3));
        w[4] = w[4] + F::ONE;
        assert!(q.quotient(&w).is_none());
    }

    #[test]
    fn column_values_match_r1cs() {
        let r = cubic();
        let q = Qap::from_r1cs(&r);
        // A_x(X) 는 X=1,2,3,4 에서 1,0,1,0
        let ax: Vec<u64> =
            (1..=4).map(|i| q.a[2].eval(F::new(i)).0).collect();
        assert_eq!(ax, vec![1, 0, 1, 0]);
    }
}
