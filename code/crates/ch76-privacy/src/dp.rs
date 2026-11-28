//! 차분 프라이버시: 라플라스 메커니즘과 무작위 응답.
//! 난수는 시연용 xorshift — 실전은 OS 난수와
//! 부동소수점 공격 방어(스냅핑 등)가 필요하다.
pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let y = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        // (0, 1) 열린 구간: 0 을 피한다.
        ((y >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
}

/// Lap(0, b) 표본: 역 CDF 로 만든다.
pub fn laplace(b: f64, rng: &mut Rng) -> f64 {
    let u = rng.unit() - 0.5;
    -b * u.signum() * (1.0 - 2.0 * u.abs()).ln()
}

/// 민감도 `sens` 인 질의 값에 eps-DP 잡음을 더한다.
pub fn laplace_mech(v: f64, sens: f64, eps: f64, rng: &mut Rng) -> f64 {
    v + laplace(sens / eps, rng)
}

/// 개수 질의: 조건을 만족하는 행 수 + 잡음(민감도 1).
pub fn dp_count<T>(
    rows: &[T],
    pred: impl Fn(&T) -> bool,
    eps: f64,
    rng: &mut Rng,
) -> f64 {
    let c = rows.iter().filter(|r| pred(r)).count() as f64;
    laplace_mech(c, 1.0, eps, rng)
}

/// 무작위 응답: 확률 e^eps/(1+e^eps) 로 진실을 말한다.
pub fn rr(truth: bool, eps: f64, rng: &mut Rng) -> bool {
    let p = eps.exp() / (1.0 + eps.exp());
    if rng.unit() < p {
        truth
    } else {
        !truth
    }
}

/// 무작위 응답 집계에서 참 비율의 불편 추정.
pub fn rr_estimate(yes_frac: f64, eps: f64) -> f64 {
    let p = eps.exp() / (1.0 + eps.exp());
    (yes_frac - (1.0 - p)) / (2.0 * p - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laplace_moments() {
        let mut r = Rng(42);
        let n = 200_000;
        let (mut s, mut a) = (0.0, 0.0);
        for _ in 0..n {
            let x = laplace(2.0, &mut r);
            s += x;
            a += x.abs();
        }
        // 평균 0, E|X| = b
        assert!((s / n as f64).abs() < 0.02);
        assert!((a / n as f64 - 2.0).abs() < 0.03);
    }

    #[test]
    fn neighbor_ratio_bounded() {
        // 이웃 데이터셋(개수 100 vs 101)에서
        // 구간 [100,101) 출력 확률 비가 e^eps 이내.
        let eps = 0.5;
        let mut r = Rng(7);
        let n = 400_000;
        let (mut h0, mut h1) = (0, 0);
        for _ in 0..n {
            let x = laplace_mech(100.0, 1.0, eps, &mut r);
            let y = laplace_mech(101.0, 1.0, eps, &mut r);
            h0 += (100.0..101.0).contains(&x) as u32;
            h1 += (100.0..101.0).contains(&y) as u32;
        }
        let ratio = h0 as f64 / h1 as f64;
        assert!(ratio < eps.exp() * 1.05, "{ratio}");
        assert!(ratio > (-eps).exp() / 1.05, "{ratio}");
    }

    #[test]
    fn randomized_response_recovers() {
        let mut r = Rng(99);
        let n = 100_000;
        let mut yes = 0;
        for i in 0..n {
            // 실제 30% 가 '예'
            yes += rr(i % 10 < 3, 1.0, &mut r) as u32;
        }
        let est = rr_estimate(yes as f64 / n as f64, 1.0);
        assert!((est - 0.3).abs() < 0.02, "{est}");
    }

    #[test]
    fn count_is_close() {
        let mut r = Rng(1);
        let rows: Vec<u32> = (0..1000).collect();
        let c = dp_count(&rows, |x| x % 2 == 0, 1.0, &mut r);
        assert!((c - 500.0).abs() < 20.0);
    }
}
