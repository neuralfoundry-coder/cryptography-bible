use crate::arith::*;
use crate::bsgs::bsgs;
use crate::elgamal::*;
use crate::index_calculus;
use crate::pohlig::*;
use crate::rho::rho;

#[test]
fn bsgs_small_textbook() {
    // 2^x ≡ 22 (mod 29) → x = 26
    assert_eq!(bsgs(2, 22, 28, 29), Some(26));
}

#[test]
fn bsgs_40bit() {
    let (p, q) = next_safe_prime(1 << 40);
    let x = 0x00AB_CDEF_1234 % q;
    let h = pow_mod(4, x, p);
    assert_eq!(bsgs(4, h, q, p), Some(x));
}

#[test]
fn rho_36bit() {
    let (p, q) = next_safe_prime(1 << 36);
    let x = 0x0BAD_C0FFEE % q;
    let h = pow_mod(4, x, p);
    let (y, steps) = rho(4, h, q, p).unwrap();
    assert_eq!(y, x);
    // 기대 걸음 수는 √q 수준 (여유 있게 상한)
    assert!(steps < 40 * (q as f64).sqrt() as u64);
}

#[test]
fn pohlig_hellman_mersenne61() {
    // p = 2^61 - 1, p - 1 은 매우 매끄럽다
    let p = (1u64 << 61) - 1;
    assert!(is_prime(p));
    let f = factor(p - 1);
    assert!(f.iter().all(|&(q, _)| q < 2000));
    let g = (2..).find(|&g| is_generator(g, p)).unwrap();
    let x = 0x1234_5678_9ABC_DEF % (p - 1);
    let h = pow_mod(g, x, p);
    assert_eq!(pohlig_hellman(g, h, p - 1, p), x);
}

#[test]
fn elgamal_roundtrip_and_homomorphism() {
    let (p, q) = next_safe_prime(1_000_000_007);
    let pp = Params { p, q, g: 4 };
    let x = 424_242 % q;
    let y = keygen(&pp, x);
    let (m1, m2) = (pow_mod(4, 11, p), pow_mod(4, 31, p));
    let c1 = encrypt(&pp, y, m1, 777);
    let c2 = encrypt(&pp, y, m2, 999);
    assert_eq!(decrypt(&pp, x, c1), m1);
    let prod = mul_ct(&pp, c1, c2);
    assert_eq!(decrypt(&pp, x, prod), mul_mod(m1, m2, p));
    // 지수 ElGamal: 덧셈 준동형 (표 집계)
    let votes = [1, 0, 1, 1, 0, 1, 1];
    let mut acc = encrypt_exp(&pp, y, 0, 5);
    for (i, &v) in votes.iter().enumerate() {
        let c = encrypt_exp(&pp, y, v, 100 + i as u64);
        acc = mul_ct(&pp, acc, c);
    }
    assert_eq!(decrypt_exp(&pp, x, acc, 100), Some(5));
    // 같은 k 재사용 → 평문 노출
    let c3 = encrypt(&pp, y, m2, 777);
    assert_eq!(reuse_attack(&pp, c1, m1, c3), m2);
}

#[test]
fn index_calculus_toy() {
    let (p, _q) = next_safe_prime(10_000_000);
    let g = (2..).find(|&g| is_generator(g, p)).unwrap();
    let (fb, logs, _tried) = index_calculus::precompute(g, p, 60);
    for (&b, &l) in fb.iter().zip(&logs) {
        let q = (p - 1) / 2;
        let ok = pow_mod(g, l, p) == b || pow_mod(g, l + q, p) == b;
        assert!(ok, "log of {b}");
    }
    let x = 5_555_555 % (p - 1);
    let h = pow_mod(g, x, p);
    assert_eq!(index_calculus::dlog(g, h, p, &fb, &logs), x);
}
