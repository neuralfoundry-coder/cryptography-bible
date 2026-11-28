//! PLONK 산술화의 두 기둥: 게이트 식과 순열 대곱.
use crate::field::F;

/// 한 행의 선택자 q_L, q_R, q_O, q_M, q_C.
#[derive(Clone, Copy)]
pub struct Gate {
    pub ql: F,
    pub qr: F,
    pub qo: F,
    pub qm: F,
    pub qc: F,
}

impl Gate {
    pub fn add() -> Gate {
        let (o, z) = (F::ONE, F::ZERO);
        Gate {
            ql: o,
            qr: o,
            qo: o.neg(),
            qm: z,
            qc: z,
        }
    }
    pub fn mul() -> Gate {
        let (o, z) = (F::ONE, F::ZERO);
        Gate {
            ql: z,
            qr: z,
            qo: o.neg(),
            qm: o,
            qc: z,
        }
    }
    /// q_L a + q_R b + q_O c + q_M ab + q_C = 0 ?
    pub fn holds(&self, a: F, b: F, c: F) -> bool {
        let v = self
            .ql
            .mul(a)
            .add(self.qr.mul(b))
            .add(self.qo.mul(c))
            .add(self.qm.mul(a.mul(b)))
            .add(self.qc);
        v == F::ZERO
    }
}

/// 복사 제약 검사: 값 벡터 w 와 순열 sigma 에 대해
/// Z = prod (w_i + beta*i + gamma)/(w_i + beta*s(i) + gamma)
/// 가 1 이면 w_i == w_sigma(i) (높은 확률로).
pub fn grand_product(w: &[F], sigma: &[usize], beta: F, gamma: F) -> F {
    let mut z = F::ONE;
    for i in 0..w.len() {
        let id = F::new(i as u64);
        let sg = F::new(sigma[i] as u64);
        let num = w[i].add(beta.mul(id)).add(gamma);
        let den = w[i].add(beta.mul(sg)).add(gamma);
        z = z.mul(num).mul(den.inv());
    }
    z
}
