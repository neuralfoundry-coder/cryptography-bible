//! TLS 1.3 레코드 보호(AES-128-GCM).
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::Aes128Gcm;

/// 논스 = IV XOR (0^32 || 64비트 순서 번호)
pub fn nonce(iv: &[u8; 12], seq: u64) -> [u8; 12] {
    let mut n = *iv;
    for (b, s) in n[4..].iter_mut().zip(seq.to_be_bytes()) {
        *b ^= s;
    }
    n
}

/// 보호된 레코드(헤더 5바이트 포함)를 연다.
/// 돌려주는 값: (내부 콘텐츠 유형, 평문)
pub fn open(
    key: &[u8; 16],
    iv: &[u8; 12],
    seq: u64,
    record: &[u8],
) -> Option<(u8, Vec<u8>)> {
    let (hdr, body) = record.split_at(5);
    let c = Aes128Gcm::new(key.into());
    let n = nonce(iv, seq);
    let p = Payload {
        msg: body,
        aad: hdr,
    };
    let mut inner = c.decrypt(&n.into(), p).ok()?;
    // TLSInnerPlaintext: 내용 || 유형 || 0 패딩
    while inner.last() == Some(&0) {
        inner.pop();
    }
    let ty = inner.pop()?;
    Some((ty, inner))
}

/// 평문을 레코드로 봉인한다(패딩 없음).
pub fn seal(
    key: &[u8; 16],
    iv: &[u8; 12],
    seq: u64,
    ty: u8,
    data: &[u8],
) -> Vec<u8> {
    let mut inner = data.to_vec();
    inner.push(ty);
    let len = (inner.len() + 16) as u16;
    let mut rec = vec![0x17, 0x03, 0x03];
    rec.extend_from_slice(&len.to_be_bytes());
    let c = Aes128Gcm::new(key.into());
    let n = nonce(iv, seq);
    let p = Payload {
        msg: &inner,
        aad: &rec,
    };
    let ct = c.encrypt(&n.into(), p).unwrap();
    rec.extend_from_slice(&ct);
    rec
}
