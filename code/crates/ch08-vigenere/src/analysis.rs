//! 카시스키 검사, 일치지수, 프리드먼 추정, 키 복구.
use std::collections::HashMap;

pub const ENGLISH: [f64; 26] = [
    8.2, 1.5, 2.8, 4.3, 12.7, 2.2, 2.0, 6.1, 7.0, 0.15, 0.77, 4.0, 2.4,
    6.7, 7.5, 1.9, 0.095, 6.0, 6.3, 9.1, 2.8, 0.98, 2.4, 0.15, 2.0, 0.074,
];

/// 영어의 일치지수(약 0.066)와 균등 분포(1/26).
pub const KAPPA_P: f64 = 0.066;
pub const KAPPA_R: f64 = 1.0 / 26.0;

/// 일치지수: 임의로 고른 두 글자가 같을 확률.
pub fn ioc(v: &[u8]) -> f64 {
    let mut c = [0u64; 26];
    for &x in v {
        c[x as usize] += 1;
    }
    let n = v.len() as f64;
    let s: u64 = c.iter().map(|&f| f * f.saturating_sub(1)).sum();
    s as f64 / (n * (n - 1.0))
}

/// 프리드먼의 키 길이 추정식.
pub fn friedman(v: &[u8]) -> f64 {
    let n = v.len() as f64;
    let k = ioc(v);
    (KAPPA_P - KAPPA_R) * n / ((n - 1.0) * k - KAPPA_R * n + KAPPA_P)
}

/// 길이 len 반복 구간 사이 거리들.
pub fn kasiski(v: &[u8], len: usize) -> Vec<usize> {
    let mut pos: HashMap<&[u8], Vec<usize>> = HashMap::new();
    for (i, w) in v.windows(len).enumerate() {
        pos.entry(w).or_default().push(i);
    }
    let mut d = Vec::new();
    for p in pos.values().filter(|p| p.len() > 1) {
        d.extend(p.windows(2).map(|w| w[1] - w[0]));
    }
    d.sort();
    d
}

/// 거리들을 가장 많이 나누는 약수(2..=max)별 득표.
pub fn factor_votes(d: &[usize], max: usize) -> Vec<(usize, usize)> {
    let mut v: Vec<(usize, usize)> = (2..=max)
        .map(|f| (f, d.iter().filter(|&&x| x % f == 0).count()))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// i번째 열(i, i+L, i+2L, ...)을 뽑는다.
pub fn column(v: &[u8], l: usize, i: usize) -> Vec<u8> {
    v.iter().skip(i).step_by(l).copied().collect()
}

/// 열들의 평균 일치지수로 키 길이를 고른다.
pub fn guess_len(v: &[u8], max: usize) -> usize {
    let avg = |l: usize| {
        (0..l).map(|i| ioc(&column(v, l, i))).sum::<f64>() / l as f64
    };
    // 0.06을 넘는 가장 짧은 길이(배수 함정을 피한다).
    (1..=max).find(|&l| avg(l) > 0.06).unwrap_or_else(|| {
        (1..=max)
            .max_by(|&a, &b| avg(a).total_cmp(&avg(b)))
            .unwrap()
    })
}

fn chi(v: &[u8], shift: u8) -> f64 {
    let mut c = [0f64; 26];
    for &x in v {
        c[((x + 26 - shift) % 26) as usize] += 1.0;
    }
    let n = v.len() as f64;
    (0..26)
        .map(|i| {
            let e = n * ENGLISH[i] / 100.0;
            (c[i] - e).powi(2) / e
        })
        .sum()
}

/// 각 열을 시저 암호로 보고 카이제곱으로 키를 복구한다.
pub fn recover_key(v: &[u8], l: usize) -> Vec<u8> {
    (0..l)
        .map(|i| {
            let col = column(v, l, i);
            (0..26u8)
                .min_by(|&a, &b| chi(&col, a).total_cmp(&chi(&col, b)))
                .unwrap()
        })
        .collect()
}

/// 상호 일치지수: 두 글자열에서 각각 뽑은 글자가 같을 확률.
pub fn mic(x: &[u8], y: &[u8]) -> f64 {
    let (mut f, mut g) = ([0f64; 26], [0f64; 26]);
    x.iter().for_each(|&a| f[a as usize] += 1.0);
    y.iter().for_each(|&b| g[b as usize] += 1.0);
    let s: f64 = (0..26).map(|i| f[i] * g[i]).sum();
    s / (x.len() * y.len()) as f64
}

/// 열 j의 상대 이동 k_j - k_0 을 MIC 최대화로 구한다.
pub fn relative_shifts(v: &[u8], l: usize) -> Vec<u8> {
    let c0 = column(v, l, 0);
    (0..l)
        .map(|j| {
            let cj = column(v, l, j);
            let back = |g: u8| -> Vec<u8> {
                cj.iter().map(|&x| (x + 26 - g) % 26).collect()
            };
            (0..26u8)
                .max_by(|&a, &b| {
                    mic(&c0, &back(a)).total_cmp(&mic(&c0, &back(b)))
                })
                .unwrap()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cipher::{normalize, to_text, vigenere_enc};
    use crate::corpus::SAMPLE;

    #[test]
    fn ioc_values() {
        let m = normalize(SAMPLE);
        assert!((ioc(&m) - 0.066).abs() < 0.01);
        let c = vigenere_enc(&m, &normalize("CRYPTOGRAPHY"));
        assert!(ioc(&c) < 0.047);
    }

    #[test]
    fn full_break() {
        let m = normalize(SAMPLE);
        let key = normalize("BELLASO");
        let c = vigenere_enc(&m, &key);
        let votes = factor_votes(&kasiski(&c, 3), 12);
        assert_eq!(votes[0].0 % 7, 0);
        let f = friedman(&c);
        assert!((2.0..12.0).contains(&f), "friedman={f}");
        let l = guess_len(&c, 20);
        assert_eq!(l, 7);
        assert_eq!(to_text(&recover_key(&c, l)), "BELLASO");
        // B=1 기준 상대 이동: E-B=3, L-B=10, A-B=25, ...
        let rel = relative_shifts(&c, l);
        assert_eq!(rel, vec![0, 3, 10, 10, 25, 17, 13]);
    }
}
