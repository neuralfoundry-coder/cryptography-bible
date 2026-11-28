//! Z_q[x]/(x^N + 1) 의 다항식. q = 2^LOGQ (2의 거듭제곱).
//! 계수는 [0, q) 에 i128 로 저장한다. 학습용 O(N^2) 곱셈.
pub const N: usize = 32;
pub const LOGQ: u32 = 50;
pub const Q: i128 = 1 << LOGQ;

pub type Poly = [i128; N];

pub fn modq(x: i128) -> i128 {
    x.rem_euclid(Q)
}
/// (-q/2, q/2] 의 대표원.
pub fn center(x: i128) -> i128 {
    let x = modq(x);
    if x > Q / 2 {
        x - Q
    } else {
        x
    }
}

pub fn add(a: &Poly, b: &Poly) -> Poly {
    std::array::from_fn(|i| modq(a[i] + b[i]))
}
pub fn neg(a: &Poly) -> Poly {
    std::array::from_fn(|i| modq(-a[i]))
}
pub fn scale(a: &Poly, k: i128) -> Poly {
    std::array::from_fn(|i| modq(a[i] * k))
}

/// 정수 계수 그대로의 negacyclic 곱 (x^N = -1). 법을 취하지 않는다.
pub fn mul_raw(a: &Poly, b: &Poly) -> Poly {
    let mut r = [0i128; N];
    for i in 0..N {
        for j in 0..N {
            let p = a[i] * b[j];
            if i + j < N {
                r[i + j] += p;
            } else {
                r[i + j - N] -= p; // x^N = -1
            }
        }
    }
    r
}

/// 법 q 곱. 중심 대표원으로 곱해 i128 넘침을 피한다.
pub fn mul(a: &Poly, b: &Poly) -> Poly {
    let ac = a.map(center);
    let bc = b.map(center);
    mul_raw(&ac, &bc).map(modq)
}
