//! 랜덤 오라클의 게으른 표본추출(lazy sampling).
use crate::rand_bytes;
use std::collections::HashMap;

/// 처음 묻는 질의에만 새 난수를 뽑아 표에 적는다.
#[derive(Default)]
pub struct RandomOracle {
    table: HashMap<Vec<u8>, [u8; 32]>,
}

impl RandomOracle {
    pub fn query(&mut self, x: &[u8]) -> [u8; 32] {
        *self.table.entry(x.to_vec()).or_insert_with(rand_bytes)
    }

    /// 지금까지 적이 물어 본 질의 수.
    pub fn queries(&self) -> usize {
        self.table.len()
    }

    /// 리덕션이 쓰는 "프로그래밍": 답을 미리 심는다.
    pub fn program(&mut self, x: &[u8], y: [u8; 32]) -> bool {
        if self.table.contains_key(x) {
            return false; // 이미 답했다면 바꿀 수 없다
        }
        self.table.insert(x.to_vec(), y);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consistent_and_programmable() {
        let mut ro = RandomOracle::default();
        let a = ro.query(b"hello");
        assert_eq!(a, ro.query(b"hello"));
        assert_ne!(a, ro.query(b"world"));
        assert!(ro.program(b"secret", [7; 32]));
        assert_eq!(ro.query(b"secret"), [7; 32]);
        assert!(!ro.program(b"hello", [0; 32]));
        assert_eq!(ro.queries(), 3);
    }
}
