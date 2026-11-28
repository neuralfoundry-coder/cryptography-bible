//! 실전: RustCrypto chacha20 (RFC 8439 2.4.2 벡터)
use chacha20::cipher::{KeyIvInit, StreamCipher};
use chacha20::ChaCha20;

pub fn chacha20_xor(key: &[u8; 32], nonce: &[u8; 12], buf: &mut [u8]) {
    // RFC 8439 의 블록 카운터 1부터 시작하려면 seek(64)
    use chacha20::cipher::StreamCipherSeek;
    let mut c = ChaCha20::new(key.into(), nonce.into());
    c.seek(64u32);
    c.apply_keystream(buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc8439_sunscreen() {
        let key: [u8; 32] = core::array::from_fn(|i| i as u8);
        let nonce = [0, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0];
        let mut m = b"Ladies and Gentlemen of the class of '99: \
If I could offer you only one tip for the future, sunscreen would be it."
            .to_vec();
        chacha20_xor(&key, &nonce, &mut m);
        assert_eq!(
            &m[..16],
            &[
                0x6e, 0x2e, 0x35, 0x9a, 0x25, 0x68, 0xf9, 0x80, 0x41, 0xba,
                0x07, 0x28, 0xdd, 0x0d, 0x69, 0x81,
            ]
        );
    }
}
