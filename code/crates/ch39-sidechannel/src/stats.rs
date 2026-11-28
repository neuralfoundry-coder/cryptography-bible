//! dudect 식 타이밍 누출 측정: 웰치 t-검정
use std::hint::black_box;
use std::time::Instant;

/// 온라인 평균·분산 (Welford 알고리즘)
#[derive(Default, Clone, Copy)]
pub struct Welford {
    pub n: f64,
    pub mean: f64,
    m2: f64,
}

impl Welford {
    pub fn push(&mut self, x: f64) {
        self.n += 1.0;
        let d = x - self.mean;
        self.mean += d / self.n;
        self.m2 += d * (x - self.mean);
    }
    pub fn var(&self) -> f64 {
        self.m2 / (self.n - 1.0)
    }
}

/// 웰치 t 통계량. |t| > 4.5 이면 누출로 본다.
pub fn welch_t(a: &Welford, b: &Welford) -> f64 {
    let se = (a.var() / a.n + b.var() / b.n).sqrt();
    (a.mean - b.mean) / se
}

/// 고정 입력(A) 대 무작위 입력(B)을 섞어 측정한다.
pub fn measure<F>(f: F, secret: &[u8], rounds: usize) -> f64
where
    F: Fn(&[u8], &[u8]) -> bool,
{
    let mut rng = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let (mut ga, mut gb) = (Welford::default(), Welford::default());
    let mut guess = secret.to_vec();
    for _ in 0..rounds {
        let class_a = next() & 1 == 0;
        if class_a {
            guess.copy_from_slice(secret); // 전부 일치
        } else {
            for g in guess.iter_mut() {
                *g = next() as u8; // 대개 첫 바이트에서 불일치
            }
        }
        let t0 = Instant::now();
        let r = f(black_box(secret), black_box(&guess));
        let dt = t0.elapsed().as_nanos() as f64;
        black_box(r);
        if dt > 50_000.0 {
            continue; // 인터럽트 등 이상치 제거
        }
        if class_a {
            ga.push(dt)
        } else {
            gb.push(dt)
        }
    }
    welch_t(&ga, &gb)
}
