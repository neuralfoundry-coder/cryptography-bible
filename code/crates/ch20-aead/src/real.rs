//! 실전: RustCrypto AEAD 크레이트 사용법.
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::ChaCha20Poly1305;

/// 무작위 96비트 논스를 만들어 nonce || ct || tag 로 묶는다.
pub fn seal(key: &[u8; 32], aad: &[u8], pt: &[u8]) -> Vec<u8> {
    let c = ChaCha20Poly1305::new(key.into());
    let n = ChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ct = c.encrypt(&n, Payload { msg: pt, aad }).unwrap();
    [n.as_slice(), &ct].concat()
}

/// 태그 검증에 실패하면 평문을 전혀 내놓지 않는다.
pub fn open(key: &[u8; 32], aad: &[u8], blob: &[u8]) -> Option<Vec<u8>> {
    if blob.len() < 12 + 16 {
        return None;
    }
    let (n, ct) = blob.split_at(12);
    let c = ChaCha20Poly1305::new(key.into());
    c.decrypt(n.into(), Payload { msg: ct, aad }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_tamper() {
        let k = [42u8; 32];
        let mut b = seal(&k, b"v1", b"hello AEAD");
        assert_eq!(open(&k, b"v1", &b).unwrap(), b"hello AEAD");
        assert!(open(&k, b"v2", &b).is_none()); // AAD 불일치
        b[13] ^= 1; // 암호문 1비트 변조
        assert!(open(&k, b"v1", &b).is_none());
    }
}
