//! R1CS: 각 제약은 <a,w> · <b,w> = <c,w>
use crate::field::F;

/// 제약 하나: 세 개의 계수 벡터
#[derive(Clone, Debug)]
pub struct Constraint {
    pub a: Vec<F>,
    pub b: Vec<F>,
    pub c: Vec<F>,
}

#[derive(Clone, Debug)]
pub struct R1cs {
    /// 변수 개수 n. w[0] 은 항상 1
    pub n_vars: usize,
    /// 공개 변수 개수(상수 1 포함): w[0..n_pub]
    pub n_pub: usize,
    pub cons: Vec<Constraint>,
}

pub fn dot(v: &[F], w: &[F]) -> F {
    v.iter().zip(w).fold(F::ZERO, |s, (&a, &b)| s + a * b)
}

impl R1cs {
    /// 만족하지 않는 첫 제약의 번호를 돌려준다
    pub fn check(&self, w: &[F]) -> Result<(), usize> {
        assert_eq!(w.len(), self.n_vars);
        if w[0] != F::ONE {
            return Err(usize::MAX);
        }
        for (i, k) in self.cons.iter().enumerate() {
            if dot(&k.a, w) * dot(&k.b, w) != dot(&k.c, w) {
                return Err(i);
            }
        }
        Ok(())
    }
}

/// 예제 회로 x^3 + x + 5 = out 의 R1CS.
/// 변수: [1, out, x, s1, y, s2], 공개는 1 과 out.
///   s1 = x · x
///   y  = s1 · x
///   s2 = (y + x) · 1
///   out = (s2 + 5) · 1
pub fn cubic() -> R1cs {
    let v = |a: [i64; 6]| a.iter().map(|&x| F::from_i64(x)).collect();
    let k = |a, b, c| Constraint {
        a: v(a),
        b: v(b),
        c: v(c),
    };
    R1cs {
        n_vars: 6,
        n_pub: 2,
        cons: vec![
            k([0, 0, 1, 0, 0, 0], [0, 0, 1, 0, 0, 0], [0, 0, 0, 1, 0, 0]),
            k([0, 0, 0, 1, 0, 0], [0, 0, 1, 0, 0, 0], [0, 0, 0, 0, 1, 0]),
            k([0, 0, 1, 0, 1, 0], [1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 1]),
            k([5, 0, 0, 0, 0, 1], [1, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0]),
        ],
    }
}

/// 비밀 x 로 전체 증인(witness) 벡터를 계산
pub fn cubic_witness(x: F) -> Vec<F> {
    let s1 = x * x;
    let y = s1 * x;
    let s2 = y + x;
    let out = s2 + F::new(5);
    vec![F::ONE, out, x, s1, y, s2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x3_satisfies() {
        let w = cubic_witness(F::new(3));
        assert_eq!(w[1], F::new(35));
        assert_eq!(cubic().check(&w), Ok(()));
    }

    #[test]
    fn tampered_witness_fails() {
        let mut w = cubic_witness(F::new(3));
        w[3] = F::new(10); // s1 을 속인다
        assert_eq!(cubic().check(&w), Err(0));
    }
}
