//! SSH 이진 패킷 계층의 순서 번호와 Terrapin 공격 모형.
//! MAC = HMAC(k, seq || payload). 순서 번호는 암묵적이다.
use hmac::{Hmac, Mac};
use sha2::Sha256;

type H = Hmac<Sha256>;

pub const IGNORE: u8 = 2;
pub const NEWKEYS: u8 = 21;
pub const EXT_INFO: u8 = 7;

#[derive(Clone, Debug, PartialEq)]
pub enum Pkt {
    /// 암호화 전: 평문 패킷(메시지 번호, 내용)
    Plain(u8, Vec<u8>),
    /// 보호된 패킷: (내용, 태그)
    Sealed(Vec<u8>, Vec<u8>),
}

fn tag(k: &[u8], seq: u32, p: &[u8]) -> Vec<u8> {
    let mut m = H::new_from_slice(k).unwrap();
    m.update(&seq.to_be_bytes());
    m.update(p);
    m.finalize().into_bytes().to_vec()
}

/// 송신자: 순서 번호는 모든 패킷마다 1 증가한다.
pub struct Sender {
    pub seq: u32,
    pub key: Vec<u8>,
    pub strict: bool,
    pub keyed: bool,
}

impl Sender {
    pub fn plain(&mut self, t: u8) -> Pkt {
        self.seq += 1;
        Pkt::Plain(t, vec![])
    }
    pub fn newkeys(&mut self) -> Pkt {
        self.seq += 1;
        self.keyed = true;
        if self.strict {
            self.seq = 0; // strict kex: NEWKEYS 뒤 0 으로 재설정
        }
        Pkt::Plain(NEWKEYS, vec![])
    }
    pub fn sealed(&mut self, body: &[u8]) -> Pkt {
        let t = tag(&self.key, self.seq, body);
        self.seq += 1;
        Pkt::Sealed(body.to_vec(), t)
    }
}

/// 수신자: 받은 패킷을 처리하고 인증된 내용 목록을 남긴다.
pub struct Receiver {
    pub seq: u32,
    pub key: Vec<u8>,
    pub strict: bool,
    pub keyed: bool,
    pub got: Vec<Vec<u8>>,
}

impl Receiver {
    pub fn recv(&mut self, p: &Pkt) -> Result<(), &'static str> {
        match p {
            Pkt::Plain(t, _) if self.keyed => {
                let _ = t;
                Err("평문 패킷 거부")
            }
            Pkt::Plain(NEWKEYS, _) => {
                self.seq += 1;
                self.keyed = true;
                if self.strict {
                    self.seq = 0;
                }
                Ok(())
            }
            Pkt::Plain(_, _) if self.strict => {
                Err("strict: 예상 밖 메시지")
            }
            Pkt::Plain(_, _) => {
                self.seq += 1;
                Ok(())
            }
            Pkt::Sealed(b, t) => {
                if tag(&self.key, self.seq, b) != *t {
                    return Err("MAC 실패");
                }
                self.seq += 1;
                self.got.push(b.clone());
                Ok(())
            }
        }
    }
}

/// 서버→클라이언트 방향에서 Terrapin 을 시도한다.
/// 반환: 클라이언트가 받아들인 보호 메시지들.
pub fn attack(strict: bool) -> Result<Vec<Vec<u8>>, &'static str> {
    let key = b"k".to_vec();
    let mut s = Sender {
        seq: 0,
        key: key.clone(),
        strict,
        keyed: false,
    };
    let mut c = Receiver {
        seq: 0,
        key,
        strict,
        keyed: false,
        got: vec![],
    };
    // 서버가 보내는 정상 흐름 (KEXINIT, KEX 응답 등)
    let wire = vec![
        s.plain(20),
        s.plain(31),
        s.newkeys(),
        s.sealed(b"EXT_INFO: server-sig-algs, ping"),
        s.sealed(b"USERAUTH ..."),
    ];
    // 공격자: NEWKEYS 전에 IGNORE 를 끼우고,
    // 암호화 뒤 첫 패킷(EXT_INFO)을 지운다.
    let forged = vec![
        wire[0].clone(),
        Pkt::Plain(IGNORE, vec![]),
        wire[1].clone(),
        wire[2].clone(),
        wire[4].clone(),
    ];
    for p in &forged {
        c.recv(p)?;
    }
    Ok(c.got)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrapin_succeeds_without_strict() {
        let got = attack(false).unwrap();
        // EXT_INFO 가 조용히 사라졌는데 MAC 은 모두 통과
        assert_eq!(got, vec![b"USERAUTH ...".to_vec()]);
    }

    #[test]
    fn strict_kex_blocks_terrapin() {
        assert!(attack(true).is_err());
    }
}
