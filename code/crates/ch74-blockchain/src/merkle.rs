//! RFC 6962(인증서 투명성) 방식 머클 트리.
//! 잎: H(0x00 || d), 내부 노드: H(0x01 || L || R).
use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

pub fn leaf_hash(d: &[u8]) -> Hash {
    let mut h = Sha256::new();
    h.update([0u8]);
    h.update(d);
    h.finalize().into()
}

pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update([1u8]);
    h.update(l);
    h.update(r);
    h.finalize().into()
}

/// n 보다 작은 가장 큰 2의 거듭제곱(n > 1).
fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

/// 머클 트리 해시(MTH). 빈 트리는 SHA-256("").
pub fn root(leaves: &[&[u8]]) -> Hash {
    match leaves.len() {
        0 => Sha256::digest(b"").into(),
        1 => leaf_hash(leaves[0]),
        n => {
            let k = split(n);
            node_hash(&root(&leaves[..k]), &root(&leaves[k..]))
        }
    }
}

/// 포함 증명: 잎에서 뿌리 방향으로 형제 해시 목록.
pub fn prove(leaves: &[&[u8]], m: usize) -> Vec<Hash> {
    let n = leaves.len();
    if n <= 1 {
        return Vec::new();
    }
    let k = split(n);
    if m < k {
        let mut p = prove(&leaves[..k], m);
        p.push(root(&leaves[k..]));
        p
    } else {
        let mut p = prove(&leaves[k..], m - k);
        p.push(root(&leaves[..k]));
        p
    }
}

/// RFC 9162 2.1.3.2 의 검증 알고리즘.
pub fn verify(
    leaf: &[u8],
    m: usize,
    n: usize,
    proof: &[Hash],
    rt: &Hash,
) -> bool {
    if m >= n {
        return false;
    }
    let (mut f, mut sn) = (m, n - 1);
    let mut r = leaf_hash(leaf);
    for p in proof {
        if sn == 0 {
            return false;
        }
        if f & 1 == 1 || f == sn {
            r = node_hash(p, &r);
            if f & 1 == 0 {
                while f & 1 == 0 && f != 0 {
                    f >>= 1;
                    sn >>= 1;
                }
            }
        } else {
            r = node_hash(&r, p);
        }
        f >>= 1;
        sn >>= 1;
    }
    sn == 0 && &r == rt
}

/// 비트코인식 순진한 트리: 도메인 분리 없음, 홀수면
/// 마지막을 복제. CVE-2012-2459 의 원인.
pub fn naive_root(leaves: &[Hash]) -> Hash {
    let mut lv = leaves.to_vec();
    while lv.len() > 1 {
        if lv.len() % 2 == 1 {
            lv.push(*lv.last().unwrap());
        }
        lv = lv
            .chunks(2)
            .map(|c| {
                let mut h = Sha256::new();
                h.update(c[0]);
                h.update(c[1]);
                h.finalize().into()
            })
            .collect();
    }
    lv[0]
}
