//! ARIA의 네 S-상자를 표 대신 수식으로 만든다.
//! SB1 = AES S-상자, SB2 = B·x^247 + 0xE2,
//! SB3 = SB1의 역, SB4 = SB2의 역.

/// GF(2^8) 곱셈 (기약다항식 x^8+x^4+x^3+x+1).
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 == 1 {
            r ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    r
}

fn gpow(x: u8, e: u32) -> u8 {
    (0..e).fold(1, |acc, _| gmul(acc, x))
}

/// 열벡터로 준 8x8 이진 행렬 곱.
fn mat(cols: [u8; 8], y: u8) -> u8 {
    (0..8)
        .filter(|i| y >> i & 1 == 1)
        .fold(0, |acc, i| acc ^ cols[i])
}

const AES_COLS: [u8; 8] = [0x1f, 0x3e, 0x7c, 0xf8, 0xf1, 0xe3, 0xc7, 0x8f];
const B_COLS: [u8; 8] = [0xac, 0xc5, 0x12, 0xcf, 0x5b, 0x5f, 0x85, 0xee];

pub struct Sboxes {
    pub s: [[u8; 256]; 4],
}

impl Default for Sboxes {
    fn default() -> Self {
        Self::new()
    }
}

impl Sboxes {
    pub fn new() -> Self {
        let mut s = [[0u8; 256]; 4];
        for x in 0..=255u8 {
            // x^254 = x^-1 (0은 0)
            s[0][x as usize] = mat(AES_COLS, gpow(x, 254)) ^ 0x63;
            s[1][x as usize] = mat(B_COLS, gpow(x, 247)) ^ 0xe2;
        }
        for x in 0..256 {
            s[2][s[0][x] as usize] = x as u8;
            s[3][s[1][x] as usize] = x as u8;
        }
        Sboxes { s }
    }

    fn layer(&self, x: u128, order: [usize; 4]) -> u128 {
        let mut b = x.to_be_bytes();
        for (i, v) in b.iter_mut().enumerate() {
            *v = self.s[order[i % 4]][*v as usize];
        }
        u128::from_be_bytes(b)
    }

    /// 홀수 라운드 치환층: SB1, SB2, SB3, SB4 반복.
    pub fn sl1(&self, x: u128) -> u128 {
        self.layer(x, [0, 1, 2, 3])
    }

    /// 짝수 라운드 치환층: SB3, SB4, SB1, SB2 반복.
    pub fn sl2(&self, x: u128) -> u128 {
        self.layer(x, [2, 3, 0, 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_entries() {
        let sb = Sboxes::new();
        assert_eq!(sb.s[0][0x00], 0x63); // AES
        assert_eq!(sb.s[0][0x53], 0xed);
        assert_eq!(&sb.s[1][..4], &[0xe2, 0x4e, 0x54, 0xfc]);
    }
}
