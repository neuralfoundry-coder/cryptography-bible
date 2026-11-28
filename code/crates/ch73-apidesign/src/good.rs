//! 좋은 API: 키는 타입, 논스는 내부 생성, 실패는 Result.
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand_core::OsRng;
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 비밀 키. Clone·Debug·Display 가 없어 복사·로그 출력이
/// 컴파일 단계에서 막히고, drop 시 메모리를 지운다.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; 32]);

impl SecretKey {
    /// 키는 OS 난수로만 만든다.
    pub fn generate() -> Self {
        let k = XChaCha20Poly1305::generate_key(&mut OsRng);
        SecretKey(k.into())
    }
    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new((&self.0).into())
    }
}

/// 논스·암호문·태그를 한 덩어리로 묶은 봉인 상자.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedBox(Vec<u8>);

impl SealedBox {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
    pub fn from_bytes(b: Vec<u8>) -> Self {
        SealedBox(b)
    }
}

/// 오류는 한 종류뿐: 원인을 구분해 알려 주지 않는다
/// (패딩·파싱 오라클 방지).
#[derive(Debug, PartialEq, Eq)]
pub struct OpenError;

/// 192비트 무작위 논스를 내부에서 만든다.
pub fn seal(key: &SecretKey, aad: &[u8], pt: &[u8]) -> SealedBox {
    let n = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ct = key
        .cipher()
        .encrypt(&n, Payload { msg: pt, aad })
        .expect("길이 한도 내");
    let mut out = n.to_vec();
    out.extend_from_slice(&ct);
    SealedBox(out)
}

/// 성공했을 때만 평문이 존재한다.
pub fn open(
    key: &SecretKey,
    aad: &[u8],
    b: &SealedBox,
) -> Result<Vec<u8>, OpenError> {
    if b.0.len() < 24 + 16 {
        return Err(OpenError);
    }
    let (n, ct) = b.0.split_at(24);
    key.cipher()
        .decrypt(XNonce::from_slice(n), Payload { msg: ct, aad })
        .map_err(|_| OpenError)
}

/// 상수 시간 비교.
pub fn tag_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && bool::from(a.ct_eq(b))
}

/// 타입 상태(typestate): 검증 전 데이터는 읽을 수 없다.
pub struct Unverified(Vec<u8>, [u8; 32]);
pub struct Verified(Vec<u8>);

impl Unverified {
    pub fn new(data: Vec<u8>, tag: [u8; 32]) -> Self {
        Unverified(data, tag)
    }
    /// 기대 태그와 비교해 통과해야만 Verified 로 바뀐다.
    pub fn verify(self, expect: &[u8; 32]) -> Result<Verified, OpenError> {
        if tag_eq(&self.1, expect) {
            Ok(Verified(self.0))
        } else {
            Err(OpenError)
        }
    }
}

impl Verified {
    pub fn data(&self) -> &[u8] {
        &self.0
    }
}
