//! 실전: RustCrypto `ascon-aead` 크레이트와 교차 검증.
use ascon_aead::aead::{Aead, KeyInit, Payload};
use ascon_aead::AsconAead128;

pub fn seal_real(
    key: &[u8; 16],
    nonce: &[u8; 16],
    ad: &[u8],
    pt: &[u8],
) -> Vec<u8> {
    let c = AsconAead128::new(key.into());
    c.encrypt(nonce.into(), Payload { msg: pt, aad: ad })
        .expect("encrypt")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ascon::seal;

    #[test]
    fn matches_crate_for_many_lengths() {
        let key: [u8; 16] = core::array::from_fn(|i| i as u8);
        let nonce: [u8; 16] = core::array::from_fn(|i| 0x10 + i as u8);
        let data: Vec<u8> = (0..40u8).collect();
        for al in [0, 1, 15, 16, 17, 33] {
            for pl in [0, 1, 15, 16, 17, 40] {
                let (a, p) = (&data[..al], &data[..pl]);
                assert_eq!(
                    seal(&key, &nonce, a, p),
                    seal_real(&key, &nonce, a, p),
                    "ad={al} pt={pl}"
                );
            }
        }
    }

    #[test]
    fn tamper_is_rejected() {
        let key = [7u8; 16];
        let nonce = [9u8; 16];
        let mut ct = seal_real(&key, &nonce, b"hdr", b"sensor=21.5C");
        ct[0] ^= 1;
        let c = AsconAead128::new((&key).into());
        let r = c.decrypt(
            (&nonce).into(),
            Payload {
                msg: &ct,
                aad: b"hdr",
            },
        );
        assert!(r.is_err());
    }
}
