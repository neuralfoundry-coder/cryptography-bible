//! ECDLP: Q = [k]G 에서 k 찾기. 아기걸음-거인걸음.
use crate::curve::{Curve, Point};
use std::collections::HashMap;

/// O(sqrt(n)) 시간·공간. n 은 G 의 위수.
pub fn bsgs(c: &Curve, g: Point, q: Point, n: u64) -> Option<u64> {
    let m = (n as f64).sqrt().ceil() as u64;
    // 아기걸음: jG (j = 0..m) 를 표에 저장
    let mut table = HashMap::new();
    let mut cur = Point::Inf;
    for j in 0..m {
        table.entry(cur).or_insert(j);
        cur = c.add(cur, g);
    }
    // 거인걸음: Q - i(mG) 가 표에 있는지
    let step = c.neg(c.mul(m, g));
    let mut gamma = q;
    for i in 0..=m {
        if let Some(&j) = table.get(&gamma) {
            return Some((i * m + j) % n);
        }
        gamma = c.add(gamma, step);
    }
    None
}

impl std::hash::Hash for Point {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match self {
            Point::Inf => 0u8.hash(h),
            Point::Aff(x, y) => (1u8, x, y).hash(h),
        }
    }
}
