//! 학습용 Ascon 순열과 Ascon-AEAD128 (NIST SP 800-232).
//! 상수 시간은 지키지만 최적화는 하지 않았다.

/// 12라운드용 라운드 상수. n라운드는 뒤쪽 n개를 쓴다.
const RC: [u64; 12] = [
    0xf0, 0xe1, 0xd2, 0xc3, 0xb4, 0xa5, 0x96, 0x87, 0x78, 0x69, 0x5a, 0x4b,
];

/// 320비트 상태 = 64비트 워드 5개.
pub type State = [u64; 5];

/// 한 라운드: 상수 덧셈 -> 5비트 S-상자 -> 선형 확산.
fn round(s: &mut State, c: u64) {
    s[2] ^= c;
    // 비트 슬라이스 S-상자 (chi 변형)
    s[0] ^= s[4];
    s[4] ^= s[3];
    s[2] ^= s[1];
    let t: [u64; 5] = core::array::from_fn(|i| !s[i] & s[(i + 1) % 5]);
    for i in 0..5 {
        s[i] ^= t[(i + 1) % 5];
    }
    s[1] ^= s[0];
    s[0] ^= s[4];
    s[3] ^= s[2];
    s[2] = !s[2];
    // 워드마다 회전량이 다른 선형층
    const R: [(u32, u32); 5] =
        [(19, 28), (61, 39), (1, 6), (10, 17), (7, 41)];
    for (x, (a, b)) in s.iter_mut().zip(R) {
        *x ^= x.rotate_right(a) ^ x.rotate_right(b);
    }
}

/// p^n: 마지막 n개의 라운드 상수를 쓴다.
pub fn permute(s: &mut State, n: usize) {
    for &c in &RC[12 - n..] {
        round(s, c);
    }
}

const IV: u64 = 0x0000_1000_808c_0001;

fn lane(b: &[u8]) -> u64 {
    let mut w = [0u8; 8];
    w[..b.len()].copy_from_slice(b);
    u64::from_le_bytes(w)
}

/// 16바이트 이하 블록을 두 레인으로 읽고 0x01 패딩을 붙인다.
fn pad_block(b: &[u8]) -> [u64; 2] {
    let mut buf = [0u8; 16];
    buf[..b.len()].copy_from_slice(b);
    if b.len() < 16 {
        buf[b.len()] = 0x01;
    }
    [lane(&buf[..8]), lane(&buf[8..])]
}

fn init(key: &[u8; 16], nonce: &[u8; 16], ad: &[u8]) -> State {
    let (k0, k1) = (lane(&key[..8]), lane(&key[8..]));
    let mut s = [IV, k0, k1, lane(&nonce[..8]), lane(&nonce[8..])];
    permute(&mut s, 12);
    s[3] ^= k0;
    s[4] ^= k1;
    if !ad.is_empty() {
        let full = ad.len() / 16;
        // 마지막(i == full) 블록은 비어 있어도 패딩 0x01을 흡수한다.
        for i in 0..=full {
            let blk = &ad[i * 16..ad.len().min(i * 16 + 16)];
            let w = pad_block(blk);
            s[0] ^= w[0];
            s[1] ^= w[1];
            permute(&mut s, 8);
        }
    }
    s[4] ^= 1 << 63; // 도메인 분리
    s
}

fn finalize(s: &mut State, key: &[u8; 16]) -> [u8; 16] {
    let (k0, k1) = (lane(&key[..8]), lane(&key[8..]));
    s[2] ^= k0;
    s[3] ^= k1;
    permute(s, 12);
    let mut tag = [0u8; 16];
    tag[..8].copy_from_slice(&(s[3] ^ k0).to_le_bytes());
    tag[8..].copy_from_slice(&(s[4] ^ k1).to_le_bytes());
    tag
}

/// 암호화: 암호문 || 16바이트 태그를 돌려준다.
pub fn seal(
    key: &[u8; 16],
    nonce: &[u8; 16],
    ad: &[u8],
    pt: &[u8],
) -> Vec<u8> {
    let mut s = init(key, nonce, ad);
    let mut out = Vec::with_capacity(pt.len() + 16);
    let mut chunks = pt.chunks_exact(16);
    for blk in &mut chunks {
        s[0] ^= lane(&blk[..8]);
        s[1] ^= lane(&blk[8..]);
        out.extend_from_slice(&s[0].to_le_bytes());
        out.extend_from_slice(&s[1].to_le_bytes());
        permute(&mut s, 8);
    }
    let rest = chunks.remainder();
    let w = pad_block(rest);
    s[0] ^= w[0];
    s[1] ^= w[1];
    let mut last = [0u8; 16];
    last[..8].copy_from_slice(&s[0].to_le_bytes());
    last[8..].copy_from_slice(&s[1].to_le_bytes());
    out.extend_from_slice(&last[..rest.len()]);
    out.extend_from_slice(&finalize(&mut s, key));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permutation_is_not_identity_and_rounds_differ() {
        let mut a = [0u64; 5];
        let mut b = [0u64; 5];
        permute(&mut a, 12);
        permute(&mut b, 8);
        assert_ne!(a, [0; 5]);
        assert_ne!(a, b);
    }

    #[test]
    fn one_bit_avalanche() {
        // 입력 1비트 차이가 p^12 뒤 약 절반의 비트로 퍼진다.
        let mut a = [1u64, 2, 3, 4, 5];
        let mut b = a;
        b[0] ^= 1;
        permute(&mut a, 12);
        permute(&mut b, 12);
        let d: u32 =
            a.iter().zip(&b).map(|(x, y)| (x ^ y).count_ones()).sum();
        assert!((120..200).contains(&d), "diff bits = {d}");
    }
}
