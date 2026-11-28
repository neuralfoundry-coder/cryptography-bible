//! 실전: X25519 (RFC 7748).
use x25519_dalek::{EphemeralSecret, PublicKey, StaticSecret};

/// 한 번 쓰고 버리는 키로 합의한다.
pub fn ephemeral_pair() -> ([u8; 32], [u8; 32]) {
    let a = EphemeralSecret::random_from_rng(rand_core::OsRng);
    let b = EphemeralSecret::random_from_rng(rand_core::OsRng);
    let (pa, pb) = (PublicKey::from(&a), PublicKey::from(&b));
    let ka = a.diffie_hellman(&pb);
    let kb = b.diffie_hellman(&pa);
    (*ka.as_bytes(), *kb.as_bytes())
}

pub fn from_bytes(sk: [u8; 32]) -> (StaticSecret, PublicKey) {
    let s = StaticSecret::from(sk);
    let p = PublicKey::from(&s);
    (s, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn ephemeral_agree() {
        let (a, b) = ephemeral_pair();
        assert_eq!(a, b);
    }

    // RFC 7748 6.1절 벡터
    #[test]
    fn rfc7748_vector() {
        let (a, pa) = from_bytes(hex!(
            "77076d0a7318a57d3c16c17251b26645"
            "df4c2f87ebc0992ab177fba51db92c2a"
        ));
        let (b, pb) = from_bytes(hex!(
            "5dab087e624a8a4b79e17f8b83800ee6"
            "6f3bb1292618b6fd1c2f8b27ff88e0eb"
        ));
        assert_eq!(
            pa.as_bytes(),
            &hex!(
                "8520f0098930a754748b7ddcb43ef75a"
                "0dbf3a0d26381af4eba4a98eaa9b4e6a"
            )
        );
        assert_eq!(
            pb.as_bytes(),
            &hex!(
                "de9edb7d7b7dc1b4d35b61c2ece43537"
                "3f8343c85b78674dadfc7e146f882b4f"
            )
        );
        let k = hex!(
            "4a5d9d5ba4ce2de1728e3bf480350f25"
            "e07e21c947d19e3376f09b3c1e161742"
        );
        assert_eq!(a.diffie_hellman(&pb).as_bytes(), &k);
        assert_eq!(b.diffie_hellman(&pa).as_bytes(), &k);
    }
}
