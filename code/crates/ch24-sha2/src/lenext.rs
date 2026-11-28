//! 길이 확장 공격: H(비밀 || 메시지) 는 MAC이 아니다.
use crate::sha256::{padding, sha256, Sha256};

/// 순진한 서버: tag = SHA-256(key || msg)
pub struct NaiveServer {
    key: Vec<u8>,
}

impl NaiveServer {
    pub fn new(key: &[u8]) -> Self {
        NaiveServer { key: key.to_vec() }
    }
    pub fn sign(&self, msg: &[u8]) -> [u8; 32] {
        sha256(&[&self.key[..], msg].concat())
    }
    pub fn verify(&self, msg: &[u8], tag: &[u8; 32]) -> bool {
        // (실전이라면 상수 시간 비교가 필요하다)
        &self.sign(msg) == tag
    }
}

/// 다이제스트 32바이트를 체인 값 8워드로 되돌린다.
fn state_of(tag: &[u8; 32]) -> [u32; 8] {
    let mut h = [0u32; 8];
    for (x, c) in h.iter_mut().zip(tag.chunks_exact(4)) {
        *x = u32::from_be_bytes(c.try_into().unwrap());
    }
    h
}

/// 키 길이 key_len 을 가정하고 위조한다.
/// 반환: (위조 메시지, 위조 태그). 키는 쓰지 않는다!
pub fn forge(
    msg: &[u8],
    tag: &[u8; 32],
    key_len: usize,
    ext: &[u8],
) -> (Vec<u8>, [u8; 32]) {
    let orig = (key_len + msg.len()) as u64;
    let glue = padding(orig);
    // 서버가 실제로 해시한 길이 = 원래 길이 + 접착 패딩
    let done = orig + glue.len() as u64;
    let mut s = Sha256::from_state(state_of(tag), done);
    s.update(ext);
    let forged_msg = [msg, &glue[..], ext].concat();
    (forged_msg, s.finalize())
}

/// 키 길이를 모르면 서버를 오라클 삼아 하나씩 시도한다.
pub fn attack(
    srv: &NaiveServer,
    msg: &[u8],
    tag: &[u8; 32],
    ext: &[u8],
) -> Option<(usize, Vec<u8>)> {
    (0..64).find_map(|kl| {
        let (m, t) = forge(msg, tag, kl, ext);
        srv.verify(&m, &t).then_some((kl, m))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hmac::{Hmac, Mac};

    const MSG: &[u8] = b"user=guest&role=reader";
    const EXT: &[u8] = b"&role=admin";

    #[test]
    fn forgery_verifies() {
        let srv = NaiveServer::new(b"super-secret-key-1234");
        let tag = srv.sign(MSG);
        let (kl, m) = attack(&srv, MSG, &tag, EXT).unwrap();
        assert_eq!(kl, 21);
        assert!(m.ends_with(EXT));
        assert!(m.starts_with(MSG));
    }

    #[test]
    fn hmac_resists() {
        type H = Hmac<sha2::Sha256>;
        let key = b"super-secret-key-1234";
        let mut mac = H::new_from_slice(key).unwrap();
        mac.update(MSG);
        let tag: [u8; 32] = mac.finalize().into_bytes().into();
        // 같은 수법으로 만든 태그는 HMAC 검증을 통과하지 못한다.
        for kl in 0..64 {
            let (m, t) = forge(MSG, &tag, kl, EXT);
            let mut v = H::new_from_slice(key).unwrap();
            v.update(&m);
            assert!(v.verify_slice(&t).is_err());
        }
    }
}
