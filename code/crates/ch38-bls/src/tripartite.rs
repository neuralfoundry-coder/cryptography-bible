//! 주(Joux)의 3자 키 합의를 유형 3 페어링으로.
//! 각자 a·g1 과 a·g2 를 모두 공개한다.
#[cfg(test)]
mod tests {
    use bls12_381::{pairing, G1Affine, G2Affine, Scalar};
    use group::Curve;

    #[test]
    fn one_round_three_party() {
        let (g1, g2) = (G1Affine::generator(), G2Affine::generator());
        let (a, b, c) = (
            Scalar::from(11u64),
            Scalar::from(13u64),
            Scalar::from(17u64),
        );
        let (b1, c2) = ((g1 * b).to_affine(), (g2 * c).to_affine());
        let (a1, c2b) = ((g1 * a).to_affine(), (g2 * c).to_affine());
        let (a1c, b2) = ((g1 * a).to_affine(), (g2 * b).to_affine());
        let k_alice = pairing(&b1, &c2) * a; // e(bP, cQ)^a
        let k_bob = pairing(&a1, &c2b) * b; // e(aP, cQ)^b
        let k_carol = pairing(&a1c, &b2) * c; // e(aP, bQ)^c
        assert_eq!(k_alice, k_bob);
        assert_eq!(k_bob, k_carol);
    }
}
