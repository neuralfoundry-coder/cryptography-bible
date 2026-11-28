//! 생일 문제: 정확한 확률, 근사식, 실험.
use crate::rng::SplitMix64;
use std::collections::HashSet;

/// N 칸에 q 개를 던졌을 때 충돌 확률(정확).
pub fn exact(q: u64, n: f64) -> f64 {
    let mut none = 1.0;
    for i in 0..q {
        none *= 1.0 - i as f64 / n;
    }
    1.0 - none
}

/// 근사식 1 - exp(-q(q-1)/2N).
pub fn approx(q: u64, n: f64) -> f64 {
    let q = q as f64;
    1.0 - (-q * (q - 1.0) / (2.0 * n)).exp()
}

/// bits 비트로 자른 값에서 첫 충돌까지 뽑은 개수.
pub fn first_collision(bits: u32, seed: u64) -> u64 {
    let mut g = SplitMix64(seed);
    let mask = (1u64 << bits) - 1;
    let mut seen = HashSet::new();
    let mut count = 0;
    loop {
        count += 1;
        if !seen.insert(g.next_u64() & mask) {
            return count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_23_people() {
        let p = exact(23, 365.0);
        assert!((p - 0.5073).abs() < 1e-4);
        assert!((approx(23, 365.0) - p).abs() < 0.01);
    }

    #[test]
    fn mean_close_to_sqrt_pi_n_over_2() {
        // 32비트: 기대값 ≈ sqrt(πN/2) ≈ 82137
        let trials = 200;
        let sum: u64 = (0..trials).map(|s| first_collision(32, s)).sum();
        let mean = sum as f64 / trials as f64;
        let want = (std::f64::consts::PI * 2f64.powi(32) / 2.0).sqrt();
        assert!((mean / want - 1.0).abs() < 0.15, "{mean}");
    }
}
