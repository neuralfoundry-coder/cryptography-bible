//! 패딩 오라클 공격 (Vaudenay, 2002) 시연.
use crate::modes::{cbc_decrypt, unpad, Block};

/// 서버: 패딩이 맞는지만 알려 주는 복호화 서비스.
pub struct Server {
    key: Block,
    pub queries: usize,
}

impl Server {
    pub fn new(key: Block) -> Self {
        Server { key, queries: 0 }
    }

    /// iv || ct 를 받아 패딩 유효 여부만 돌려준다.
    pub fn check(&mut self, iv: &Block, ct: &Block) -> bool {
        self.queries += 1;
        let p = cbc_decrypt(&self.key, iv, ct);
        unpad(&p).is_some()
    }
}

/// 블록 하나 복구: D(ct) 의 중간값을 바이트 단위로 찾는다.
fn crack_block(srv: &mut Server, prev: &Block, ct: &Block) -> Block {
    let mut inter = [0u8; 16]; // I = D_K(ct)
    for pos in (0..16).rev() {
        let pv = (16 - pos) as u8; // 목표 패딩 값
        let mut iv = [0u8; 16];
        for j in pos + 1..16 {
            iv[j] = inter[j] ^ pv;
        }
        let mut found = None;
        for g in 0..=255u8 {
            iv[pos] = g;
            if !srv.check(&iv, ct) {
                continue;
            }
            // 마지막 바이트에서 우연히 02 02 가 된 경우 배제
            if pos == 15 {
                let mut t = iv;
                t[14] ^= 0xFF;
                if !srv.check(&t, ct) {
                    continue;
                }
            }
            found = Some(g);
            break;
        }
        inter[pos] = found.expect("오라클 응답 없음") ^ pv;
    }
    let mut p = [0u8; 16];
    for i in 0..16 {
        p[i] = inter[i] ^ prev[i];
    }
    p
}

/// 키 없이 전체 평문(패딩 포함)을 복구한다.
pub fn attack(srv: &mut Server, iv: &Block, ct: &[u8]) -> Vec<u8> {
    let mut prev = *iv;
    let mut out = Vec::new();
    for c in ct.chunks(16) {
        let c: Block = c.try_into().unwrap();
        out.extend_from_slice(&crack_block(srv, &prev, &c));
        prev = c;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{cbc_encrypt, pad};

    #[test]
    fn recovers_plaintext() {
        let key = *b"YELLOW SUBMARINE";
        let iv = *b"0123456789abcdef";
        let msg = b"attack at dawn; the password is hunter2";
        let ct = cbc_encrypt(&key, &iv, &pad(msg));
        let mut srv = Server::new(key);
        let rec = attack(&mut srv, &iv, &ct);
        assert_eq!(unpad(&rec).unwrap(), msg);
        // 블록당 평균 약 128 * 16 회 이하
        assert!(srv.queries < 256 * 16 * 3 + 100);
        println!("queries = {}", srv.queries);
    }
}
