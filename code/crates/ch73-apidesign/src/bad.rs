//! 나쁜 API: 호출자가 논스를 고르고, 실패를 bool 로 받는다.
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

/// 논스를 호출자에게 맡긴다. 같은 논스를 두 번 넘겨도
/// 아무도 막지 않는다.
pub fn encrypt(key: &[u8; 32], nonce: &[u8; 12], pt: &[u8]) -> Vec<u8> {
    let c = ChaCha20Poly1305::new(Key::from_slice(key));
    c.encrypt(Nonce::from_slice(nonce), pt).unwrap()
}

/// 실패하면 빈 Vec 과 false. 호출자가 bool 을 무시하면
/// 빈 평문을 "정상"으로 처리하게 된다.
pub fn decrypt(
    key: &[u8; 32],
    nonce: &[u8; 12],
    ct: &[u8],
) -> (Vec<u8>, bool) {
    let c = ChaCha20Poly1305::new(Key::from_slice(key));
    let p = Payload { msg: ct, aad: b"" };
    match c.decrypt(Nonce::from_slice(nonce), p) {
        Ok(v) => (v, true),
        Err(_) => (Vec::new(), false),
    }
}

/// 태그를 == 로 비교: 첫 불일치 바이트에서 멈춘다(시간 누출).
pub fn tag_eq_leaky(a: &[u8], b: &[u8]) -> bool {
    a == b
}
