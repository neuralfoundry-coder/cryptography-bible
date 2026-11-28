//! 모의 전력 트레이스에 대한 상관 전력 분석(CPA)

/// AES S-box 를 GF(2^8) 역원 + 아핀 변환으로 생성
pub fn aes_sbox() -> [u8; 256] {
    let mul = |mut a: u8, mut b: u8| {
        let mut p = 0u8;
        while b != 0 {
            if b & 1 == 1 {
                p ^= a;
            }
            let hi = a & 0x80;
            a <<= 1;
            if hi != 0 {
                a ^= 0x1b;
            }
            b >>= 1;
        }
        p
    };
    let mut s = [0u8; 256];
    for x in 0..256usize {
        // x^254 = x^{-1} (x=0 이면 0)
        let mut inv = 1u8;
        for _ in 0..254 {
            inv = mul(inv, x as u8);
        }
        if x == 0 {
            inv = 0;
        }
        let r = |k: u32| inv.rotate_left(k);
        s[x] = inv ^ r(1) ^ r(2) ^ r(3) ^ r(4) ^ 0x63;
    }
    s
}

/// 누출 모델: 해밍 무게 + 가우스 비슷한 잡음
pub fn simulate(key: u8, n: usize, noise: f64) -> Vec<(u8, f64)> {
    let sbox = aes_sbox();
    let mut st = 0x2545_f491_4f6c_dd1du64;
    let mut rnd = move || {
        st ^= st << 13;
        st ^= st >> 7;
        st ^= st << 17;
        st
    };
    (0..n)
        .map(|_| {
            let p = rnd() as u8;
            let hw = sbox[(p ^ key) as usize].count_ones() as f64;
            // 균등 난수 12개 합 - 6 ≈ 표준정규
            let z: f64 = (0..12)
                .map(|_| (rnd() >> 11) as f64 / (1u64 << 53) as f64)
                .sum::<f64>()
                - 6.0;
            (p, hw + noise * z)
        })
        .collect()
}

fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx) * (a - mx);
        syy += (b - my) * (b - my);
    }
    sxy / (sxx * syy).sqrt()
}

/// 256개 추측 키마다 상관계수를 구해 최댓값을 고른다.
pub fn cpa_attack(traces: &[(u8, f64)]) -> (u8, f64) {
    let sbox = aes_sbox();
    let y: Vec<f64> = traces.iter().map(|t| t.1).collect();
    let mut best = (0u8, 0.0f64);
    for k in 0..=255u8 {
        let h: Vec<f64> = traces
            .iter()
            .map(|t| sbox[(t.0 ^ k) as usize].count_ones() as f64)
            .collect();
        let r = pearson(&h, &y).abs();
        if r > best.1 {
            best = (k, r);
        }
    }
    best
}
