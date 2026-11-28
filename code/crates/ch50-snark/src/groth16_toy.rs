//! 장난감 Groth16: "지수 속" 값을 F_p 원소로 그대로
//! 들고 다닌다. 실제로는 [v]_1 = v·G1, [v]_2 = v·G2 이고
//! 검증의 곱셈은 페어링 e([a]_1,[b]_2) 가 대신한다.
//! 여기서는 숨김이 없으므로 구조 학습용일 뿐이다.
use crate::field::F;
use crate::poly::Poly;
use crate::qap::Qap;
use rand::Rng;

/// 증명 키: 실제로는 모두 군 원소다
pub struct ProvingKey {
    pub alpha: F,
    pub beta: F,
    pub delta: F,
    /// A_j(τ), B_j(τ)
    pub a_query: Vec<F>,
    pub b_query: Vec<F>,
    /// 비밀 변수 j: (βA_j + αB_j + C_j)(τ) / δ
    pub l_query: Vec<F>,
    /// τ^i · Z(τ) / δ
    pub h_query: Vec<F>,
}

/// 검증 키
pub struct VerifyingKey {
    pub alpha_beta: F, // 실제로는 e(α,β) ∈ G_T
    pub gamma: F,
    pub delta: F,
    /// 공개 변수 j: (βA_j + αB_j + C_j)(τ) / γ
    pub ic: Vec<F>,
}

pub struct Proof {
    pub a: F, // G1
    pub b: F, // G2
    pub c: F, // G1
}

/// 신뢰 설정: 독성 폐기물(τ, α, β, γ, δ)은 버려야 한다
pub fn setup<R: Rng>(rng: &mut R, q: &Qap) -> (ProvingKey, VerifyingKey) {
    let mut nz = || loop {
        let v = F::random(rng);
        if v != F::ZERO {
            break v;
        }
    };
    let (tau, alpha, beta) = (nz(), nz(), nz());
    let (gamma, delta) = (nz(), nz());
    let n = q.a.len();
    let at: Vec<F> = q.a.iter().map(|p| p.eval(tau)).collect();
    let bt: Vec<F> = q.b.iter().map(|p| p.eval(tau)).collect();
    let ct: Vec<F> = q.c.iter().map(|p| p.eval(tau)).collect();
    let lin = |j: usize| beta * at[j] + alpha * bt[j] + ct[j];
    let (gi, di) = (gamma.inv(), delta.inv());
    let ic = (0..q.n_pub).map(|j| lin(j) * gi).collect();
    let l_query = (q.n_pub..n).map(|j| lin(j) * di).collect();
    let zt = q.z.eval(tau);
    let deg_h = q.z.degree().unwrap() - 1;
    let h_query = (0..deg_h).map(|i| tau.pow(i as u64) * zt * di).collect();
    let pk = ProvingKey {
        alpha,
        beta,
        delta,
        a_query: at,
        b_query: bt,
        l_query,
        h_query,
    };
    let vk = VerifyingKey {
        alpha_beta: alpha * beta,
        gamma,
        delta,
        ic,
    };
    (pk, vk)
}

fn lc(v: &[F], w: &[F]) -> F {
    crate::r1cs::dot(v, w)
}

/// 증명 생성: 키의 원소들의 선형 결합만 쓴다
pub fn prove<R: Rng>(
    rng: &mut R,
    pk: &ProvingKey,
    q: &Qap,
    w: &[F],
) -> Option<Proof> {
    let h: Poly = q.quotient(w)?;
    let (r, s) = (F::random(rng), F::random(rng));
    let a = pk.alpha + lc(&pk.a_query, w) + r * pk.delta;
    let b = pk.beta + lc(&pk.b_query, w) + s * pk.delta;
    let priv_w = &w[q.n_pub..];
    let hz = lc(&pk.h_query, &h.0);
    let c = lc(&pk.l_query, priv_w) + hz + s * a + r * b - r * s * pk.delta;
    Some(Proof { a, b, c })
}

/// 검증: e(A,B) = e(α,β) · e(IC,γ) · e(C,δ)
pub fn verify(vk: &VerifyingKey, public: &[F], pf: &Proof) -> bool {
    let ic = lc(&vk.ic, public);
    pf.a * pf.b == vk.alpha_beta + ic * vk.gamma + pf.c * vk.delta
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::r1cs::{cubic, cubic_witness};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn toy_groth16_accepts_and_rejects() {
        let mut rng = StdRng::seed_from_u64(50);
        let q = Qap::from_r1cs(&cubic());
        let (pk, vk) = setup(&mut rng, &q);
        let w = cubic_witness(F::new(3));
        let pf = prove(&mut rng, &pk, &q, &w).unwrap();
        assert!(verify(&vk, &w[..2], &pf));
        // 공개 출력을 36 으로 바꾸면 거부
        let fake = [F::ONE, F::new(36)];
        assert!(!verify(&vk, &fake, &pf));
    }

    #[test]
    fn invalid_witness_cannot_prove() {
        let mut rng = StdRng::seed_from_u64(51);
        let q = Qap::from_r1cs(&cubic());
        let (pk, _) = setup(&mut rng, &q);
        let mut w = cubic_witness(F::new(3));
        w[1] = F::new(36);
        assert!(prove(&mut rng, &pk, &q, &w).is_none());
    }

    #[test]
    fn proofs_are_rerandomized() {
        let mut rng = StdRng::seed_from_u64(52);
        let q = Qap::from_r1cs(&cubic());
        let (pk, vk) = setup(&mut rng, &q);
        let w = cubic_witness(F::new(3));
        let p1 = prove(&mut rng, &pk, &q, &w).unwrap();
        let p2 = prove(&mut rng, &pk, &q, &w).unwrap();
        assert_ne!(p1.a, p2.a);
        assert!(verify(&vk, &w[..2], &p2));
    }
}
