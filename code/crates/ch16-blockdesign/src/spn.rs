//! Heys 튜토리얼의 16비트 토이 SPN: 4비트 S-박스 4개,
//! 비트 전치, 5개 라운드 키(라운드 4회).

pub const SBOX: [u8; 16] = [
    0xE, 0x4, 0xD, 0x1, 0x2, 0xF, 0xB, 0x8, 0x3, 0xA, 0x6, 0xC, 0x5, 0x9,
    0x0, 0x7,
];

fn inv_sbox() -> [u8; 16] {
    let mut inv = [0u8; 16];
    for (i, &s) in SBOX.iter().enumerate() {
        inv[s as usize] = i as u8;
    }
    inv
}

fn subst(x: u16, t: &[u8; 16]) -> u16 {
    (0..4).fold(0, |acc, i| {
        let nib = (x >> (4 * i)) & 0xF;
        acc | (t[nib as usize] as u16) << (4 * i)
    })
}

/// 비트 전치: 니블 i의 비트 j가 니블 j의 비트 i로 간다.
/// 자기 자신이 역함수다.
pub fn permute(x: u16) -> u16 {
    let mut y = 0;
    for i in 0..4 {
        for j in 0..4 {
            let bit = (x >> (4 * i + j)) & 1;
            y |= bit << (4 * j + i);
        }
    }
    y
}

/// k[0..4]는 라운드 1–4의 키 혼합, k[4]는 마지막 화이트닝.
pub fn encrypt(k: &[u16; 5], p: u16) -> u16 {
    let mut x = p;
    for r in 0..3 {
        x = permute(subst(x ^ k[r], &SBOX));
    }
    subst(x ^ k[3], &SBOX) ^ k[4] // 마지막 라운드는 전치 없음
}

pub fn decrypt(k: &[u16; 5], c: u16) -> u16 {
    let inv = inv_sbox();
    let mut x = subst(c ^ k[4], &inv) ^ k[3];
    for r in (0..3).rev() {
        x = subst(permute(x), &inv) ^ k[r];
    }
    x
}

/// 차분 분포표(DDT): ddt[a][b] = #{x : S(x) ^ S(x ^ a) = b}.
pub fn ddt() -> [[u8; 16]; 16] {
    let mut t = [[0u8; 16]; 16];
    for a in 0..16 {
        for x in 0..16 {
            let b = SBOX[x] ^ SBOX[x ^ a];
            t[a][b as usize] += 1;
        }
    }
    t
}

/// 선형 근사표(LAT): 편향 = #{x : a.x = b.S(x)} - 8.
pub fn lat() -> [[i8; 16]; 16] {
    let mut t = [[0i8; 16]; 16];
    for a in 0..16usize {
        for b in 0..16usize {
            let n = (0..16usize)
                .filter(|&x| {
                    let l = (a & x).count_ones() & 1;
                    let r = (b & SBOX[x] as usize).count_ones() & 1;
                    l == r
                })
                .count();
            t[a][b] = n as i8 - 8;
        }
    }
    t
}
