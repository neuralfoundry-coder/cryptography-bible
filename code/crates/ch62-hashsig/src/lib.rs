//! 62장: 해시 기반 서명 실습 (학습용 직접 구현 + slh-dsa).
pub mod lamport;
pub mod merkle;
pub mod slh;
pub mod wots;

use sha2::{Digest, Sha256};

/// 32바이트 해시값
pub type H32 = [u8; 32];

/// 여러 조각을 이어 SHA-256
pub fn h(parts: &[&[u8]]) -> H32 {
    let mut d = Sha256::new();
    for p in parts {
        d.update(p);
    }
    d.finalize().into()
}
