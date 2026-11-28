//! 비밀 인덱스 테이블 조회: 직접 조회 대 전체 훑기
use subtle::{ConditionallySelectable, ConstantTimeEq};

/// AES S-box 앞 16개 (FIPS 197) — 데모용 작은 표.
pub const SBOX16: [u8; 16] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b,
    0xfe, 0xd7, 0xab, 0x76,
];

/// 나쁜 예: 주소가 비밀에 의존 → 캐시 라인이 샌다.
pub fn lookup_leaky(table: &[u8], secret: usize) -> u8 {
    table[secret]
}

/// 좋은 예: 모든 원소를 읽고 마스크로 하나만 남긴다.
pub fn lookup_ct(table: &[u8], secret: usize) -> u8 {
    let mut out = 0u8;
    for (i, &v) in table.iter().enumerate() {
        let hit = (i as u64).ct_eq(&(secret as u64));
        out.conditional_assign(&v, hit);
    }
    out
}

/// 여러 바이트짜리 항목(예: 미리 계산한 점) 조회.
pub fn lookup_ct_entry<const N: usize>(
    table: &[[u8; N]],
    secret: usize,
) -> [u8; N] {
    let mut out = [0u8; N];
    for (i, entry) in table.iter().enumerate() {
        let hit = (i as u64).ct_eq(&(secret as u64));
        for k in 0..N {
            out[k].conditional_assign(&entry[k], hit);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct_lookup_equals_direct() {
        for s in 0..16 {
            assert_eq!(lookup_ct(&SBOX16, s), lookup_leaky(&SBOX16, s));
        }
        // 범위 밖 인덱스는 0 (패닉 없음, 분기 없음)
        assert_eq!(lookup_ct(&SBOX16, 99), 0);
    }

    #[test]
    fn entry_lookup() {
        let t = [[1u8, 2, 3], [4, 5, 6], [7, 8, 9]];
        assert_eq!(lookup_ct_entry(&t, 1), [4, 5, 6]);
        assert_eq!(lookup_ct_entry(&t, 2), [7, 8, 9]);
    }
}
