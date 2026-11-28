//! 알리바바 동굴 시뮬레이션: 사기꾼의 성공 확률
use rand::Rng;

/// 한 라운드. knows 이면 항상 통과.
/// 모르면 미리 고른 길과 도전이 같을 때만 통과.
pub fn round<R: Rng>(rng: &mut R, knows: bool) -> bool {
    let entered: bool = rng.gen(); // 증명자가 들어간 길
    let asked: bool = rng.gen(); // 검증자가 부른 길
    knows || entered == asked
}

/// k 라운드를 모두 통과해야 수락
pub fn run<R: Rng>(rng: &mut R, knows: bool, k: u32) -> bool {
    (0..k).all(|_| round(rng, knows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn cheater_rate_is_about_2_pow_minus_k() {
        let mut rng = StdRng::seed_from_u64(42);
        let trials = 200_000;
        let k = 5;
        let ok = (0..trials).filter(|_| run(&mut rng, false, k)).count();
        let rate = ok as f64 / trials as f64;
        assert!((rate - 1.0 / 32.0).abs() < 0.003, "{rate}");
    }

    #[test]
    fn honest_always_passes() {
        let mut rng = StdRng::seed_from_u64(0);
        assert!(run(&mut rng, true, 40));
    }
}
