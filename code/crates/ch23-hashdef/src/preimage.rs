//! 역상과 제2 역상: 전수 탐색밖에 방법이 없다.
use crate::toy::th_salted;

/// target 의 역상을 찾는다. 반환: (x, 시도 횟수)
pub fn preimage(n: u32, salt: u64, target: u64) -> (u64, u64) {
    (0u64..)
        .find(|&x| th_salted(n, salt, x) == target)
        .map(|x| (x, x + 1))
        .unwrap()
}

/// m 과 같은 해시를 갖는, m 이 아닌 입력.
pub fn second_preimage(n: u32, salt: u64, m: u64) -> u64 {
    let t = th_salted(n, salt, m);
    (0u64..)
        .map(|i| i.wrapping_add(1 << 40))
        .find(|&x| x != m && th_salted(n, salt, x) == t)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preimage_cost_about_2n() {
        // n = 16 이면 평균 2^16 = 65536 회
        let runs = 20u64;
        let total: u64 = (0..runs).map(|s| preimage(16, s, 0xBEEF).1).sum();
        let avg = total as f64 / runs as f64;
        assert!(avg > 20_000.0 && avg < 200_000.0, "avg = {avg}");
    }

    #[test]
    fn second_preimage_works() {
        let x = second_preimage(16, 1, 42);
        assert_ne!(x, 42);
        assert_eq!(th_salted(16, 1, x), th_salted(16, 1, 42));
    }
}
