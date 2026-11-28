//! Z_q[x]/(x^N + 1) 산술. q = 2^61 - 1 (메르센 소수).
use rand::Rng;

pub const Q: u64 = (1u64 << 61) - 1;

pub fn add(a: u64, b: u64) -> u64 {
    (a + b) % Q
}
pub fn sub(a: u64, b: u64) -> u64 {
    (a + Q - b) % Q
}
pub fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % Q as u128) as u64
}
/// 페르마 소정리로 역원: a^(q-2).
pub fn inv(a: u64) -> u64 {
    let (mut base, mut e, mut r) = (a, Q - 2, 1u64);
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, base);
        }
        base = mul(base, base);
        e >>= 1;
    }
    r
}
/// 부호 있는 정수를 Z_q 원소로.
pub fn from_i64(x: i64) -> u64 {
    x.rem_euclid(Q as i64) as u64
}
/// Z_q 원소를 (-q/2, q/2] 대표로.
pub fn center(x: u64) -> i64 {
    if x > Q / 2 {
        x as i64 - Q as i64
    } else {
        x as i64
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Poly(pub Vec<u64>);

impl Poly {
    pub fn zero(n: usize) -> Self {
        Poly(vec![0; n])
    }
    pub fn from_signed(v: &[i64]) -> Self {
        Poly(v.iter().map(|&x| from_i64(x)).collect())
    }
    pub fn uniform<R: Rng>(n: usize, rng: &mut R) -> Self {
        Poly((0..n).map(|_| rng.gen_range(0..Q)).collect())
    }
    pub fn add(&self, o: &Poly) -> Poly {
        let v = self.0.iter().zip(&o.0);
        Poly(v.map(|(&a, &b)| add(a, b)).collect())
    }
    pub fn sub(&self, o: &Poly) -> Poly {
        let v = self.0.iter().zip(&o.0);
        Poly(v.map(|(&a, &b)| sub(a, b)).collect())
    }
    /// 교과서 음순환 곱: x^N = -1.
    pub fn mul(&self, o: &Poly) -> Poly {
        let n = self.0.len();
        let mut r = vec![0u64; n];
        for i in 0..n {
            for j in 0..n {
                let p = mul(self.0[i], o.0[j]);
                let k = i + j;
                if k < n {
                    r[k] = add(r[k], p);
                } else {
                    r[k - n] = sub(r[k - n], p);
                }
            }
        }
        Poly(r)
    }
}

/// 이산 가우스 근사(박스–뮬러 후 반올림).
pub fn gaussian<R: Rng>(n: usize, sigma: f64, rng: &mut R) -> Vec<i64> {
    (0..n)
        .map(|_| {
            let u1: f64 = rng.gen_range(f64::EPSILON..1.0);
            let u2: f64 = rng.gen();
            let z = (-2.0 * u1.ln()).sqrt()
                * (2.0 * std::f64::consts::PI * u2).cos();
            (z * sigma).round() as i64
        })
        .collect()
}

/// {-1, 0, 1} 균등 삼진 비밀.
pub fn ternary<R: Rng>(n: usize, rng: &mut R) -> Vec<i64> {
    (0..n).map(|_| rng.gen_range(-1..=1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negacyclic() {
        // x^(N-1) * x = x^N = -1
        let n = 4;
        let a = Poly::from_signed(&[0, 0, 0, 1]);
        let b = Poly::from_signed(&[0, 1, 0, 0]);
        let c = a.mul(&b);
        assert_eq!(c, Poly::from_signed(&[-1, 0, 0, 0]));
        assert_eq!(mul(inv(12345), 12345), 1);
        assert_eq!(center(from_i64(-7)), -7);
        let _ = n;
    }
}
