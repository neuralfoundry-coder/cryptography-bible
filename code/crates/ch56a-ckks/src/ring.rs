//! RNS 표현의 다항식 환 Z_Q[X]/(X^N+1).
//! 각 소수 q_i 마다 계수 벡터(limb)를 하나씩 둔다.

pub fn mul_mod(a: u64, b: u64, q: u64) -> u64 {
    ((a as u128 * b as u128) % q as u128) as u64
}

pub fn pow_mod(mut a: u64, mut e: u64, q: u64) -> u64 {
    let mut r = 1u64;
    a %= q;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, a, q);
        }
        a = mul_mod(a, a, q);
        e >>= 1;
    }
    r
}

/// q 가 소수일 때 역원 (페르마).
pub fn inv_mod(a: u64, q: u64) -> u64 {
    pow_mod(a, q - 2, q)
}

/// 64비트 결정적 밀러-라빈.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let bases = [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for &p in &bases {
        if n % p == 0 {
            return n == p;
        }
    }
    let (mut d, mut s) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    'outer: for &a in &bases {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'outer;
            }
        }
        return false;
    }
    true
}

/// 2^bits 아래에서 q ≡ 1 (mod 2N) 인 소수를 차례로 찾는다.
pub fn find_primes(
    bits: u32,
    n: usize,
    cnt: usize,
    used: &[u64],
) -> Vec<u64> {
    let step = 2 * n as u64;
    let mut x = (1u64 << bits) + 1;
    let mut out = Vec::new();
    while out.len() < cnt {
        x -= step;
        if is_prime(x) && !used.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// 부호 있는 정수를 [0, q) 로.
pub fn to_mod(v: i128, q: u64) -> u64 {
    v.rem_euclid(q as i128) as u64
}

/// [0, q) 값을 (-q/2, q/2] 로.
pub fn center(v: u64, q: u64) -> i128 {
    if v > q / 2 {
        v as i128 - q as i128
    } else {
        v as i128
    }
}

/// limb 목록. c[k] 는 mods[k] 에 대한 계수.
#[derive(Clone, Debug)]
pub struct Poly {
    pub c: Vec<Vec<u64>>,
}

impl Poly {
    pub fn zero(n: usize, limbs: usize) -> Self {
        Poly {
            c: vec![vec![0; n]; limbs],
        }
    }

    pub fn from_signed(v: &[i128], mods: &[u64]) -> Self {
        let c = mods
            .iter()
            .map(|&q| v.iter().map(|&x| to_mod(x, q)).collect())
            .collect();
        Poly { c }
    }

    pub fn add(&self, o: &Poly, mods: &[u64]) -> Poly {
        let mut r = self.clone();
        for (k, &q) in mods.iter().enumerate() {
            for i in 0..r.c[k].len() {
                r.c[k][i] = (r.c[k][i] + o.c[k][i]) % q;
            }
        }
        r
    }

    pub fn neg(&self, mods: &[u64]) -> Poly {
        let mut r = self.clone();
        for (k, &q) in mods.iter().enumerate() {
            for x in r.c[k].iter_mut() {
                *x = (q - *x) % q;
            }
        }
        r
    }

    /// X^N = -1 인 네가사이클릭 곱 (학습용 O(N^2)).
    pub fn mul(&self, o: &Poly, mods: &[u64]) -> Poly {
        let n = self.c[0].len();
        let mut r = Poly::zero(n, mods.len());
        for (k, &q) in mods.iter().enumerate() {
            let (a, b) = (&self.c[k], &o.c[k]);
            for i in 0..n {
                if a[i] == 0 {
                    continue;
                }
                for j in 0..n {
                    let t = mul_mod(a[i], b[j], q);
                    let d = i + j;
                    let s = &mut r.c[k][d % n];
                    if d < n {
                        *s = (*s + t) % q;
                    } else {
                        *s = (*s + q - t) % q;
                    }
                }
            }
        }
        r
    }

    /// 갈루아 자기동형 X -> X^g (g 홀수).
    pub fn automorph(&self, g: usize, mods: &[u64]) -> Poly {
        let n = self.c[0].len();
        let mut r = Poly::zero(n, mods.len());
        for (k, &q) in mods.iter().enumerate() {
            for i in 0..n {
                let e = (i * g) % (2 * n);
                let v = self.c[k][i];
                if e < n {
                    r.c[k][e] = v;
                } else {
                    r.c[k][e - n] = (q - v) % q;
                }
            }
        }
        r
    }

    /// 마지막 limb(소수 ql)로 나누고 반올림해 limb 하나를 버린다.
    /// 재스케일과 키 스위칭의 ModDown 이 모두 이 연산이다.
    pub fn divide_last(&self, mods: &[u64]) -> Poly {
        let l = mods.len() - 1;
        let ql = mods[l];
        let n = self.c[0].len();
        let mut r = Poly::zero(n, l);
        for k in 0..l {
            let q = mods[k];
            let inv = inv_mod(ql % q, q);
            for i in 0..n {
                let last = center(self.c[l][i], ql);
                let d = (self.c[k][i] + q - to_mod(last, q)) % q;
                r.c[k][i] = mul_mod(d, inv, q);
            }
        }
        r
    }

    /// 나누지 않고 마지막 limb 를 버린다 (모듈러스만 낮춤).
    pub fn drop_last(&self) -> Poly {
        let mut r = self.clone();
        r.c.pop();
        r
    }
}
