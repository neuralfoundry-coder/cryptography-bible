//! 장난감 RNS-CKKS: 매개변수, 키 생성, 암호화·복호.
use crate::encoding::{decode, encode, C};
use crate::ring::{center, find_primes, to_mod, Poly};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;

pub struct Params {
    pub n: usize,
    /// q[0] 은 기저 소수, q[1..=L] 은 재스케일용(약 Delta).
    pub q: Vec<u64>,
    /// 키 스위칭용 특수 소수 P.
    pub p: u64,
    pub delta: f64,
}

impl Params {
    /// 예: new(32, 55, 40, 6, 61).
    pub fn new(n: usize, b0: u32, bq: u32, l: usize, bp: u32) -> Self {
        let q0 = find_primes(b0, n, 1, &[]);
        let qs = find_primes(bq, n, l, &q0);
        let mut q = q0.clone();
        q.extend(qs);
        let p = find_primes(bp, n, 1, &q)[0];
        let delta = (1u64 << bq) as f64;
        Params { n, q, p, delta }
    }
    pub fn max_level(&self) -> usize {
        self.q.len() - 1
    }
    pub fn mods(&self, l: usize) -> &[u64] {
        &self.q[..=l]
    }
    /// q_0..q_l 과 P.
    pub fn ext(&self, l: usize) -> Vec<u64> {
        let mut m = self.q[..=l].to_vec();
        m.push(self.p);
        m
    }
}

#[derive(Clone, Debug)]
pub struct Ct {
    pub c0: Poly,
    pub c1: Poly,
    pub level: usize,
    pub scale: f64,
}

/// 키 스위칭 키: RNS 자리 j 마다 (b_j, a_j), 법 Q_L * P.
pub struct Ksk {
    pub b: Vec<Poly>,
    pub a: Vec<Poly>,
}

pub struct Keys {
    pub s: Vec<i128>,
    pub pk: (Poly, Poly),
    pub rlk: Ksk,
    pub rot: HashMap<usize, Ksk>,
}

pub struct Ckks {
    pub par: Params,
    pub rng: StdRng,
}

fn negacyclic_int(a: &[i128], b: &[i128]) -> Vec<i128> {
    let n = a.len();
    let mut r = vec![0i128; n];
    for i in 0..n {
        for j in 0..n {
            let t = a[i] * b[j];
            if i + j < n {
                r[i + j] += t;
            } else {
                r[i + j - n] -= t;
            }
        }
    }
    r
}

/// 정수 다항식에 X -> X^g 적용.
pub fn automorph_int(a: &[i128], g: usize) -> Vec<i128> {
    let n = a.len();
    let mut r = vec![0i128; n];
    for (i, &v) in a.iter().enumerate() {
        let e = (i * g) % (2 * n);
        if e < n {
            r[e] = v;
        } else {
            r[e - n] = -v;
        }
    }
    r
}

impl Ckks {
    pub fn new(par: Params, seed: u64) -> Self {
        Ckks {
            par,
            rng: StdRng::seed_from_u64(seed),
        }
    }

    fn ternary(&mut self) -> Vec<i128> {
        let n = self.par.n;
        (0..n).map(|_| self.rng.gen_range(-1..=1)).collect()
    }

    /// 중심 이항 분포(표준편차 약 3.2).
    pub fn error(&mut self) -> Vec<i128> {
        let n = self.par.n;
        (0..n)
            .map(|_| {
                let mut s = 0i128;
                for _ in 0..21 {
                    s += self.rng.gen_range(0..2) as i128;
                    s -= self.rng.gen_range(0..2) as i128;
                }
                s
            })
            .collect()
    }

    pub fn uniform(&mut self, mods: &[u64]) -> Poly {
        let n = self.par.n;
        let c = mods
            .iter()
            .map(|&q| (0..n).map(|_| self.rng.gen_range(0..q)).collect())
            .collect();
        Poly { c }
    }

    /// s' 에서 s 로 바꾸는 키: b_j = -a_j s + e_j + P g_j s'.
    /// g_j 는 CRT 기저라 법 q_i 에서 delta_ij 가 된다.
    pub(crate) fn gen_ksk(&mut self, s: &[i128], s2: &[i128]) -> Ksk {
        let lmax = self.par.max_level();
        let ext = self.par.ext(lmax);
        let sp = Poly::from_signed(s, &ext);
        let (mut bs, mut as_) = (vec![], vec![]);
        for j in 0..=lmax {
            let a = self.uniform(&ext);
            let e = Poly::from_signed(&self.error(), &ext);
            let mut b = a.mul(&sp, &ext).neg(&ext).add(&e, &ext);
            let q = ext[j];
            let pm = self.par.p % q;
            for i in 0..self.par.n {
                let t = crate::ring::mul_mod(pm, to_mod(s2[i], q), q);
                b.c[j][i] = (b.c[j][i] + t) % q;
            }
            bs.push(b);
            as_.push(a);
        }
        Ksk { b: bs, a: as_ }
    }

    pub fn keygen(&mut self, rots: &[usize]) -> Keys {
        let s = self.ternary();
        let lmax = self.par.max_level();
        let mods = self.par.mods(lmax).to_vec();
        let a = self.uniform(&mods);
        let e = Poly::from_signed(&self.error(), &mods);
        let sp = Poly::from_signed(&s, &mods);
        let b = a.mul(&sp, &mods).neg(&mods).add(&e, &mods);
        let s2 = negacyclic_int(&s, &s);
        let rlk = self.gen_ksk(&s, &s2);
        let mut rot = HashMap::new();
        for &k in rots {
            let g = self.galois(k);
            let sg = automorph_int(&s, g);
            rot.insert(g, self.gen_ksk(&s, &sg));
        }
        Keys {
            s,
            pk: (b, a),
            rlk,
            rot,
        }
    }

    /// 왼쪽 회전 k 칸의 갈루아 원소 5^k mod 2N.
    pub fn galois(&self, k: usize) -> usize {
        let two_n = 2 * self.par.n;
        let mut g = 1;
        for _ in 0..k % (self.par.n / 2) {
            g = g * 5 % two_n;
        }
        g
    }

    /// 슬롯 벡터 -> 정수 계수 round(scale * m).
    pub fn encode_pt(&self, z: &[C], scale: f64, l: usize) -> Poly {
        let m = encode(z);
        let v: Vec<i128> =
            m.iter().map(|&x| (x * scale).round() as i128).collect();
        Poly::from_signed(&v, self.par.mods(l))
    }

    pub fn encrypt(&mut self, keys: &Keys, z: &[C]) -> Ct {
        let l = self.par.max_level();
        let mods = self.par.mods(l).to_vec();
        let m = self.encode_pt(z, self.par.delta, l);
        let v = Poly::from_signed(&self.ternary(), &mods);
        let e0 = Poly::from_signed(&self.error(), &mods);
        let e1 = Poly::from_signed(&self.error(), &mods);
        let c0 = keys.pk.0.mul(&v, &mods).add(&e0, &mods).add(&m, &mods);
        let c1 = keys.pk.1.mul(&v, &mods).add(&e1, &mods);
        Ct {
            c0,
            c1,
            level: l,
            scale: self.par.delta,
        }
    }

    /// 위상 c0 + c1 s 를 법 q0 로 중심화 (|Delta m + e| < q0/2 가정).
    pub fn phase(&self, keys: &Keys, ct: &Ct) -> Vec<i128> {
        let mods = self.par.mods(ct.level);
        let sp = Poly::from_signed(&keys.s, mods);
        let ph = ct.c0.add(&ct.c1.mul(&sp, mods), mods);
        let q0 = self.par.q[0];
        ph.c[0].iter().map(|&x| center(x, q0)).collect()
    }

    pub fn decrypt(&self, keys: &Keys, ct: &Ct) -> Vec<C> {
        let ph = self.phase(keys, ct);
        let m: Vec<f64> = ph.iter().map(|&x| x as f64 / ct.scale).collect();
        decode(&m)
    }
}
