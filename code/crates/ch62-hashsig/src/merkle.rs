//! WOTS+ 2^h 개를 머클 트리로 묶은 상태 유지(stateful) 서명.
//! XMSS·LMS 의 뼈대만 남긴 학습용 구현이다.
use crate::wots::{self, KeyPair};
use crate::{h, H32};

/// 내부 노드: H(seed, 높이, 위치, 왼쪽, 오른쪽)
fn node(seed: &H32, lvl: u32, idx: u32, l: &H32, r: &H32) -> H32 {
    h(&[seed, &lvl.to_be_bytes(), &idx.to_be_bytes(), l, r])
}

pub struct Signature {
    pub idx: u32,
    pub wots: Vec<H32>,
    pub auth: Vec<H32>, // 형제 노드 h 개
}

#[derive(Debug, PartialEq)]
pub enum Error {
    Exhausted,
}

pub struct Signer {
    seed: H32,
    leaves: Vec<KeyPair>,
    levels: Vec<Vec<H32>>, // levels[0] = 잎
    next: u32,             // 상태: 다음에 쓸 잎 번호
}

impl Signer {
    pub fn new(sk_seed: &H32, seed: &H32, height: u32) -> Self {
        let n = 1u32 << height;
        let leaves: Vec<KeyPair> =
            (0..n).map(|i| KeyPair::new(sk_seed, seed, i)).collect();
        let mut levels =
            vec![leaves.iter().map(|k| k.pk).collect::<Vec<_>>()];
        for lvl in 1..=height {
            let prev = &levels[lvl as usize - 1];
            let cur = prev
                .chunks(2)
                .enumerate()
                .map(|(i, p)| node(seed, lvl, i as u32, &p[0], &p[1]))
                .collect();
            levels.push(cur);
        }
        Signer {
            seed: *seed,
            leaves,
            levels,
            next: 0,
        }
    }

    pub fn root(&self) -> H32 {
        self.levels.last().unwrap()[0]
    }

    pub fn remaining(&self) -> u32 {
        self.leaves.len() as u32 - self.next
    }

    /// 상태를 먼저 전진시킨 뒤 서명한다(순서가 중요하다).
    pub fn sign(&mut self, msg: &[u8]) -> Result<Signature, Error> {
        if self.next as usize >= self.leaves.len() {
            return Err(Error::Exhausted);
        }
        let idx = self.next;
        self.next += 1; // 실전: 여기서 디스크에 기록·fsync
        let mh = h(&[&self.seed, &idx.to_be_bytes(), msg]);
        let wots = self.leaves[idx as usize].sign(&mh);
        let mut auth = Vec::new();
        let mut i = idx as usize;
        for lvl in &self.levels[..self.levels.len() - 1] {
            auth.push(lvl[i ^ 1]);
            i >>= 1;
        }
        Ok(Signature { idx, wots, auth })
    }
}

pub fn verify(seed: &H32, root: &H32, msg: &[u8], sig: &Signature) -> bool {
    if sig.wots.len() != wots::LEN {
        return false;
    }
    let mh = h(&[seed, &sig.idx.to_be_bytes(), msg]);
    let mut cur = wots::pk_from_sig(seed, sig.idx, &mh, &sig.wots);
    let mut i = sig.idx;
    for (lvl, sib) in sig.auth.iter().enumerate() {
        let (l, r) = if i & 1 == 0 { (&cur, sib) } else { (sib, &cur) };
        cur = node(seed, lvl as u32 + 1, i >> 1, l, r);
        i >>= 1;
    }
    cur == *root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_leaves_then_exhausted() {
        let seed = [9u8; 32];
        let mut s = Signer::new(&[7; 32], &seed, 3);
        let root = s.root();
        for k in 0..8 {
            let m = format!("message {k}");
            let sig = s.sign(m.as_bytes()).unwrap();
            assert_eq!(sig.idx, k);
            assert_eq!(sig.auth.len(), 3);
            assert!(verify(&seed, &root, m.as_bytes(), &sig));
            assert!(!verify(&seed, &root, b"other", &sig));
        }
        assert_eq!(s.remaining(), 0);
        assert_eq!(s.sign(b"one more").err(), Some(Error::Exhausted));
    }

    /// 백업에서 상태를 되돌리면 같은 잎으로 두 번 서명하게 된다.
    #[test]
    fn state_rollback_reuses_leaf() {
        let seed = [9u8; 32];
        let mut a = Signer::new(&[7; 32], &seed, 2);
        let mut b = Signer::new(&[7; 32], &seed, 2); // '복원된 백업'
        let s1 = a.sign(b"from primary").unwrap();
        let s2 = b.sign(b"from restored VM").unwrap();
        assert_eq!(s1.idx, s2.idx); // 일회용 키가 재사용됐다
    }
}
