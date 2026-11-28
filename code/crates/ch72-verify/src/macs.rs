//! 검사 대상: 올바른 HMAC 검증과 일부러 틀린 검증.
use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub fn tag(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut m = HmacSha256::new_from_slice(key).unwrap();
    m.update(msg);
    m.finalize().into_bytes().into()
}

/// 올바른 검증: 잘린 태그 길이까지 정확히 비교.
pub fn verify(key: &[u8], msg: &[u8], t: &[u8]) -> bool {
    if t.is_empty() || t.len() > 32 {
        return false;
    }
    let full = tag(key, msg);
    full[..t.len()].ct_eq(t).into()
}

/// 버그 1: 첫 바이트만 비교(실제로 있었던 유형).
pub fn verify_first_byte(k: &[u8], m: &[u8], t: &[u8]) -> bool {
    !t.is_empty() && tag(k, m)[0] == t[0]
}

/// 버그 2: 짧은 쪽 길이만큼만 비교 — 빈 태그 통과.
pub fn verify_prefix(k: &[u8], m: &[u8], t: &[u8]) -> bool {
    let full = tag(k, m);
    full.iter().zip(t).all(|(a, b)| a == b)
}
