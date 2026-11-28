//! 머클 퍼즐(1974) 시뮬레이션.
//! 퍼즐 = 약한 키(2^bits)로 잠근 (식별자, 세션 키).
use sha2::{Digest, Sha256};

fn pad(weak: u32, i: usize) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(weak.to_le_bytes());
    h.update((i as u64).to_le_bytes());
    h.finalize().into()
}

/// 퍼즐 평문: "PZ" + id(4) + key(8), 나머지 0.
pub struct Puzzle(pub [u8; 32]);

fn seal(weak: u32, id: u32, key: u64) -> Puzzle {
    let mut m = [0u8; 32];
    m[..2].copy_from_slice(b"PZ");
    m[2..6].copy_from_slice(&id.to_le_bytes());
    m[6..14].copy_from_slice(&key.to_le_bytes());
    let k = pad(weak, 0);
    for (a, b) in m.iter_mut().zip(k) {
        *a ^= b;
    }
    Puzzle(m)
}

/// 앨리스: n 개의 퍼즐과 (id -> key) 표를 만든다.
pub fn make(n: u32, bits: u32, seed: u64) -> (Vec<Puzzle>, Vec<u64>) {
    let mut keys = Vec::new();
    let mut pz = Vec::new();
    let mut s = seed;
    for id in 0..n {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = s;
        let weak = (s >> 40) as u32 & ((1 << bits) - 1);
        keys.push(key);
        pz.push(seal(weak, id, key));
    }
    (pz, keys)
}

/// 밥(또는 이브): 약한 키를 전수 조사해 퍼즐 하나를 푼다.
/// 돌려주는 값: (id, key, 시도 횟수)
pub fn solve(p: &Puzzle, bits: u32) -> (u32, u64, u64) {
    for w in 0..(1u32 << bits) {
        let k = pad(w, 0);
        let mut m = p.0;
        for (a, b) in m.iter_mut().zip(k) {
            *a ^= b;
        }
        if &m[..2] == b"PZ" && m[14..].iter().all(|&x| x == 0) {
            let id = u32::from_le_bytes(m[2..6].try_into().unwrap());
            let key = u64::from_le_bytes(m[6..14].try_into().unwrap());
            return (id, key, w as u64 + 1);
        }
    }
    panic!("unsolvable")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bob_agrees_eve_pays_quadratic() {
        let (n, bits) = (256, 8);
        let (pz, keys) = make(n, bits, 42);
        // 밥은 하나를 골라 푼다: 약 2^bits 번
        let (id, key, _) = solve(&pz[137], bits);
        assert_eq!(keys[id as usize], key);
        // 이브는 id 를 들었지만 어느 퍼즐인지 몰라
        // 평균 n/2 개를 풀어야 한다
        let mut work = 0;
        for p in &pz {
            let (i, k, w) = solve(p, bits);
            work += w;
            if i == id {
                assert_eq!(k, key);
                break;
            }
        }
        assert!(work > 1000);
    }
}
