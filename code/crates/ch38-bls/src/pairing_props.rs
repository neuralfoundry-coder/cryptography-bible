//! 페어링의 성질을 숫자로 확인한다.
#[cfg(test)]
mod tests {
    use bls12_381::{pairing, G1Affine, G2Affine, Gt, Scalar};
    use group::Curve;

    #[test]
    fn bilinear_and_nondegenerate() {
        let g1 = G1Affine::generator();
        let g2 = G2Affine::generator();
        let a = Scalar::from(6u64);
        let b = Scalar::from(7u64);
        let lhs = pairing(&(g1 * a).to_affine(), &(g2 * b).to_affine());
        // e(aP, bQ) = e(P, Q)^(ab); Gt 는 덧셈 표기라 * 스칼라
        let rhs = pairing(&g1, &g2) * (a * b);
        assert_eq!(lhs, rhs);
        let swap = pairing(&(g1 * b).to_affine(), &(g2 * a).to_affine());
        assert_eq!(lhs, swap);
        assert_ne!(pairing(&g1, &g2), Gt::identity());
    }

    #[test]
    fn order_r_kills_gt() {
        // e(P,Q)^r = 1 : -1 = r - 1 이므로 e^(r-1) * e = 1
        let e = pairing(&G1Affine::generator(), &G2Affine::generator());
        let minus_one = -Scalar::one();
        assert_eq!(e * minus_one + e, Gt::identity());
    }
}
