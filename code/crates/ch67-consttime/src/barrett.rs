//! 비밀 값 나눗셈 제거 (KyberSlash 교훈)
//! q = 3329 (ML-KEM) 로 나누는 연산을 곱셈+시프트로.

pub const Q: u32 = 3329;
/// M = ceil(2^32 / q)
pub const M: u64 = (1u64 << 32).div_ceil(Q as u64);

/// x / q (x < 2^16). 하드웨어 나눗셈 명령을 쓰지 않는다.
#[inline]
pub fn div_q(x: u32) -> u32 {
    ((x as u64 * M) >> 32) as u32
}

/// x mod q (x < 2^16).
#[inline]
pub fn mod_q(x: u32) -> u32 {
    x - div_q(x) * Q
}

/// ML-KEM Compress_1: round(2x/q) mod 2, x 는 [0, q).
/// 나쁜 예: 비밀 계수를 q 로 직접 나눈다.
pub fn compress1_div(x: u32) -> u32 {
    ((x << 1) + Q / 2) / Q & 1
}

/// 좋은 예: 같은 값을 곱셈과 시프트로 계산한다.
pub fn compress1_ct(x: u32) -> u32 {
    div_q((x << 1) + Q / 2) & 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_div() {
        for x in 0..(1u32 << 16) {
            assert_eq!(div_q(x), x / Q, "x = {x}");
            assert_eq!(mod_q(x), x % Q);
        }
    }

    #[test]
    fn compress_agrees() {
        for x in 0..Q {
            assert_eq!(compress1_ct(x), compress1_div(x));
        }
        // q/4 근처에서 0→1, 3q/4 근처에서 1→0
        assert_eq!(compress1_ct(0), 0);
        assert_eq!(compress1_ct(Q / 2), 1);
    }
}
