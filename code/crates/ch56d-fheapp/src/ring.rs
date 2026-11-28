//! 환 R_q = Z_q[x]/(x^N + 1), q = 2^60.
//! q 가 2의 거듭제곱이라 u64 의 wrapping 연산에
//! 마스크만 씌우면 mod q 연산이 된다.

/// 다항식 차수(= 슬롯 수)
pub const N: usize = 16;
/// log2 q
pub const LOGQ: u32 = 60;
/// 암호문 법 q
pub const Q: u64 = 1 << LOGQ;
pub const MASK: u64 = Q - 1;
/// 평문 법 t: 소수이고 t = 1 (mod 2N) 이라
/// 배치가 가능하다 (97 = 3*32 + 1).
pub const T: u64 = 97;
/// 축척 인자 Delta = floor(q / t)
pub const DELTA: u64 = Q / T;

pub type Poly = [u64; N];

pub fn add(a: &Poly, b: &Poly) -> Poly {
    let mut r = [0; N];
    for i in 0..N {
        r[i] = a[i].wrapping_add(b[i]) & MASK;
    }
    r
}

pub fn sub(a: &Poly, b: &Poly) -> Poly {
    let mut r = [0; N];
    for i in 0..N {
        r[i] = a[i].wrapping_sub(b[i]) & MASK;
    }
    r
}

/// 부정순환(negacyclic) 곱: x^N = -1
pub fn mul(a: &Poly, b: &Poly) -> Poly {
    let mut r = [0u64; N];
    for i in 0..N {
        for j in 0..N {
            let p = a[i].wrapping_mul(b[j]);
            let k = i + j;
            if k < N {
                r[k] = r[k].wrapping_add(p);
            } else {
                r[k - N] = r[k - N].wrapping_sub(p);
            }
        }
    }
    r.map(|x| x & MASK)
}

/// 상수배 (k 는 mod 2^64 로 해석)
pub fn scale(a: &Poly, k: u64) -> Poly {
    a.map(|x| x.wrapping_mul(k) & MASK)
}

/// [0, q) 를 [-q/2, q/2) 로 중심화
pub fn center(x: u64) -> i64 {
    if x >= Q / 2 {
        x as i64 - Q as i64
    } else {
        x as i64
    }
}

/// 부호 있는 정수를 mod q 로
pub fn from_i64(x: i64) -> u64 {
    (x as u64) & MASK
}

/// 갈루아 자기동형 x -> x^k (k 는 홀수)
pub fn galois(a: &Poly, k: usize) -> Poly {
    let mut r = [0u64; N];
    for (i, &c) in a.iter().enumerate() {
        let e = (i * k) % (2 * N);
        if e < N {
            r[e] = r[e].wrapping_add(c) & MASK;
        } else {
            r[e - N] = r[e - N].wrapping_sub(c) & MASK;
        }
    }
    r
}

/// 외부 의존성 없는 결정적 난수 (splitmix64).
/// 학습용일 뿐 암호학적으로 안전하지 않다.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn uniform(&mut self) -> Poly {
        let mut r = [0; N];
        for x in r.iter_mut() {
            *x = self.next_u64() & MASK;
        }
        r
    }
    /// 계수 {-1, 0, 1}
    pub fn ternary(&mut self) -> Poly {
        let mut r = [0; N];
        for x in r.iter_mut() {
            *x = from_i64((self.next_u64() % 3) as i64 - 1);
        }
        r
    }
    /// 중심 이항 분포 eta=2: 계수 [-2, 2]
    pub fn noise(&mut self) -> Poly {
        let mut r = [0; N];
        for x in r.iter_mut() {
            let v = self.next_u64();
            let a = (v & 3).count_ones() as i64;
            let b = ((v >> 2) & 3).count_ones() as i64;
            *x = from_i64(a - b);
        }
        r
    }
}
