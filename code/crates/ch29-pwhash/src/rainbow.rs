//! 장난감 레인보우 테이블: 6자리 PIN, SHA-256.
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub const SPACE: u64 = 1_000_000;

pub fn h(pin: u64) -> [u8; 32] {
    Sha256::digest(format!("{pin:06}")).into()
}

/// 축약 함수 R_i: 해시를 다시 PIN 공간으로.
/// 열 번호 i 를 섞어 체인 병합을 줄인다.
pub fn reduce(d: &[u8; 32], i: u64) -> u64 {
    let mut x = [0u8; 8];
    x.copy_from_slice(&d[..8]);
    (u64::from_le_bytes(x).wrapping_add(i)) % SPACE
}

pub struct Table {
    pub len: u64,
    /// 끝점 -> 시작점
    pub ends: HashMap<u64, u64>,
}

impl Table {
    pub fn build(starts: impl Iterator<Item = u64>, len: u64) -> Self {
        let mut ends = HashMap::new();
        for s in starts {
            let mut p = s;
            for i in 0..len {
                p = reduce(&h(p), i);
            }
            ends.insert(p, s);
        }
        Table { len, ends }
    }

    /// 표적 해시의 원상을 찾는다.
    pub fn lookup(&self, target: &[u8; 32]) -> Option<u64> {
        // 표적이 열 col 에 있었다고 가정하고 끝까지 진행
        for col in (0..self.len).rev() {
            let mut p = reduce(target, col);
            for i in col + 1..self.len {
                p = reduce(&h(p), i);
            }
            if let Some(&s) = self.ends.get(&p) {
                // 시작점에서 다시 걸어 가며 확인
                let mut q = s;
                for i in 0..self.len {
                    if &h(q) == target {
                        return Some(q);
                    }
                    q = reduce(&h(q), i);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_many_pins() {
        // 체인 4000개 x 길이 500 = 200만 칸 (공간의 2배)
        let t = Table::build((0..4000).map(|i| i * 250), 500);
        let mut found = 0;
        for pin in (0..SPACE).step_by(9973).take(100) {
            if t.lookup(&h(pin)) == Some(pin) {
                found += 1;
            }
        }
        // 저장은 4000쌍뿐인데 상당수를 찾는다
        assert!(found > 30, "found = {found}");
    }

    #[test]
    fn salt_defeats_table() {
        // 솔트가 붙으면 같은 PIN 도 해시가 다르다
        let salted: [u8; 32] = Sha256::digest(b"x9Q2:123456").into();
        assert_ne!(salted, h(123456));
    }
}
