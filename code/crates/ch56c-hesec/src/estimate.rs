//! Core-SVP 근사: 원초적(uSVP) 공격, 2016 추정.
//! 조건: sigma*sqrt(beta) <= delta(beta)^(2beta-d) * vol^(1/d)
//! 비용: 고전 0.292*beta, 양자 0.265*beta (비트).
use std::f64::consts::{E, PI};

/// BKZ-beta 의 루트 에르미트 인자 delta(beta).
pub fn delta(beta: f64) -> f64 {
    let x = beta / (2.0 * PI * E) * (PI * beta).powf(1.0 / beta);
    x.powf(1.0 / (2.0 * (beta - 1.0)))
}

pub struct Lwe {
    pub n: usize,     // 비밀 차원
    pub log_q: f64,   // log2 q
    pub sigma: f64,   // 오차 표준편차
    pub sigma_s: f64, // 비밀 표준편차
    pub max_m: usize, // 공격자가 쓸 표본 수 상한
}

/// 성공에 필요한 최소 블록 크기 beta 와 표본 수 m.
pub fn primal_beta(p: &Lwe) -> (usize, usize) {
    let n = p.n as f64;
    // 비밀을 오차 크기로 맞추는 척도(작은 비밀 이용).
    let nu = p.sigma / p.sigma_s;
    // 비밀이 균등(거대)하면 비밀 좌표를 빼고 m+1 차원.
    let uniform = nu < 1e-3;
    let mut best = (usize::MAX, 0);
    for beta in 50..=(2 * p.n + 1) {
        let b = beta as f64;
        let lhs = (p.sigma * b.sqrt()).ln();
        let dl = delta(b).ln();
        // m 을 훑어 조건을 만족하는 것이 있으면 성공.
        let step = (p.max_m / 64).max(1);
        let mut m = step;
        while m <= p.max_m {
            let mf = m as f64;
            let ln_q = p.log_q * 2f64.ln();
            let (d, lv) = if uniform {
                (mf + 1.0, (mf - n) * ln_q)
            } else {
                (n + mf + 1.0, mf * ln_q + n * nu.ln())
            };
            if (beta as f64) < d && lv > 0.0 {
                let rhs = (2.0 * b - d) * dl + lv / d;
                if lhs <= rhs {
                    best = (beta, m);
                    break;
                }
            }
            m += step;
        }
        if best.0 != usize::MAX {
            return best;
        }
    }
    best
}

/// (고전 비트, 양자 비트) Core-SVP 비용.
pub fn core_svp(p: &Lwe) -> (f64, f64) {
    let (beta, _) = primal_beta(p);
    let b = beta as f64;
    (0.292 * b, 0.265 * b)
}

/// HE 표준(2018)의 "BKZ.sieve" 모형:
/// BKZ 한 번 = 8d 번의 체, 체 한 번 = 2^(0.292b + 16.4).
pub fn bkz_sieve_bits(p: &Lwe) -> f64 {
    let (beta, m) = primal_beta(p);
    let d = (p.n + m + 1) as f64;
    0.292 * beta as f64 + 16.4 + (8.0 * d).log2()
}

/// HE 표준식 RLWE: 삼진 비밀, sigma = 3.2, 표본 n 개.
pub fn he_rlwe(n: usize, log_q: f64) -> Lwe {
    Lwe {
        n,
        log_q,
        sigma: 3.2,
        sigma_s: (2.0f64 / 3.0).sqrt(),
        max_m: n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_values() {
        // 큰 beta 에서 delta 는 1 에 가까워진다.
        assert!(delta(100.0) > delta(400.0));
        assert!((delta(400.0) - 1.0035).abs() < 0.001);
    }

    #[test]
    fn kyber512_like() {
        // Kyber-512: n=512, q=3329, eta=3 → sigma=sqrt(1.5)
        let p = Lwe {
            n: 512,
            log_q: 3329f64.log2(),
            sigma: 1.5f64.sqrt(),
            sigma_s: 1.5f64.sqrt(),
            max_m: 512,
        };
        let (c, _) = core_svp(&p);
        println!("kyber512-like core-svp = {c:.1}");
        assert!(c > 105.0 && c < 130.0);
    }

    #[test]
    fn he_standard_table() {
        // 표 2(BKZ.ADPS16 고전 = Core-SVP), 균등 비밀:
        // n=8192, logq=177 이 128.5 비트.
        let mut p = he_rlwe(8192, 177.0);
        p.sigma_s = 2f64.powf(177.0) / 12f64.sqrt();
        p.max_m = 2 * 8192;
        let (c, _) = core_svp(&p);
        println!("uniform n=8192 logq=177 core-svp={c:.1}");
        assert!((c - 128.5).abs() < 6.0);
        // 표 1(BKZ.sieve), 삼진 비밀 128비트 행.
        let rows = [
            (1024, 27.0),
            (2048, 54.0),
            (4096, 109.0),
            (8192, 218.0),
            (16384, 438.0),
            (32768, 881.0),
        ];
        for (n, lq) in rows {
            let p = he_rlwe(n, lq);
            let (c, _) = core_svp(&p);
            let sv = bkz_sieve_bits(&p);
            println!("n={n} logq={lq} core={c:.1} sieve={sv:.1}");
            assert!((sv - 128.0).abs() < 10.0, "n={n} sv={sv}");
            assert!(c < sv);
        }
        // logq 를 두 배로 키우면 안전성이 무너진다.
        let (weak, _) = core_svp(&he_rlwe(8192, 436.0));
        println!("n=8192 logq=436 core-svp={weak:.1}");
        assert!(weak < 60.0);
    }
}
