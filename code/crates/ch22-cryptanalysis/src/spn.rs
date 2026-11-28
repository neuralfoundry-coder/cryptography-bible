//! Heys 튜토리얼의 16비트 장난감 SPN: 4라운드, 라운드 키 5개.
//! 비트 번호는 왼쪽(최상위)부터 1..16, 니블도 왼쪽부터 1..4.

pub const S: [u8; 16] = [
    0xE, 0x4, 0xD, 0x1, 0x2, 0xF, 0xB, 0x8, 0x3, 0xA, 0x6, 0xC, 0x5, 0x9,
    0x0, 0x7,
];

pub fn s_inv() -> [u8; 16] {
    let mut inv = [0u8; 16];
    for (x, &y) in S.iter().enumerate() {
        inv[y as usize] = x as u8;
    }
    inv
}

pub fn subst(x: u16, s: &[u8; 16]) -> u16 {
    (0..4).fold(0, |acc, i| {
        let n = (x >> (4 * i)) & 0xF;
        acc | (s[n as usize] as u16) << (4 * i)
    })
}

/// 4x4 비트 행렬 전치: 니블 i의 j번째 비트 -> 니블 j의 i번째 비트.
pub fn perm(x: u16) -> u16 {
    let mut y = 0;
    for i in 0..16 {
        let bit = (x >> (15 - i)) & 1;
        let j = (i % 4) * 4 + i / 4;
        y |= bit << (15 - j);
    }
    y
}

pub fn encrypt(k: &[u16; 5], p: u16) -> u16 {
    let mut x = p;
    for &key in &k[..3] {
        x = perm(subst(x ^ key, &S));
    }
    subst(x ^ k[3], &S) ^ k[4]
}

/// 결정적 xorshift 난수 (외부 의존성 없이 실험을 재현).
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn key(&mut self) -> [u16; 5] {
        core::array::from_fn(|_| self.next() as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perm_is_involution() {
        for x in [0x1234u16, 0x8000, 0xFFFF, 0x0B00] {
            assert_eq!(perm(perm(x)), x);
        }
        assert_eq!(perm(0x8000), 0x8000);
        assert_eq!(perm(0x4000), 0x0800);
    }
}
