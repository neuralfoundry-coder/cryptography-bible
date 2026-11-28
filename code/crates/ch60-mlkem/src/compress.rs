//! 압축/복원과 바이트 인코딩 (FIPS 203 4.2.1절)
use crate::ntt::{Poly, Q};

/// Compress_d(x) = round(2^d / q * x) mod 2^d
pub fn compress(x: u16, d: u32) -> u16 {
    let num = ((x as u32) << d) + Q / 2;
    ((num / Q) & ((1 << d) - 1)) as u16
}

/// Decompress_d(y) = round(q / 2^d * y)
pub fn decompress(y: u16, d: u32) -> u16 {
    ((y as u32 * Q + (1 << (d - 1))) >> d) as u16
}

/// ByteEncode_d: 계수마다 d 비트, 하위 비트부터 채운다
pub fn byte_encode(f: &Poly, d: u32) -> Vec<u8> {
    let mut out = vec![0u8; 32 * d as usize];
    let mut bit = 0usize;
    for &c in f.iter() {
        for k in 0..d {
            if (c >> k) & 1 == 1 {
                out[bit / 8] |= 1 << (bit % 8);
            }
            bit += 1;
        }
    }
    out
}

pub fn byte_decode(b: &[u8], d: u32) -> Poly {
    let mut f = [0u16; 256];
    let mut bit = 0usize;
    for c in f.iter_mut() {
        let mut v = 0u32;
        for k in 0..d {
            v |= ((b[bit / 8] >> (bit % 8)) as u32 & 1) << k;
            bit += 1;
        }
        // d = 12 이면 mod q 로 정규화(FIPS 203)
        *c = if d == 12 { (v % Q) as u16 } else { v as u16 };
    }
    f
}

pub fn compress_poly(f: &Poly, d: u32) -> Poly {
    f.map(|x| compress(x, d))
}

pub fn decompress_poly(f: &Poly, d: u32) -> Poly {
    f.map(|y| decompress(y, d))
}

/// 중심화된 거리 |x - y| mod q
pub fn dist(x: u16, y: u16) -> u32 {
    let d = (x as u32 + Q - y as u32) % Q;
    d.min(Q - d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compression_error_bound() {
        // |Decompress(Compress(x)) - x| <= round(q / 2^(d+1))
        for d in [1u32, 4, 5, 10, 11] {
            let bound = (Q + (1 << d)) >> (d + 1);
            let mut worst = 0;
            for x in 0..Q as u16 {
                let y = decompress(compress(x, d), d);
                worst = worst.max(dist(x, y));
            }
            assert!(worst <= bound, "d={d}: {worst} > {bound}");
        }
    }

    #[test]
    fn one_bit_compression_is_decoding() {
        assert_eq!(compress(0, 1), 0);
        assert_eq!(compress(832, 1), 0);
        assert_eq!(compress(833, 1), 1);
        assert_eq!(compress(1665, 1), 1);
        assert_eq!(compress(2496, 1), 1);
        assert_eq!(compress(2497, 1), 0);
        assert_eq!(decompress(1, 1), 1665);
    }

    #[test]
    fn encode_roundtrip() {
        let mut f = [0u16; 256];
        for (i, c) in f.iter_mut().enumerate() {
            *c = (i as u16 * 37) % 1024;
        }
        assert_eq!(byte_decode(&byte_encode(&f, 10), 10), f);
        assert_eq!(byte_encode(&f, 10).len(), 320);
    }
}
