//! HChaCha20과 XChaCha20: 192비트 논스로 확장.

use crate::chacha::{double_round, init_state, xor_stream};

/// HChaCha20: 피드포워드 없이 0–3, 12–15번 워드를 꺼낸다.
pub fn hchacha20(key: &[u8; 32], n16: &[u8; 16]) -> [u8; 32] {
    let ctr = u32::from_le_bytes(n16[..4].try_into().unwrap());
    let rest: [u8; 12] = n16[4..].try_into().unwrap();
    let mut s = init_state(key, ctr, &rest);
    for _ in 0..10 {
        double_round(&mut s);
    }
    let mut out = [0u8; 32];
    let idx = [0, 1, 2, 3, 12, 13, 14, 15];
    for (j, &i) in idx.iter().enumerate() {
        out[4 * j..4 * j + 4].copy_from_slice(&s[i].to_le_bytes());
    }
    out
}

/// XChaCha20: 앞 16바이트로 서브키를 만들고 뒤 8바이트를 논스로.
pub fn xor_stream_x(
    key: &[u8; 32],
    nonce: &[u8; 24],
    ctr: u32,
    data: &mut [u8],
) {
    let sub = hchacha20(key, nonce[..16].try_into().unwrap());
    let mut n12 = [0u8; 12];
    n12[4..].copy_from_slice(&nonce[16..]);
    xor_stream(&sub, ctr, &n12, data);
}
