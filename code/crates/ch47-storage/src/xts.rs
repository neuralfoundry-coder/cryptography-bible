//! AES-XTS 디스크 섹터 암호화 (IEEE 1619).
use aes::cipher::KeyInit;
use aes::Aes128;
use xts_mode::{get_tweak_default, Xts128};

pub fn xts(key: &[u8; 32]) -> Xts128<Aes128> {
    let k1 = Aes128::new(key[..16].into());
    let k2 = Aes128::new(key[16..].into());
    Xts128::new(k1, k2)
}

/// 섹터 번호를 트윅으로 써서 제자리 암호화.
pub fn encrypt_sector(key: &[u8; 32], sector: u128, buf: &mut [u8]) {
    xts(key).encrypt_sector(buf, get_tweak_default(sector));
}

pub fn decrypt_sector(key: &[u8; 32], sector: u128, buf: &mut [u8]) {
    xts(key).decrypt_sector(buf, get_tweak_default(sector));
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn ieee1619_vector1() {
        // 키 전부 0, 데이터 단위 0, 평문 32바이트 0
        let mut b = [0u8; 32];
        encrypt_sector(&[0u8; 32], 0, &mut b);
        assert_eq!(
            b,
            hex!(
                "917cf69ebd68b2ec9b9fe9a3eadda692"
                "cd43d2f59598ed858c02c2652fbf922e"
            )
        );
    }

    #[test]
    fn same_data_other_sector_differs() {
        let k = [7u8; 32];
        let (mut a, mut b) = ([1u8; 512], [1u8; 512]);
        encrypt_sector(&k, 10, &mut a);
        encrypt_sector(&k, 11, &mut b);
        assert_ne!(a, b);
    }

    #[test]
    fn bitflip_garbles_one_block_only() {
        let k = [9u8; 32];
        let orig = [0x41u8; 512];
        let mut s = orig;
        encrypt_sector(&k, 3, &mut s);
        s[100] ^= 1; // 6번째 16바이트 블록(96..112)
        decrypt_sector(&k, 3, &mut s);
        for blk in 0..32 {
            let r = blk * 16..blk * 16 + 16;
            let same = s[r.clone()] == orig[r];
            assert_eq!(same, blk != 6, "block {blk}");
        }
        // 인증이 없으니 오류 없이 "복호화"된다.
    }
}
