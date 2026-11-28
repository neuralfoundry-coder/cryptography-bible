//! NIST SP 800-22 의 빈도·연속 검정 (공식 예제로 검증).

/// erfc 근사 (Numerical Recipes erfcc, 오차 < 1.2e-7).
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = -z * z - 1.265_512_23
        + t * (1.000_023_68
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_203_98
                                + t * (1.488_515_87
                                    + t * (-0.822_152_23
                                        + t * 0.170_872_77))))))));
    let r = t * poly.exp();
    if x >= 0.0 {
        r
    } else {
        2.0 - r
    }
}

fn bits(s: &str) -> Vec<u8> {
    s.bytes().map(|c| c - b'0').collect()
}

/// 2.1 빈도(모노비트) 검정의 P-값.
pub fn monobit(eps: &[u8]) -> f64 {
    let n = eps.len() as f64;
    let s: i64 = eps.iter().map(|&b| 2 * b as i64 - 1).sum();
    let s_obs = (s.abs() as f64) / n.sqrt();
    erfc(s_obs / 2f64.sqrt())
}

/// 2.3 연속(runs) 검정의 P-값.
pub fn runs(eps: &[u8]) -> f64 {
    let n = eps.len() as f64;
    let pi = eps.iter().map(|&b| b as f64).sum::<f64>() / n;
    if (pi - 0.5).abs() >= 2.0 / n.sqrt() {
        return 0.0; // 빈도 검정 선행 조건 실패
    }
    let v = 1 + eps.windows(2).filter(|w| w[0] != w[1]).count();
    let num = (v as f64 - 2.0 * n * pi * (1.0 - pi)).abs();
    let den = 2.0 * (2.0 * n).sqrt() * pi * (1.0 - pi);
    erfc(num / den)
}

/// 바이트를 MSB 먼저 비트로 편다.
pub fn to_bits(data: &[u8]) -> Vec<u8> {
    data.iter()
        .flat_map(|b| (0..8).rev().map(move |i| (b >> i) & 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sp800_22_examples() {
        // 문서 2.1.4, 2.3.4 의 예제.
        let p = monobit(&bits("1011010101"));
        assert!((p - 0.527089).abs() < 1e-5);
        let p = runs(&bits("1001101011"));
        assert!((p - 0.147232).abs() < 1e-5);
    }

    #[test]
    fn os_random_passes_biased_fails() {
        let mut buf = vec![0u8; 12_500]; // 10만 비트
        crate::rng::os_bytes(&mut buf);
        let e = to_bits(&buf);
        assert!(monobit(&e) > 0.0001);
        // 1 이 55% 인 편향 열은 빈도 검정에서 탈락한다.
        let mut g = crate::rng::SplitMix64(7);
        let biased: Vec<u8> = (0..100_000)
            .map(|_| (g.next_u64() % 100 < 55) as u8)
            .collect();
        assert!(monobit(&biased) < 1e-10);
        // 0101... 은 빈도는 완벽하나 연속 검정에서 탈락.
        let alt: Vec<u8> = (0..10_000u32).map(|i| (i % 2) as u8).collect();
        assert!(monobit(&alt) > 0.99);
        assert!(runs(&alt) < 1e-10);
    }
}
