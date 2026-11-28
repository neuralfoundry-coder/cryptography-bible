//! 실전: RustCrypto 의 hmac, cmac, aes-gcm(GMAC) 사용.
use aes::Aes128;
use aes_gcm::aead::{AeadInPlace, KeyInit as _};
use aes_gcm::Aes128Gcm;
use cmac::Cmac;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub fn hmac_tag(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut m = <HmacSha256 as Mac>::new_from_slice(key).unwrap();
    m.update(msg);
    m.finalize().into_bytes().into()
}

/// verify_slice 는 내부에서 상수 시간 비교를 한다.
pub fn hmac_verify(key: &[u8], msg: &[u8], tag: &[u8]) -> bool {
    let mut m = <HmacSha256 as Mac>::new_from_slice(key).unwrap();
    m.update(msg);
    m.verify_slice(tag).is_ok()
}

pub fn cmac_tag(key: &[u8; 16], msg: &[u8]) -> [u8; 16] {
    let mut m = <Cmac<Aes128> as Mac>::new(key.into());
    m.update(msg);
    m.finalize().into_bytes().into()
}

/// GMAC = 평문이 빈 AES-GCM. 데이터는 전부 AAD 로 넣는다.
pub fn gmac_tag(key: &[u8; 16], iv: &[u8; 12], msg: &[u8]) -> [u8; 16] {
    let c = Aes128Gcm::new(key.into());
    let mut empty = [0u8; 0];
    let t = c.encrypt_in_place_detached(iv.into(), msg, &mut empty);
    t.unwrap().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn crate_matches_ours() {
        let k = b"key";
        let m = b"The quick brown fox";
        assert_eq!(hmac_tag(k, m), crate::hmac::hmac_sha256(k, m));
        let t = hmac_tag(k, m);
        assert!(hmac_verify(k, m, &t));
        assert!(!hmac_verify(k, b"The quick brown fax", &t));
        let k16 = [7u8; 16];
        let long = [0x5au8; 100];
        assert_eq!(cmac_tag(&k16, &long), crate::cmac::cmac(&k16, &long));
    }

    // GCM 명세 테스트 케이스 1: 0 키, 0 IV, 빈 입력
    #[test]
    fn gmac_empty() {
        let t = gmac_tag(&[0; 16], &[0; 12], b"");
        assert_eq!(t, hex!("58e2fccefa7e3061367f1d57a4e7455a"));
    }
}
