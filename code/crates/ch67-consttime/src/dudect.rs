//! dudect 방식 검증 도구: 웰치 t-검정과 측정 하네스
use std::time::Instant;

/// 웰퍼드 온라인 평균·분산.
#[derive(Default, Clone, Copy, Debug)]
pub struct Stat {
    n: f64,
    mean: f64,
    m2: f64,
}

impl Stat {
    pub fn push(&mut self, x: f64) {
        self.n += 1.0;
        let d = x - self.mean;
        self.mean += d / self.n;
        self.m2 += d * (x - self.mean);
    }
    pub fn var(&self) -> f64 {
        if self.n < 2.0 {
            0.0
        } else {
            self.m2 / (self.n - 1.0)
        }
    }
}

/// 웰치 t 통계량.
pub fn welch_t(a: &Stat, b: &Stat) -> f64 {
    let se = (a.var() / a.n + b.var() / b.n).sqrt();
    if se == 0.0 {
        return 0.0;
    }
    (a.mean - b.mean) / se
}

/// 결정적 의사난수(xorshift64*) — 측정 순서 섞기용.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
}

/// 백분위 자르기 후 t-검정 결과.
pub struct Report {
    pub t_raw: f64,
    pub t_cropped: f64,
    pub samples: usize,
}

/// 두 클래스(고정/무작위) 입력으로 f 를 n 번 측정한다.
/// 입력은 측정 전에 모두 만들어 둔다(하네스 잡음 제거).
/// 클래스는 무작위로 섞어 시간에 따른 드리프트를 상쇄한다.
pub fn measure<F>(n: usize, seed: u64, mut f: F) -> Report
where
    F: FnMut(&[u8; 32]) -> bool,
{
    let mut rng = Rng::new(seed);
    let mut inputs: Vec<(usize, [u8; 32])> = Vec::with_capacity(n);
    for _ in 0..n {
        let class = (rng.next() & 1) as usize;
        let mut input = [0u8; 32];
        if class == 1 {
            for b in input.iter_mut() {
                *b = rng.next() as u8;
            }
        }
        inputs.push((class, input));
    }
    let mut data: Vec<(usize, f64)> = Vec::with_capacity(n);
    for (class, input) in &inputs {
        let t0 = Instant::now();
        let r = f(input);
        let dt = t0.elapsed().as_nanos() as f64;
        core::hint::black_box(r);
        data.push((*class, dt));
    }
    analyze(&data)
}

/// (클래스, 시간) 표본을 분석한다. 상위 10% 는 잡음으로 자른다.
pub fn analyze(data: &[(usize, f64)]) -> Report {
    let mut raw = [Stat::default(); 2];
    for &(c, x) in data {
        raw[c].push(x);
    }
    let mut times: Vec<f64> = data.iter().map(|d| d.1).collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let cut = times[(times.len() * 9) / 10];
    let mut crop = [Stat::default(); 2];
    for &(c, x) in data {
        if x < cut {
            crop[c].push(x);
        }
    }
    Report {
        t_raw: welch_t(&raw[0], &raw[1]),
        t_cropped: welch_t(&crop[0], &crop[1]),
        samples: data.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welch_on_synthetic_data() {
        // 시간 측정 대신 합성 표본으로 통계 부분만 검증한다.
        let mut rng = Rng::new(7);
        let mut same = Vec::new();
        let mut diff = Vec::new();
        for i in 0..20_000 {
            let c = i & 1;
            let noise = (rng.next() % 100) as f64;
            same.push((c, 1000.0 + noise));
            diff.push((c, 1000.0 + noise + 5.0 * c as f64));
        }
        assert!(analyze(&same).t_raw.abs() < 4.5);
        assert!(analyze(&diff).t_raw.abs() > 4.5);
    }

    #[test]
    fn harness_runs() {
        let secret = [0u8; 32];
        let r = measure(2_000, 1, |x| {
            crate::mask::ct_eq_bytes(x, &secret) == 1
        });
        assert_eq!(r.samples, 2_000);
        assert!(r.t_raw.is_finite() && r.t_cropped.is_finite());
    }
}
