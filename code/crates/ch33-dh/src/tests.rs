use crate::arith::*;
use crate::modp::*;
use crate::real::*;
use crate::smallsub::*;
use crate::toy::Group;
use hex_literal::hex;
use num_bigint::BigUint;

#[test]
fn toy_dh_agrees() {
    let (p, q) = next_safe_prime(1 << 40);
    let g = Group::from_safe_prime(p, q);
    let (a, b) = (123_456_789, 987_654_321);
    let (ya, yb) = (g.public(a), g.public(b));
    assert!(g.validate(ya) && g.validate(yb));
    assert_eq!(g.shared(a, yb), g.shared(b, ya));
    // 위수 2 원소 p-1 과 1 은 거부된다.
    assert!(!g.validate(p - 1) && !g.validate(1));
}

#[test]
fn crt_works() {
    let (x, m) = crt(&[2, 3, 2], &[3, 5, 7]);
    assert_eq!((x, m), (23, 105));
}

#[test]
fn lim_lee_recovers_secret() {
    let p = weak_prime();
    let secret = 0x0123_4567_89AB_CDEF % (p - 1);
    let v = Victim::new(p, secret);
    let (x, m, n) = attack(&v);
    assert_eq!(n, 14);
    assert_eq!(x, secret % m);
}

#[test]
fn rfc3526_group14() {
    let p = p14();
    assert_eq!(p.bits(), 2048);
    assert!(probably_prime(&p, &[2, 3]));
    let q: BigUint = (&p - 1u32) >> 1;
    assert!(probably_prime(&q, &[2]));
    let a = BigUint::from(0xA11CEu32) << 200;
    let b = BigUint::from(0xB0Bu32) << 220;
    let (ya, yb) = (public(&a), public(&b));
    assert_eq!(shared(&a, &yb), shared(&b, &ya));
    assert!(shared(&a, &(&p - 1u32)).is_none());
}

#[test]
fn rfc7748_x25519() {
    let a = hex!(
        "77076d0a7318a57d3c16c17251b26645"
        "df4c2f87ebc0992ab177fba51db92c2a"
    );
    let b = hex!(
        "5dab087e624a8a4b79e17f8b83800ee6"
        "6f3bb1292618b6fd1c2f8b27ff88e0eb"
    );
    let pa = x25519_public(a);
    assert_eq!(
        pa,
        hex!(
            "8520f0098930a754748b7ddcb43ef75a"
            "0dbf3a0d26381af4eba4a98eaa9b4e6a"
        )
    );
    let k = x25519(b, pa);
    assert_eq!(
        k,
        hex!(
            "4a5d9d5ba4ce2de1728e3bf480350f25"
            "e07e21c947d19e3376f09b3c1e161742"
        )
    );
    assert_eq!(x25519(a, x25519_public(b)), k);
}
