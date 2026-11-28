use crate::attack::recover_key;
use crate::ckks::{Ckks, Keys, Params};
use crate::encoding::*;
use crate::linalg::*;

const N: usize = 32;
const H: usize = N / 2;

fn setup() -> (Ckks, Keys) {
    let mut h = Ckks::new(Params::new(N, 55, 40, 6, 61), 7);
    let rots: Vec<usize> = (1..H).collect();
    let k = h.keygen(&rots);
    (h, k)
}

fn vec_a() -> Vec<C> {
    (0..H)
        .map(|j| C::new(0.1 * j as f64 - 0.7, 0.05 * j as f64))
        .collect()
}

fn max_err(a: &[C], b: &[C]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x - *y).abs())
        .fold(0.0, f64::max)
}

#[test]
fn fft_matches_naive_and_roundtrips() {
    let z = vec_a();
    let m1 = encode_naive(&z);
    let m2 = encode(&z);
    for (a, b) in m1.iter().zip(&m2) {
        assert!((a - b).abs() < 1e-12);
    }
    assert!(max_err(&decode_naive(&m2), &z) < 1e-12);
    assert!(max_err(&decode(&m2), &z) < 1e-12);
}

#[test]
fn encrypt_decrypt_add() {
    let (mut h, k) = setup();
    let (a, b) = (vec_a(), vec![C::new(0.25, -0.5); H]);
    let ca = h.encrypt(&k, &a);
    let cb = h.encrypt(&k, &b);
    assert!(max_err(&h.decrypt(&k, &ca), &a) < 1e-9);
    let s: Vec<C> = a.iter().zip(&b).map(|(x, y)| *x + *y).collect();
    assert!(max_err(&h.decrypt(&k, &h.add(&ca, &cb)), &s) < 1e-9);
}

#[test]
fn mul_relin_rescale() {
    let (mut h, k) = setup();
    let a = vec_a();
    let ca = h.encrypt(&k, &a);
    let c2 = h.rescale(&h.mul(&ca, &ca, &k));
    assert_eq!(c2.level, 5);
    let want: Vec<C> = a.iter().map(|x| *x * *x).collect();
    assert!(max_err(&h.decrypt(&k, &c2), &want) < 1e-8);
}

#[test]
fn depth_six_power() {
    // x^(2^6) 까지 제곱 반복: 레벨을 모두 쓴다.
    let (mut h, k) = setup();
    let z: Vec<C> = (0..H)
        .map(|j| C::new(1.0 - 0.003 * j as f64, 0.0))
        .collect();
    let mut c = h.encrypt(&k, &z);
    let mut want = z.clone();
    for _ in 0..6 {
        c = h.rescale(&h.mul(&c, &c, &k));
        want = want.iter().map(|x| *x * *x).collect();
    }
    assert_eq!(c.level, 0);
    assert!(max_err(&h.decrypt(&k, &c), &want) < 1e-6);
}

#[test]
fn rotation_and_conjugation() {
    let (mut h, mut k) = setup();
    h.conj_key(&mut k);
    let a = vec_a();
    let ca = h.encrypt(&k, &a);
    for r in [1, 3, 8] {
        let got = h.decrypt(&k, &h.rotate(&ca, r, &k));
        let want: Vec<C> = (0..H).map(|j| a[(j + r) % H]).collect();
        assert!(max_err(&got, &want) < 1e-8);
    }
    let got = h.decrypt(&k, &h.conjugate(&ca, &k));
    let want: Vec<C> = a.iter().map(|x| x.conj()).collect();
    assert!(max_err(&got, &want) < 1e-8);
}

#[test]
fn inner_product() {
    let (mut h, k) = setup();
    let a = vec_a();
    let b: Vec<C> =
        (0..H).map(|j| C::new(0.5 - 0.03 * j as f64, 0.0)).collect();
    let (ca, cb) = (h.encrypt(&k, &a), h.encrypt(&k, &b));
    let p = h.rescale(&h.mul(&ca, &cb, &k));
    let s = sum_slots(&h, &p, &k);
    let want = a
        .iter()
        .zip(&b)
        .fold(C::new(0.0, 0.0), |s, (x, y)| s + *x * *y);
    for v in h.decrypt(&k, &s) {
        assert!((v - want).abs() < 1e-7);
    }
}

#[test]
fn matvec_diag_and_bsgs() {
    let (mut h, k) = setup();
    let m: Vec<Vec<f64>> = (0..H)
        .map(|i| {
            (0..H)
                .map(|j| ((i * 7 + j * 3) % 11) as f64 / 10.0 - 0.5)
                .collect()
        })
        .collect();
    let x = vec_a();
    let want: Vec<C> = (0..H)
        .map(|i| {
            (0..H).fold(C::new(0.0, 0.0), |s, j| s + x[j].scale(m[i][j]))
        })
        .collect();
    let cx = h.encrypt(&k, &x);
    let (y1, r1) = matvec_diag(&h, &m, &cx, &k);
    let (y2, r2) = matvec_bsgs(&h, &m, &cx, &k, 4);
    assert_eq!((r1, r2), (15, 6));
    assert!(max_err(&h.decrypt(&k, &y1), &want) < 1e-7);
    assert!(max_err(&h.decrypt(&k, &y2), &want) < 1e-7);
}

#[test]
fn sigmoid_chebyshev() {
    let (mut h, k) = setup();
    let sig = |x: f64| 1.0 / (1.0 + (-x).exp());
    let p = cheb_to_power(&cheb_coeffs(sig, 7, 4.0), 4.0);
    let xs: Vec<C> =
        (0..H).map(|j| C::new(-4.0 + 0.5 * j as f64, 0.0)).collect();
    let c = h.encrypt(&k, &xs);
    let y = eval_poly(&h, &c, &p, &k);
    assert_eq!(y.level, 2); // 깊이 3(거듭제곱) + 1(계수)
    let got = h.decrypt(&k, &y);
    for (g, x) in got.iter().zip(&xs) {
        // 근사 오차(~1e-3)가 암호 오차(~1e-8)보다 훨씬 크다.
        assert!((g.re - sig(x.re)).abs() < 5e-3);
    }
}

#[test]
fn sine_approximates_mod() {
    // EvalMod: t = Delta m + q I 에서 (q/2pi) sin(2pi t/q) ~ Delta m.
    let q = 2f64.powi(60);
    let dm = 2f64.powi(50); // |Delta m| / q = 2^-10
    for i in -3..=3 {
        let t = dm + i as f64 * q;
        let err = (sine_mod(t, q) - dm).abs() / dm;
        assert!(err < 1e-5, "{err}");
    }
}

#[test]
fn key_recovery_from_decryption() {
    // IND-CPA^D: 복호 결과 하나로 비밀키 전체가 나온다.
    let (mut h, k) = setup();
    let a = vec_a();
    let ct = h.encrypt(&k, &a);
    let z = h.decrypt(&k, &ct);
    assert_eq!(recover_key(&h, &ct, &z).unwrap(), k.s);
}
