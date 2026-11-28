//! GF(2^8) 산술과 S-박스 생성. 기약 다항식 x^8+x^4+x^3+x+1.

/// x를 곱한다(xtime): 왼쪽 시프트 후 넘치면 0x1b를 XOR.
pub const fn xtime(a: u8) -> u8 {
    (a << 1) ^ (((a >> 7) & 1) * 0x1b)
}

/// 러시아 농부 곱셈으로 GF(2^8) 곱.
pub const fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    p
}

/// 역원: a^254 = a^(-1) (0은 0으로 보낸다).
pub const fn ginv(a: u8) -> u8 {
    let mut r = 1u8;
    let mut i = 0;
    while i < 254 {
        r = gmul(r, a);
        i += 1;
    }
    if a == 0 {
        0
    } else {
        r
    }
}

/// S(a) = 아핀변환(a^-1). 상수 0x63.
pub const fn sbox_entry(a: u8) -> u8 {
    let b = ginv(a);
    b ^ b.rotate_left(1)
        ^ b.rotate_left(2)
        ^ b.rotate_left(3)
        ^ b.rotate_left(4)
        ^ 0x63
}

const fn build_sbox() -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = sbox_entry(i as u8);
        i += 1;
    }
    t
}

const fn build_inv(s: &[u8; 256]) -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[s[i] as usize] = i as u8;
        i += 1;
    }
    t
}

/// 컴파일 시간에 계산되는 S-박스와 역 S-박스.
pub const SBOX: [u8; 256] = build_sbox();
pub const INV_SBOX: [u8; 256] = build_inv(&SBOX);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips197_mul_examples() {
        // FIPS 197 4.2절: {57}·{83} = {c1}, {57}·{13} = {fe}
        assert_eq!(gmul(0x57, 0x83), 0xc1);
        assert_eq!(gmul(0x57, 0x13), 0xfe);
        assert_eq!(xtime(0x57), 0xae);
    }

    #[test]
    fn sbox_known_entries() {
        assert_eq!(SBOX[0x00], 0x63);
        assert_eq!(SBOX[0x53], 0xed);
        assert_eq!(SBOX[0xff], 0x16);
        assert_eq!(INV_SBOX[0x63], 0x00);
    }

    #[test]
    fn sbox_has_no_fixed_points() {
        for i in 0..=255u8 {
            assert_ne!(SBOX[i as usize], i);
            assert_ne!(SBOX[i as usize], !i);
        }
    }
}
