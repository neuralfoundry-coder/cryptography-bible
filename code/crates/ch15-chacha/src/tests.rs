use crate::chacha::*;
use crate::{salsa, xchacha};

fn hex(s: &str) -> Vec<u8> {
    let s: String = s.split_whitespace().collect();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn key_seq() -> [u8; 32] {
    core::array::from_fn(|i| i as u8)
}

#[test]
fn rfc8439_2_1_1_quarter_round() {
    let mut s = [0u32; 16];
    s[..4].copy_from_slice(&[
        0x1111_1111,
        0x0102_0304,
        0x9b8d_6f43,
        0x0123_4567,
    ]);
    quarter_round(&mut s, 0, 1, 2, 3);
    assert_eq!(
        s[..4],
        [0xea2a_92f4, 0xcb1c_f8ce, 0x4581_472e, 0x5881_c4bb]
    );
}

#[test]
fn rfc8439_2_3_2_block() {
    let nonce: [u8; 12] =
        hex("000000090000004a00000000").try_into().unwrap();
    let out = block(&key_seq(), 1, &nonce);
    let want = hex("10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c06803\
         0422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2\
         b5129cd1de164eb9cbd083e8a2503c4e");
    assert_eq!(out.to_vec(), want);
}

const SUNSCREEN: &[u8] = b"Ladies and Gentlemen of the class of '99: \
If I could offer you only one tip for the future, sunscreen would be it.";

#[test]
fn rfc8439_2_4_2_encrypt() {
    let nonce: [u8; 12] =
        hex("000000000000004a00000000").try_into().unwrap();
    let mut buf = SUNSCREEN.to_vec();
    xor_stream(&key_seq(), 1, &nonce, &mut buf);
    let want = hex("6e2e359a2568f98041ba0728dd0d6981e97e7aec1d4360c2\
         0a27afccfd9fae0bf91b65c5524733ab8f593dabcd62b357\
         1639d624e65152ab8f530c359f0861d807ca0dbf500d6a61\
         56a38e088a22b65e52bc514d16ccf806818ce91ab7793736\
         5af90bbf74a35be6b40b8eedf2785e42874d");
    assert_eq!(buf, want);
    xor_stream(&key_seq(), 1, &nonce, &mut buf);
    assert_eq!(buf, SUNSCREEN);
}

#[test]
fn xchacha_hchacha_draft_vector() {
    let n: [u8; 16] =
        hex("000000090000004a0000000031415927").try_into().unwrap();
    let want = hex("82413b4227b27bfed30e42508a877d73\
         a0f9e4d58a74a853c12ec41326d3ecdc");
    assert_eq!(xchacha::hchacha20(&key_seq(), &n).to_vec(), want);
}

#[test]
fn matches_rustcrypto_chacha20_and_xchacha20() {
    use chacha20::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
    use chacha20::{ChaCha20, XChaCha20};
    let key = [7u8; 32];
    let nonce = [9u8; 12];
    let mut a = vec![0u8; 1000];
    let mut b = a.clone();
    xor_stream(&key, 0, &nonce, &mut a);
    ChaCha20::new(&key.into(), &nonce.into()).apply_keystream(&mut b);
    assert_eq!(a, b);

    let xn = [3u8; 24];
    let mut a = vec![0u8; 300];
    let mut b = a.clone();
    xchacha::xor_stream_x(&key, &xn, 0, &mut a);
    let mut c = XChaCha20::new(&key.into(), &xn.into());
    c.seek(0u64);
    c.apply_keystream(&mut b);
    assert_eq!(a, b);
}

#[test]
fn salsa20_matches_rustcrypto() {
    use salsa20::cipher::{KeyIvInit, StreamCipher};
    let key = [1u8; 32];
    let nonce = [2u8; 8];
    let mut want = vec![0u8; 128];
    salsa20::Salsa20::new(&key.into(), &nonce.into())
        .apply_keystream(&mut want);
    let mut got = salsa::block(&key, &nonce, 0).to_vec();
    got.extend_from_slice(&salsa::block(&key, &nonce, 1));
    assert_eq!(got, want);
}

#[test]
fn diffusion_one_bit_flips_half() {
    // 키 1비트 차이가 출력 약 256비트(절반)를 바꾼다.
    let k1 = key_seq();
    let mut k2 = k1;
    k2[0] ^= 1;
    let n = [0u8; 12];
    let (a, b) = (block(&k1, 0, &n), block(&k2, 0, &n));
    let d: u32 = a.iter().zip(&b).map(|(x, y)| (x ^ y).count_ones()).sum();
    assert!((200..312).contains(&d), "hamming = {d}");
}
