//! RFC 9162(CT v2) 머클 트리: 포함 증명과 일관성 증명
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

/// n 보다 작은 가장 큰 2의 거듭제곱 (n > 1)
fn split(n: usize) -> usize {
    let mut k = 1;
    while k << 1 < n {
        k <<= 1;
    }
    k
}

/// MTH(D[n])
pub fn root(d: &[Vec<u8>]) -> Hash {
    match d.len() {
        0 => Sha256::digest([]).into(),
        1 => leaf_hash(&d[0]),
        n => {
            let k = split(n);
            node_hash(&root(&d[..k]), &root(&d[k..]))
        }
    }
}

/// PATH(m, D[n])
pub fn inclusion_proof(m: usize, d: &[Vec<u8>]) -> Vec<Hash> {
    let n = d.len();
    if n <= 1 {
        return vec![];
    }
    let k = split(n);
    if m < k {
        let mut p = inclusion_proof(m, &d[..k]);
        p.push(root(&d[k..]));
        p
    } else {
        let mut p = inclusion_proof(m - k, &d[k..]);
        p.push(root(&d[..k]));
        p
    }
}

pub fn verify_inclusion(
    idx: usize,
    size: usize,
    leaf: &Hash,
    path: &[Hash],
    root: &Hash,
) -> bool {
    if idx >= size {
        return false;
    }
    let (mut fn_, mut sn, mut r) = (idx, size - 1, *leaf);
    for p in path {
        if sn == 0 {
            return false;
        }
        if fn_ & 1 == 1 || fn_ == sn {
            r = node_hash(p, &r);
            while fn_ & 1 == 0 && fn_ != 0 {
                fn_ >>= 1;
                sn >>= 1;
            }
        } else {
            r = node_hash(&r, p);
        }
        fn_ >>= 1;
        sn >>= 1;
    }
    sn == 0 && &r == root
}

fn subproof(m: usize, d: &[Vec<u8>], b: bool) -> Vec<Hash> {
    let n = d.len();
    if m == n {
        return if b { vec![] } else { vec![root(d)] };
    }
    let k = split(n);
    if m <= k {
        let mut p = subproof(m, &d[..k], b);
        p.push(root(&d[k..]));
        p
    } else {
        let mut p = subproof(m - k, &d[k..], false);
        p.push(root(&d[..k]));
        p
    }
}

/// PROOF(m, D[n]): 크기 m 트리가 크기 n 트리의 접두임을 증명
pub fn consistency_proof(m: usize, d: &[Vec<u8>]) -> Vec<Hash> {
    subproof(m, d, true)
}

pub fn verify_consistency(
    m: usize,
    n: usize,
    old: &Hash,
    new: &Hash,
    proof: &[Hash],
) -> bool {
    if m == 0 || m > n {
        return false;
    }
    if m == n {
        return proof.is_empty() && old == new;
    }
    let mut path = proof.to_vec();
    if m.is_power_of_two() {
        path.insert(0, *old);
    }
    if path.is_empty() {
        return false;
    }
    let (mut fn_, mut sn) = (m - 1, n - 1);
    while fn_ & 1 == 1 {
        fn_ >>= 1;
        sn >>= 1;
    }
    let (mut fr, mut sr) = (path[0], path[0]);
    for c in &path[1..] {
        if sn == 0 {
            return false;
        }
        if fn_ & 1 == 1 || fn_ == sn {
            fr = node_hash(c, &fr);
            sr = node_hash(c, &sr);
            while fn_ & 1 == 0 && fn_ != 0 {
                fn_ >>= 1;
                sn >>= 1;
            }
        } else {
            sr = node_hash(&sr, c);
        }
        fn_ >>= 1;
        sn >>= 1;
    }
    &fr == old && &sr == new && sn == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(n: usize) -> Vec<Vec<u8>> {
        (0..n).map(|i| format!("cert-{i}").into_bytes()).collect()
    }

    #[test]
    fn all_inclusion_proofs() {
        for n in 1..=17 {
            let d = log(n);
            let r = root(&d);
            for i in 0..n {
                let p = inclusion_proof(i, &d);
                let lh = leaf_hash(&d[i]);
                assert!(verify_inclusion(i, n, &lh, &p, &r));
                let bad = leaf_hash(b"evil");
                assert!(!verify_inclusion(i, n, &bad, &p, &r));
            }
        }
    }

    #[test]
    fn all_consistency_proofs() {
        for n in 1..=17 {
            let d = log(n);
            let rn = root(&d);
            for m in 1..=n {
                let rm = root(&d[..m]);
                let p = consistency_proof(m, &d);
                assert!(verify_consistency(m, n, &rm, &rn, &p));
            }
        }
    }

    #[test]
    fn rewritten_history_detected() {
        let mut d = log(10);
        let old = root(&d[..6]);
        d[2] = b"backdated-cert".to_vec(); // 과거 항목 바꿔치기
        let p = consistency_proof(6, &d);
        assert!(!verify_consistency(6, 10, &old, &root(&d), &p));
    }

    #[test]
    fn known_proof_shape() {
        // RFC 9162 2.1.5 예: 크기 7 트리, 크기 3 -> 4 원소 증명
        let d = log(7);
        assert_eq!(consistency_proof(3, &d).len(), 4);
        assert_eq!(consistency_proof(4, &d).len(), 1);
        assert_eq!(consistency_proof(6, &d).len(), 3);
    }
}
