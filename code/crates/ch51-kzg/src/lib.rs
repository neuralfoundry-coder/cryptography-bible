//! 51장: KZG 다항식 커밋먼트와 PLONK 핵심 검사의
//! 학습용 구현 (작은 소수체, 장난감 "페어링").
pub mod field;
pub mod kzg;
pub mod plonk;
pub mod poly;

#[cfg(test)]
mod tests {
    use crate::field::F;
    use crate::kzg::*;
    use crate::plonk::*;
    use crate::poly::Poly;

    fn srs() -> Srs {
        setup(F::new(123_456_789), 16)
    }

    #[test]
    fn root_of_unity_order() {
        let w = F::root_of_unity(8);
        assert_eq!(w.pow(8), F::ONE);
        assert_ne!(w.pow(4), F::ONE);
    }

    #[test]
    fn quotient_is_exact() {
        let p = Poly::from_u64(&[5, 0, 3, 1]);
        let z = F::new(10);
        let (q, r) = p.div_linear(z);
        assert_eq!(r, p.eval(z));
        let back = q.mul(&Poly(vec![z.neg(), F::ONE]));
        assert_eq!(back.add(&Poly(vec![r])), p);
    }

    #[test]
    fn kzg_open_verify() {
        let s = srs();
        let p = Poly::from_u64(&[1, 2, 3, 4, 5]);
        let c = commit(&s, &p);
        let z = F::new(77);
        let (y, pi) = open(&s, &p, z);
        assert_eq!(y, p.eval(z));
        assert!(verify(&s, c, z, y, pi));
        // 틀린 값은 거부된다.
        assert!(!verify(&s, c, z, y.add(F::ONE), pi));
    }

    #[test]
    fn kzg_batch() {
        let s = srs();
        let ps = [Poly::from_u64(&[1, 1]), Poly::from_u64(&[2, 0, 9])];
        let cs: Vec<F> = ps.iter().map(|p| commit(&s, p)).collect();
        let z = F::new(5);
        let ys: Vec<F> = ps.iter().map(|p| p.eval(z)).collect();
        let g = F::new(31337);
        let pi = batch_open(&s, &ps, z, g);
        assert!(batch_verify(&s, &cs, &ys, z, g, pi));
    }

    #[test]
    fn interpolate_roundtrip() {
        let w = F::root_of_unity(4);
        let xs: Vec<F> = (0..4).map(|i| w.pow(i)).collect();
        let ys: Vec<F> = [3, 1, 4, 1].iter().map(|&v| F::new(v)).collect();
        let p = Poly::interpolate(&xs, &ys);
        for i in 0..4 {
            assert_eq!(p.eval(xs[i]), ys[i]);
        }
    }

    #[test]
    fn plonk_gates_and_copy() {
        // 회로: x=3, t = x*x, y = t + x  (y = 12)
        let f = |v| F::new(v);
        assert!(Gate::mul().holds(f(3), f(3), f(9)));
        assert!(Gate::add().holds(f(9), f(3), f(12)));
        assert!(!Gate::add().holds(f(9), f(3), f(13)));
        // 배선: [a0,a1,b0,b1,c0,c1] = [3,9,3,3,9,12]
        // a0=b0=b1 (x), c0=a1 (t)
        let w = [3, 9, 3, 3, 9, 12].map(f);
        let sigma = [2, 4, 3, 0, 1, 5];
        let (b, g) = (f(1111), f(2222));
        assert_eq!(grand_product(&w, &sigma, b, g), F::ONE);
        let bad = [3, 9, 3, 4, 9, 12].map(f);
        assert_ne!(grand_product(&bad, &sigma, b, g), F::ONE);
    }
}
