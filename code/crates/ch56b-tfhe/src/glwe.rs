//! GLWE(k=1, 즉 RLWE) 와 GGSW, 가젯 분해, 외부곱, CMux.
//! 다항식 환은 T_N[X] = T[X]/(X^N + 1).
use crate::torus::{gaussian, Torus};
use rand::Rng;

pub type Poly = Vec<Torus>;

/// 음순환(negacyclic) 곱: 작은 정수 계수 d 와 토러스 다항식 p.
pub fn mul_small(d: &[i32], p: &[Torus]) -> Poly {
    let n = p.len();
    let mut r = vec![0u32; n];
    for (i, &di) in d.iter().enumerate() {
        if di == 0 {
            continue;
        }
        let di = di as u32;
        for (j, &pj) in p.iter().enumerate() {
            let t = di.wrapping_mul(pj);
            let k = i + j;
            if k < n {
                r[k] = r[k].wrapping_add(t);
            } else {
                r[k - n] = r[k - n].wrapping_sub(t); // X^N = -1
            }
        }
    }
    r
}

pub fn add(a: &[Torus], b: &[Torus]) -> Poly {
    a.iter().zip(b).map(|(x, y)| x.wrapping_add(*y)).collect()
}

pub fn sub(a: &[Torus], b: &[Torus]) -> Poly {
    a.iter().zip(b).map(|(x, y)| x.wrapping_sub(*y)).collect()
}

/// X^k * p (k 는 0..2N, 음순환 회전).
pub fn rotate(p: &[Torus], k: usize) -> Poly {
    let n = p.len();
    let k = k % (2 * n);
    let mut r = vec![0u32; n];
    for (i, &c) in p.iter().enumerate() {
        let j = i + k;
        let (idx, neg) = if j < n {
            (j, false)
        } else if j < 2 * n {
            (j - n, true)
        } else {
            (j - 2 * n, false)
        };
        r[idx] = if neg { c.wrapping_neg() } else { c };
    }
    r
}

#[derive(Clone, Debug)]
pub struct GlweKey(pub Vec<i32>); // 이진 다항식 S(X)

/// GLWE 암호문 (A, B = A*S + M + E).
#[derive(Clone, Debug)]
pub struct GlweCt {
    pub a: Poly,
    pub b: Poly,
}

impl GlweCt {
    pub fn trivial(m: Poly) -> Self {
        GlweCt {
            a: vec![0; m.len()],
            b: m,
        }
    }
    pub fn add(&self, o: &GlweCt) -> GlweCt {
        GlweCt {
            a: add(&self.a, &o.a),
            b: add(&self.b, &o.b),
        }
    }
    pub fn sub(&self, o: &GlweCt) -> GlweCt {
        GlweCt {
            a: sub(&self.a, &o.a),
            b: sub(&self.b, &o.b),
        }
    }
    pub fn rotate(&self, k: usize) -> GlweCt {
        GlweCt {
            a: rotate(&self.a, k),
            b: rotate(&self.b, k),
        }
    }
}

impl GlweKey {
    pub fn generate<R: Rng>(rng: &mut R, n: usize) -> Self {
        GlweKey((0..n).map(|_| rng.gen_range(0..2)).collect())
    }
    pub fn n(&self) -> usize {
        self.0.len()
    }
    pub fn encrypt<R: Rng>(
        &self,
        rng: &mut R,
        m: &[Torus],
        sigma: f64,
    ) -> GlweCt {
        let a: Poly = (0..self.n()).map(|_| rng.gen()).collect();
        let e: Poly = (0..self.n()).map(|_| gaussian(rng, sigma)).collect();
        let b = add(&add(&mul_small(&self.0, &a), m), &e);
        GlweCt { a, b }
    }
    /// 위상 B - A*S.
    pub fn phase(&self, c: &GlweCt) -> Poly {
        sub(&c.b, &mul_small(&self.0, &c.a))
    }
}

/// 가젯 분해 매개변수: 밑 2^base_log, 단계 level.
#[derive(Clone, Copy, Debug)]
pub struct Gadget {
    pub base_log: u32,
    pub level: usize,
}

impl Gadget {
    /// x ~ sum_j d_j * 2^(32 - base_log*(j+1)), |d_j| <= B/2.
    /// 상위 base_log*level 비트만 반올림해 부호 있는 자릿수로.
    pub fn decompose(&self, x: Torus) -> Vec<i32> {
        let bl = self.base_log;
        let total = bl * self.level as u32;
        // 버릴 하위 비트를 반올림
        let shift = 32 - total;
        let mut v = if shift == 0 {
            x as u64
        } else {
            ((x as u64) + (1u64 << (shift - 1))) >> shift
        };
        v &= (1u64 << total) - 1;
        let base = 1i64 << bl;
        let mut digits = vec![0i32; self.level];
        let mut carry = 0i64;
        for j in (0..self.level).rev() {
            let mut d = (v & (base as u64 - 1)) as i64 + carry;
            v >>= bl;
            carry = 0;
            if d >= base / 2 {
                d -= base; // 부호 있는 자릿수로 옮기고 올림
                carry = 1;
            }
            digits[j] = d as i32;
        }
        // 최상위 올림은 2^32 = 0 (mod 1) 이므로 버린다.
        digits
    }
    pub fn factor(&self, j: usize) -> Torus {
        1u32 << (32 - self.base_log * (j as u32 + 1))
    }
}

/// GGSW(mu): 2*level 개의 GLWE 행.
/// 행 (0,j): GLWE(0) + (mu*g_j, 0)  — A 성분에 더함
/// 행 (1,j): GLWE(0) + (0, mu*g_j)  — B 성분에 더함
#[derive(Clone, Debug)]
pub struct GgswCt {
    pub rows: Vec<GlweCt>, // [A행들..., B행들...]
    pub g: Gadget,
}

impl GlweKey {
    pub fn encrypt_ggsw<R: Rng>(
        &self,
        rng: &mut R,
        mu: i32,
        g: Gadget,
        sigma: f64,
    ) -> GgswCt {
        let n = self.n();
        let zero = vec![0u32; n];
        let mut rows = Vec::with_capacity(2 * g.level);
        for comp in 0..2 {
            for j in 0..g.level {
                let mut c = self.encrypt(rng, &zero, sigma);
                let t = (mu as u32).wrapping_mul(g.factor(j));
                if comp == 0 {
                    c.a[0] = c.a[0].wrapping_add(t);
                } else {
                    c.b[0] = c.b[0].wrapping_add(t);
                }
                rows.push(c);
            }
        }
        GgswCt { rows, g }
    }
}

/// 외부곱 GGSW(mu) ⊡ GLWE(M) = GLWE(mu*M).
/// <Decomp(A, B), 행들>: A행 위상 -mu*g*S, B행 위상 mu*g 이므로
/// 합의 위상은 mu*(B - A*S) + 작은 잡음.
pub fn external_product(c: &GgswCt, x: &GlweCt) -> GlweCt {
    let n = x.a.len();
    let l = c.g.level;
    let mut acc = GlweCt {
        a: vec![0; n],
        b: vec![0; n],
    };
    for (comp, poly) in [&x.a, &x.b].into_iter().enumerate() {
        // 계수별 분해 → 단계별 작은 다항식
        let mut dec = vec![vec![0i32; n]; l];
        for (i, &coef) in poly.iter().enumerate() {
            for (j, d) in c.g.decompose(coef).into_iter().enumerate() {
                dec[j][i] = d;
            }
        }
        for (j, dj) in dec.iter().enumerate() {
            let row = &c.rows[comp * l + j];
            acc.a = add(&acc.a, &mul_small(dj, &row.a));
            acc.b = add(&acc.b, &mul_small(dj, &row.b));
        }
    }
    acc
}

/// CMux(b; c0, c1) = c0 + b ⊡ (c1 - c0): b 가 0 이면 c0, 1 이면 c1.
pub fn cmux(b: &GgswCt, c0: &GlweCt, c1: &GlweCt) -> GlweCt {
    c0.add(&external_product(b, &c1.sub(c0)))
}
