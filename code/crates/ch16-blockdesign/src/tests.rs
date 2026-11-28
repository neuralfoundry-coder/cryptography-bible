use crate::{aes_ks, feistel, spn};

#[test]
fn feistel_roundtrip_with_any_f() {
    let keys = [1, 2, 3, 4, 5, 6, 7, 8];
    for p in [0u64, 1, 0xdead_beef_cafe_babe, u64::MAX] {
        let c = feistel::encrypt(feistel::toy_f, &keys, p);
        assert_eq!(feistel::decrypt(feistel::toy_f, &keys, c), p);
    }
    // F가 상수 함수여도 페이스텔은 가역이다.
    fn zero(_: u32, _: u32) -> u32 {
        0
    }
    let c = feistel::encrypt(zero, &keys, 42);
    assert_eq!(feistel::decrypt(zero, &keys, c), 42);
}

#[test]
fn two_rounds_are_distinguishable_four_are_not() {
    let k2 = [0x1111_1111, 0x2222_2222];
    let f2 = |x| feistel::encrypt(feistel::toy_f, &k2, x);
    assert!(feistel::two_round_distinguisher(f2));
    let k4 = [9, 8, 7, 6];
    let f4 = |x| feistel::encrypt(feistel::toy_f, &k4, x);
    assert!(!feistel::two_round_distinguisher(f4));
}

#[test]
fn spn_roundtrip_and_permutation() {
    let k = [0x3a94, 0xa94d, 0x94d6, 0x4d63, 0xd63f];
    let mut seen = vec![false; 1 << 16];
    for p in 0..=u16::MAX {
        let c = spn::encrypt(&k, p);
        assert_eq!(spn::decrypt(&k, c), p);
        assert!(!seen[c as usize], "not a permutation");
        seen[c as usize] = true;
    }
    assert_eq!(spn::permute(spn::permute(0xabcd)), 0xabcd);
}

#[test]
fn heys_sbox_tables() {
    let d = spn::ddt();
    assert_eq!(d[0][0], 16);
    // Heys: 입력 차분 B -> 출력 차분 2 가 8/16 확률.
    assert_eq!(d[0xB][0x2], 8);
    let l = spn::lat();
    // 비자명 근사의 최대 편향은 6/16.
    assert_eq!(l[0][0], 8);
    let max = l.iter().skip(1).flatten().map(|v| v.abs()).max();
    assert_eq!(max, Some(6));
}

#[test]
fn aes_sbox_known_values() {
    assert_eq!(aes_ks::sbox(0x00), 0x63);
    assert_eq!(aes_ks::sbox(0x01), 0x7c);
    assert_eq!(aes_ks::sbox(0x53), 0xed); // FIPS 197 예시
}

#[test]
fn fips197_a1_key_expansion() {
    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15,
        0x88, 0x09, 0xcf, 0x4f, 0x3c,
    ];
    let w = aes_ks::expand_key(&key);
    assert_eq!(w[4], 0xa0fa_fe17);
    assert_eq!(w[43], 0xb663_0ca6);
}

#[test]
fn fips197_c1_with_rustcrypto_aes() {
    use aes::cipher::{BlockEncrypt, KeyInit};
    let key: [u8; 16] = core::array::from_fn(|i| i as u8);
    let mut b: [u8; 16] = core::array::from_fn(|i| (i as u8) * 0x11);
    aes::Aes128::new(&key.into()).encrypt_block((&mut b).into());
    let want = [
        0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7,
        0x80, 0x70, 0xb4, 0xc5, 0x5a,
    ];
    assert_eq!(b, want);
}
