//! 더블 래칫의 두 KDF: 루트 체인과 대칭 체인.
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// KDF_RK(rk, dh_out) -> (새 루트 키, 새 체인 키)
pub fn kdf_rk(rk: &[u8; 32], dh: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let hk = Hkdf::<Sha256>::new(Some(rk), dh);
    let mut okm = [0u8; 64];
    hk.expand(b"DoubleRatchetRoot", &mut okm).unwrap();
    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    a.copy_from_slice(&okm[..32]);
    b.copy_from_slice(&okm[32..]);
    (a, b)
}

fn hmac1(key: &[u8; 32], byte: u8) -> [u8; 32] {
    let mut m = HmacSha256::new_from_slice(key).unwrap();
    m.update(&[byte]);
    m.finalize().into_bytes().into()
}

/// KDF_CK(ck) -> (다음 체인 키, 메시지 키)
pub fn kdf_ck(ck: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    (hmac1(ck, 0x02), hmac1(ck, 0x01))
}
