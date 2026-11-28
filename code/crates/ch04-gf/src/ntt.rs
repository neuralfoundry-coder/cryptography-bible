//! 수론 변환(NTT): Z_q 위의 이산 푸리에 변환.
//! q = 998244353 = 119 * 2^23 + 1, 원시근 3.

pub const Q: u64 = 998_244_353;
const G: u64 = 3;

fn pw(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    b %= Q;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % Q;
        }
        b = b * b % Q;
        e >>= 1;
    }
    r
}

/// 제자리 반복형 쿨리–튜키 NTT. inverse 면 역변환.
pub fn ntt(a: &mut [u64], inverse: bool) {
    let n = a.len();
    assert!(n.is_power_of_two());
    // 비트 반전 순서로 재배열
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let mut w = pw(G, (Q - 1) / len as u64);
        if inverse {
            w = pw(w, Q - 2);
        }
        for s in (0..n).step_by(len) {
            let mut wk = 1;
            for k in 0..len / 2 {
                let u = a[s + k];
                let v = a[s + k + len / 2] * wk % Q;
                a[s + k] = (u + v) % Q;
                a[s + k + len / 2] = (u + Q - v) % Q;
                wk = wk * w % Q;
            }
        }
        len <<= 1;
    }
    if inverse {
        let ninv = pw(n as u64, Q - 2);
        for x in a.iter_mut() {
            *x = *x * ninv % Q;
        }
    }
}

/// NTT 로 다항식 곱셈: O(n log n).
pub fn poly_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let m = a.len() + b.len() - 1;
    let n = m.next_power_of_two();
    let mut fa = a.to_vec();
    let mut fb = b.to_vec();
    fa.resize(n, 0);
    fb.resize(n, 0);
    ntt(&mut fa, false);
    ntt(&mut fb, false);
    for i in 0..n {
        fa[i] = fa[i] * fb[i] % Q;
    }
    ntt(&mut fa, true);
    fa.truncate(m);
    fa
}

/// 교과서식 O(n^2) 곱셈 (비교용).
pub fn schoolbook(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut r = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            r[i + j] = (r[i + j] + x * y) % Q;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let orig: Vec<u64> = (0..16).map(|i| i * i + 7).collect();
        let mut a = orig.clone();
        ntt(&mut a, false);
        ntt(&mut a, true);
        assert_eq!(a, orig);
    }

    #[test]
    fn matches_schoolbook() {
        let mut s = 1u64;
        let mut rnd = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            (s >> 33) % Q
        };
        let a: Vec<u64> = (0..100).map(|_| rnd()).collect();
        let b: Vec<u64> = (0..77).map(|_| rnd()).collect();
        assert_eq!(poly_mul(&a, &b), schoolbook(&a, &b));
    }

    #[test]
    fn big_integer_digits() {
        // 123 * 456 = 56088 을 자릿수 다항식으로.
        let r = poly_mul(&[3, 2, 1], &[6, 5, 4]);
        let mut v = 0u64;
        for (i, &d) in r.iter().enumerate() {
            v += d * 10u64.pow(i as u32);
        }
        assert_eq!(v, 56088);
    }
}
