//! 배치(SIMD) 인코딩. x^N + 1 은 mod t 에서
//! (x - z^1)(x - z^3)...(x - z^(2N-1)) 로 쪼개진다
//! (z 는 원시 2N 제곱근). 슬롯 i 의 값 = m(z^(2i+1)).
use crate::bfv::{self, Ct, EvalKeys};
use crate::ring::{Poly, N, T};

fn pow(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    b %= T;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % T;
        }
        b = b * b % T;
        e >>= 1;
    }
    r
}

/// z^N = -1 이면 z 의 위수는 정확히 2N
pub fn zeta() -> u64 {
    (2..T).find(|&g| pow(g, N as u64) == T - 1).unwrap()
}

/// 슬롯 값 -> 계수: m_j = N^-1 sum_i v_i z^-(2i+1)j
pub fn encode(v: &[u64]) -> Poly {
    let z = zeta();
    let zinv = pow(z, T - 2);
    let ninv = pow(N as u64, T - 2);
    let mut m = [0u64; N];
    for (j, mj) in m.iter_mut().enumerate() {
        let mut acc = 0;
        for i in 0..N {
            let vi = v.get(i).copied().unwrap_or(0) % T;
            let e = ((2 * i + 1) * j) as u64;
            acc = (acc + vi * pow(zinv, e)) % T;
        }
        *mj = acc * ninv % T;
    }
    m
}

/// 계수 -> 슬롯 값 (각 근에서 평가)
pub fn decode(m: &Poly) -> Vec<u64> {
    let z = zeta();
    (0..N)
        .map(|i| {
            let r = pow(z, (2 * i + 1) as u64);
            let mut acc = 0;
            for j in (0..N).rev() {
                acc = (acc * r + m[j]) % T;
            }
            acc
        })
        .collect()
}

/// 모든 슬롯의 합을 모든 슬롯에 놓는다.
/// 자기동형 log2(N) 번: 회전-덧셈 반복
pub fn sum_slots(a: &Ct, ek: &EvalKeys) -> Ct {
    let mut acc = a.clone();
    for g in bfv::galois_elems() {
        let r = bfv::apply_galois(&acc, g, ek);
        acc = bfv::add(&acc, &r);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let v: Vec<u64> = (0..N as u64).map(|i| i * 7 % T).collect();
        assert_eq!(decode(&encode(&v)), v);
    }
}
