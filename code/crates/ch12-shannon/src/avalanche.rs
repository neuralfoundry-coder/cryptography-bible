//! 실전 블록 암호(RustCrypto aes)의 눈사태 효과 측정.
use aes::cipher::{generic_array::GenericArray, BlockEncrypt, KeyInit};
use aes::Aes128;

/// 평문 한 비트를 뒤집었을 때 바뀐 암호문 비트 수(128비트 중).
pub fn aes_flip(key: [u8; 16], pt: [u8; 16], bit: usize) -> u32 {
    let c = Aes128::new(&GenericArray::from(key));
    let mut a = GenericArray::from(pt);
    let mut b = a;
    b[bit / 8] ^= 1 << (bit % 8);
    c.encrypt_block(&mut a);
    c.encrypt_block(&mut b);
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x ^ y).count_ones())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips197_vector() {
        // FIPS-197 부록 C.1
        let key: [u8; 16] = core::array::from_fn(|i| i as u8);
        let pt: [u8; 16] = core::array::from_fn(|i| (i * 0x11) as u8);
        let c = Aes128::new(&GenericArray::from(key));
        let mut b = GenericArray::from(pt);
        c.encrypt_block(&mut b);
        let want = [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd,
            0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a,
        ];
        assert_eq!(b.as_slice(), &want);
    }

    #[test]
    fn about_half_the_bits_change() {
        let key = [7u8; 16];
        let pt = [0u8; 16];
        let avg: f64 =
            (0..128).map(|i| aes_flip(key, pt, i) as f64).sum::<f64>()
                / 128.0;
        assert!((58.0..70.0).contains(&avg), "avg={avg}");
    }
}
