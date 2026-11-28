//! SHA-256 카운터 모드 PRG: 시드 -> u32 벡터 (마스크 생성용)
use sha2::{Digest, Sha256};

pub fn expand(seed: &[u8], len: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(len);
    let mut ctr: u64 = 0;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(b"ch77-prg");
        h.update(seed);
        h.update(ctr.to_be_bytes());
        let blk = h.finalize();
        for c in blk.chunks(4) {
            if out.len() < len {
                out.push(u32::from_le_bytes(c.try_into().unwrap()));
            }
        }
        ctr += 1;
    }
    out
}

/// 결정적 테스트용 난수원 (실전은 OS 난수 사용)
pub struct TestRng(pub u64);

impl TestRng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        let d = Sha256::digest(self.0.to_le_bytes());
        u64::from_le_bytes(d[..8].try_into().unwrap())
    }
    pub fn field(&mut self) -> u64 {
        self.next_u64() % crate::field::P
    }
}
