//! NIST SP 800-108r1 카운터 모드 KDF (PRF = HMAC-SHA-256).
//! K(i) = PRF(K_in, [i]_4 || Label || 0x00 || Context || [L]_4)
use hmac::{Hmac, Mac};
use sha2::Sha256;

pub fn kdf_ctr(
    k_in: &[u8],
    label: &[u8],
    ctx: &[u8],
    len: usize,
) -> Vec<u8> {
    let l_bits = (len as u32) * 8;
    let mut out = Vec::with_capacity(len);
    let mut i = 1u32;
    while out.len() < len {
        let mut m = <Hmac<Sha256> as Mac>::new_from_slice(k_in).unwrap();
        m.update(&i.to_be_bytes());
        m.update(label);
        m.update(&[0x00]); // 구분자
        m.update(ctx);
        m.update(&l_bits.to_be_bytes()); // 출력 길이도 입력에
        out.extend_from_slice(&m.finalize().into_bytes());
        i += 1;
    }
    out.truncate(len);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_is_bound() {
        // L 이 입력에 들어가므로 짧은 출력은 긴 출력의 접두사가 아니다.
        let a = kdf_ctr(b"k", b"enc", b"c", 16);
        let b = kdf_ctr(b"k", b"enc", b"c", 32);
        assert_ne!(a[..], b[..16]);
    }

    #[test]
    fn labels_separate() {
        let a = kdf_ctr(b"k", b"enc", b"c", 32);
        let b = kdf_ctr(b"k", b"mac", b"c", 32);
        assert_ne!(a, b);
    }
}
