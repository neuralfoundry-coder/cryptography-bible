//! 52장: FRI 저차 검사의 학습용 구현.
//! Goldilocks 체 + SHA-256 머클 트리 + 피아트–샤미르.
pub mod field;
pub mod fri;
pub mod merkle;
pub mod transcript;

#[cfg(test)]
mod tests {
    use crate::field::{evaluate_on_domain, F};
    use crate::fri::*;
    use crate::merkle::{verify_path, Tree};

    fn params() -> Params {
        Params {
            degree_bound: 16,
            blowup: 4,
            num_queries: 20,
        }
    }

    fn low_degree_evals() -> Vec<F> {
        let c: Vec<F> = (1..=16).map(|i| F::new(i * 1000 + 7)).collect();
        evaluate_on_domain(&c, 64)
    }

    #[test]
    fn merkle_paths() {
        let v: Vec<F> = (0..8).map(F::new).collect();
        let t = Tree::new(&v);
        for i in 0..8 {
            assert!(verify_path(&t.root(), i, v[i], &t.path(i)));
        }
        assert!(!verify_path(&t.root(), 3, F::new(99), &t.path(3)));
    }

    #[test]
    fn fold_halves_degree() {
        // 차수 < 4 를 크기 8 에서 접으면 차수 < 2 (크기 4)
        let c = [3, 1, 4, 1].map(F::new);
        let e = evaluate_on_domain(&c, 8);
        let beta = F::new(5);
        let f = fold(&e, F::root_of_unity(8), beta);
        // 기대: f'(y) = (3 + 4y) + beta(1 + 1y)
        let want = [F::new(3).add(beta), F::new(4).add(beta)];
        assert_eq!(f, evaluate_on_domain(&want, 4));
    }

    #[test]
    fn honest_proof_accepts() {
        let p = params();
        let proof = prove(&p, &low_degree_evals());
        assert!(verify(&p, &proof));
    }

    #[test]
    fn high_degree_rejected() {
        let p = params();
        // 차수 63 짜리(64개 계수) 다항식은 d=16 을 어긴다
        let c: Vec<F> = (0..64).map(|i| F::new(i * i + 1)).collect();
        let proof = prove(&p, &evaluate_on_domain(&c, 64));
        assert!(!verify(&p, &proof));
    }

    #[test]
    fn tampered_value_rejected() {
        let p = params();
        let mut proof = prove(&p, &low_degree_evals());
        proof.queries[0][1].v = proof.queries[0][1].v.add(F::ONE);
        assert!(!verify(&p, &proof));
    }
}
