//! 생일 공격: 표 방식과 메모리 없는 rho 방식.
use crate::toy::th_salted;
use std::collections::HashMap;

/// 표 방식. 반환: (x1, x2, 해시 계산 횟수)
pub fn table_collision(n: u32, salt: u64) -> (u64, u64, u64) {
    let mut seen: HashMap<u64, u64> = HashMap::new();
    for x in 0u64.. {
        let d = th_salted(n, salt, x);
        if let Some(&y) = seen.get(&d) {
            return (y, x, x + 1);
        }
        seen.insert(d, x);
    }
    unreachable!()
}

/// 플로이드 순환 탐지. 메모리 O(1).
/// 시작점이 이미 순환 위에 있으면 None.
pub fn rho_collision(n: u32, salt: u64, seed: u64) -> Option<(u64, u64)> {
    let f = |x: u64| th_salted(n, salt, x);
    // 1단계: 거북이와 토끼가 순환 안에서 만난다.
    let (mut t, mut h) = (f(seed), f(f(seed)));
    while t != h {
        t = f(t);
        h = f(f(h));
    }
    // 2단계: 한쪽을 시작점으로 되돌려 한 걸음씩.
    let mut a = seed;
    let mut b = t;
    if a == b {
        return None;
    }
    loop {
        let (fa, fb) = (f(a), f(b));
        if fa == fb {
            return Some((a, b)); // a != b, f(a) == f(b)
        }
        a = fa;
        b = fb;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_finds_real_collision() {
        let (a, b, _) = table_collision(32, 7);
        assert_ne!(a, b);
        assert_eq!(th_salted(32, 7, a), th_salted(32, 7, b));
    }

    #[test]
    fn average_close_to_sqrt() {
        // n = 24: 기대값 sqrt(pi/2 * 2^24) 약 5134
        let runs = 40;
        let total: u64 = (0..runs).map(|s| table_collision(24, s).2).sum();
        let avg = total as f64 / runs as f64;
        assert!(avg > 3000.0 && avg < 8000.0, "avg = {avg}");
    }

    #[test]
    fn rho_finds_collision() {
        let (a, b) =
            (1..).find_map(|seed| rho_collision(28, 3, seed)).unwrap();
        assert_ne!(a, b);
        assert_eq!(th_salted(28, 3, a), th_salted(28, 3, b));
    }
}
