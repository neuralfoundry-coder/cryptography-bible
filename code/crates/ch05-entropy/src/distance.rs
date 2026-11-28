//! 통계적 거리와 모듈로 편향.

/// SD(P,Q) = ½ Σ |P(x) - Q(x)|.
pub fn statistical_distance(p: &[f64], q: &[f64]) -> f64 {
    assert_eq!(p.len(), q.len());
    0.5 * p.iter().zip(q).map(|(a, b)| (a - b).abs()).sum::<f64>()
}

/// k 비트 균등값을 `x mod n` 했을 때의 분포.
pub fn modulo_distribution(k: u32, n: u64) -> Vec<f64> {
    let total = 1u128 << k;
    let n128 = n as u128;
    let (q, r) = (total / n128, total % n128);
    (0..n128)
        .map(|i| {
            let c = if i < r { q + 1 } else { q };
            c as f64 / total as f64
        })
        .collect()
}

/// 모듈로 편향의 통계적 거리(닫힌 꼴).
pub fn modulo_bias(k: u32, n: u64) -> f64 {
    let u = vec![1.0 / n as f64; n as usize];
    statistical_distance(&modulo_distribution(k, n), &u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_mod_3_and_100() {
        // 256 = 3*85 + 1: 0 이 한 번 더 나온다.
        let d = modulo_distribution(8, 3);
        assert_eq!(d[0], 86.0 / 256.0);
        assert!((modulo_bias(8, 3) - 2.0 / 768.0).abs() < 1e-12);
        // 256 mod 100: 0..55 가 3번, 나머지 2번.
        assert!((modulo_bias(8, 100) - 0.1).abs() < 0.03);
    }

    #[test]
    fn more_bits_shrink_bias() {
        let a = modulo_bias(8, 100);
        let b = modulo_bias(16, 100);
        let c = modulo_bias(24, 100);
        assert!(a > b && b > c && c < 1e-5);
    }
}
