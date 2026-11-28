//! 빈도 분석: 카이제곱 점수로 시저·아핀을 깬다.
use crate::classic::{affine_dec, caesar, inv26};

/// 영어 문자 빈도(백분율, 대략값).
pub const ENGLISH: [f64; 26] = [
    8.2, 1.5, 2.8, 4.3, 12.7, 2.2, 2.0, 6.1, 7.0, 0.15, 0.77, 4.0, 2.4,
    6.7, 7.5, 1.9, 0.095, 6.0, 6.3, 9.1, 2.8, 0.98, 2.4, 0.15, 2.0, 0.074,
];

/// 문자별 개수.
pub fn counts(v: &[u8]) -> [usize; 26] {
    let mut c = [0usize; 26];
    for &x in v {
        c[x as usize] += 1;
    }
    c
}

/// 카이제곱 통계량: 작을수록 영어에 가깝다.
pub fn chi_squared(v: &[u8]) -> f64 {
    let n = v.len() as f64;
    let c = counts(v);
    (0..26)
        .map(|i| {
            let e = n * ENGLISH[i] / 100.0;
            (c[i] as f64 - e).powi(2) / e
        })
        .sum()
}

/// 시저 키 26개를 모두 시도해 가장 영어다운 키를 고른다.
pub fn break_caesar(c: &[u8]) -> u8 {
    (0..26u8)
        .min_by(|&a, &b| {
            let sa = chi_squared(&caesar(c, 26 - a));
            let sb = chi_squared(&caesar(c, 26 - b));
            sa.total_cmp(&sb)
        })
        .unwrap()
}

/// 아핀 키 312개 전수조사.
pub fn break_affine(c: &[u8]) -> (u8, u8) {
    let mut best = (f64::MAX, 0, 0);
    for a in (1..26u8).filter(|&a| inv26(a).is_some()) {
        for b in 0..26u8 {
            let s = chi_squared(&affine_dec(c, a, b).unwrap());
            if s < best.0 {
                best = (s, a, b);
            }
        }
    }
    (best.1, best.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic::{affine_enc, normalize};
    use crate::corpus::SAMPLE;

    #[test]
    fn caesar_broken() {
        let m = normalize(&SAMPLE[..300]);
        assert_eq!(break_caesar(&caesar(&m, 17)), 17);
    }

    #[test]
    fn affine_broken() {
        let m = normalize(&SAMPLE[..400]);
        let c = affine_enc(&m, 7, 19).unwrap();
        assert_eq!(break_affine(&c), (7, 19));
    }
}
