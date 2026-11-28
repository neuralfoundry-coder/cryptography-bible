//! 같은 k 로 서명한 두 서명에서 개인키 d 를 복구한다.
//! s1 - s2 = k^-1 (z1 - z2)  =>  k = (z1 - z2)/(s1 - s2)
//! d = (s1 k - z1) / r
use crate::ecdsa_toy::hash_to_scalar;
use p256::Scalar;

pub struct Recovered {
    pub k: Scalar,
    pub d: Scalar,
}

pub fn recover(
    m1: &[u8],
    sig1: (Scalar, Scalar),
    m2: &[u8],
    sig2: (Scalar, Scalar),
) -> Option<Recovered> {
    let (r1, s1) = sig1;
    let (r2, s2) = sig2;
    if r1 != r2 {
        return None; // 논스가 다르면 r 도 다르다
    }
    let (z1, z2) = (hash_to_scalar(m1), hash_to_scalar(m2));
    let ds = Option::<Scalar>::from((s1 - s2).invert())?;
    let k = (z1 - z2) * ds;
    let r_inv = Option::<Scalar>::from(r1.invert())?;
    let d = (s1 * k - z1) * r_inv;
    Some(Recovered { k, d })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecdsa_toy::{sign_with_k, verify};
    use p256::ecdsa::signature::Verifier;
    use p256::ecdsa::{Signature, VerifyingKey};
    use p256::elliptic_curve::PrimeField;
    use p256::ProjectivePoint;

    fn scalar(n: u64) -> Scalar {
        Scalar::from(n) * Scalar::from(0x9e37_79b9_7f4a_7c15u64)
    }

    #[test]
    fn ps3_style_key_recovery() {
        let d = scalar(31337); // 피해자의 비밀키
        let q = ProjectivePoint::GENERATOR * d;
        let k = scalar(4); // "무작위로 고른" 고정 논스
        let m1 = b"firmware v3.55";
        let m2 = b"homebrew loader";
        let sig1 = sign_with_k(&d, &k, m1);
        let sig2 = sign_with_k(&d, &k, m2);
        assert!(verify(&q, m1, &sig1.0, &sig1.1));
        assert!(verify(&q, m2, &sig2.0, &sig2.1));
        assert_eq!(sig1.0, sig2.0); // 같은 r: 재사용의 흔적

        let rec = recover(m1, sig1, m2, sig2).unwrap();
        assert_eq!(rec.k, k);
        assert_eq!(rec.d, d);

        // 복구한 키로 새 메시지에 서명하면
        // 표준 p256 검증기도 받아들인다.
        let m3 = b"attacker-signed update";
        let (r, s) = sign_with_k(&rec.d, &scalar(777), m3);
        let sig =
            Signature::from_scalars(r.to_repr(), s.to_repr()).unwrap();
        let vk = VerifyingKey::from_affine(q.to_affine()).unwrap();
        assert!(vk.verify(m3, &sig).is_ok());
    }

    #[test]
    fn different_nonces_do_not_match() {
        let d = scalar(5);
        let a = sign_with_k(&d, &scalar(11), b"a");
        let b = sign_with_k(&d, &scalar(12), b"b");
        assert!(recover(b"a", a, b"b", b).is_none());
    }
}
