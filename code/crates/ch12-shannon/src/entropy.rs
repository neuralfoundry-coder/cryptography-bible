//! 엔트로피, 잉여도, 유일 해독 거리.

/// 영어 글자 빈도(%), A..Z. 널리 쓰이는 근사표.
pub const ENGLISH: [f64; 26] = [
    8.17, 1.49, 2.78, 4.25, 12.70, 2.23, 2.02, 6.09, 6.97, 0.15, 0.77,
    4.03, 2.41, 6.75, 7.51, 1.93, 0.10, 5.99, 6.33, 9.06, 2.76, 0.98, 2.36,
    0.15, 1.97, 0.07,
];

/// 섀넌 엔트로피 H = -sum p log2 p (가중치는 자동 정규화).
pub fn entropy(w: &[f64]) -> f64 {
    let s: f64 = w.iter().sum();
    w.iter()
        .filter(|&&x| x > 0.0)
        .map(|&x| {
            let p = x / s;
            -p * p.log2()
        })
        .sum()
}

/// log2(n!) — 키 공간 크기의 비트 수.
pub fn log2_factorial(n: u32) -> f64 {
    (2..=n).map(|k| (k as f64).log2()).sum()
}

/// 유일 해독 거리 U = H(K) / D (글자 수).
pub fn unicity(key_bits: f64, redundancy: f64) -> f64 {
    key_bits / redundancy
}

/// 거짓 키(spurious key) 기대 개수의 근사 2^(H(K)-nD) - 1.
pub fn spurious_keys(key_bits: f64, d: f64, n: f64) -> f64 {
    (2f64.powf(key_bits - n * d) - 1.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_first_order() {
        let h = entropy(&ENGLISH);
        assert!((4.17..4.19).contains(&h), "H1={h}");
        assert!((entropy(&[1.0; 26]) - 26f64.log2()).abs() < 1e-12);
    }

    #[test]
    fn substitution_unicity() {
        let hk = log2_factorial(26);
        assert!((hk - 88.38).abs() < 0.01);
        // 섀넌: 영어 잉여도 약 3.2비트/글자 → 약 28글자.
        let u = unicity(hk, 3.2);
        assert!((27.0..28.0).contains(&u));
        assert!(spurious_keys(hk, 3.2, 40.0) < 1e-3);
    }
}
