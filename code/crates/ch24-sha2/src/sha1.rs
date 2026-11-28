//! 학습용 SHA-1 (FIPS 180-4 6.1절). 충돌이 실증되었다.
pub const H0: [u32; 5] =
    [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];

pub fn compress(h: &mut [u32; 5], block: &[u8]) {
    let mut w = [0u32; 80];
    for t in 0..16 {
        let b = &block[4 * t..4 * t + 4];
        w[t] = u32::from_be_bytes(b.try_into().unwrap());
    }
    for t in 16..80 {
        // 이 1비트 회전이 SHA-0과의 유일한 차이다.
        w[t] = (w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e] = *h;
    for (t, &wt) in w.iter().enumerate() {
        let (f, k) = match t / 20 {
            0 => ((b & c) | (!b & d), 0x5a827999),
            1 => (b ^ c ^ d, 0x6ed9eba1),
            2 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
            _ => (b ^ c ^ d, 0xca62c1d6),
        };
        let tmp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(wt);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = tmp;
    }
    for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
        *x = x.wrapping_add(y);
    }
}

pub fn sha1(data: &[u8]) -> [u8; 20] {
    // 패딩 규칙은 SHA-256과 같다.
    let mut m = data.to_vec();
    m.extend(crate::sha256::padding(data.len() as u64));
    let mut h = H0;
    for blk in m.chunks_exact(64) {
        compress(&mut h, blk);
    }
    let mut out = [0u8; 20];
    for (o, x) in out.chunks_exact_mut(4).zip(h) {
        o.copy_from_slice(&x.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn fips_vectors() {
        assert_eq!(
            sha1(b"abc"),
            hex!("a9993e364706816aba3e25717850c26c9cd0d89d")
        );
        let m = b"abcdbcdecdefdefgefghfghighijhij\
                  kijkljklmklmnlmnomnopnopq";
        assert_eq!(
            sha1(m),
            hex!("84983e441c3bd26ebaae4aa1f95129e5e54670f1")
        );
    }
}
