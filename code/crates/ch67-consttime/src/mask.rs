//! 마스크 기반 상수 시간 기본 연산 (학습용 직접 구현)
use core::hint::black_box;

/// 비트 b(0 또는 1)를 0x0000_0000 또는 0xFFFF_FFFF 로.
#[inline]
pub fn mask_from_bit(b: u32) -> u32 {
    // 최적화기가 b 의 범위를 추론하지 못하게 장벽을 둔다.
    black_box(b & 1).wrapping_neg()
}

/// x == 0 이면 1, 아니면 0 (분기 없음).
#[inline]
pub fn is_zero(x: u32) -> u32 {
    // x != 0 이면 x | -x 의 최상위 비트가 1 이다.
    let nz = (x | x.wrapping_neg()) >> 31;
    nz ^ 1
}

/// a == b 이면 1.
#[inline]
pub fn ct_eq_u32(a: u32, b: u32) -> u32 {
    is_zero(a ^ b)
}

/// a < b 이면 1 (부호 없는 비교, 빌림 비트 이용).
#[inline]
pub fn ct_lt_u32(a: u32, b: u32) -> u32 {
    // 64비트로 넓혀 뺄셈의 빌림을 최상위로 끌어낸다.
    let d = (a as u64).wrapping_sub(b as u64);
    (d >> 63) as u32
}

/// choice=1 이면 a, 0 이면 b.
#[inline]
pub fn ct_select_u32(a: u32, b: u32, choice: u32) -> u32 {
    let m = mask_from_bit(choice);
    b ^ (m & (a ^ b))
}

/// 두 바이트열이 같으면 1. 길이는 공개 정보로 본다.
pub fn ct_eq_bytes(a: &[u8], b: &[u8]) -> u32 {
    if a.len() != b.len() {
        return 0;
    }
    let mut acc: u8 = 0;
    for (x, y) in a.iter().zip(b) {
        acc |= x ^ y;
    }
    is_zero(black_box(acc) as u32)
}

/// 나쁜 예: 첫 불일치에서 바로 반환한다.
pub fn leaky_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prims_match_reference() {
        let vals = [0u32, 1, 2, 7, 0x7fff_ffff, 0x8000_0000, u32::MAX];
        for &a in &vals {
            assert_eq!(is_zero(a), (a == 0) as u32);
            for &b in &vals {
                assert_eq!(ct_eq_u32(a, b), (a == b) as u32);
                assert_eq!(ct_lt_u32(a, b), (a < b) as u32);
                assert_eq!(ct_select_u32(a, b, 1), a);
                assert_eq!(ct_select_u32(a, b, 0), b);
            }
        }
    }

    #[test]
    fn bytes_eq() {
        assert_eq!(ct_eq_bytes(b"tag-0001", b"tag-0001"), 1);
        assert_eq!(ct_eq_bytes(b"tag-0001", b"tag-0002"), 0);
        assert_eq!(ct_eq_bytes(b"short", b"longer"), 0);
        assert!(!leaky_eq_bytes(b"ab", b"ac"));
    }
}
