//! Ed25519: ed25519-dalek 과 ring 의 상호 운용.
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier};

pub fn dalek_sign(seed: &[u8; 32], msg: &[u8]) -> ([u8; 32], [u8; 64]) {
    let sk = SigningKey::from_bytes(seed);
    let sig = sk.sign(msg);
    (sk.verifying_key().to_bytes(), sig.to_bytes())
}

pub fn ring_sign(seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
    use ring::signature::Ed25519KeyPair;
    let kp = Ed25519KeyPair::from_seed_unchecked(seed).unwrap();
    kp.sign(msg).as_ref().try_into().unwrap()
}

pub fn ring_verify(pk: &[u8; 32], msg: &[u8], sig: &[u8]) -> bool {
    use ring::signature::{UnparsedPublicKey, ED25519};
    UnparsedPublicKey::new(&ED25519, pk)
        .verify(msg, sig)
        .is_ok()
}

pub fn dalek_verify(pk: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
    let vk = ed25519_dalek::VerifyingKey::from_bytes(pk).unwrap();
    vk.verify(msg, &Signature::from_bytes(sig)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc8032_test1_both_crates() {
        let seed = hex!(
            "9d61b19deffd5a60ba844af492ec2cc4"
            "4449c5697b326919703bac031cae7f60"
        );
        let (pk, s1) = dalek_sign(&seed, b"");
        assert_eq!(
            pk,
            hex!(
                "d75a980182b10ab7d54bfed3c964073a"
                "0ee172f3daa62325af021a68f707511a"
            )
        );
        let s2 = ring_sign(&seed, b"");
        assert_eq!(s1, s2); // Ed25519 는 결정적
        assert!(ring_verify(&pk, b"", &s1));
        assert!(dalek_verify(&pk, b"", &s2));
        assert!(!ring_verify(&pk, b"x", &s1));
    }
}
