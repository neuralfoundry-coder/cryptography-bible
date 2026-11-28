//! LWE 암호문 (a, b = <a,s> + mu + e), 이진 비밀키.
use crate::torus::{gaussian, Torus};
use rand::Rng;

#[derive(Clone, Debug)]
pub struct LweKey(pub Vec<u32>); // 0/1 계수

#[derive(Clone, Debug)]
pub struct LweCt {
    pub a: Vec<Torus>,
    pub b: Torus,
}

impl LweKey {
    pub fn generate<R: Rng>(rng: &mut R, n: usize) -> Self {
        LweKey((0..n).map(|_| rng.gen_range(0..2)).collect())
    }

    pub fn encrypt<R: Rng>(
        &self,
        rng: &mut R,
        mu: Torus,
        sigma: f64,
    ) -> LweCt {
        let a: Vec<Torus> = (0..self.0.len()).map(|_| rng.gen()).collect();
        let b = dot(&a, &self.0)
            .wrapping_add(mu)
            .wrapping_add(gaussian(rng, sigma));
        LweCt { a, b }
    }

    /// 위상 b - <a,s> = mu + e.
    pub fn phase(&self, ct: &LweCt) -> Torus {
        ct.b.wrapping_sub(dot(&ct.a, &self.0))
    }
}

pub fn dot(a: &[Torus], s: &[u32]) -> Torus {
    a.iter()
        .zip(s)
        .fold(0u32, |acc, (x, y)| acc.wrapping_add(x.wrapping_mul(*y)))
}

impl LweCt {
    /// 자명한 암호문 (0, mu): 키 없이도 "암호화"된 상수.
    pub fn trivial(n: usize, mu: Torus) -> Self {
        LweCt {
            a: vec![0; n],
            b: mu,
        }
    }
    pub fn add(&self, o: &LweCt) -> LweCt {
        LweCt {
            a: self
                .a
                .iter()
                .zip(&o.a)
                .map(|(x, y)| x.wrapping_add(*y))
                .collect(),
            b: self.b.wrapping_add(o.b),
        }
    }
    pub fn sub(&self, o: &LweCt) -> LweCt {
        LweCt {
            a: self
                .a
                .iter()
                .zip(&o.a)
                .map(|(x, y)| x.wrapping_sub(*y))
                .collect(),
            b: self.b.wrapping_sub(o.b),
        }
    }
    /// 평문 정수 k 를 곱한다(잡음도 k 배).
    pub fn scale(&self, k: u32) -> LweCt {
        LweCt {
            a: self.a.iter().map(|x| x.wrapping_mul(k)).collect(),
            b: self.b.wrapping_mul(k),
        }
    }
    pub fn add_const(&self, mu: Torus) -> LweCt {
        LweCt {
            a: self.a.clone(),
            b: self.b.wrapping_add(mu),
        }
    }
}
