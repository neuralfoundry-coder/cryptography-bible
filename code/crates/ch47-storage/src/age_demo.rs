//! age 파일 암호화 (X25519 수신자).
use age::x25519::{Identity, Recipient};

pub fn keypair() -> (Identity, Recipient) {
    let id = Identity::generate();
    let r = id.to_public();
    (id, r)
}

pub fn seal(r: &Recipient, data: &[u8]) -> Vec<u8> {
    age::encrypt(r, data).expect("age encrypt")
}

pub fn open(id: &Identity, ct: &[u8]) -> Option<Vec<u8>> {
    age::decrypt(id, ct).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_roundtrip() {
        let (id, r) = keypair();
        assert!(r.to_string().starts_with("age1"));
        let ct = seal(&r, b"backup.tar");
        assert!(ct.starts_with(b"age-encryption.org/v1\n"));
        assert_eq!(open(&id, &ct).unwrap(), b"backup.tar");
        let (other, _) = keypair();
        assert!(open(&other, &ct).is_none());
    }

    #[test]
    fn age_detects_tamper() {
        let (id, r) = keypair();
        let mut ct = seal(&r, &[0u8; 1000]);
        let n = ct.len();
        ct[n - 20] ^= 1;
        assert!(open(&id, &ct).is_none());
    }
}
