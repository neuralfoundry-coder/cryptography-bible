//! 3DES(TDEA) EDE 구성: C = E_K3(D_K2(E_K1(P))).
use crate::des::{decrypt, encrypt};

pub fn tdes_encrypt(k: [u64; 3], p: u64) -> u64 {
    encrypt(k[2], decrypt(k[1], encrypt(k[0], p)))
}

pub fn tdes_decrypt(k: [u64; 3], c: u64) -> u64 {
    decrypt(k[0], encrypt(k[1], decrypt(k[2], c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k1_eq_k2_degenerates_to_des() {
        // 하위 호환: K1 = K2 이면 단일 DES와 같다.
        let (a, b) = (0x1334_5779_9BBC_DFF1, 0x0123_4567_89AB_CDEF);
        let p = 0x4E6F_7720_6973_2074;
        assert_eq!(tdes_encrypt([a, a, b], p), encrypt(b, p));
    }

    #[test]
    fn roundtrip_and_rustcrypto() {
        use ::des::cipher::{BlockEncrypt, KeyInit};
        let k = [
            0x0123_4567_89AB_CDEF,
            0x2345_6789_ABCD_EF01,
            0x4567_89AB_CDEF_0123,
        ];
        let p = 0x5468_6520_7175_6663; // "The qufc"
        let c = tdes_encrypt(k, p);
        assert_eq!(tdes_decrypt(k, c), p);
        let mut key = Vec::new();
        for x in k {
            key.extend_from_slice(&x.to_be_bytes());
        }
        let ede = ::des::TdesEde3::new_from_slice(&key).unwrap();
        let mut b = p.to_be_bytes().into();
        ede.encrypt_block(&mut b);
        assert_eq!(u64::from_be_bytes(b.into()), c);
    }
}
