//! BB84 몬테카를로 시뮬레이션.
//! 기저: false = 직교(+), true = 대각(x).
use crate::rng::Rng;

/// 광자 하나의 상태: (준비 기저, 비트 값).
#[derive(Clone, Copy)]
pub struct Photon {
    pub basis: bool,
    pub bit: bool,
}

/// 기저 `b` 로 광자를 측정한다. 기저가 같으면
/// 결정적, 다르면 결과가 50:50 으로 무작위다.
/// 측정 후 광자는 측정 기저의 상태로 붕괴한다.
pub fn measure(p: Photon, b: bool, rng: &mut Rng) -> Photon {
    let bit = if p.basis == b { p.bit } else { rng.bit() };
    Photon { basis: b, bit }
}

pub struct Params {
    pub n: usize,
    /// 가로채기-재전송 도청 비율(0..=1).
    pub eve: f64,
    /// 채널 잡음: 비트 반전 확률.
    pub noise: f64,
}

#[derive(Debug)]
pub struct Report {
    pub sent: usize,
    pub sifted: usize,
    pub errors: usize,
}

impl Report {
    pub fn qber(&self) -> f64 {
        self.errors as f64 / self.sifted.max(1) as f64
    }
}

pub fn run(p: &Params, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let (mut sifted, mut errors) = (0, 0);
    for _ in 0..p.n {
        // 1. 앨리스: 무작위 비트와 기저.
        let a = Photon {
            basis: rng.bit(),
            bit: rng.bit(),
        };
        let mut ph = a;
        // 2. 이브: 무작위 기저로 측정 후 재전송.
        if rng.unit() < p.eve {
            let eb = rng.bit();
            ph = measure(ph, eb, &mut rng);
        }
        // 3. 채널 잡음.
        if rng.unit() < p.noise {
            ph.bit = !ph.bit;
        }
        // 4. 밥: 무작위 기저로 측정.
        let bb = rng.bit();
        let got = measure(ph, bb, &mut rng);
        // 5. 선별(sifting): 기저가 같은 것만.
        if a.basis == bb {
            sifted += 1;
            if a.bit != got.bit {
                errors += 1;
            }
        }
    }
    Report {
        sent: p.n,
        sifted,
        errors,
    }
}

/// 이진 엔트로피 h(q).
pub fn h2(q: f64) -> f64 {
    if q <= 0.0 || q >= 1.0 {
        return 0.0;
    }
    -q * q.log2() - (1.0 - q) * (1.0 - q).log2()
}

/// Shor–Preskill 비밀 키율 r = 1 - 2h(Q).
/// 0 이하이면 키를 만들 수 없다.
pub fn key_rate(q: f64) -> f64 {
    (1.0 - 2.0 * h2(q)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(eve: f64, noise: f64) -> Params {
        Params {
            n: 200_000,
            eve,
            noise,
        }
    }

    #[test]
    fn no_eve_no_error() {
        let r = run(&p(0.0, 0.0), 7);
        assert_eq!(r.errors, 0);
        let s = r.sifted as f64 / r.sent as f64;
        assert!((s - 0.5).abs() < 0.01);
    }

    #[test]
    fn full_eve_gives_quarter() {
        let q = run(&p(1.0, 0.0), 11).qber();
        assert!((q - 0.25).abs() < 0.01, "{q}");
    }

    #[test]
    fn partial_eve_linear() {
        let q = run(&p(0.4, 0.0), 13).qber();
        assert!((q - 0.10).abs() < 0.01, "{q}");
    }

    #[test]
    fn threshold_11_percent() {
        assert!(key_rate(0.05) > 0.0);
        assert!(key_rate(0.111) < 0.002);
        assert_eq!(key_rate(0.25), 0.0);
    }
}
