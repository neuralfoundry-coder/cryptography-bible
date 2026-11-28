//! RFC 9001 5.2절: QUIC v1 Initial 패킷 보호 키.
use hkdf::Hkdf;
use sha2::Sha256;

pub const SALT_V1: [u8; 20] = [
    0x38, 0x76, 0x2c, 0xf7, 0xf5, 0x59, 0x34, 0xb3, 0x4d, 0x17, 0x9a, 0xe6,
    0xa4, 0xc8, 0x0c, 0xad, 0xcc, 0xbb, 0x7f, 0x0a,
];

/// TLS 1.3 HKDF-Expand-Label (컨텍스트는 빈 문자열).
pub fn expand_label(secret: &[u8], label: &str, len: usize) -> Vec<u8> {
    let hk = Hkdf::<Sha256>::from_prk(secret).unwrap();
    let full = format!("tls13 {label}");
    let mut info = vec![(len >> 8) as u8, len as u8];
    info.push(full.len() as u8);
    info.extend_from_slice(full.as_bytes());
    info.push(0);
    let mut out = vec![0u8; len];
    hk.expand(&info, &mut out).unwrap();
    out
}

pub struct Keys {
    pub secret: Vec<u8>,
    pub key: Vec<u8>,
    pub iv: Vec<u8>,
    pub hp: Vec<u8>,
}

/// 목적지 연결 ID 로부터 (클라이언트, 서버) Initial 키.
pub fn initial_keys(dcid: &[u8]) -> (Keys, Keys) {
    let (prk, _) = Hkdf::<Sha256>::extract(Some(&SALT_V1), dcid);
    let side = |label: &str| {
        let s = expand_label(&prk, label, 32);
        Keys {
            key: expand_label(&s, "quic key", 16),
            iv: expand_label(&s, "quic iv", 12),
            hp: expand_label(&s, "quic hp", 16),
            secret: s,
        }
    };
    (side("client in"), side("server in"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc9001_appendix_a1() {
        let (c, s) = initial_keys(&hex!("8394c8f03e515708"));
        assert_eq!(
            c.secret,
            hex!(
                "c00cf151ca5be075ed0ebfb5c80323c4"
                "2d6b7db67881289af4008f1f6c357aea"
            )
        );
        assert_eq!(c.key, hex!("1f369613dd76d5467730efcbe3b1a22d"));
        assert_eq!(c.iv, hex!("fa044b2f42a3fd3b46fb255c"));
        assert_eq!(c.hp, hex!("9f50449e04a0e810283a1e9933adedd2"));
        assert_eq!(
            s.secret,
            hex!(
                "3c199828fd139efd216c155ad844cc81"
                "fb82fa8d7446fa7d78be803acdda951b"
            )
        );
        assert_eq!(s.key, hex!("cf3a5331653c364c88f0f379b6067e37"));
        assert_eq!(s.iv, hex!("0ac1493ca1905853b0bba03e"));
        assert_eq!(s.hp, hex!("c206b8d9b9f0f37644430b490eeaa314"));
    }
}
