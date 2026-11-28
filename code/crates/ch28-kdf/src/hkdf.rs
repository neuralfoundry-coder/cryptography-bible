//! 학습용 HKDF-SHA-256 (RFC 5869). HMAC 은 hmac 크레이트.
use hmac::{Hmac, Mac};
use sha2::Sha256;

type H = Hmac<Sha256>;
const HL: usize = 32; // 해시 출력 길이

fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; HL] {
    let mut m = H::new_from_slice(key).unwrap();
    for p in parts {
        m.update(p);
    }
    m.finalize().into_bytes().into()
}

/// 추출: PRK = HMAC(salt, IKM). 빈 salt 는 0x00 * HL.
pub fn extract(salt: &[u8], ikm: &[u8]) -> [u8; HL] {
    let zero = [0u8; HL];
    let s = if salt.is_empty() { &zero[..] } else { salt };
    hmac(s, &[ikm])
}

/// 확장: T(i) = HMAC(PRK, T(i-1) || info || i).
pub fn expand(prk: &[u8], info: &[u8], len: usize) -> Option<Vec<u8>> {
    if len > 255 * HL {
        return None; // 카운터가 한 바이트이므로
    }
    let mut okm = Vec::with_capacity(len);
    let mut t: Vec<u8> = Vec::new();
    let mut i = 1u8;
    while okm.len() < len {
        t = hmac(prk, &[&t, info, &[i]]).to_vec();
        okm.extend_from_slice(&t);
        i = i.wrapping_add(1);
    }
    okm.truncate(len);
    Some(okm)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc5869_case1() {
        let ikm = [0x0b; 22];
        let salt = hex!("000102030405060708090a0b0c");
        let info = hex!("f0f1f2f3f4f5f6f7f8f9");
        let prk = extract(&salt, &ikm);
        assert_eq!(
            prk,
            hex!(
                "077709362c2e32df0ddc3f0dc47bba63"
                "90b6c73bb50f9c3122ec844ad7c2b3e5"
            )
        );
        let okm = expand(&prk, &info, 42).unwrap();
        assert_eq!(
            okm,
            hex!(
                "3cb25f25faacd57a90434f64d0362f2a"
                "2d2d0a90cf1a5a4c5db02d56ecc4c5bf"
                "34007208d5b887185865"
            )
        );
    }

    #[test]
    fn rfc5869_case2_long() {
        let ikm: Vec<u8> = (0x00..=0x4f).collect();
        let salt: Vec<u8> = (0x60..=0xaf).collect();
        let info: Vec<u8> = (0xb0..=0xff).collect();
        let prk = extract(&salt, &ikm);
        assert_eq!(
            prk,
            hex!(
                "06a6b88c5853361a06104c9ceb35b45c"
                "ef760014904671014a193f40c15fc244"
            )
        );
        let okm = expand(&prk, &info, 82).unwrap();
        assert_eq!(
            okm,
            hex!(
                "b11e398dc80327a1c8e7f78c596a4934"
                "4f012eda2d4efad8a050cc4c19afa97c"
                "59045a99cac7827271cb41c65e590e09"
                "da3275600c2f09b8367793a9aca3db71"
                "cc30c58179ec3e87c14c01d5c1f3434f"
                "1d87"
            )
        );
    }

    #[test]
    fn rfc5869_case3_empty_salt_info() {
        let prk = extract(b"", &[0x0b; 22]);
        assert_eq!(
            prk,
            hex!(
                "19ef24a32c717b167f33a91d6f648bdf"
                "96596776afdb6377ac434c1c293ccb04"
            )
        );
        let okm = expand(&prk, b"", 42).unwrap();
        assert_eq!(
            okm,
            hex!(
                "8da4e775a563c18f715f802a063c5a31"
                "b8a11f5c5ee1879ec3454e5f3c738d2d"
                "9d201395faa4b61a96c8"
            )
        );
    }

    #[test]
    fn length_limit() {
        let prk = [1u8; 32];
        assert!(expand(&prk, b"", 255 * 32).is_some());
        assert!(expand(&prk, b"", 255 * 32 + 1).is_none());
    }
}
