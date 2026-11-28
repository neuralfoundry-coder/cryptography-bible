//! 장난감 BFV (Brakerski/Fan–Vercauteren, 2012).
//! N = 32, q = 2^50, t = 16. 절대로 안전하지 않은 매개변수다.
use crate::poly::{add, center, modq, mul, mul_raw, neg, Poly, N, Q};
use rand::Rng;

pub const T: i128 = 16; // 평문 법
pub const DELTA: i128 = Q / T; // 스케일 2^46
const LOG_W: u32 = 10; // 재선형화 기저 w = 2^10
const L: usize = 5; // 50 / 10 자리

#[derive(Clone)]
pub struct Ct(pub Poly, pub Poly);

pub struct Keys {
    s: Poly,
    pub pk: (Poly, Poly),
    pub rlk: Vec<(Poly, Poly)>,
}

/// {-1, 0, 1} 계수 (비밀키, 암호화 난수).
fn ternary<R: Rng>(rng: &mut R) -> Poly {
    std::array::from_fn(|_| modq(rng.gen_range(-1..=1)))
}
/// 작은 잡음: 중심 이항분포 CBD(4), [-4, 4].
fn noise<R: Rng>(rng: &mut R) -> Poly {
    std::array::from_fn(|_| {
        let b: u8 = rng.gen();
        let v = (b & 0xF).count_ones() as i128;
        modq(v - (b >> 4).count_ones() as i128)
    })
}
fn uniform<R: Rng>(rng: &mut R) -> Poly {
    std::array::from_fn(|_| rng.gen_range(0..Q))
}

/// RLWE 표본 (-(a s + e), a): 첫 성분이 균등처럼 보인다.
fn rlwe<R: Rng>(s: &Poly, rng: &mut R) -> (Poly, Poly) {
    let a = uniform(rng);
    let e = noise(rng);
    (neg(&add(&mul(&a, s), &e)), a)
}

pub fn keygen<R: Rng>(rng: &mut R) -> Keys {
    let s = ternary(rng);
    let pk = rlwe(&s, rng);
    let s2 = mul(&s, &s);
    // rlk_i = (-(a_i s + e_i) + w^i s^2, a_i)
    let rlk = (0..L)
        .map(|i| {
            let (b, a) = rlwe(&s, rng);
            let wi = 1i128 << (LOG_W * i as u32);
            (add(&b, &s2.map(|c| modq(c * wi))), a)
        })
        .collect();
    Keys { s, pk, rlk }
}

/// 평문 다항식 (계수 mod t) 을 암호화한다.
pub fn encrypt<R: Rng>(k: &Keys, m: &Poly, rng: &mut R) -> Ct {
    let u = ternary(rng);
    let dm = m.map(|c| modq(c.rem_euclid(T) * DELTA));
    let c0 = add(&add(&mul(&k.pk.0, &u), &noise(rng)), &dm);
    let c1 = add(&mul(&k.pk.1, &u), &noise(rng));
    Ct(c0, c1)
}

/// [c0 + c1 s]_q = Delta m + v.
fn phase(k: &Keys, ct: &Ct) -> Poly {
    add(&ct.0, &mul(&ct.1, &k.s))
}

/// round(t x / q): q = 2^50, t = 2^4 이므로 2^46 로 반올림 나눗셈.
fn round_tq(x: i128) -> i128 {
    (x + (DELTA >> 1)) >> 46
}

pub fn decrypt(k: &Keys, ct: &Ct) -> Poly {
    phase(k, ct).map(|c| round_tq(center(c)).rem_euclid(T))
}

/// 잡음 v 의 최대 절댓값의 log2. 한계는 log2(Delta/2) = 45.
pub fn noise_bits(k: &Keys, ct: &Ct, m: &Poly) -> f64 {
    let p = phase(k, ct);
    let mx = (0..N)
        .map(|i| center(p[i] - m[i].rem_euclid(T) * DELTA).abs())
        .max()
        .unwrap();
    (mx.max(1) as f64).log2()
}

pub fn add_ct(a: &Ct, b: &Ct) -> Ct {
    Ct(add(&a.0, &b.0), add(&a.1, &b.1))
}

/// 평문 상수 k 곱 (잡음도 k 배).
pub fn mul_const(a: &Ct, k: i128) -> Ct {
    Ct(a.0.map(|c| modq(c * k)), a.1.map(|c| modq(c * k)))
}

/// 텐서곱 후 t/q 로 축척해 3성분 (d0, d1, d2) 를 얻는다.
fn tensor(a: &Ct, b: &Ct) -> (Poly, Poly, Poly) {
    let f = |p: &Poly| p.map(center);
    let (a0, a1, b0, b1) = (f(&a.0), f(&a.1), f(&b.0), f(&b.1));
    let sc = |p: Poly| p.map(|c| modq(round_tq(c)));
    let d0 = mul_raw(&a0, &b0);
    let x = mul_raw(&a0, &b1);
    let y = mul_raw(&a1, &b0);
    let d1: Poly = std::array::from_fn(|i| x[i] + y[i]);
    let d2 = mul_raw(&a1, &b1);
    (sc(d0), sc(d1), sc(d2))
}

/// 재선형화: d2 s^2 항을 rlk 로 (c0, c1) 에 흡수한다.
fn relin(k: &Keys, d: (Poly, Poly, Poly)) -> Ct {
    let (mut c0, mut c1, d2) = d;
    let mask = (1i128 << LOG_W) - 1;
    for (i, (r0, r1)) in k.rlk.iter().enumerate() {
        let sh = LOG_W * i as u32;
        let digit: Poly = d2.map(|c| (c >> sh) & mask);
        c0 = add(&c0, &mul(&digit, r0));
        c1 = add(&c1, &mul(&digit, r1));
    }
    Ct(c0, c1)
}

/// 동형 곱셈: 평문은 Z_t[x]/(x^N+1) 에서 곱해진다.
pub fn mul_ct(k: &Keys, a: &Ct, b: &Ct) -> Ct {
    relin(k, tensor(a, b))
}

/// 평문 쪽 기준 곱셈 (검증용).
pub fn mul_plain_poly(a: &Poly, b: &Poly) -> Poly {
    mul_raw(a, b).map(|c| c.rem_euclid(T))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn msg<R: Rng>(rng: &mut R) -> Poly {
        std::array::from_fn(|_| rng.gen_range(0..T))
    }

    #[test]
    fn enc_dec_add() {
        let mut rng = StdRng::seed_from_u64(1);
        let k = keygen(&mut rng);
        let (m1, m2) = (msg(&mut rng), msg(&mut rng));
        let c1 = encrypt(&k, &m1, &mut rng);
        let c2 = encrypt(&k, &m2, &mut rng);
        assert_eq!(decrypt(&k, &c1), m1);
        let s: Poly = std::array::from_fn(|i| (m1[i] + m2[i]) % T);
        assert_eq!(decrypt(&k, &add_ct(&c1, &c2)), s);
    }

    #[test]
    fn multiply_and_noise() {
        let mut rng = StdRng::seed_from_u64(2);
        let k = keygen(&mut rng);
        let (m1, m2) = (msg(&mut rng), msg(&mut rng));
        let c1 = encrypt(&k, &m1, &mut rng);
        let c2 = encrypt(&k, &m2, &mut rng);
        let p = mul_ct(&k, &c1, &c2);
        let m = mul_plain_poly(&m1, &m2);
        assert_eq!(decrypt(&k, &p), m);
        let fresh = noise_bits(&k, &c1, &m1);
        let after = noise_bits(&k, &p, &m);
        println!("fresh {fresh:.1} bits, after mul {after:.1} bits");
        assert!(after > fresh + 5.0); // 곱셈은 잡음을 크게 키운다
    }

    #[test]
    fn depth_until_failure() {
        // 같은 암호문을 거듭 제곱하며 잡음 예산이 바닥나는 깊이.
        let mut rng = StdRng::seed_from_u64(3);
        let k = keygen(&mut rng);
        let mut m = [0i128; N];
        m[0] = 3; // 상수 다항식 3
        let mut c = encrypt(&k, &m, &mut rng);
        let mut ok_depth = 0;
        for d in 1..=6 {
            c = mul_ct(&k, &c, &c);
            m = mul_plain_poly(&m, &m);
            let bits = noise_bits(&k, &c, &m);
            let good = decrypt(&k, &c) == m;
            println!("depth {d}: noise {bits:.1} bits, ok={good}");
            if good {
                ok_depth = d;
            } else {
                break;
            }
        }
        assert!((1..6).contains(&ok_depth), "depth {ok_depth}");
    }
}
