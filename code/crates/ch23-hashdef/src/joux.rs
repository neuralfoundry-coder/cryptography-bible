//! 주(Joux) 다중 충돌: k번의 생일 공격으로 2^k 충돌.
use crate::md::{compress, BLOCK};
use std::collections::HashMap;

/// 상태를 n비트로 줄인 압축 함수(실험용).
fn f(n: u32, h: u32, m: u64) -> u32 {
    let mask = if n == 32 { u32::MAX } else { (1 << n) - 1 };
    compress(h, &m.to_be_bytes()) & mask
}

/// 상태 h 에서 같은 출력을 내는 두 블록을 찾는다.
fn collide(n: u32, h: u32, stage: u64) -> (u64, u64, u32) {
    let mut seen: HashMap<u32, u64> = HashMap::new();
    for i in 0u64.. {
        let m = (stage << 40) | i;
        let o = f(n, h, m);
        if let Some(&p) = seen.get(&o) {
            return (p, m, o);
        }
        seen.insert(o, m);
    }
    unreachable!()
}

/// k단계 블록 쌍과 최종 상태.
pub fn multicollision(n: u32, k: usize) -> (Vec<(u64, u64)>, u32) {
    let mut h = crate::md::IV & ((1u64 << n) - 1) as u32;
    let mut pairs = Vec::new();
    for s in 0..k {
        let (a, b, o) = collide(n, h, s as u64);
        pairs.push((a, b));
        h = o;
    }
    (pairs, h)
}

/// 선택 비트열 sel 로 2^k 개 메시지 중 하나를 고른다.
pub fn pick(pairs: &[(u64, u64)], sel: u32) -> Vec<[u8; BLOCK]> {
    pairs
        .iter()
        .enumerate()
        .map(|(i, &(a, b))| {
            let m = if sel >> i & 1 == 0 { a } else { b };
            m.to_be_bytes()
        })
        .collect()
}

/// 실험용 해시 체인(n비트 상태).
pub fn run(n: u32, blocks: &[[u8; BLOCK]]) -> u32 {
    let mut h = crate::md::IV & ((1u64 << n) - 1) as u32;
    for b in blocks {
        h = f(n, h, u64::from_be_bytes(*b));
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn two_to_the_k_messages_one_digest() {
        let (n, k) = (24, 8);
        let (pairs, fin) = multicollision(n, k);
        let mut msgs = HashSet::new();
        for sel in 0..(1u32 << k) {
            let m = pick(&pairs, sel);
            assert_eq!(run(n, &m), fin);
            msgs.insert(m);
        }
        assert_eq!(msgs.len(), 256); // 모두 서로 다르다
    }
}
