//! 거부 샘플링 장난감 모델. 격자도, 모듈러도 없다.
//! z = y + c*s 의 분포가 비밀 s 와 무관해지는지만 본다.

/// 재현 가능한 작은 PRNG (xorshift64*). 학습용.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [-b, b] 구간의 균등 정수
    pub fn range(&mut self, b: i64) -> i64 {
        (self.next() % (2 * b as u64 + 1)) as i64 - b
    }
}

/// 장난감 파라미터
pub struct Params {
    pub n: usize,     // 벡터 길이
    pub eta: i64,     // 비밀 계수 범위
    pub gamma: i64,   // 마스크 y 의 범위
    pub reject: bool, // 거부 샘플링을 할지
}

/// 한 번 서명을 시도한다. 성공하면 z, 실패하면 None.
/// c 는 ±1 스칼라 도전값이라 beta = eta 이다.
pub fn try_sign(
    p: &Params,
    s: &[i64],
    c: i64,
    rng: &mut Rng,
) -> Option<Vec<i64>> {
    let beta = p.eta;
    let z: Vec<i64> =
        s.iter().map(|si| rng.range(p.gamma) + c * si).collect();
    let bound = p.gamma - beta;
    if p.reject && z.iter().any(|zi| zi.abs() > bound) {
        return None; // 중단(abort): 처음부터 다시
    }
    Some(z)
}

/// 성공할 때까지 반복. (z, 시도 횟수)
pub fn sign(
    p: &Params,
    s: &[i64],
    c: i64,
    rng: &mut Rng,
) -> (Vec<i64>, u32) {
    let mut tries = 0;
    loop {
        tries += 1;
        if let Some(z) = try_sign(p, s, c, rng) {
            return (z, tries);
        }
    }
}

/// 이론적 통과 확률 ((2(γ-β)+1)/(2γ+1))^n
pub fn accept_prob(p: &Params) -> f64 {
    let num = (2 * (p.gamma - p.eta) + 1) as f64;
    let den = (2 * p.gamma + 1) as f64;
    (num / den).powi(p.n as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(p: &Params, rng: &mut Rng) -> Vec<i64> {
        (0..p.n).map(|_| rng.range(p.eta)).collect()
    }

    #[test]
    fn rate_matches_theory() {
        let p = Params {
            n: 64,
            eta: 2,
            gamma: 128,
            reject: true,
        };
        let mut rng = Rng::new(7);
        let s = secret(&p, &mut rng);
        let runs = 4000;
        let mut total = 0u32;
        for _ in 0..runs {
            total += sign(&p, &s, 1, &mut rng).1;
        }
        let avg = total as f64 / runs as f64;
        let expect = 1.0 / accept_prob(&p);
        // 기대 반복 수 약 2.7회
        assert!((avg - expect).abs() / expect < 0.08);
    }

    /// 거부 없이 c=1 로 많이 서명하면 z 의 평균이 s 로 수렴:
    /// 비밀이 그대로 샌다. 거부하면 평균이 0 근처에 머문다.
    #[test]
    fn rejection_hides_secret() {
        for reject in [false, true] {
            let p = Params {
                n: 16,
                eta: 2,
                gamma: 16,
                reject,
            };
            let mut rng = Rng::new(99);
            let s = secret(&p, &mut rng);
            let mut sum = vec![0i64; p.n];
            let m = 20000;
            for _ in 0..m {
                let (z, _) = sign(&p, &s, 1, &mut rng);
                for (a, b) in sum.iter_mut().zip(z) {
                    *a += b;
                }
            }
            let guess: Vec<i64> = sum
                .iter()
                .map(|t| (*t as f64 / m as f64).round() as i64)
                .collect();
            if reject {
                assert!(guess.iter().all(|g| *g == 0));
            } else {
                assert_eq!(guess, s); // 비밀 완전 복구
            }
        }
    }

    #[test]
    fn accepted_z_within_bound() {
        let p = Params {
            n: 32,
            eta: 4,
            gamma: 64,
            reject: true,
        };
        let mut rng = Rng::new(3);
        let s = secret(&p, &mut rng);
        for _ in 0..500 {
            let (z, _) = sign(&p, &s, -1, &mut rng);
            assert!(z.iter().all(|x| x.abs() <= 60));
        }
    }
}
