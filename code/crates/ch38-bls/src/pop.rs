//! 소유 증명(PoP)과 다중 밀러 루프 검증.
use crate::bls::{hash_to_g2, public_key};
use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{
    multi_miller_loop, G1Affine, G1Projective, G2Affine, G2Prepared,
    G2Projective, Gt, Scalar,
};
use group::Curve;

pub const POP_DST: &[u8] = b"BLS_POP_BLS12381G2_XMD:SHA-256_SSWU_RO_POP_";

type Xmd = ExpandMsgXmd<sha2::Sha256>;

fn hash_pop(pk: &G1Affine) -> G2Projective {
    let bytes = pk.to_compressed();
    <G2Projective as HashToCurve<Xmd>>::hash_to_curve(bytes, POP_DST)
}

/// PoP = sk · H'(pk)  (서명과 다른 DST)
pub fn prove(sk: &Scalar) -> G2Affine {
    (hash_pop(&public_key(sk)) * sk).to_affine()
}

/// e(-g1, s) · e(pk, h) == 1 을 밀러 루프 한 번,
/// 최종 지수승 한 번으로 확인한다.
pub fn check_pair(pk: &G1Affine, h: &G2Affine, s: &G2Affine) -> bool {
    let neg_g1 = -G1Affine::generator();
    let terms = [
        (&neg_g1, &G2Prepared::from(*s)),
        (pk, &G2Prepared::from(*h)),
    ];
    multi_miller_loop(&terms).final_exponentiation() == Gt::identity()
}

pub fn verify_pop(pk: &G1Affine, pop: &G2Affine) -> bool {
    !bool::from(pk.is_identity())
        && check_pair(pk, &hash_pop(pk).to_affine(), pop)
}

/// PoP 를 모두 확인한 뒤에만 빠른 집계 검증을 한다.
pub fn safe_fast_verify(
    keys: &[(G1Affine, G2Affine)],
    msg: &[u8],
    sig: &G2Affine,
) -> bool {
    if keys.iter().any(|(pk, pop)| !verify_pop(pk, pop)) {
        return false;
    }
    let apk = keys
        .iter()
        .fold(G1Projective::identity(), |a, (pk, _)| a + pk)
        .to_affine();
    check_pair(&apk, &hash_to_g2(msg).to_affine(), sig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bls::{aggregate, sign};

    #[test]
    fn honest_signers_pass() {
        let sks = [Scalar::from(3u64), Scalar::from(5u64)];
        let keys: Vec<_> =
            sks.iter().map(|k| (public_key(k), prove(k))).collect();
        let m = b"slot 42";
        let agg = aggregate(&[sign(&sks[0], m), sign(&sks[1], m)]);
        assert!(safe_fast_verify(&keys, m, &agg));
    }

    #[test]
    fn rogue_key_is_rejected() {
        let alice = Scalar::from(99u64);
        let pk_a = public_key(&alice);
        let x = Scalar::from(7u64);
        let rogue = (G1Projective::generator() * x
            - G1Projective::from(pk_a))
        .to_affine();
        // 말로리는 rogue 의 비밀키를 모르므로
        // 자기 x 로 만든 가짜 PoP 를 낼 수밖에 없다.
        let fake_pop = (hash_pop(&rogue) * x).to_affine();
        let keys = [(pk_a, prove(&alice)), (rogue, fake_pop)];
        let m = b"Alice and Mallory agree";
        assert!(!safe_fast_verify(&keys, m, &sign(&x, m)));
    }
}
