//! 타입으로 논스 재사용 막기
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce as RawNonce};
use zeroize::ZeroizeOnDrop;

/// 한 번만 쓸 수 있는 논스. Clone/Copy 가 없고 생성자는
/// NonceSequence 안에만 있다.
#[derive(Debug)]
pub struct Nonce([u8; 12]);

/// 단조 증가 카운터 논스 생성기. 소진되면 None.
pub struct NonceSequence {
    next: u64,
    prefix: [u8; 4],
}

impl NonceSequence {
    pub fn new(prefix: [u8; 4]) -> Self {
        NonceSequence { next: 0, prefix }
    }
    /// &mut self: 같은 값을 두 번 줄 수 없다.
    pub fn advance(&mut self) -> Option<Nonce> {
        let c = self.next;
        self.next = c.checked_add(1)?;
        let mut n = [0u8; 12];
        n[..4].copy_from_slice(&self.prefix);
        n[4..].copy_from_slice(&c.to_be_bytes());
        Some(Nonce(n))
    }
}

/// 봉인 전용 키. 논스 생성기를 안에 품어 사용자가 논스를
/// 고를 수 없게 한다.
#[derive(ZeroizeOnDrop)]
pub struct SealingKey {
    key: [u8; 32],
    #[zeroize(skip)]
    seq: NonceSequence,
}

/// 전송용 봉인 결과: 논스와 암호문.
pub struct Sealed {
    pub nonce: [u8; 12],
    pub ct: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum SealError {
    NoncesExhausted,
    Aead,
}

impl SealingKey {
    pub fn new(key: [u8; 32], prefix: [u8; 4]) -> Self {
        SealingKey {
            key,
            seq: NonceSequence::new(prefix),
        }
    }

    pub fn seal(
        &mut self,
        aad: &[u8],
        pt: &[u8],
    ) -> Result<Sealed, SealError> {
        let n = self.seq.advance().ok_or(SealError::NoncesExhausted)?;
        let ct = seal_with(&self.key, n.0, aad, pt)?;
        // n 은 여기서 소비되어 사라진다.
        Ok(Sealed { nonce: n.0, ct })
    }
}

fn seal_with(
    key: &[u8; 32],
    nonce: [u8; 12],
    aad: &[u8],
    msg: &[u8],
) -> Result<Vec<u8>, SealError> {
    let c = ChaCha20Poly1305::new(Key::from_slice(key));
    c.encrypt(RawNonce::from_slice(&nonce), Payload { msg, aad })
        .map_err(|_| SealError::Aead)
}

/// 수신 측: 열기는 논스를 받아도 재사용 위험이 없다.
pub fn open(
    key: &[u8; 32],
    s: &Sealed,
    aad: &[u8],
) -> Result<Vec<u8>, SealError> {
    let c = ChaCha20Poly1305::new(Key::from_slice(key));
    let p = Payload { msg: &s.ct, aad };
    c.decrypt(RawNonce::from_slice(&s.nonce), p)
        .map_err(|_| SealError::Aead)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonces_are_unique_and_roundtrip() {
        let k = [7u8; 32];
        let mut sk = SealingKey::new(k, *b"conn");
        let a = sk.seal(b"hdr", b"hello").unwrap();
        let b = sk.seal(b"hdr", b"hello").unwrap();
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ct, b.ct);
        assert_eq!(open(&k, &a, b"hdr").unwrap(), b"hello");
        assert_eq!(open(&k, &a, b"bad"), Err(SealError::Aead));
    }

    #[test]
    fn sequence_exhausts() {
        let mut s = NonceSequence {
            next: u64::MAX - 1,
            prefix: [0; 4],
        };
        assert!(s.advance().is_some());
        assert!(s.advance().is_none());
        assert!(s.advance().is_none());
    }

    #[test]
    fn rfc8439_vector() {
        // RFC 8439 2.8.2 AEAD 테스트 벡터의 태그
        let key: [u8; 32] = core::array::from_fn(|i| 0x80 + i as u8);
        let nonce = [
            0x07, 0, 0, 0, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47,
        ];
        let aad = [
            0x50, 0x51, 0x52, 0x53, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5,
            0xc6, 0xc7,
        ];
        let pt = b"Ladies and Gentlemen of the class of '99: \
If I could offer you only one tip for the future, sunscreen \
would be it.";
        let ct = seal_with(&key, nonce, &aad, pt).unwrap();
        let tag = &ct[ct.len() - 16..];
        assert_eq!(
            tag,
            [
                0x1a, 0xe1, 0x0b, 0x59, 0x4f, 0x09, 0xe2, 0x6a, 0x7e, 0x90,
                0x2e, 0xcb, 0xd0, 0x60, 0x06, 0x91
            ]
        );
    }
}
