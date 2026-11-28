//! 학습용 AES-128-GCM (NIST SP 800-38D). 상수 시간 아님!
use aes::cipher::{generic_array::GenericArray, BlockEncrypt, KeyInit};
use aes::Aes128;

/// GF(2^128) 곱셈. 비트 순서는 GCM 규약(최상위 비트 = x^0).
pub fn gf_mul(x: u128, y: u128) -> u128 {
    const R: u128 = 0xE1 << 120;
    let (mut z, mut v) = (0u128, y);
    for i in 0..128 {
        if (x >> (127 - i)) & 1 == 1 {
            z ^= v;
        }
        v = if v & 1 == 1 { (v >> 1) ^ R } else { v >> 1 };
    }
    z
}

fn blk(b: &[u8]) -> u128 {
    let mut t = [0u8; 16];
    t[..b.len()].copy_from_slice(b);
    u128::from_be_bytes(t)
}

/// GHASH_H(A, C): 16바이트 단위로 X = (X xor B) * H.
pub fn ghash(h: u128, aad: &[u8], ct: &[u8]) -> u128 {
    let mut x = 0u128;
    for c in aad.chunks(16).chain(ct.chunks(16)) {
        x = gf_mul(x ^ blk(c), h);
    }
    let lens = ((aad.len() as u128 * 8) << 64) | (ct.len() as u128 * 8);
    gf_mul(x ^ lens, h)
}

fn e(c: &Aes128, x: u128) -> u128 {
    let mut g = GenericArray::from(x.to_be_bytes());
    c.encrypt_block(&mut g);
    u128::from_be_bytes(g.into())
}

/// 96비트 IV 전용. (암호문, 태그) 를 돌려준다.
pub fn seal(
    key: &[u8; 16],
    iv: &[u8; 12],
    aad: &[u8],
    pt: &[u8],
) -> (Vec<u8>, [u8; 16]) {
    let c = Aes128::new(key.into());
    let h = e(&c, 0);
    let j0 = (blk(iv) & !0xFFFF_FFFF) | 1;
    let mut ct = Vec::with_capacity(pt.len());
    for (i, ch) in pt.chunks(16).enumerate() {
        let cb = (j0 as u32).wrapping_add(1 + i as u32);
        let ks = e(&c, (j0 & !0xFFFF_FFFF) | cb as u128);
        let ks = ks.to_be_bytes();
        ct.extend(ch.iter().zip(ks).map(|(a, b)| a ^ b));
    }
    let tag = ghash(h, aad, &ct) ^ e(&c, j0);
    (ct, tag.to_be_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // McGrew–Viega GCM 명세의 테스트 케이스 1, 2
    #[test]
    fn tc1_empty() {
        let (c, t) = seal(&[0; 16], &[0; 12], b"", b"");
        assert!(c.is_empty());
        assert_eq!(t, hex!("58e2fccefa7e3061367f1d57a4e7455a"));
    }

    #[test]
    fn tc2_zero_block() {
        let (c, t) = seal(&[0; 16], &[0; 12], b"", &[0; 16]);
        assert_eq!(c, hex!("0388dace60b6a392f328c2b971b2fe78"));
        assert_eq!(t, hex!("ab6e47d42cec13bdf53a67b21257bddf"));
    }

    #[test]
    fn matches_aes_gcm_crate() {
        use aes_gcm::aead::{Aead, Payload};
        use aes_gcm::{Aes128Gcm, KeyInit as _};
        let k = [9u8; 16];
        let n = [3u8; 12];
        let pt = b"forty-one bytes of plaintext for gcm test";
        let (c, t) = seal(&k, &n, b"hdr", pt);
        let g = Aes128Gcm::new(&k.into());
        let p = Payload {
            msg: pt,
            aad: b"hdr",
        };
        let r = g.encrypt(&n.into(), p).unwrap();
        assert_eq!(r[..pt.len()], c[..]);
        assert_eq!(r[pt.len()..], t);
    }
}
