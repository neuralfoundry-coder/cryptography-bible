//! 실전: RustCrypto 해시 크레이트의 공통 인터페이스.
use sha2::{Digest, Sha256, Sha512};
use sha3::Sha3_256;

/// Digest 트레이트를 구현하는 어떤 해시든 받는다.
pub fn hex_digest<D: Digest>(data: &[u8]) -> String {
    D::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// 조각으로 나눠 넣어도 결과는 같다(스트리밍).
pub fn streamed_sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

pub fn demo() -> Vec<(&'static str, String)> {
    vec![
        ("SHA-256", hex_digest::<Sha256>(b"abc")),
        ("SHA-512", hex_digest::<Sha512>(b"abc")),
        ("SHA3-256", hex_digest::<Sha3_256>(b"abc")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nist_abc_vectors() {
        let d = demo();
        assert_eq!(
            d[0].1,
            "ba7816bf8f01cfea414140de5dae2223\
             b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            d[2].1,
            "3a985da74fe225b2045c172d6bd390bd\
             855f086e3e9d525b46bfe24511431532"
        );
        assert!(d[1].1.starts_with("ddaf35a193617aba"));
    }

    #[test]
    fn streaming_equals_oneshot() {
        let one: [u8; 32] = Sha256::digest(b"hello world").into();
        assert_eq!(streamed_sha256(&[b"hello", b" ", b"world"]), one);
    }
}
