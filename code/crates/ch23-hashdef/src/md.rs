//! 장난감 머클-담고르: 32비트 상태, 8바이트 블록.
use crate::toy::th;

pub const IV: u32 = 0x0123_4567;
pub const BLOCK: usize = 8;

/// 압축 함수 f(h, m): 4 + 8 바이트를 32비트로.
pub fn compress(h: u32, m: &[u8; BLOCK]) -> u32 {
    let mut buf = [0u8; 12];
    buf[..4].copy_from_slice(&h.to_be_bytes());
    buf[4..].copy_from_slice(m);
    th(32, &buf) as u32
}

/// 블록열을 차례로 압축한다(반복 구조).
pub fn chain(iv: u32, blocks: &[[u8; BLOCK]]) -> u32 {
    blocks.iter().fold(iv, |h, b| compress(h, b))
}

/// 0으로만 채우는 순진한 패딩(안전하지 않음).
pub fn pad_zero(msg: &[u8]) -> Vec<[u8; BLOCK]> {
    msg.chunks(BLOCK)
        .map(|c| {
            let mut b = [0u8; BLOCK];
            b[..c.len()].copy_from_slice(c);
            b
        })
        .collect()
}

/// MD 강화 패딩: 0x80, 0들, 마지막 블록에 비트 길이.
pub fn pad_md(msg: &[u8]) -> Vec<[u8; BLOCK]> {
    let mut v = msg.to_vec();
    v.push(0x80);
    while v.len() % BLOCK != 0 {
        v.push(0);
    }
    v.extend_from_slice(&((msg.len() as u64) * 8).to_be_bytes());
    pad_zero(&v)
}

pub fn hash_naive(msg: &[u8]) -> u32 {
    chain(IV, &pad_zero(msg))
}

pub fn hash_md(msg: &[u8]) -> u32 {
    chain(IV, &pad_md(msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_padding_collides_trivially() {
        // "abc" 와 "abc\0" 은 같은 블록열이 된다.
        assert_eq!(hash_naive(b"abc"), hash_naive(b"abc\0"));
        assert_ne!(hash_md(b"abc"), hash_md(b"abc\0"));
    }

    #[test]
    fn padding_is_injective_on_lengths() {
        for n in 0..40 {
            let p = pad_md(&vec![0u8; n]);
            let last = p.last().unwrap();
            assert_eq!(u64::from_be_bytes(*last), n as u64 * 8);
        }
    }
}
