use crate::Aead256;

/// RustCrypto: 순수 Rust, trait 기반(aead::Aead).
pub struct RustCryptoChaCha;

impl Aead256 for RustCryptoChaCha {
    const NAME: &'static str = "RustCrypto chacha20poly1305";
    fn seal(k: &[u8; 32], n: &[u8; 12], aad: &[u8], pt: &[u8]) -> Vec<u8> {
        use chacha20poly1305::aead::{Aead, KeyInit, Payload};
        use chacha20poly1305::ChaCha20Poly1305;
        let c = ChaCha20Poly1305::new(k.into());
        c.encrypt(n.into(), Payload { msg: pt, aad }).unwrap()
    }
    fn open(
        k: &[u8; 32],
        n: &[u8; 12],
        aad: &[u8],
        ct: &[u8],
    ) -> Option<Vec<u8>> {
        use chacha20poly1305::aead::{Aead, KeyInit, Payload};
        use chacha20poly1305::ChaCha20Poly1305;
        let c = ChaCha20Poly1305::new(k.into());
        c.decrypt(n.into(), Payload { msg: ct, aad }).ok()
    }
}

/// ring: 어셈블리 중심, 논스 하나짜리 LessSafeKey.
pub struct RingChaCha;

impl Aead256 for RingChaCha {
    const NAME: &'static str = "ring CHACHA20_POLY1305";
    fn seal(k: &[u8; 32], n: &[u8; 12], aad: &[u8], pt: &[u8]) -> Vec<u8> {
        use ring::aead::*;
        let key = UnboundKey::new(&CHACHA20_POLY1305, k).unwrap();
        let key = LessSafeKey::new(key);
        let mut buf = pt.to_vec();
        let nonce = Nonce::assume_unique_for_key(*n);
        key.seal_in_place_append_tag(nonce, Aad::from(aad), &mut buf)
            .unwrap();
        buf
    }
    fn open(
        k: &[u8; 32],
        n: &[u8; 12],
        aad: &[u8],
        ct: &[u8],
    ) -> Option<Vec<u8>> {
        use ring::aead::*;
        let key = UnboundKey::new(&CHACHA20_POLY1305, k).ok()?;
        let key = LessSafeKey::new(key);
        let mut buf = ct.to_vec();
        let nonce = Nonce::assume_unique_for_key(*n);
        let pt = key.open_in_place(nonce, Aad::from(aad), &mut buf).ok()?;
        Some(pt.to_vec())
    }
}

/// aws-lc-rs: ring 호환 API, 내부는 AWS-LC(C/어셈블리).
pub struct AwsLcChaCha;

impl Aead256 for AwsLcChaCha {
    const NAME: &'static str = "aws-lc-rs CHACHA20_POLY1305";
    fn seal(k: &[u8; 32], n: &[u8; 12], aad: &[u8], pt: &[u8]) -> Vec<u8> {
        use aws_lc_rs::aead::*;
        let key = UnboundKey::new(&CHACHA20_POLY1305, k).unwrap();
        let key = LessSafeKey::new(key);
        let mut buf = pt.to_vec();
        let nonce = Nonce::assume_unique_for_key(*n);
        key.seal_in_place_append_tag(nonce, Aad::from(aad), &mut buf)
            .unwrap();
        buf
    }
    fn open(
        k: &[u8; 32],
        n: &[u8; 12],
        aad: &[u8],
        ct: &[u8],
    ) -> Option<Vec<u8>> {
        use aws_lc_rs::aead::*;
        let key = UnboundKey::new(&CHACHA20_POLY1305, k).ok()?;
        let key = LessSafeKey::new(key);
        let mut buf = ct.to_vec();
        let nonce = Nonce::assume_unique_for_key(*n);
        let pt = key.open_in_place(nonce, Aad::from(aad), &mut buf).ok()?;
        Some(pt.to_vec())
    }
}

/// AES-256-GCM: RustCrypto 와 ring 비교용.
pub fn gcm_rustcrypto(k: &[u8; 32], n: &[u8; 12], pt: &[u8]) -> Vec<u8> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::Aes256Gcm;
    Aes256Gcm::new(k.into()).encrypt(n.into(), pt).unwrap()
}

pub fn gcm_ring(k: &[u8; 32], n: &[u8; 12], pt: &[u8]) -> Vec<u8> {
    use ring::aead::*;
    let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, k).unwrap());
    let mut buf = pt.to_vec();
    let nonce = Nonce::assume_unique_for_key(*n);
    key.seal_in_place_append_tag(nonce, Aad::empty(), &mut buf)
        .unwrap();
    buf
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // RFC 8439 2.8.2 AEAD 테스트 벡터
    const K: [u8; 32] = hex!(
        "808182838485868788898a8b8c8d8e8f"
        "909192939495969798999a9b9c9d9e9f"
    );
    const N: [u8; 12] = hex!("070000004041424344454647");
    const AAD: [u8; 12] = hex!("50515253c0c1c2c3c4c5c6c7");
    const PT: &[u8] = b"Ladies and Gentlemen of the class of '99: \
If I could offer you only one tip for the future, sunscreen would be it.";
    const TAG: [u8; 16] = hex!("1ae10b594f09e26a7e902ecbd0600691");

    fn check<A: Aead256>() -> Vec<u8> {
        let ct = A::seal(&K, &N, &AAD, PT);
        assert_eq!(&ct[ct.len() - 16..], &TAG, "{}", A::NAME);
        assert_eq!(&ct[..4], &hex!("d31a8d34"));
        assert_eq!(A::open(&K, &N, &AAD, &ct).unwrap(), PT);
        let mut bad = ct.clone();
        bad[0] ^= 1;
        assert!(A::open(&K, &N, &AAD, &bad).is_none());
        ct
    }

    #[test]
    fn three_crates_agree_on_rfc8439() {
        let a = check::<RustCryptoChaCha>();
        let b = check::<RingChaCha>();
        let c = check::<AwsLcChaCha>();
        assert_eq!(a, b);
        assert_eq!(b, c);
        // 교차 복호: ring이 봉인한 것을 RustCrypto가 연다.
        assert_eq!(RustCryptoChaCha::open(&K, &N, &AAD, &b).unwrap(), PT);
    }

    #[test]
    fn gcm_cross_check() {
        // NIST GCM 벡터(테스트 케이스 13): 0키, 0논스, 빈 평문
        let t = gcm_rustcrypto(&[0; 32], &[0; 12], b"");
        assert_eq!(t, hex!("530f8afbc74536b9a963b4f1c4cb738b"));
        let m = b"same bytes from different stacks";
        assert_eq!(gcm_rustcrypto(&K, &N, m), gcm_ring(&K, &N, m));
    }
}
