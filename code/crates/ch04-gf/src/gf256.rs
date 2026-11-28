//! AES 의 GF(2^8) = GF(2)[x]/(x^8+x^4+x^3+x+1).

/// x 곱하기(xtime). 상수 시간.
pub fn xtime(a: u8) -> u8 {
    let mask = 0u8.wrapping_sub(a >> 7);
    (a << 1) ^ (0x1b & mask)
}

/// 시프트-XOR 곱셈(러시아 농부). 분기 없음.
pub fn mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0u8;
    for _ in 0..8 {
        r ^= a & 0u8.wrapping_sub(b & 1);
        a = xtime(a);
        b >>= 1;
    }
    r
}

/// a^254 = a^(-1) (a != 0), 0 은 0 으로.
pub fn inv(a: u8) -> u8 {
    let mut r = 1u8;
    let mut b = a;
    let mut e = 254u8;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    r
}

/// 생성원 3 을 이용한 로그/지수 표.
pub fn tables() -> ([u8; 256], [u8; 256]) {
    let mut exp = [0u8; 256];
    let mut log = [0u8; 256];
    let mut x = 1u8;
    for i in 0..255 {
        exp[i] = x;
        log[x as usize] = i as u8;
        x = mul(x, 3);
    }
    exp[255] = exp[0];
    (exp, log)
}

/// AES S-박스 = 역원 뒤 아핀 변환.
pub fn sbox(a: u8) -> u8 {
    let b = inv(a);
    b ^ b.rotate_left(1)
        ^ b.rotate_left(2)
        ^ b.rotate_left(3)
        ^ b.rotate_left(4)
        ^ 0x63
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips197_examples() {
        // FIPS 197 4.2 절의 예.
        assert_eq!(0x57 ^ 0x83, 0xd4);
        assert_eq!(mul(0x57, 0x83), 0xc1);
        assert_eq!(mul(0x57, 0x13), 0xfe);
        assert_eq!(xtime(0x57), 0xae);
        assert_eq!(xtime(0xae), 0x47);
    }

    #[test]
    fn inverse_and_tables() {
        assert_eq!(inv(0x53), 0xca); // FIPS 197 5.1.1
        let (exp, log) = tables();
        for a in 1..=255u8 {
            assert_eq!(mul(a, inv(a)), 1);
            for b in [1u8, 7, 0x80, 0xff] {
                let s = (log[a as usize] as usize
                    + log[b as usize] as usize)
                    % 255;
                assert_eq!(exp[s], mul(a, b));
            }
        }
    }

    #[test]
    fn aes_sbox() {
        assert_eq!(sbox(0x00), 0x63);
        assert_eq!(sbox(0x01), 0x7c);
        assert_eq!(sbox(0x53), 0xed);
        assert_eq!(sbox(0xff), 0x16);
    }
}
