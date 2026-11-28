//! 장난감 레게브(Regev) LWE 공개키 암호. 한 번에 1비트.
//! 매개변수는 교육용이며 안전하지 않다.
use crate::rng::Rng;

pub const N: usize = 32; // 비밀 차원
pub const M: usize = 128; // 공개 표본 수
pub const Q: i64 = 12289; // 법
pub const B: i64 = 2; // 오차 범위 [-B, B]

pub struct PublicKey {
    pub a: Vec<[i64; N]>, // M x N 행렬 A
    pub b: Vec<i64>,      // b = A s + e
}

pub struct SecretKey {
    pub s: [i64; N],
}

pub fn modq(x: i64) -> i64 {
    x.rem_euclid(Q)
}

pub fn keygen(rng: &mut Rng) -> (PublicKey, SecretKey) {
    let mut s = [0i64; N];
    for x in s.iter_mut() {
        *x = rng.below(Q as u64) as i64;
    }
    let mut a = Vec::with_capacity(M);
    let mut b = Vec::with_capacity(M);
    for _ in 0..M {
        let mut row = [0i64; N];
        for x in row.iter_mut() {
            *x = rng.below(Q as u64) as i64;
        }
        let dot: i64 = row.iter().zip(&s).map(|(x, y)| x * y).sum();
        b.push(modq(dot + rng.small(B)));
        a.push(row);
    }
    (PublicKey { a, b }, SecretKey { s })
}

/// 암호문 (u, v): 공개 표본의 무작위 부분합 + 비트 * floor(q/2)
pub fn encrypt(pk: &PublicKey, bit: u8, rng: &mut Rng) -> ([i64; N], i64) {
    let mut u = [0i64; N];
    let mut v = 0i64;
    for i in 0..M {
        if rng.below(2) == 1 {
            for (uj, aj) in u.iter_mut().zip(&pk.a[i]) {
                *uj = modq(*uj + aj);
            }
            v = modq(v + pk.b[i]);
        }
    }
    v = modq(v + bit as i64 * (Q / 2));
    (u, v)
}

/// v - <u, s> 가 0 근처면 0, q/2 근처면 1
pub fn decrypt(sk: &SecretKey, ct: &([i64; N], i64)) -> u8 {
    let (u, v) = ct;
    let dot: i64 = u.iter().zip(&sk.s).map(|(x, y)| x * y % Q).sum();
    let d = modq(v - dot);
    // 거리 비교: q/4 와 3q/4 사이면 1
    u8::from(d > Q / 4 && d < 3 * Q / 4)
}

/// 복호 직전의 "잡음" (중심화된 값) — 실험용
pub fn noise(sk: &SecretKey, ct: &([i64; N], i64), bit: u8) -> i64 {
    let (u, v) = ct;
    let dot: i64 = u.iter().zip(&sk.s).map(|(x, y)| x * y % Q).sum();
    let d = modq(v - dot - bit as i64 * (Q / 2));
    if d > Q / 2 {
        d - Q
    } else {
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_many_bits() {
        let mut rng = Rng::new(2005);
        let (pk, sk) = keygen(&mut rng);
        let mut worst = 0;
        for t in 0..2000 {
            let bit = (t % 2) as u8;
            let ct = encrypt(&pk, bit, &mut rng);
            assert_eq!(decrypt(&sk, &ct), bit);
            worst = worst.max(noise(&sk, &ct, bit).abs());
        }
        // 최악의 잡음도 M*B = 256 을 넘을 수 없고 q/4 보다 훨씬 작다
        assert!(worst <= (M as i64) * B);
        assert!(worst < Q / 4);
    }

    #[test]
    fn homomorphic_xor() {
        // 두 암호문의 합은 비트 XOR 의 암호문(잡음은 더해짐)
        let mut rng = Rng::new(7);
        let (pk, sk) = keygen(&mut rng);
        for (x, y) in [(0u8, 0u8), (0, 1), (1, 0), (1, 1)] {
            let c1 = encrypt(&pk, x, &mut rng);
            let c2 = encrypt(&pk, y, &mut rng);
            let mut u = [0i64; N];
            for j in 0..N {
                u[j] = modq(c1.0[j] + c2.0[j]);
            }
            let sum = (u, modq(c1.1 + c2.1));
            assert_eq!(decrypt(&sk, &sum), x ^ y);
        }
    }
}
