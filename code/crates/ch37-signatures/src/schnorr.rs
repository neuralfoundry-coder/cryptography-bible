//! 학습용 슈노르 서명(P-256 위).
//! R = kG, e = H(R || Q || m), s = k + e d
//! 검증: sG == R + eQ
use crate::ecdsa_toy::hash_to_scalar;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{ProjectivePoint, Scalar};

fn challenge(
    r: &ProjectivePoint,
    q: &ProjectivePoint,
    msg: &[u8],
) -> Scalar {
    let mut buf = Vec::new();
    buf.extend_from_slice(r.to_encoded_point(true).as_bytes());
    buf.extend_from_slice(q.to_encoded_point(true).as_bytes());
    buf.extend_from_slice(msg);
    hash_to_scalar(&buf)
}

pub fn sign(
    d: &Scalar,
    k: &Scalar,
    msg: &[u8],
) -> (ProjectivePoint, Scalar) {
    let q = ProjectivePoint::GENERATOR * d;
    let r = ProjectivePoint::GENERATOR * k;
    let e = challenge(&r, &q, msg);
    (r, *k + e * d)
}

pub fn verify(
    q: &ProjectivePoint,
    msg: &[u8],
    sig: &(ProjectivePoint, Scalar),
) -> bool {
    let (r, s) = sig;
    let e = challenge(r, q, msg);
    ProjectivePoint::GENERATOR * s == *r + *q * e
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schnorr_roundtrip_and_reuse() {
        let d = Scalar::from(123_456_789u64);
        let q = ProjectivePoint::GENERATOR * d;
        let k = Scalar::from(42u64);
        let s1 = sign(&d, &k, b"m1");
        assert!(verify(&q, b"m1", &s1));
        assert!(!verify(&q, b"m2", &s1));

        // 슈노르도 논스 재사용에 똑같이 취약하다:
        // d = (s1 - s2) / (e1 - e2)
        let s2 = sign(&d, &k, b"m2");
        let e1 = challenge(&s1.0, &q, b"m1");
        let e2 = challenge(&s2.0, &q, b"m2");
        let inv = (e1 - e2).invert().unwrap();
        assert_eq!((s1.1 - s2.1) * inv, d);
    }
}
