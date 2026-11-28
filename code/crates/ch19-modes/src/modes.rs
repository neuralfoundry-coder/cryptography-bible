//! AES-128 위에 직접 구현한 ECB, CBC, CTR 모드.
use aes::cipher::{
    generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit,
};
use aes::Aes128;

pub type Block = [u8; 16];

fn enc(c: &Aes128, b: &Block) -> Block {
    let mut g = GenericArray::clone_from_slice(b);
    c.encrypt_block(&mut g);
    g.into()
}

fn dec(c: &Aes128, b: &Block) -> Block {
    let mut g = GenericArray::clone_from_slice(b);
    c.decrypt_block(&mut g);
    g.into()
}

fn xor(a: &Block, b: &Block) -> Block {
    let mut o = [0u8; 16];
    for i in 0..16 {
        o[i] = a[i] ^ b[i];
    }
    o
}

/// PKCS#7 패딩: 항상 1–16바이트를 덧붙인다.
pub fn pad(m: &[u8]) -> Vec<u8> {
    let n = 16 - m.len() % 16;
    let mut v = m.to_vec();
    v.extend(std::iter::repeat(n as u8).take(n));
    v
}

/// 패딩 검사. 실패하면 None (이 차이가 오라클이 된다).
pub fn unpad(m: &[u8]) -> Option<Vec<u8>> {
    let n = *m.last()? as usize;
    if n == 0 || n > 16 || n > m.len() {
        return None;
    }
    if m[m.len() - n..].iter().any(|&b| b as usize != n) {
        return None;
    }
    Some(m[..m.len() - n].to_vec())
}

fn blocks(m: &[u8]) -> impl Iterator<Item = Block> + '_ {
    m.chunks(16).map(|c| c.try_into().unwrap())
}

/// ECB: 블록마다 독립 암호화 (쓰지 말 것).
pub fn ecb_encrypt(key: &Block, m: &[u8]) -> Vec<u8> {
    let c = Aes128::new(key.into());
    blocks(m).flat_map(|b| enc(&c, &b)).collect()
}

/// CBC 암호화: C_i = E(P_i xor C_(i-1)), C_0 = IV.
pub fn cbc_encrypt(key: &Block, iv: &Block, m: &[u8]) -> Vec<u8> {
    let c = Aes128::new(key.into());
    let mut prev = *iv;
    let mut out = Vec::with_capacity(m.len());
    for b in blocks(m) {
        prev = enc(&c, &xor(&b, &prev));
        out.extend_from_slice(&prev);
    }
    out
}

/// CBC 복호화: P_i = D(C_i) xor C_(i-1).
pub fn cbc_decrypt(key: &Block, iv: &Block, ct: &[u8]) -> Vec<u8> {
    let c = Aes128::new(key.into());
    let mut prev = *iv;
    let mut out = Vec::with_capacity(ct.len());
    for b in blocks(ct) {
        out.extend_from_slice(&xor(&dec(&c, &b), &prev));
        prev = b;
    }
    out
}

/// CTR: 128비트 카운터 블록을 빅엔디언으로 1씩 늘린다.
pub fn ctr_apply(key: &Block, ctr0: &Block, m: &[u8]) -> Vec<u8> {
    let c = Aes128::new(key.into());
    let mut ctr = u128::from_be_bytes(*ctr0);
    let mut out = Vec::with_capacity(m.len());
    for chunk in m.chunks(16) {
        let ks = enc(&c, &ctr.to_be_bytes());
        out.extend(chunk.iter().zip(ks).map(|(a, b)| a ^ b));
        ctr = ctr.wrapping_add(1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // NIST SP 800-38A 부록 F의 AES-128 벡터
    const K: Block = hex!("2b7e151628aed2a6abf7158809cf4f3c");
    const P: [u8; 32] = hex!(
        "6bc1bee22e409f96e93d7e117393172a"
        "ae2d8a571e03ac9c9eb76fac45af8e51"
    );

    #[test]
    fn ecb_f11() {
        let c = ecb_encrypt(&K, &P);
        assert_eq!(c[..16], hex!("3ad77bb40d7a3660a89ecaf32466ef97"));
        assert_eq!(c[16..], hex!("f5d3d58503b9699de785895a96fdbaaf"));
    }

    #[test]
    fn cbc_f21() {
        let iv = hex!("000102030405060708090a0b0c0d0e0f");
        let c = cbc_encrypt(&K, &iv, &P);
        assert_eq!(c[..16], hex!("7649abac8119b246cee98e9b12e9197d"));
        assert_eq!(c[16..], hex!("5086cb9b507219ee95db113a917678b2"));
        assert_eq!(cbc_decrypt(&K, &iv, &c), P);
    }

    #[test]
    fn ctr_f51() {
        let ctr = hex!("f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff");
        let c = ctr_apply(&K, &ctr, &P);
        assert_eq!(c[..16], hex!("874d6191b620e3261bef6864990db6ce"));
        assert_eq!(c[16..], hex!("9806f66b7970fdff8617187bb9fffdff"));
        assert_eq!(ctr_apply(&K, &ctr, &c), P);
    }

    #[test]
    fn ecb_leaks_equal_blocks() {
        let m = [7u8; 48];
        let c = ecb_encrypt(&K, &m);
        assert_eq!(c[..16], c[16..32]);
        assert_eq!(c[16..32], c[32..]);
    }

    #[test]
    fn padding_roundtrip() {
        for n in 0..40 {
            let m = vec![0xAB; n];
            let p = pad(&m);
            assert_eq!(p.len() % 16, 0);
            assert_eq!(unpad(&p).unwrap(), m);
        }
        assert!(unpad(&[3u8, 3, 2]).is_none());
    }
}
