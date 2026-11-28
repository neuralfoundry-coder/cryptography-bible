//! RFC 9591 6.2절의 해시 H1..H5 (ristretto255, SHA-512).
use curve25519_dalek::scalar::Scalar;
use sha2::{Digest, Sha512};

pub const CONTEXT: &[u8] = b"FROST-RISTRETTO255-SHA512-v1";

/// SHA-512(context || tag || 조각들) 의 64바이트.
fn h(tag: &[u8], parts: &[&[u8]]) -> [u8; 64] {
    let mut d = Sha512::new();
    d.update(CONTEXT);
    d.update(tag);
    for p in parts {
        d.update(p);
    }
    d.finalize().into()
}

/// 64바이트를 군 위수 l 로 줄여 스칼라로 만든다.
fn to_scalar(tag: &[u8], parts: &[&[u8]]) -> Scalar {
    Scalar::from_bytes_mod_order_wide(&h(tag, parts))
}

/// H1: 바인딩 계수.
pub fn h1(m: &[&[u8]]) -> Scalar {
    to_scalar(b"rho", m)
}
/// H2: 챌린지.
pub fn h2(m: &[&[u8]]) -> Scalar {
    to_scalar(b"chal", m)
}
/// H3: 논스 생성.
pub fn h3(m: &[&[u8]]) -> Scalar {
    to_scalar(b"nonce", m)
}
/// H4: 메시지 해시 (64바이트 그대로).
pub fn h4(m: &[u8]) -> [u8; 64] {
    h(b"msg", &[m])
}
/// H5: 커밋 목록 해시 (64바이트 그대로).
pub fn h5(m: &[u8]) -> [u8; 64] {
    h(b"com", &[m])
}
