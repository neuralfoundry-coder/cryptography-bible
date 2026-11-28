//! 최소 공개키 크기 BLS 서명(min-pk):
//! 공개키 G1(48B), 서명 G2(96B).
use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{
    pairing, G1Affine, G1Projective, G2Affine, G2Projective, Scalar,
};
use group::Curve;

/// IETF BLS 초안 기본(NUL) 스킴 DST
pub const DST: &[u8] = b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_NUL_";

type Xmd = ExpandMsgXmd<sha2::Sha256>;

pub fn hash_to_g2(msg: &[u8]) -> G2Projective {
    <G2Projective as HashToCurve<Xmd>>::hash_to_curve(msg, DST)
}

pub fn public_key(sk: &Scalar) -> G1Affine {
    (G1Projective::generator() * sk).to_affine()
}

/// σ = sk · H(m)
pub fn sign(sk: &Scalar, msg: &[u8]) -> G2Affine {
    (hash_to_g2(msg) * sk).to_affine()
}

/// e(g1, σ) == e(pk, H(m))
pub fn verify(pk: &G1Affine, msg: &[u8], sig: &G2Affine) -> bool {
    let h = hash_to_g2(msg).to_affine();
    pairing(&G1Affine::generator(), sig) == pairing(pk, &h)
}

/// 서명 집계: 그냥 G2 에서 더한다.
pub fn aggregate(sigs: &[G2Affine]) -> G2Affine {
    sigs.iter()
        .fold(G2Projective::identity(), |acc, s| acc + s)
        .to_affine()
}

/// 서로 다른 메시지의 집계 검증:
/// e(g1, σ) == Π e(pk_i, H(m_i))
pub fn aggregate_verify(
    pks: &[G1Affine],
    msgs: &[&[u8]],
    sig: &G2Affine,
) -> bool {
    let lhs = pairing(&G1Affine::generator(), sig);
    let mut rhs = bls12_381::Gt::identity();
    for (pk, m) in pks.iter().zip(msgs) {
        let h = hash_to_g2(m).to_affine();
        rhs += pairing(pk, &h); // Gt 는 덧셈 표기
    }
    lhs == rhs
}

/// 같은 메시지 다중 서명: 공개키도 더해서 한 번에.
pub fn fast_aggregate_verify(
    pks: &[G1Affine],
    msg: &[u8],
    sig: &G2Affine,
) -> bool {
    let apk = pks
        .iter()
        .fold(G1Projective::identity(), |acc, p| acc + p)
        .to_affine();
    verify(&apk, msg, sig)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sk(n: u64) -> Scalar {
        Scalar::from(n) * Scalar::from(0x1234_5678_9abc_def1u64)
    }

    #[test]
    fn sign_verify() {
        let k = sk(1);
        let pk = public_key(&k);
        let s = sign(&k, b"hello");
        assert!(verify(&pk, b"hello", &s));
        assert!(!verify(&pk, b"hellp", &s));
        // 결정적: 같은 메시지면 같은 서명
        assert_eq!(s, sign(&k, b"hello"));
    }

    #[test]
    fn aggregate_distinct_messages() {
        let keys: Vec<Scalar> = (1..=4).map(sk).collect();
        let pks: Vec<G1Affine> = keys.iter().map(public_key).collect();
        let msgs: [&[u8]; 4] = [b"tx-a", b"tx-b", b"tx-c", b"tx-d"];
        let sigs: Vec<G2Affine> =
            keys.iter().zip(msgs).map(|(k, m)| sign(k, m)).collect();
        let agg = aggregate(&sigs);
        assert!(aggregate_verify(&pks, &msgs, &agg));
        let mut wrong = msgs;
        wrong.swap(0, 1);
        assert!(!aggregate_verify(&pks, &wrong, &agg));
    }

    #[test]
    fn same_message_multisig() {
        let keys: Vec<Scalar> = (10..20).map(sk).collect();
        let pks: Vec<G1Affine> = keys.iter().map(public_key).collect();
        let m = b"block 0xabc";
        let sigs: Vec<G2Affine> = keys.iter().map(|k| sign(k, m)).collect();
        let agg = aggregate(&sigs);
        assert!(fast_aggregate_verify(&pks, m, &agg));
    }

    #[test]
    fn rogue_key_attack() {
        // 앨리스의 공개키 pk_a 를 본 말로리는
        // pk_m = x·g1 - pk_a 를 "자기 키"로 등록한다.
        let pk_a = public_key(&sk(99));
        let x = sk(7);
        let rogue = (G1Projective::generator() * x
            - G1Projective::from(pk_a))
        .to_affine();
        // 집계 키 pk_a + pk_m = x·g1 이므로
        // 말로리 혼자 x 로 "둘의 공동 서명"을 만든다.
        let m = b"Alice and Mallory agree";
        let forged = sign(&x, m);
        assert!(fast_aggregate_verify(&[pk_a, rogue], m, &forged));
    }
}
