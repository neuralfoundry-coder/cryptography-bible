//! E91: 얽힌 쌍의 상관과 CHSH 값 S 의 몬테카를로.
//! 싱글렛 상태에서 각도 a, b 로 측정하면
//! 두 결과가 같을 확률은 sin^2(a - b) 이다.
use crate::rng::Rng;
use std::f64::consts::PI;

/// 상관 E(a,b) 를 n 쌍으로 추정(결과는 +-1).
pub fn corr(a: f64, b: f64, n: usize, rng: &mut Rng) -> f64 {
    let p_same = (a - b).sin().powi(2);
    let mut sum = 0i64;
    for _ in 0..n {
        sum += if rng.unit() < p_same { 1 } else { -1 };
    }
    sum as f64 / n as f64
}

/// 국소 숨은 변수 모형: 쌍마다 공유 각도 lam 을
/// 정하고 각자 sign(cos(2(x - lam))) 를 낸다.
fn lhv_out(x: f64, lam: f64) -> i64 {
    if (2.0 * (x - lam)).cos() >= 0.0 {
        1
    } else {
        -1
    }
}

pub fn corr_lhv(a: f64, b: f64, n: usize, rng: &mut Rng) -> f64 {
    let mut sum = 0i64;
    for _ in 0..n {
        let lam = rng.unit() * PI;
        sum -= lhv_out(a, lam) * lhv_out(b, lam);
    }
    sum as f64 / n as f64
}

/// CHSH: S = E(a1,b1) - E(a1,b2) + E(a2,b1) + E(a2,b2)
/// 편광 각도 a1=0, a2=45, b1=22.5, b2=67.5 도.
pub fn chsh<F>(mut e: F) -> f64
where
    F: FnMut(f64, f64) -> f64,
{
    let d = PI / 180.0;
    let (a1, a2) = (0.0, 45.0 * d);
    let (b1, b2) = (22.5 * d, 67.5 * d);
    e(a1, b1) - e(a1, b2) + e(a2, b1) + e(a2, b2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantum_violates_bell() {
        let mut r = Rng::new(3);
        let s = chsh(|a, b| corr(a, b, 100_000, &mut r));
        // 이론값 |S| = 2 sqrt 2 = 2.828
        assert!((s.abs() - 2.828).abs() < 0.03, "{s}");
    }

    #[test]
    fn local_model_obeys_bell() {
        let mut r = Rng::new(5);
        let s = chsh(|a, b| corr_lhv(a, b, 100_000, &mut r));
        assert!(s.abs() <= 2.03, "{s}");
    }

    #[test]
    fn same_angle_anticorrelated() {
        let mut r = Rng::new(9);
        assert_eq!(corr(0.3, 0.3, 1000, &mut r), -1.0);
    }
}
