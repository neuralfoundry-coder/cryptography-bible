//! 장난감 CKKS: 계수 인코딩, 척도 Delta, 재축척 없음.
//! 위상 c0 + c1*s = Delta*m + e 를 Delta 로 나눈
//! "근사값"을 그대로 돌려준다(교과서 CKKS 복호).
use crate::ring::{center, gaussian, ternary, Poly};
use rand::Rng;

pub const SIGMA: f64 = 3.2;

pub struct Params {
    pub n: usize,
    pub delta: f64, // 2의 거듭제곱 척도
}

pub struct SecretKey(pub Vec<i64>);
pub struct PublicKey {
    pub b: Poly, // -a*s + e
    pub a: Poly,
}
#[derive(Clone)]
pub struct Ciphertext {
    pub c0: Poly,
    pub c1: Poly,
}

pub fn keygen<R: Rng>(p: &Params, rng: &mut R) -> (SecretKey, PublicKey) {
    let s = ternary(p.n, rng);
    let a = Poly::uniform(p.n, rng);
    let e = Poly::from_signed(&gaussian(p.n, SIGMA, rng));
    let b = Poly::zero(p.n).sub(&a.mul(&Poly::from_signed(&s))).add(&e);
    (SecretKey(s), PublicKey { b, a })
}

/// 실수 벡터(계수)를 Delta 배 해 반올림.
pub fn encode(p: &Params, m: &[f64]) -> Poly {
    let v: Vec<i64> =
        m.iter().map(|x| (x * p.delta).round() as i64).collect();
    Poly::from_signed(&v)
}

pub fn encrypt<R: Rng>(
    p: &Params,
    pk: &PublicKey,
    m: &[f64],
    rng: &mut R,
) -> Ciphertext {
    let v = Poly::from_signed(&ternary(p.n, rng));
    let e0 = Poly::from_signed(&gaussian(p.n, SIGMA, rng));
    let e1 = Poly::from_signed(&gaussian(p.n, SIGMA, rng));
    let c0 = pk.b.mul(&v).add(&e0).add(&encode(p, m));
    let c1 = pk.a.mul(&v).add(&e1);
    Ciphertext { c0, c1 }
}

/// 동형 덧셈.
pub fn add(x: &Ciphertext, y: &Ciphertext) -> Ciphertext {
    Ciphertext {
        c0: x.c0.add(&y.c0),
        c1: x.c1.add(&y.c1),
    }
}

/// 위상(phase) = c0 + c1*s, 중심 대표.
pub fn phase(sk: &SecretKey, c: &Ciphertext) -> Vec<i64> {
    let s = Poly::from_signed(&sk.0);
    let ph = c.c0.add(&c.c1.mul(&s));
    ph.0.iter().map(|&x| center(x)).collect()
}

/// 교과서 복호: 위상 / Delta. 잡음이 그대로 남는다.
pub fn decrypt(p: &Params, sk: &SecretKey, c: &Ciphertext) -> Vec<f64> {
    phase(sk, c).iter().map(|&x| x as f64 / p.delta).collect()
}

/// 잡음 홍수 복호: 2^flood_bits 폭의 가우스 잡음을 더한다.
pub fn decrypt_flooded<R: Rng>(
    p: &Params,
    sk: &SecretKey,
    c: &Ciphertext,
    flood_bits: u32,
    rng: &mut R,
) -> Vec<f64> {
    let sigma = 2f64.powi(flood_bits as i32);
    let f = gaussian(p.n, sigma, rng);
    phase(sk, c)
        .iter()
        .zip(f)
        .map(|(&x, e)| (x + e) as f64 / p.delta)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};
    #[test]
    fn approx_correct() {
        let mut rng = StdRng::seed_from_u64(1);
        let p = Params {
            n: 16,
            delta: 2f64.powi(30),
        };
        let (sk, pk) = keygen(&p, &mut rng);
        let m: Vec<f64> = (0..16).map(|i| i as f64 * 0.25 - 1.5).collect();
        let c = add(
            &encrypt(&p, &pk, &m, &mut rng),
            &encrypt(&p, &pk, &m, &mut rng),
        );
        let d = decrypt(&p, &sk, &c);
        for (x, y) in d.iter().zip(&m) {
            assert!((x - 2.0 * y).abs() < 1e-6);
        }
    }
}
