//! 쇼어 알고리즘의 고전 후처리: 연분수로 주기를 복원하고
//! gcd(a^{r/2} ± 1, N) 로 인수를 얻는다.
use crate::qpe::{distribution, modpow};

pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// 고전적 주기 찾기(지수 시간): 검증용 기준.
pub fn order_classical(a: u64, n: u64) -> u64 {
    let mut r = 1;
    let mut x = a % n;
    while x != 1 {
        x = x * a % n;
        r += 1;
    }
    r
}

/// y/Q 의 연분수 수렴분수 분모들 중 d < n 인 것.
pub fn convergent_denoms(y: u64, q: u64, n: u64) -> Vec<u64> {
    let (mut num, mut den) = (y, q);
    let (mut h0, mut h1) = (0u64, 1u64); // 분자
    let (mut k0, mut k1) = (1u64, 0u64); // 분모
    let mut out = Vec::new();
    while den != 0 {
        let a = num / den;
        let (h2, k2) = (a * h1 + h0, a * k1 + k0);
        if k2 >= n {
            break;
        }
        out.push(k2);
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        (num, den) = (den, num % den);
    }
    out
}

/// 측정값 y 에서 주기 후보를 찾는다.
pub fn order_from_sample(a: u64, n: u64, y: u64, t: u32) -> Option<u64> {
    for d in convergent_denoms(y, 1 << t, n) {
        // 분모의 작은 배수도 확인(gcd(k,r)>1 인 경우)
        for m in 1..=4 {
            let r = d * m;
            if r > 0 && r < n && modpow(a, r, n) == 1 {
                return Some(r);
            }
        }
    }
    None
}

/// 작은 결정적 난수(xorshift): 측정 샘플링용.
pub struct Rng(pub u64);
impl Rng {
    pub fn next_f64(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn sample(p: &[f64], rng: &mut Rng) -> u64 {
    let u = rng.next_f64();
    let mut acc = 0.0;
    for (y, &py) in p.iter().enumerate() {
        acc += py;
        if u < acc {
            return y as u64;
        }
    }
    (p.len() - 1) as u64
}

/// 쇼어 알고리즘 전체. 성공하면 (p, q, a, r, 시도 수).
pub fn factor(n: u64, seed: u64) -> Option<(u64, u64, u64, u64, u32)> {
    if n % 2 == 0 {
        return Some((2, n / 2, 0, 0, 0));
    }
    // t ≈ 2 log2 N 비트 카운팅 레지스터
    let t = 2 * (64 - n.leading_zeros());
    let mut rng = Rng(seed | 1);
    for tries in 1..=50 {
        let a = 2 + (rng.next_f64() * (n - 3) as f64) as u64;
        let g = gcd(a, n);
        if g > 1 {
            return Some((g, n / g, a, 0, tries)); // 운 좋은 경우
        }
        let p = distribution(a, n, t);
        let y = sample(&p, &mut rng);
        let Some(r) = order_from_sample(a, n, y, t) else {
            continue;
        };
        if r % 2 == 1 {
            continue;
        }
        let h = modpow(a, r / 2, n);
        if h == n - 1 {
            continue;
        }
        let f = gcd(h + 1, n);
        if f > 1 && f < n {
            return Some((f, n / f, a, r, tries));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_of_7_mod_15() {
        assert_eq!(order_classical(7, 15), 4);
    }

    #[test]
    fn distribution_peaks() {
        // a=7, N=15, r=4: 피크는 y = 0, 64, 128, 192 (Q=256)
        let p = distribution(7, 15, 8);
        let s: f64 = p.iter().sum();
        assert!((s - 1.0).abs() < 1e-9);
        for y in [0, 64, 128, 192] {
            assert!((p[y] - 0.25).abs() < 1e-9);
        }
    }

    #[test]
    fn continued_fraction() {
        // 85/256 ≈ 1/3 → 분모 3 후보
        let d = convergent_denoms(85, 256, 21);
        assert!(d.contains(&3));
    }

    #[test]
    fn factor_small() {
        for (n, seed) in [(15, 1), (21, 2), (33, 3), (35, 4)] {
            let (p, q, ..) = factor(n, seed).expect("fail");
            assert_eq!(p * q, n);
            assert!(p > 1 && q > 1);
        }
    }
}
