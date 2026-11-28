//! 엔트로피 측도: 섀넌, 최소, 충돌(레니 2차).

/// 바이트 열의 경험 분포(256칸 히스토그램).
pub fn histogram(data: &[u8]) -> [u64; 256] {
    let mut h = [0u64; 256];
    for &b in data {
        h[b as usize] += 1;
    }
    h
}

/// 확률 벡터로 바꾼다.
pub fn probs(counts: &[u64]) -> Vec<f64> {
    let n: u64 = counts.iter().sum();
    counts.iter().map(|&c| c as f64 / n as f64).collect()
}

/// 섀넌 엔트로피 H = -Σ p log2 p (비트).
pub fn shannon(p: &[f64]) -> f64 {
    p.iter().filter(|&&x| x > 0.0).map(|&x| -x * x.log2()).sum()
}

/// 최소 엔트로피 H∞ = -log2 max p.
pub fn min_entropy(p: &[f64]) -> f64 {
    let m = p.iter().cloned().fold(0.0, f64::max);
    -m.log2()
}

/// 충돌 엔트로피 H2 = -log2 Σ p².
pub fn collision_entropy(p: &[f64]) -> f64 {
    let s: f64 = p.iter().map(|x| x * x).sum();
    -s.log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn fair_coin_and_uniform_byte() {
        assert!(close(shannon(&[0.5, 0.5]), 1.0));
        let u = vec![1.0 / 256.0; 256];
        assert!(close(shannon(&u), 8.0));
        assert!(close(min_entropy(&u), 8.0));
        assert!(close(collision_entropy(&u), 8.0));
    }

    #[test]
    fn skewed_ordering() {
        // H∞ <= H2 <= H 가 항상 성립한다.
        let p = [0.5, 0.25, 0.125, 0.125];
        assert!(close(shannon(&p), 1.75));
        assert!(close(min_entropy(&p), 1.0));
        let h2 = collision_entropy(&p);
        assert!(1.0 <= h2 && h2 <= 1.75);
    }

    #[test]
    fn os_random_looks_full_entropy() {
        let mut buf = vec![0u8; 1 << 16];
        crate::rng::os_bytes(&mut buf);
        let p = probs(&histogram(&buf));
        assert!(shannon(&p) > 7.99);
    }
}
