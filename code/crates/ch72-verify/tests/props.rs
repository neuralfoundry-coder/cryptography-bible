//! proptest 속성 기반 테스트.
use ch72_verify::field::{mul_buggy, mul_fast, mul_ref, P};
use ch72_verify::macs::{tag, verify};
use proptest::prelude::*;

proptest! {
    // 속성 1: 정상 태그는 항상 검증된다.
    #[test]
    fn roundtrip(k in any::<Vec<u8>>(), m in any::<Vec<u8>>()) {
        prop_assert!(verify(&k, &m, &tag(&k, &m)));
    }

    // 속성 2: 태그의 어느 비트를 뒤집어도 거부된다.
    #[test]
    fn bitflip(m in any::<Vec<u8>>(), i in 0usize..256) {
        let mut t = tag(b"key", &m);
        t[i / 8] ^= 1 << (i % 8);
        prop_assert!(!verify(b"key", &m, &t));
    }

    // 속성 3: 빠른 곱셈 == 참조 곱셈 (차분 테스트).
    #[test]
    fn field_diff(a in 0..P, b in 0..P) {
        prop_assert_eq!(mul_fast(a, b), mul_ref(a, b));
    }

    // 속성 4: 대수 법칙 — 교환·결합·분배.
    #[test]
    fn field_laws(a in 0..P, b in 0..P, c in 0..P) {
        let m = mul_fast;
        prop_assert_eq!(m(a, b), m(b, a));
        prop_assert_eq!(m(m(a, b), c), m(a, m(b, c)));
        let s = (b + c) % P;
        prop_assert_eq!(m(a, s), (m(a, b) + m(a, c)) % P);
    }

    // 속성 5: 빈 태그·잘린 1바이트 태그는 거부한다.
    // macs::verify_prefix 는 여기서 실패한다.
    #[test]
    fn short_tags_rejected(m in any::<Vec<u8>>()) {
        prop_assert!(!verify(b"key", &m, &[]));
    }

    // 버그 있는 곱셈도 정규형 입력(0..P)에선 통과한다.
    #[test]
    fn buggy_hides_in_canonical(a in 0..P, b in 0..P) {
        prop_assert_eq!(mul_buggy(a, b), mul_ref(a, b));
    }
}

/// 비정규 입력 P(= 0 의 다른 표현)를 넣어야 드러난다.
#[test]
fn edge_case_finds_bug() {
    assert_eq!(mul_fast(P, 1), 0);
    assert_eq!(mul_buggy(P, 1), P); // 0 이어야 한다
    assert!(ch72_verify::macs::verify_prefix(b"k", b"m", &[]));
}
