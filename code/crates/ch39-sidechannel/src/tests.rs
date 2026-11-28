use crate::compare::*;
use crate::cpa::*;
use crate::stats::*;

#[test]
fn compare_agree() {
    let cases: [(&[u8], &[u8]); 4] = [
        (b"abc", b"abc"),
        (b"abc", b"abd"),
        (b"", b""),
        (b"ab", b"abc"),
    ];
    for (a, b) in cases {
        let e = a == b;
        assert_eq!(leaky_eq(a, b), e);
        assert_eq!(ct_eq_manual(a, b), e);
        assert_eq!(ct_eq_subtle(a, b), e);
    }
}

#[test]
fn sbox_known_values() {
    let s = aes_sbox();
    assert_eq!(s[0x00], 0x63);
    assert_eq!(s[0x01], 0x7c);
    assert_eq!(s[0x53], 0xed); // FIPS 197 예시
}

#[test]
fn welch_detects_shift() {
    let (mut a, mut b) = (Welford::default(), Welford::default());
    for i in 0..1000 {
        a.push(100.0 + (i % 7) as f64);
        b.push(103.0 + (i % 7) as f64);
    }
    assert!(welch_t(&a, &b) < -4.5);
}

#[test]
fn cpa_recovers_key() {
    let tr = simulate(0x3c, 2000, 1.0);
    let (k, r) = cpa_attack(&tr);
    assert_eq!(k, 0x3c);
    assert!(r > 0.3);
}

#[test]
#[ignore] // 실제 타이밍: cargo test -- --ignored --nocapture
fn timing_experiment() {
    let secret = [0x42u8; 4096];
    let t1 = measure(leaky_eq, &secret, 200_000);
    let t2 = measure(ct_eq_subtle, &secret, 200_000);
    println!("leaky t = {t1:.1}, subtle t = {t2:.1}");
    assert!(t1.abs() > 4.5);
}
