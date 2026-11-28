//! 그로버 탐색의 상태 벡터 시뮬레이션 (실수 진폭).
pub fn run(n_qubits: u32, marked: usize, iters: usize) -> f64 {
    let n = 1usize << n_qubits;
    let mut amp = vec![1.0 / (n as f64).sqrt(); n];
    for _ in 0..iters {
        amp[marked] = -amp[marked]; // 오라클: 위상 반전
        let mean = amp.iter().sum::<f64>() / n as f64;
        for a in amp.iter_mut() {
            *a = 2.0 * mean - *a; // 평균에 대한 반전
        }
    }
    amp[marked] * amp[marked]
}

/// 최적 반복 수 ⌊π/4 · √N⌋
pub fn optimal_iters(n_qubits: u32) -> usize {
    let n = (1u64 << n_qubits) as f64;
    (std::f64::consts::FRAC_PI_4 * n.sqrt()).floor() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_qubits_one_step() {
        // N=4 이면 한 번에 확률 1
        assert!((run(2, 3, 1) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn ten_qubits_near_one() {
        let k = optimal_iters(10); // 25
        assert_eq!(k, 25);
        assert!(run(10, 777, k) > 0.99);
    }

    #[test]
    fn overshoot_hurts() {
        let k = optimal_iters(10);
        assert!(run(10, 1, 2 * k) < 0.1);
    }
}
