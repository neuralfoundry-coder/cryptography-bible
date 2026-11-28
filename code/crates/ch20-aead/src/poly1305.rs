//! 학습용 Poly1305 (RFC 8439 2.5). 큰 정수로 그대로 옮겼다.
use num_bigint::BigUint;

pub fn mac(key: &[u8; 32], msg: &[u8]) -> [u8; 16] {
    let mut r = key[..16].to_vec();
    // 클램핑: r 의 특정 비트를 0으로
    for i in [3, 7, 11, 15] {
        r[i] &= 15;
    }
    for i in [4, 8, 12] {
        r[i] &= 252;
    }
    let r = BigUint::from_bytes_le(&r);
    let s = BigUint::from_bytes_le(&key[16..]);
    let p = (BigUint::from(1u8) << 130u32) - 5u32;
    let mut acc = BigUint::from(0u8);
    for ch in msg.chunks(16) {
        let mut b = ch.to_vec();
        b.push(1); // 2^(8*len) 비트를 붙인다
        acc = (acc + BigUint::from_bytes_le(&b)) * &r % &p;
    }
    acc += s;
    let mut out = acc.to_bytes_le();
    out.resize(32, 0);
    out[..16].try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc8439_2_5_2() {
        let key = hex!(
            "85d6be7857556d337f4452fe42d506a8"
            "0103808afb0db2fd4abff6af4149f51b"
        );
        let t = mac(&key, b"Cryptographic Forum Research Group");
        assert_eq!(t, hex!("a8061dc1305136c6c22b8baf0c0127a9"));
    }
}
