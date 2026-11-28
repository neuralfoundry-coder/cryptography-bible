//! Salsa20/20 (Bernstein 2005): ChaCha의 전신.

use crate::chacha::SIGMA;

/// Salsa20 쿼터라운드: 더하고 회전한 값을 XOR한다.
fn qr(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[b] ^= s[a].wrapping_add(s[d]).rotate_left(7);
    s[c] ^= s[b].wrapping_add(s[a]).rotate_left(9);
    s[d] ^= s[c].wrapping_add(s[b]).rotate_left(13);
    s[a] ^= s[d].wrapping_add(s[c]).rotate_left(18);
}

/// 열 라운드 뒤 행 라운드. 상수는 대각선에 놓인다.
pub fn double_round(s: &mut [u32; 16]) {
    qr(s, 0, 4, 8, 12);
    qr(s, 5, 9, 13, 1);
    qr(s, 10, 14, 2, 6);
    qr(s, 15, 3, 7, 11);
    qr(s, 0, 1, 2, 3);
    qr(s, 5, 6, 7, 4);
    qr(s, 10, 11, 8, 9);
    qr(s, 15, 12, 13, 14);
}

/// 256비트 키, 8바이트 논스, 64비트 블록 카운터.
pub fn block(key: &[u8; 32], nonce: &[u8; 8], ctr: u64) -> [u8; 64] {
    let k = |i: usize| {
        u32::from_le_bytes(key[4 * i..4 * i + 4].try_into().unwrap())
    };
    let n = |i: usize| {
        u32::from_le_bytes(nonce[4 * i..4 * i + 4].try_into().unwrap())
    };
    let init = [
        SIGMA[0],
        k(0),
        k(1),
        k(2),
        k(3),
        SIGMA[1],
        n(0),
        n(1),
        ctr as u32,
        (ctr >> 32) as u32,
        SIGMA[2],
        k(4),
        k(5),
        k(6),
        k(7),
        SIGMA[3],
    ];
    let mut s = init;
    for _ in 0..10 {
        double_round(&mut s);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        let w = s[i].wrapping_add(init[i]);
        out[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
    }
    out
}
