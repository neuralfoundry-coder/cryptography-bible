//! BLAKE2b (RFC 7693). 64비트 워드, 12라운드.

/// SHA-512 와 같은 초기값 IV.
pub const IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

/// 메시지 워드 순열 SIGMA (10행, 라운드 r 은 r % 10).
pub const SIGMA: [[usize; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];

/// 혼합 함수 G: 회전량 32, 24, 16, 63.
#[inline(always)]
fn g(
    v: &mut [u64; 16],
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    x: u64,
    y: u64,
) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(32);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(24);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(63);
}

/// 압축 함수 F. t 는 지금까지 처리한 바이트 수.
pub fn compress(h: &mut [u64; 8], blk: &[u8; 128], t: u128, last: bool) {
    let mut m = [0u64; 16];
    for (i, w) in m.iter_mut().enumerate() {
        let b = &blk[8 * i..8 * i + 8];
        *w = u64::from_le_bytes(b.try_into().unwrap());
    }
    let mut v = [0u64; 16];
    v[..8].copy_from_slice(h);
    v[8..].copy_from_slice(&IV);
    v[12] ^= t as u64;
    v[13] ^= (t >> 64) as u64;
    if last {
        v[14] = !v[14];
    }
    for r in 0..12 {
        let s = &SIGMA[r % 10];
        // 열(column) 단계
        g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
        g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
        g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
        g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
        // 대각선(diagonal) 단계
        g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
        g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
        g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
        g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
    }
    for i in 0..8 {
        h[i] ^= v[i] ^ v[i + 8];
    }
}

/// BLAKE2b(key, msg), 출력 nn 바이트 (1..=64).
pub fn blake2b(key: &[u8], msg: &[u8], nn: usize) -> Vec<u8> {
    assert!((1..=64).contains(&nn) && key.len() <= 64);
    let mut h = IV;
    // 매개변수 블록: 깊이 1, 팬아웃 1, 키 길이, 출력 길이
    h[0] ^= 0x0101_0000 ^ ((key.len() as u64) << 8) ^ nn as u64;

    // 키가 있으면 128바이트로 0 채워 첫 블록으로 쓴다.
    let mut data = Vec::new();
    if !key.is_empty() {
        let mut kb = [0u8; 128];
        kb[..key.len()].copy_from_slice(key);
        data.extend_from_slice(&kb);
    }
    data.extend_from_slice(msg);

    let mut t: u128 = 0;
    let n = data.len();
    // 마지막 블록은 반드시 따로 남긴다(빈 입력도 1블록).
    let full = if n == 0 { 0 } else { (n - 1) / 128 };
    for i in 0..full {
        let blk: &[u8; 128] =
            data[128 * i..128 * i + 128].try_into().unwrap();
        t += 128;
        compress(&mut h, blk, t, false);
    }
    let mut last = [0u8; 128];
    let rest = &data[128 * full..];
    last[..rest.len()].copy_from_slice(rest);
    t += rest.len() as u128;
    compress(&mut h, &last, t, true);

    let mut out = Vec::with_capacity(64);
    for w in h {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out.truncate(nn);
    out
}
