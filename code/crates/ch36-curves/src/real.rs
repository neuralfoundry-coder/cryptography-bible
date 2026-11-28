//! 실전용: x25519-dalek 과 p256 (RustCrypto) 크레이트.
use p256::ecdh::EphemeralSecret;
use p256::PublicKey;
use rand_core::OsRng;
use x25519_dalek::{PublicKey as XPub, StaticSecret};

/// X25519 고정 키로 공개키·공유 비밀 계산
pub fn x25519_dh(sk: [u8; 32], peer: [u8; 32]) -> ([u8; 32], [u8; 32]) {
    let s = StaticSecret::from(sk);
    let pk = XPub::from(&s);
    let shared = s.diffie_hellman(&XPub::from(peer));
    (pk.to_bytes(), shared.to_bytes())
}

/// P-256 임시 ECDH: 두 쪽 공유 비밀이 같은지 돌려준다.
pub fn p256_roundtrip() -> bool {
    let a = EphemeralSecret::random(&mut OsRng);
    let b = EphemeralSecret::random(&mut OsRng);
    let (pa, pb) = (a.public_key(), b.public_key());
    // SEC1 압축 인코딩으로 보내고 받는다 (33바이트)
    let wire = p256::EncodedPoint::from(pb).compress();
    let pb2 = PublicKey::from_sec1_bytes(wire.as_bytes()).unwrap();
    let s1 = a.diffie_hellman(&pb2);
    let s2 = b.diffie_hellman(&pa);
    s1.raw_secret_bytes() == s2.raw_secret_bytes()
}

/// 곡선 위에 없는 점은 디코드 단계에서 거부된다.
pub fn p256_rejects(bytes: &[u8]) -> bool {
    PublicKey::from_sec1_bytes(bytes).is_err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;
    use p256::elliptic_curve::sec1::ToEncodedPoint;
    use p256::{AffinePoint, ProjectivePoint, Scalar};

    #[test]
    fn dalek_rfc7748_dh() {
        let a = hex!(
            "77076d0a7318a57d3c16c17251b26645"
            "df4c2f87ebc0992ab177fba51db92c2a"
        );
        let bpub = hex!(
            "de9edb7d7b7dc1b4d35b61c2ece43537"
            "3f8343c85b78674dadfc7e146f882b4f"
        );
        let (apub, k) = x25519_dh(a, bpub);
        assert_eq!(
            apub,
            hex!(
                "8520f0098930a754748b7ddcb43ef75a"
                "0dbf3a0d26381af4eba4a98eaa9b4e6a"
            )
        );
        assert_eq!(
            k,
            hex!(
                "4a5d9d5ba4ce2de1728e3bf480350f25"
                "e07e21c947d19e3376f09b3c1e161742"
            )
        );
    }

    #[test]
    fn p256_generator_and_ecdh() {
        let g = (ProjectivePoint::GENERATOR * Scalar::ONE).to_affine();
        assert_eq!(g, AffinePoint::GENERATOR);
        let enc = g.to_encoded_point(false);
        assert_eq!(
            &enc.x().unwrap()[..],
            hex!(
                "6b17d1f2e12c4247f8bce6e563a440f2"
                "77037d812deb33a0f4a13945d898c296"
            )
        );
        // n G = O : 위수 n 의 스칼라는 0 으로 환원된다
        let minus1 = -Scalar::ONE;
        let p = ProjectivePoint::GENERATOR * minus1;
        let sum = p + ProjectivePoint::GENERATOR;
        assert_eq!(sum, ProjectivePoint::IDENTITY);
        assert!(p256_roundtrip());
    }

    #[test]
    fn p256_invalid_point() {
        // G 의 x 에 y = 1 을 붙인 비압축 점: 곡선 밖
        let mut bad = vec![0x04];
        bad.extend_from_slice(&hex!(
            "6b17d1f2e12c4247f8bce6e563a440f2"
            "77037d812deb33a0f4a13945d898c296"
        ));
        bad.extend_from_slice(&[0u8; 31]);
        bad.push(1);
        assert!(p256_rejects(&bad));
    }
}
