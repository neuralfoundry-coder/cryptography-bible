//! 학습용 PBKDF2-HMAC-SHA256 (RFC 8018).
use sha2::{Digest, Sha256};

/// HMAC-SHA256 (RFC 2104), 블록 64바이트.
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = Sha256::new();
    let mut opad = Sha256::new();
    ipad.update(k.map(|b| b ^ 0x36));
    opad.update(k.map(|b| b ^ 0x5c));
    ipad.update(msg);
    opad.update(ipad.finalize());
    opad.finalize().into()
}

/// T_i = U_1 xor U_2 xor ... xor U_c
fn block(pw: &[u8], salt: &[u8], c: u32, i: u32) -> [u8; 32] {
    let mut s = salt.to_vec();
    s.extend_from_slice(&i.to_be_bytes());
    let mut u = hmac_sha256(pw, &s);
    let mut t = u;
    for _ in 1..c {
        u = hmac_sha256(pw, &u);
        for (a, b) in t.iter_mut().zip(u) {
            *a ^= b;
        }
    }
    t
}

/// 길이 out.len() 의 키를 유도한다.
pub fn pbkdf2_sha256(pw: &[u8], salt: &[u8], c: u32, out: &mut [u8]) {
    for (i, chunk) in out.chunks_mut(32).enumerate() {
        let t = block(pw, salt, c, i as u32 + 1);
        chunk.copy_from_slice(&t[..chunk.len()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // RFC 7914 11절 PBKDF2-HMAC-SHA256 벡터
    #[test]
    fn rfc7914_vector() {
        let mut dk = [0u8; 64];
        pbkdf2_sha256(b"passwd", b"salt", 1, &mut dk);
        let want = hex!(
            "55ac046e56e3089fec1691c22544b605"
            "f94185216dde0465e68b9d57c20dacbc"
            "49ca9cccf179b645991664b39d77ef31"
            "7c71b845b1e30bd509112041d3a19783"
        );
        assert_eq!(dk, want);
    }

    // 실전 크레이트와 같은 결과인지 비교
    #[test]
    fn matches_pbkdf2_crate() {
        let mut a = [0u8; 40];
        let mut b = [0u8; 40];
        pbkdf2_sha256(b"password", b"NaCl-salt", 1000, &mut a);
        pbkdf2::pbkdf2_hmac::<sha2::Sha256>(
            b"password",
            b"NaCl-salt",
            1000,
            &mut b,
        );
        assert_eq!(a, b);
    }
}
