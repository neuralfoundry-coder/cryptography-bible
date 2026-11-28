//! 학습용 HMAC-SHA-256 (RFC 2104).
use sha2::{Digest, Sha256};

const B: usize = 64; // SHA-256 블록 크기(바이트)

/// HMAC(K, m) = H((K' ^ opad) || H((K' ^ ipad) || m))
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    // 1. 블록보다 긴 키는 먼저 해시한다.
    let mut k = [0u8; B];
    if key.len() > B {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    // 2. 두 패드 키를 만든다.
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    // 3. 안쪽 해시, 바깥쪽 해시.
    let inner = Sha256::new().chain_update(&ipad).chain_update(msg);
    let inner = inner.finalize();
    let outer = Sha256::new().chain_update(&opad).chain_update(inner);
    outer.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    // RFC 4231 테스트 케이스 1, 2, 5(절단), 6
    #[test]
    fn rfc4231_case1() {
        let t = hmac_sha256(&[0x0b; 20], b"Hi There");
        assert_eq!(
            t,
            hex!(
                "b0344c61d8db38535ca8afceaf0bf12b"
                "881dc200c9833da726e9376c2e32cff7"
            )
        );
    }

    #[test]
    fn rfc4231_case2() {
        let m = b"what do ya want for nothing?";
        let t = hmac_sha256(b"Jefe", m);
        assert_eq!(
            t,
            hex!(
                "5bdcc146bf60754e6a042426089575c7"
                "5a003f089d2739839dec58b964ec3843"
            )
        );
    }

    #[test]
    fn rfc4231_case5_truncated() {
        let t = hmac_sha256(&[0x0c; 20], b"Test With Truncation");
        assert_eq!(t[..16], hex!("a3b6167473100ee06e0c796c2955552b"));
    }

    #[test]
    fn rfc4231_case6_long_key() {
        let m = b"Test Using Larger Than Block-Size Key - Hash Key First";
        let t = hmac_sha256(&[0xaa; 131], m);
        assert_eq!(
            t,
            hex!(
                "60e431591ee0b67f0d8a26aacbf5b77f"
                "8e0bc6213728c5140546040f0ee37f54"
            )
        );
    }
}
