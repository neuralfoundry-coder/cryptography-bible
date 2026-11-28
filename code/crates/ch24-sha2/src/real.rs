//! 실전: RustCrypto sha1/sha2/md-5 와 직접 구현 비교.
use sha2::{Digest, Sha224, Sha256, Sha384, Sha512, Sha512_256};

/// SHA-2 계열의 출력 길이와 블록 길이.
pub fn family() -> Vec<(&'static str, usize, usize)> {
    vec![
        ("SHA-224", Sha224::output_size(), 64),
        ("SHA-256", Sha256::output_size(), 64),
        ("SHA-384", Sha384::output_size(), 128),
        ("SHA-512", Sha512::output_size(), 128),
        ("SHA-512/256", Sha512_256::output_size(), 128),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Vec<Vec<u8>> {
        (0..300usize)
            .map(|n| (0..n).map(|i| (i * 31 + n) as u8).collect())
            .collect()
    }

    #[test]
    fn mine_equal_rustcrypto() {
        for m in inputs() {
            let a: [u8; 32] = Sha256::digest(&m).into();
            assert_eq!(crate::sha256::sha256(&m), a);
            let b: [u8; 20] = sha1::Sha1::digest(&m).into();
            assert_eq!(crate::sha1::sha1(&m), b);
            let c: [u8; 16] = md5::Md5::digest(&m).into();
            assert_eq!(crate::md5::md5(&m), c);
        }
    }

    #[test]
    fn family_sizes() {
        let f = family();
        assert_eq!(f[0].1, 28);
        assert_eq!(f[2].1, 48);
        assert_eq!(f[4].1, 32);
    }
}
