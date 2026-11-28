//! 정준 임베딩: C^{N/2} <-> R[X]/(X^N+1).
//! 슬롯 j 는 근 zeta_j = w^{5^j} (w = exp(i pi/N)) 에서의 값.
use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C {
    pub re: f64,
    pub im: f64,
}

impl C {
    pub fn new(re: f64, im: f64) -> Self {
        C { re, im }
    }
    pub fn expi(t: f64) -> Self {
        C::new(t.cos(), t.sin())
    }
    pub fn conj(self) -> Self {
        C::new(self.re, -self.im)
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn scale(self, s: f64) -> Self {
        C::new(self.re * s, self.im * s)
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        C::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        let re = self.re * o.re - self.im * o.im;
        C::new(re, self.re * o.im + self.im * o.re)
    }
}

/// 5^j mod 2N (j < N/2): 회전군.
pub fn rot_group(n: usize) -> Vec<usize> {
    let mut g = vec![1usize; n / 2];
    for j in 1..n / 2 {
        g[j] = g[j - 1] * 5 % (2 * n);
    }
    g
}

/// 정의 그대로: z_j = m(zeta_j). O(N^2).
pub fn decode_naive(m: &[f64]) -> Vec<C> {
    let n = m.len();
    rot_group(n)
        .iter()
        .map(|&g| {
            let mut s = C::new(0.0, 0.0);
            for (i, &mi) in m.iter().enumerate() {
                let e = (g * i) % (2 * n);
                s = s + C::expi(PI * e as f64 / n as f64).scale(mi);
            }
            s
        })
        .collect()
}

/// 역변환: m_i = (2/N) Re sum_j z_j zeta_j^{-i}.
pub fn encode_naive(z: &[C]) -> Vec<f64> {
    let n = 2 * z.len();
    let g = rot_group(n);
    (0..n)
        .map(|i| {
            let mut s = 0.0;
            for (j, &zj) in z.iter().enumerate() {
                let e = (g[j] * i) % (2 * n);
                let r = C::expi(-PI * e as f64 / n as f64);
                s += (zj * r).re;
            }
            2.0 * s / n as f64
        })
        .collect()
}

fn bit_reverse(v: &mut [C]) {
    let n = v.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            v.swap(i, j);
        }
    }
}

/// 특수 FFT: 길이 N/2 벡터 a 를 근 zeta_j 에서 평가.
/// 결과 v_j = sum_k a_k zeta_j^k.  O(N log N).
pub fn special_fft(v: &mut [C], m2n: usize) {
    let n = v.len();
    let g = rot_group(2 * n);
    bit_reverse(v);
    let mut len = 2;
    while len <= n {
        let (h, lq) = (len / 2, len * 4);
        for i in (0..n).step_by(len) {
            for j in 0..h {
                let idx = (g[j] % lq) * (m2n / lq);
                let w = C::expi(2.0 * PI * idx as f64 / m2n as f64);
                let u = v[i + j];
                let t = v[i + j + h] * w;
                v[i + j] = u + t;
                v[i + j + h] = u - t;
            }
        }
        len *= 2;
    }
}

/// special_fft 의 역변환.
pub fn special_ifft(v: &mut [C], m2n: usize) {
    let n = v.len();
    let g = rot_group(2 * n);
    let mut len = n;
    while len >= 2 {
        let (h, lq) = (len / 2, len * 4);
        for i in (0..n).step_by(len) {
            for j in 0..h {
                let idx = (lq - g[j] % lq) * (m2n / lq);
                let w = C::expi(2.0 * PI * idx as f64 / m2n as f64);
                let u = v[i + j] + v[i + j + h];
                let t = (v[i + j] - v[i + j + h]) * w;
                v[i + j] = u;
                v[i + j + h] = t;
            }
        }
        len /= 2;
    }
    bit_reverse(v);
    for x in v.iter_mut() {
        *x = x.scale(1.0 / n as f64);
    }
}

/// zeta^{N/2} = i 이므로 m_i + i m_{i+N/2} 로 묶어 FFT.
pub fn decode(m: &[f64]) -> Vec<C> {
    let h = m.len() / 2;
    let mut v: Vec<C> = (0..h).map(|i| C::new(m[i], m[i + h])).collect();
    special_fft(&mut v, 2 * m.len());
    v
}

pub fn encode(z: &[C]) -> Vec<f64> {
    let h = z.len();
    let mut v = z.to_vec();
    special_ifft(&mut v, 4 * h);
    let mut m = vec![0.0; 2 * h];
    for i in 0..h {
        m[i] = v[i].re;
        m[i + h] = v[i].im;
    }
    m
}
