//! SHA-256 이진 머클 트리. 잎 개수는 2의 거듭제곱.
use crate::field::F;
use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

fn leaf(v: F) -> Hash {
    let mut h = Sha256::new();
    h.update([0u8]); // 잎/내부 노드 도메인 분리
    h.update(v.to_bytes());
    h.finalize().into()
}

fn node(l: &Hash, r: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update([1u8]);
    h.update(l);
    h.update(r);
    h.finalize().into()
}

pub struct Tree {
    /// levels[0] = 잎 해시, 마지막 = [루트]
    levels: Vec<Vec<Hash>>,
}

impl Tree {
    pub fn new(vals: &[F]) -> Tree {
        assert!(vals.len().is_power_of_two());
        let mut levels: Vec<Vec<Hash>> =
            vec![vals.iter().map(|&v| leaf(v)).collect()];
        while levels.last().unwrap().len() > 1 {
            let prev: &Vec<Hash> = levels.last().unwrap();
            let next = prev.chunks(2).map(|p| node(&p[0], &p[1])).collect();
            levels.push(next);
        }
        Tree { levels }
    }
    pub fn root(&self) -> Hash {
        self.levels.last().unwrap()[0]
    }
    /// 잎 i 의 인증 경로(형제 해시들).
    pub fn path(&self, mut i: usize) -> Vec<Hash> {
        let mut p = vec![];
        for lv in &self.levels[..self.levels.len() - 1] {
            p.push(lv[i ^ 1]);
            i >>= 1;
        }
        p
    }
}

pub fn verify_path(root: &Hash, mut i: usize, v: F, path: &[Hash]) -> bool {
    let mut h = leaf(v);
    for s in path {
        h = if i & 1 == 0 { node(&h, s) } else { node(s, &h) };
        i >>= 1;
    }
    &h == root
}
