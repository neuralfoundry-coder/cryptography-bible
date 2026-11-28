//! 주기 찾기(위상 추정) 단계의 정확한 확률 분포.
//! 상태 (1/√Q) Σ_x |x>|a^x mod N> 에 QFT 를 걸고 첫
//! 레지스터를 측정할 때 y 가 나올 확률을 계산한다.
use std::f64::consts::PI;

pub fn modpow(mut b: u64, mut e: u64, n: u64) -> u64 {
    let mut r = 1 % n;
    b %= n;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % n;
        }
        b = b * b % n;
        e >>= 1;
    }
    r
}

/// 측정 분포 P(y), y = 0..Q-1, Q = 2^t.
/// P(y) = Σ_v |(1/Q) Σ_{x: f(x)=v} e^{2πi xy/Q}|^2
pub fn distribution(a: u64, n: u64, t: u32) -> Vec<f64> {
    let q = 1usize << t;
    // 둘째 레지스터 값 v 별로 x 를 묶는다.
    let mut classes: Vec<(u64, Vec<usize>)> = Vec::new();
    for x in 0..q {
        let v = modpow(a, x as u64, n);
        match classes.iter_mut().find(|c| c.0 == v) {
            Some(c) => c.1.push(x),
            None => classes.push((v, vec![x])),
        }
    }
    let mut p = vec![0.0; q];
    for (y, py) in p.iter_mut().enumerate() {
        for (_, xs) in &classes {
            let (mut re, mut im) = (0.0, 0.0);
            for &x in xs {
                let th = 2.0 * PI * ((x * y) % q) as f64 / q as f64;
                re += th.cos();
                im += th.sin();
            }
            *py += (re * re + im * im) / (q * q) as f64;
        }
    }
    p
}
