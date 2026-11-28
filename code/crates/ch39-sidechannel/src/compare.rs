//! 비상수시간 비교와 상수시간 비교
use subtle::ConstantTimeEq;

/// 나쁜 예: 첫 불일치에서 바로 빠져나온다.
pub fn leaky_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return false; // 여기서 시간이 샌다
        }
    }
    true
}

/// 손으로 쓴 상수시간 비교: 차이를 OR로 누적한다.
pub fn ct_eq_manual(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false; // 길이는 비밀이 아니라고 가정
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    // 분기 없이 0 여부를 판정
    let d = diff as u32;
    ((d.wrapping_sub(1) >> 8) & 1) == 1
}

/// 실전: subtle 크레이트의 Choice 를 쓴다.
pub fn ct_eq_subtle(a: &[u8], b: &[u8]) -> bool {
    a.ct_eq(b).into()
}
