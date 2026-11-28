//! 학습용 MD5 (RFC 1321). 충돌은 몇 초면 만든다.
/// 라운드별 회전량.
const S: [u32; 16] =
    [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];

/// T[i] = floor(|sin(i + 1)| * 2^32)
fn t_table() -> [u32; 64] {
    let mut t = [0u32; 64];
    for (i, x) in t.iter_mut().enumerate() {
        *x = ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32;
    }
    t
}

pub fn md5(data: &[u8]) -> [u8; 16] {
    let t = t_table();
    // 패딩은 SHA와 같되 길이가 리틀엔디언이다.
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_le_bytes());

    let mut h: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    for blk in m.chunks_exact(64) {
        let x: Vec<u32> = blk
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let s = S[(i / 16) * 4 + i % 4];
            let tmp = a
                .wrapping_add(f)
                .wrapping_add(t[i])
                .wrapping_add(x[g])
                .rotate_left(s);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(tmp);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 16];
    for (o, x) in out.chunks_exact_mut(4).zip(h) {
        o.copy_from_slice(&x.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc1321_vectors() {
        assert_eq!(md5(b""), hex!("d41d8cd98f00b204e9800998ecf8427e"));
        assert_eq!(md5(b"abc"), hex!("900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!(
            md5(b"message digest"),
            hex!("f96b697d7cb7938d525a2f31aaf161d0")
        );
    }
}
