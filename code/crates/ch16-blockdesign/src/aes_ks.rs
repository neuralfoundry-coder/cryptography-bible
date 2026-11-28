//! AES-128 키 스케줄(FIPS 197 5.2절). S-박스를 표 대신
//! GF(2^8) 역원과 아핀 변환으로 직접 계산한다.

/// GF(2^8) 곱셈, 기약다항식 x^8 + x^4 + x^3 + x + 1.
pub fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

/// a^254 = a^(-1) (a = 0이면 0).
fn ginv(a: u8) -> u8 {
    let mut r = 1u8;
    for _ in 0..254 {
        r = gmul(r, a);
    }
    if a == 0 {
        0
    } else {
        r
    }
}

pub fn sbox(a: u8) -> u8 {
    let b = ginv(a);
    b ^ b.rotate_left(1)
        ^ b.rotate_left(2)
        ^ b.rotate_left(3)
        ^ b.rotate_left(4)
        ^ 0x63
}

fn sub_word(w: u32) -> u32 {
    u32::from_be_bytes(w.to_be_bytes().map(sbox))
}

/// 16바이트 키를 44개 워드(라운드 키 11개)로 확장한다.
pub fn expand_key(key: &[u8; 16]) -> [u32; 44] {
    let mut w = [0u32; 44];
    for i in 0..4 {
        w[i] =
            u32::from_be_bytes(key[4 * i..4 * i + 4].try_into().unwrap());
    }
    let mut rcon = 1u8;
    for i in 4..44 {
        let mut t = w[i - 1];
        if i % 4 == 0 {
            // RotWord -> SubWord -> Rcon XOR
            t = sub_word(t.rotate_left(8)) ^ ((rcon as u32) << 24);
            rcon = gmul(rcon, 2);
        }
        w[i] = w[i - 4] ^ t;
    }
    w
}
