//! 학습용 AES-128-CMAC (NIST SP 800-38B, RFC 4493).
use aes::cipher::{BlockEncrypt, KeyInit};
use aes::Aes128;

fn enc(c: &Aes128, x: u128) -> u128 {
    let mut b = x.to_be_bytes().into();
    c.encrypt_block(&mut b);
    u128::from_be_bytes(b.into())
}

/// GF(2^128)에서 x 를 곱한다: 왼쪽 시프트, 넘치면 0x87.
fn dbl(x: u128) -> u128 {
    (x << 1) ^ if x >> 127 == 1 { 0x87 } else { 0 }
}

/// 부분키 K1 = L*x, K2 = L*x^2 (L = E_K(0)).
pub fn subkeys(key: &[u8; 16]) -> (u128, u128) {
    let c = Aes128::new(key.into());
    let k1 = dbl(enc(&c, 0));
    (k1, dbl(k1))
}

pub fn cmac(key: &[u8; 16], msg: &[u8]) -> [u8; 16] {
    let c = Aes128::new(key.into());
    let (k1, k2) = subkeys(key);
    let n = msg.len().div_ceil(16).max(1);
    let full = !msg.is_empty() && msg.len() % 16 == 0;
    let mut x = 0u128;
    for i in 0..n {
        let s = &msg[i * 16..msg.len().min(i * 16 + 16)];
        let mut b = [0u8; 16];
        b[..s.len()].copy_from_slice(s);
        let mut m = u128::from_be_bytes(b);
        if i == n - 1 {
            if full {
                m ^= k1;
            } else {
                // 10* 패딩: 데이터 뒤에 0x80 한 바이트
                b[s.len()] = 0x80;
                m = u128::from_be_bytes(b) ^ k2;
            }
        }
        x = enc(&c, x ^ m);
    }
    x.to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    const K: [u8; 16] = hex!("2b7e151628aed2a6abf7158809cf4f3c");
    const M: [u8; 64] = hex!(
        "6bc1bee22e409f96e93d7e117393172a"
        "ae2d8a571e03ac9c9eb76fac45af8e51"
        "30c81c46a35ce411e5fbc1191a0a52ef"
        "f69f2445df4f9b17ad2b417be66c3710"
    );

    #[test]
    fn rfc4493_subkeys() {
        let (k1, k2) = subkeys(&K);
        assert_eq!(
            k1.to_be_bytes(),
            hex!("fbeed618357133667c85e08f7236a8de")
        );
        assert_eq!(
            k2.to_be_bytes(),
            hex!("f7ddac306ae266ccf90bc11ee46d513b")
        );
    }

    #[test]
    fn rfc4493_examples() {
        let cases: [(usize, [u8; 16]); 4] = [
            (0, hex!("bb1d6929e95937287fa37d129b756746")),
            (16, hex!("070a16b46b4d4144f79bdd9dd04a287c")),
            (40, hex!("dfa66747de9ae63030ca32611497c827")),
            (64, hex!("51f0bebf7e3b9d92fc49741779363cfe")),
        ];
        for (len, tag) in cases {
            assert_eq!(cmac(&K, &M[..len]), tag, "len={len}");
        }
    }
}
