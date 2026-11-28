//! 학습용 PRESENT-80 (Bogdanov 외, CHES 2007; ISO/IEC 29192-2).

const S: [u8; 16] = [
    0xC, 0x5, 0x6, 0xB, 0x9, 0x0, 0xA, 0xD, 0x3, 0xE, 0xF, 0x8, 0x4, 0x7,
    0x1, 0x2,
];

fn s_layer(x: u64) -> u64 {
    (0..16).fold(0, |acc, i| {
        let n = (x >> (4 * i)) & 0xF;
        acc | (S[n as usize] as u64) << (4 * i)
    })
}

/// 비트 i -> 16i mod 63 (63번 비트는 제자리).
fn p_layer(x: u64) -> u64 {
    (0..64).fold(0, |acc, i| {
        let j = if i == 63 { 63 } else { (16 * i) % 63 };
        acc | ((x >> i) & 1) << j
    })
}

/// 80비트 키에서 64비트 라운드 키 32개를 만든다.
pub fn round_keys(key: u128) -> [u64; 32] {
    let mask = (1u128 << 80) - 1;
    let mut k = key & mask;
    let mut rk = [0u64; 32];
    for (i, r) in rk.iter_mut().enumerate() {
        *r = (k >> 16) as u64; // 상위 64비트
                               // 왼쪽으로 61비트 회전
        k = ((k << 61) | (k >> 19)) & mask;
        // 최상위 니블을 S-상자에 통과
        let top = (k >> 76) as usize;
        k = (k & !(0xF << 76)) | (S[top] as u128) << 76;
        // 라운드 카운터를 15..19번 비트에 XOR
        k ^= ((i as u128 + 1) & 0x1F) << 15;
    }
    rk
}

pub fn encrypt(key: u128, pt: u64) -> u64 {
    let rk = round_keys(key);
    let mut x = pt;
    for k in &rk[..31] {
        x = p_layer(s_layer(x ^ k));
    }
    x ^ rk[31]
}

#[cfg(test)]
mod tests {
    use super::*;
    const F80: u128 = (1 << 80) - 1;

    #[test]
    fn paper_vectors() {
        // PRESENT 논문 부록의 테스트 벡터
        assert_eq!(encrypt(0, 0), 0x5579C1387B228445);
        assert_eq!(encrypt(F80, 0), 0xE72C46C0F5945049);
        assert_eq!(encrypt(0, u64::MAX), 0xA112FFC72F68417B);
        assert_eq!(encrypt(F80, u64::MAX), 0x3333DCD3213210D2);
    }
}
