//! 블라인드 인덱스: 암호화된 열에서 일치 검색.
use hmac::{Hmac, Mac};
use sha2::Sha256;

type H = Hmac<Sha256>;

/// 정규화 후 HMAC, 앞 `n` 바이트만 저장한다.
pub fn blind_index(key: &[u8], value: &str, n: usize) -> Vec<u8> {
    let norm = value.trim().to_lowercase();
    let mut m = H::new_from_slice(key).expect("key");
    m.update(norm.as_bytes());
    m.finalize().into_bytes()[..n].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_values_match() {
        let k = b"index-key-separate-from-dek";
        let a = blind_index(k, "Alice@Example.com ", 8);
        let b = blind_index(k, "alice@example.com", 8);
        assert_eq!(a, b);
        assert_ne!(a, blind_index(k, "bob@example.com", 8));
    }

    #[test]
    fn short_index_collides() {
        // 1바이트 인덱스: 257개 값이면 반드시 충돌
        let k = b"k";
        let mut seen = std::collections::HashSet::new();
        let mut hit = false;
        for i in 0..257 {
            let v = format!("user{i}");
            hit |= !seen.insert(blind_index(k, &v, 1));
        }
        assert!(hit);
    }
}
