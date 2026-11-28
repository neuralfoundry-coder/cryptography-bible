//! 실험용 "작은 해시": SHA-256 출력의 앞 n비트만 쓴다.
use sha2::{Digest, Sha256};

/// SHA-256(data)의 앞 n비트(1 <= n <= 64)를 정수로.
pub fn th(n: u32, data: &[u8]) -> u64 {
    assert!((1..=64).contains(&n));
    let d = Sha256::digest(data);
    let x = u64::from_be_bytes(d[..8].try_into().unwrap());
    x >> (64 - n)
}

/// 소금(salt)을 앞에 붙여 서로 다른 해시 "인스턴스"를 만든다.
pub fn th_salted(n: u32, salt: u64, x: u64) -> u64 {
    let mut buf = [0u8; 16];
    buf[..8].copy_from_slice(&salt.to_le_bytes());
    buf[8..].copy_from_slice(&x.to_le_bytes());
    th(n, &buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation_is_prefix() {
        // "abc"의 SHA-256 = ba7816bf...
        assert_eq!(th(32, b"abc"), 0xba78_16bf);
        assert_eq!(th(8, b"abc"), 0xba);
    }
}
