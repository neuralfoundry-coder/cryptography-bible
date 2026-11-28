//! Ed25519 (RFC 8032) — ed25519-dalek 사용.
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier};

pub fn sign_hex(seed_hex: &str, msg: &[u8]) -> (String, String) {
    let seed: [u8; 32] = hex::decode(seed_hex).unwrap().try_into().unwrap();
    let sk = SigningKey::from_bytes(&seed);
    let sig: Signature = sk.sign(msg);
    let pk = sk.verifying_key();
    assert!(pk.verify(msg, &sig).is_ok());
    (hex::encode(pk.to_bytes()), hex::encode(sig.to_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 8032 7.1절 TEST 1 (빈 메시지)
    #[test]
    fn rfc8032_test1() {
        let (pk, sig) = sign_hex(
            "9d61b19deffd5a60ba844af492ec2cc4\
             4449c5697b326919703bac031cae7f60",
            b"",
        );
        assert_eq!(
            pk,
            "d75a980182b10ab7d54bfed3c964073a\
             0ee172f3daa62325af021a68f707511a"
        );
        assert_eq!(
            sig,
            "e5564300c360ac729086e2cc806e828a\
             84877f1eb8e5d974d873e06522490155\
             5fb8821590a33bacc61e39701cf9b46b\
             d25bf5f0595bbe24655141438e7a100b"
        );
    }

    // RFC 8032 7.1절 TEST 2 (1바이트 0x72)
    #[test]
    fn rfc8032_test2() {
        let (pk, sig) = sign_hex(
            "4ccd089b28ff96da9db6c346ec114e0f\
             5b8a319f35aba624da8cf6ed4fb8a6fb",
            &[0x72],
        );
        assert_eq!(
            pk,
            "3d4017c3e843895a92b70aa74d1b7ebc\
             9c982ccf2ec4968cc0cd55f12af4660c"
        );
        assert_eq!(
            sig,
            "92a009a9f0d4cab8720e820b5f642540\
             a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c\
             387b2eaeb4302aeeb00d291612bb0c00"
        );
    }

    #[test]
    fn deterministic_and_tamper() {
        let seed = [7u8; 32];
        let sk = SigningKey::from_bytes(&seed);
        let a = sk.sign(b"hello");
        let b = sk.sign(b"hello");
        assert_eq!(a, b); // 결정적: 논스가 H(prefix||m)
        let mut bad = a.to_bytes();
        bad[0] ^= 1;
        let bad = Signature::from_bytes(&bad);
        assert!(sk.verifying_key().verify(b"hello", &bad).is_err());
    }
}
