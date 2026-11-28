//! 실전: hkdf 크레이트로 키 분리, TLS 1.3 식 HKDF-Expand-Label.
use hkdf::Hkdf;
use sha2::Sha256;

pub struct Keys {
    pub enc: [u8; 32],
    pub mac: [u8; 32],
    pub iv: [u8; 12],
}

/// 공유 비밀 하나에서 용도별 키를 info 로 분리해 꺼낸다.
pub fn derive(shared: &[u8], salt: &[u8], ctx: &[u8]) -> Keys {
    let hk = Hkdf::<Sha256>::new(Some(salt), shared);
    let mut k = Keys {
        enc: [0; 32],
        mac: [0; 32],
        iv: [0; 12],
    };
    let get = |label: &[u8], out: &mut [u8]| {
        let info = [label, b"|", ctx].concat();
        hk.expand(&info, out).expect("길이 한도");
    };
    get(b"app enc key", &mut k.enc);
    get(b"app mac key", &mut k.mac);
    get(b"app iv", &mut k.iv);
    k
}

/// RFC 8446 7.1: HkdfLabel = 길이(2) || "tls13 "+label || context
pub fn expand_label(
    secret: &[u8],
    label: &str,
    ctx: &[u8],
    len: u16,
) -> Vec<u8> {
    let full = [b"tls13 ", label.as_bytes()].concat();
    let mut info = len.to_be_bytes().to_vec();
    info.push(full.len() as u8);
    info.extend_from_slice(&full);
    info.push(ctx.len() as u8);
    info.extend_from_slice(ctx);
    let hk = Hkdf::<Sha256>::from_prk(secret).expect("PRK 길이");
    let mut out = vec![0u8; len as usize];
    hk.expand(&info, &mut out).unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn crate_matches_ours() {
        let ikm = [0x0b; 22];
        let salt = hex!("000102030405060708090a0b0c");
        let info = hex!("f0f1f2f3f4f5f6f7f8f9");
        let hk = Hkdf::<Sha256>::new(Some(&salt), &ikm);
        let mut okm = [0u8; 42];
        hk.expand(&info, &mut okm).unwrap();
        let prk = crate::hkdf::extract(&salt, &ikm);
        let ours = crate::hkdf::expand(&prk, &info, 42).unwrap();
        assert_eq!(okm.to_vec(), ours);
    }

    #[test]
    fn separation() {
        let k = derive(b"shared secret", b"salt", b"session-1");
        assert_ne!(k.enc, k.mac);
        let k2 = derive(b"shared secret", b"salt", b"session-2");
        assert_ne!(k.enc, k2.enc);
    }

    #[test]
    fn label_layout() {
        let a = expand_label(&[1; 32], "key", b"", 16);
        let b = expand_label(&[1; 32], "iv", b"", 16);
        assert_eq!(a.len(), 16);
        assert_ne!(a, b);
    }
}
