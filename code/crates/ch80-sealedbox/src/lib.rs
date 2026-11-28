//! 미니 프로토콜: 봉인 상자(sealed box).
//! X25519(33·35장) + HKDF(28장) + ChaCha20-Poly1305(20장).
//! 받는 사람의 공개키만으로 익명 송신자가 봉인한다.
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::ChaCha20Poly1305;
use hkdf::Hkdf;
use rand_core::OsRng;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

pub const INFO: &[u8] = b"crypto-bible sealed box v1";
pub const EPK_LEN: usize = 32;

#[derive(Debug, PartialEq)]
pub enum Error {
    TooShort,
    LowOrderPoint,
    Auth,
}

/// 공유 비밀 + 두 공개키 → 32바이트 AEAD 키.
fn derive_key(ss: &[u8; 32], epk: &[u8; 32], rpk: &[u8; 32]) -> [u8; 32] {
    let mut salt = [0u8; 64];
    salt[..32].copy_from_slice(epk);
    salt[32..].copy_from_slice(rpk);
    let hk = Hkdf::<Sha256>::new(Some(&salt), ss);
    let mut okm = [0u8; 32];
    hk.expand(INFO, &mut okm).expect("32바이트는 허용 길이");
    okm
}

/// 임시 비밀키를 받는 결정적 버전(테스트용).
pub fn seal_with(
    eph: &StaticSecret,
    rpk: &PublicKey,
    msg: &[u8],
) -> Vec<u8> {
    let epk = PublicKey::from(eph);
    let ss = eph.diffie_hellman(rpk);
    let key = derive_key(ss.as_bytes(), epk.as_bytes(), rpk.as_bytes());
    let aead = ChaCha20Poly1305::new(&key.into());
    // 키가 메시지마다 새로우므로 고정 논스가 안전하다.
    let nonce = [0u8; 12];
    let payload = Payload {
        msg,
        aad: epk.as_bytes(),
    };
    let ct = aead.encrypt(&nonce.into(), payload).unwrap();
    [epk.as_bytes().as_slice(), &ct].concat()
}

/// 실전 경로: 매번 새 임시 키를 OS 난수로 만든다.
pub fn seal(rpk: &PublicKey, msg: &[u8]) -> Vec<u8> {
    let eph = StaticSecret::random_from_rng(OsRng);
    seal_with(&eph, rpk, msg)
}

pub fn open(sk: &StaticSecret, sealed: &[u8]) -> Result<Vec<u8>, Error> {
    if sealed.len() < EPK_LEN + 16 {
        return Err(Error::TooShort);
    }
    let (e, ct) = sealed.split_at(EPK_LEN);
    let epk = PublicKey::from(<[u8; 32]>::try_from(e).unwrap());
    let ss = sk.diffie_hellman(&epk);
    // 저차수 점이면 공유 비밀이 0이 된다.
    if !ss.was_contributory() {
        return Err(Error::LowOrderPoint);
    }
    let rpk = PublicKey::from(sk);
    let key = derive_key(ss.as_bytes(), epk.as_bytes(), rpk.as_bytes());
    let aead = ChaCha20Poly1305::new(&key.into());
    let payload = Payload { msg: ct, aad: e };
    aead.decrypt(&[0u8; 12].into(), payload)
        .map_err(|_| Error::Auth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // RFC 7748 6.1절의 앨리스·밥 키
    const A_SK: [u8; 32] = hex!(
        "77076d0a7318a57d3c16c17251b26645"
        "df4c2f87ebc0992ab177fba51db92c2a"
    );
    const B_SK: [u8; 32] = hex!(
        "5dab087e624a8a4b79e17f8b83800ee6"
        "6f3bb1292618b6fd1c2f8b27ff88e0eb"
    );
    const SHARED: [u8; 32] = hex!(
        "4a5d9d5ba4ce2de1728e3bf480350f25"
        "e07e21c947d19e3376f09b3c1e161742"
    );

    #[test]
    fn x25519_rfc7748_vector() {
        let a = StaticSecret::from(A_SK);
        let b = StaticSecret::from(B_SK);
        let ss = a.diffie_hellman(&PublicKey::from(&b));
        assert_eq!(ss.as_bytes(), &SHARED);
    }

    #[test]
    fn roundtrip_and_layout() {
        let bob = StaticSecret::from(B_SK);
        let bpk = PublicKey::from(&bob);
        let m = b"meet at the library at noon";
        let s = seal(&bpk, m);
        assert_eq!(s.len(), 32 + m.len() + 16);
        assert_eq!(open(&bob, &s).unwrap(), m);
    }

    #[test]
    fn deterministic_with_fixed_ephemeral() {
        let eph = StaticSecret::from(A_SK);
        let bpk = PublicKey::from(&StaticSecret::from(B_SK));
        let s1 = seal_with(&eph, &bpk, b"hi");
        let s2 = seal_with(&eph, &bpk, b"hi");
        assert_eq!(s1, s2);
        assert_ne!(s1, seal(&bpk, b"hi"));
    }

    #[test]
    fn tamper_and_wrong_key_rejected() {
        let bob = StaticSecret::from(B_SK);
        let bpk = PublicKey::from(&bob);
        let mut s = seal(&bpk, b"secret");
        let eve = StaticSecret::from([7u8; 32]);
        assert_eq!(open(&eve, &s), Err(Error::Auth));
        s[40] ^= 1;
        assert_eq!(open(&bob, &s), Err(Error::Auth));
        assert_eq!(open(&bob, &s[..20]), Err(Error::TooShort));
    }

    #[test]
    fn low_order_point_rejected() {
        let bob = StaticSecret::from(B_SK);
        let mut s = vec![0u8; 32]; // 0은 저차수 점
        s.extend_from_slice(&[0u8; 20]);
        assert_eq!(open(&bob, &s), Err(Error::LowOrderPoint));
    }
}
