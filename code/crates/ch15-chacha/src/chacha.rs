//! ChaCha20 (RFC 8439): 쿼터라운드, 블록 함수, 스트림 암호화.

/// "expand 32-byte k"를 리틀 엔디언 32비트 4개로 읽은 상수.
pub const SIGMA: [u32; 4] =
    [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];

/// 쿼터라운드: 덧셈(A), 회전(R), XOR(X)만 쓴다.
#[inline(always)]
pub fn quarter_round(
    s: &mut [u32; 16],
    a: usize,
    b: usize,
    c: usize,
    d: usize,
) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(7);
}

/// 열 라운드 + 대각 라운드 = 더블라운드 한 번.
pub fn double_round(s: &mut [u32; 16]) {
    quarter_round(s, 0, 4, 8, 12);
    quarter_round(s, 1, 5, 9, 13);
    quarter_round(s, 2, 6, 10, 14);
    quarter_round(s, 3, 7, 11, 15);
    quarter_round(s, 0, 5, 10, 15);
    quarter_round(s, 1, 6, 11, 12);
    quarter_round(s, 2, 7, 8, 13);
    quarter_round(s, 3, 4, 9, 14);
}

/// 32바이트 키, 카운터, 12바이트 논스로 초기 상태를 만든다.
pub fn init_state(key: &[u8; 32], ctr: u32, nonce: &[u8; 12]) -> [u32; 16] {
    let mut s = [0u32; 16];
    s[..4].copy_from_slice(&SIGMA);
    for i in 0..8 {
        s[4 + i] =
            u32::from_le_bytes(key[4 * i..4 * i + 4].try_into().unwrap());
    }
    s[12] = ctr;
    for i in 0..3 {
        let w = &nonce[4 * i..4 * i + 4];
        s[13 + i] = u32::from_le_bytes(w.try_into().unwrap());
    }
    s
}

/// 블록 함수: 20라운드 뒤 입력 상태를 더해(피드포워드) 64바이트 출력.
pub fn block(key: &[u8; 32], ctr: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let init = init_state(key, ctr, nonce);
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

/// 키스트림을 XOR한다. 암호화와 복호화가 같은 함수다.
pub fn xor_stream(
    key: &[u8; 32],
    ctr: u32,
    nonce: &[u8; 12],
    data: &mut [u8],
) {
    for (j, chunk) in data.chunks_mut(64).enumerate() {
        // 카운터가 넘치면 키스트림이 반복된다: 256GiB 한계.
        let c = ctr.checked_add(j as u32).expect("counter overflow");
        let ks = block(key, c, nonce);
        for (b, k) in chunk.iter_mut().zip(ks.iter()) {
            *b ^= k;
        }
    }
}
