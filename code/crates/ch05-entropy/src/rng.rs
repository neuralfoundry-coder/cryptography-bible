//! 학습용 결정적 생성기와 OS 난수원.

/// SplitMix64: 빠르고 재현 가능하지만 암호용이 아니다.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// 실전: 운영체제의 CSPRNG에서 바이트를 받는다.
pub fn os_bytes(buf: &mut [u8]) {
    getrandom::fill(buf).expect("OS 난수원 실패");
}

/// 편향 없는 [0, n) 정수: 거절 표본추출.
pub fn uniform_below(n: u64) -> u64 {
    assert!(n > 0);
    // 2^64 를 n 으로 나눈 나머지 구간은 버린다.
    let zone = u64::MAX - (u64::MAX % n + 1) % n;
    loop {
        let mut b = [0u8; 8];
        os_bytes(&mut b);
        let x = u64::from_le_bytes(b);
        if x <= zone {
            return x % n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_below_in_range() {
        for n in [1u64, 2, 3, 10, 1000, u64::MAX] {
            for _ in 0..100 {
                assert!(uniform_below(n) < n);
            }
        }
    }

    #[test]
    fn os_bytes_not_all_zero() {
        let mut b = [0u8; 32];
        os_bytes(&mut b);
        assert_ne!(b, [0u8; 32]);
    }
}
