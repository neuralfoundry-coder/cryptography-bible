//! 보네–프랭클린 IBE (BasicIdent, 학습용).
//! 마스터 공개키 P = s·g1 (G1), 신원 Q = H1(id) (G2),
//! 신원 비밀키 d = s·Q (G2).
use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{
    pairing, G1Affine, G1Projective, G2Affine, G2Projective, Gt, Scalar,
};
use group::Curve;
use sha2::{Digest, Sha256};

const DST: &[u8] = b"BOOK-CH57-IBE-BF_XMD:SHA-256_SSWU_RO_";

pub struct MasterKey {
    s: Scalar,
}

pub struct Params {
    pub p_pub: G1Affine,
}

pub struct IdKey {
    pub d: G2Affine,
}

pub struct Ciphertext {
    pub u: G1Affine,
    pub v: Vec<u8>,
}

/// H1: 신원 문자열 -> G2 점
pub fn h1(id: &str) -> G2Projective {
    type X = ExpandMsgXmd<Sha256>;
    <G2Projective as HashToCurve<X>>::hash_to_curve(id.as_bytes(), DST)
}

/// H2: Gt 원소 -> 길이 n 의 키 스트림.
/// bls12_381 의 Gt 는 직렬화 API 가 없어 Debug 문자열을
/// 정규 인코딩 대용으로 쓴다(학습용 한정).
pub fn h2(g: &Gt, n: usize) -> Vec<u8> {
    let enc = format!("{:?}", g);
    let mut out = Vec::new();
    let mut ctr = 0u32;
    while out.len() < n {
        let mut h = Sha256::new();
        h.update(b"H2");
        h.update(ctr.to_be_bytes());
        h.update(enc.as_bytes());
        out.extend_from_slice(&h.finalize());
        ctr += 1;
    }
    out.truncate(n);
    out
}

/// Setup: 신뢰 기관(PKG)이 마스터 비밀 s 를 고른다.
pub fn setup(s: Scalar) -> (MasterKey, Params) {
    let p_pub = (G1Projective::generator() * s).to_affine();
    (MasterKey { s }, Params { p_pub })
}

/// Extract: d_id = s · H1(id)
pub fn extract(mk: &MasterKey, id: &str) -> IdKey {
    IdKey {
        d: (h1(id) * mk.s).to_affine(),
    }
}

/// Encrypt: U = r·g1, V = M xor H2(e(P, Q_id)^r)
pub fn encrypt(pp: &Params, id: &str, msg: &[u8], r: Scalar) -> Ciphertext {
    let q = h1(id).to_affine();
    let g_id = pairing(&pp.p_pub, &q) * r; // Gt 는 덧셈 표기
    let u = (G1Projective::generator() * r).to_affine();
    let ks = h2(&g_id, msg.len());
    let v = msg.iter().zip(ks).map(|(m, k)| m ^ k).collect();
    Ciphertext { u, v }
}

/// Decrypt: e(U, d_id) = e(g1, Q)^{rs} = e(P, Q)^r
pub fn decrypt(sk: &IdKey, ct: &Ciphertext) -> Vec<u8> {
    let g = pairing(&ct.u, &sk.d);
    let ks = h2(&g, ct.v.len());
    ct.v.iter().zip(ks).map(|(c, k)| c ^ k).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ff::Field;
    use rand_core::OsRng;

    #[test]
    fn roundtrip() {
        let (mk, pp) = setup(Scalar::random(OsRng));
        let id = "alice@example.com";
        let m = b"meet at noon";
        let ct = encrypt(&pp, id, m, Scalar::random(OsRng));
        let sk = extract(&mk, id);
        assert_eq!(decrypt(&sk, &ct), m.to_vec());
    }

    #[test]
    fn wrong_identity_fails() {
        let (mk, pp) = setup(Scalar::from(12345u64));
        let ct = encrypt(&pp, "alice", b"secret!!", Scalar::from(7u64));
        let bob = extract(&mk, "bob");
        assert_ne!(decrypt(&bob, &ct), b"secret!!".to_vec());
    }

    #[test]
    fn key_is_bls_signature_on_id() {
        // d_id 는 신원에 대한 BLS 서명이다:
        // e(g1, d) == e(P, H1(id))
        let (mk, pp) = setup(Scalar::from(99u64));
        let sk = extract(&mk, "carol");
        let q = h1("carol").to_affine();
        let lhs = pairing(&G1Affine::generator(), &sk.d);
        assert_eq!(lhs, pairing(&pp.p_pub, &q));
    }
}
