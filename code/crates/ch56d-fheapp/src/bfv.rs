//! 장난감 BFV (비밀키 암호화판).
//! 매개변수 N=16, q=2^60, t=97 은 전혀 안전하지 않다.
use crate::ring::{self, Poly, Rng, DELTA, LOGQ, MASK, N, Q, T};

/// 키 전환 분해 기저 B = 2^LOGB
const LOGB: u32 = 10;
const DIGITS: usize = (LOGQ / LOGB) as usize;

#[derive(Clone, Debug)]
pub struct Ct {
    pub c0: Poly,
    pub c1: Poly,
}

/// s_from 으로 복호되는 성분을 s 로 옮기는 키.
/// k[i] = (-a_i s + e_i + B^i s_from, a_i)
#[derive(Clone)]
pub struct KsKey {
    k: Vec<(Poly, Poly)>,
}

/// 서버에 주는 평가 키: 재선형화 키 + 갈루아 키
pub struct EvalKeys {
    pub rlk: KsKey,
    pub gal: Vec<(usize, KsKey)>,
}

/// 비밀키를 가진 클라이언트
pub struct Client {
    s: Poly,
    rng: Rng,
}

/// 슬롯 합에 쓰는 갈루아 원소: 5^(2^j), 그리고 -1
pub fn galois_elems() -> Vec<usize> {
    let m = 2 * N;
    let mut v = Vec::new();
    let mut g = 5 % m;
    let mut len = 1;
    while len < N / 2 {
        v.push(g);
        g = g * g % m;
        len *= 2;
    }
    v.push(m - 1);
    v
}

impl Client {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let s = rng.ternary();
        Client { s, rng }
    }

    fn ks_key(&mut self, from: &Poly) -> KsKey {
        let mut k = Vec::new();
        for i in 0..DIGITS {
            let a = self.rng.uniform();
            let e = self.rng.noise();
            let b = ring::scale(from, 1u64 << (LOGB * i as u32));
            let k0 = ring::add(&ring::sub(&e, &ring::mul(&a, &self.s)), &b);
            k.push((k0, a));
        }
        KsKey { k }
    }

    pub fn eval_keys(&mut self) -> EvalKeys {
        let s2 = ring::mul(&self.s, &self.s);
        let rlk = self.ks_key(&s2);
        let mut gal = Vec::new();
        for g in galois_elems() {
            let sg = ring::galois(&self.s, g);
            gal.push((g, self.ks_key(&sg)));
        }
        EvalKeys { rlk, gal }
    }

    /// m: 계수가 mod t 인 평문 다항식
    pub fn encrypt(&mut self, m: &Poly) -> Ct {
        let a = self.rng.uniform();
        let e = self.rng.noise();
        let dm = ring::scale(m, DELTA);
        let c0 = ring::add(&ring::sub(&e, &ring::mul(&a, &self.s)), &dm);
        Ct { c0, c1: a }
    }

    fn phase(&self, ct: &Ct) -> Poly {
        ring::add(&ct.c0, &ring::mul(&ct.c1, &self.s))
    }

    pub fn decrypt(&self, ct: &Ct) -> Poly {
        // m = round(t * phase / q) mod t
        self.phase(ct).map(|x| {
            let v = (T as u128 * x as u128 + (Q as u128 >> 1)) >> LOGQ;
            (v as u64) % T
        })
    }

    /// 남은 잡음 예산(비트): log2(Delta/2) - log2|e|
    pub fn noise_budget(&self, ct: &Ct) -> f64 {
        let m = self.decrypt(ct);
        let p = self.phase(ct);
        let mut worst = 1i64;
        for i in 0..N {
            let e = ring::center(p[i].wrapping_sub(m[i] * DELTA) & MASK);
            worst = worst.max(e.abs());
        }
        let b = (DELTA as f64 / 2.0).log2() - (worst as f64).log2();
        b.max(0.0)
    }
}

pub fn add(a: &Ct, b: &Ct) -> Ct {
    Ct {
        c0: ring::add(&a.c0, &b.c0),
        c1: ring::add(&a.c1, &b.c1),
    }
}

/// 평문 다항식 p (mod t, 중심화해서 곱함)
pub fn mul_plain(a: &Ct, p: &Poly) -> Ct {
    let pc = p.map(|x| ring::from_i64(center_t(x)));
    Ct {
        c0: ring::mul(&a.c0, &pc),
        c1: ring::mul(&a.c1, &pc),
    }
}

/// 모든 슬롯에 같은 상수 k 를 곱한다
pub fn mul_scalar(a: &Ct, k: u64) -> Ct {
    let kc = ring::from_i64(center_t(k % T));
    Ct {
        c0: ring::scale(&a.c0, kc),
        c1: ring::scale(&a.c1, kc),
    }
}

/// 모든 슬롯에 상수 k 를 더한다
pub fn add_scalar(a: &Ct, k: u64) -> Ct {
    let mut c0 = a.c0;
    c0[0] = c0[0].wrapping_add((k % T) * DELTA) & MASK;
    Ct { c0, c1: a.c1 }
}

fn center_t(x: u64) -> i64 {
    if x > T / 2 {
        x as i64 - T as i64
    } else {
        x as i64
    }
}

/// 정수 위 부정순환 곱 (중심화한 계수, i128)
fn mul_z(a: &Poly, b: &Poly) -> [i128; N] {
    let mut r = [0i128; N];
    for i in 0..N {
        let x = ring::center(a[i]) as i128;
        for j in 0..N {
            let p = x * ring::center(b[j]) as i128;
            if i + j < N {
                r[i + j] += p;
            } else {
                r[i + j - N] -= p;
            }
        }
    }
    r
}

/// round(t * x / q) mod q, x = hi*q + lo 로 쪼개 넘침을 피한다
fn round_tq(x: &[i128; N]) -> Poly {
    let mut r = [0u64; N];
    for i in 0..N {
        let hi = x[i] >> LOGQ;
        let lo = x[i] & MASK as i128;
        let t = T as i128;
        let v = t * hi + ((t * lo + (Q as i128 >> 1)) >> LOGQ);
        r[i] = (v as u64) & MASK;
    }
    r
}

/// 키 전환: c 를 B 진 자릿수로 쪼개 k[i] 와 내적
fn key_switch(c: &Poly, ks: &KsKey) -> (Poly, Poly) {
    let mut r0 = [0u64; N];
    let mut r1 = [0u64; N];
    for (i, (k0, k1)) in ks.k.iter().enumerate() {
        let sh = LOGB * i as u32;
        let d = c.map(|x| (x >> sh) & ((1 << LOGB) - 1));
        r0 = ring::add(&r0, &ring::mul(&d, k0));
        r1 = ring::add(&r1, &ring::mul(&d, k1));
    }
    (r0, r1)
}

/// 암호문 곱셈: 텐서 -> t/q 축척 -> 재선형화
pub fn mul(a: &Ct, b: &Ct, ek: &EvalKeys) -> Ct {
    let d0 = mul_z(&a.c0, &b.c0);
    let mut d1 = mul_z(&a.c0, &b.c1);
    let d1b = mul_z(&a.c1, &b.c0);
    for i in 0..N {
        d1[i] += d1b[i];
    }
    let d2 = mul_z(&a.c1, &b.c1);
    let (e0, e1, e2) = (round_tq(&d0), round_tq(&d1), round_tq(&d2));
    let (k0, k1) = key_switch(&e2, &ek.rlk);
    Ct {
        c0: ring::add(&e0, &k0),
        c1: ring::add(&e1, &k1),
    }
}

/// 갈루아 자기동형 x -> x^g 를 암호문에 적용
pub fn apply_galois(a: &Ct, g: usize, ek: &EvalKeys) -> Ct {
    let ks = &ek.gal.iter().find(|(h, _)| *h == g).expect("no key").1;
    let c0 = ring::galois(&a.c0, g);
    let c1 = ring::galois(&a.c1, g);
    let (k0, k1) = key_switch(&c1, ks);
    Ct {
        c0: ring::add(&c0, &k0),
        c1: k1,
    }
}
