//! 통계적 편향 측정 (Mantin-Shamir 둘째 바이트)
use crate::rc4::Rc4;

/// 간단한 xorshift 로 무작위 키를 만든다(재현 가능).
fn xorshift(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

/// 무작위 16바이트 키 `trials`개에서 위치 `pos`(1부터)의
/// 출력 바이트가 0 인 비율을 잰다.
pub fn zero_rate(pos: usize, trials: u32, seed: u64) -> f64 {
    let mut x = seed | 1;
    let mut hits = 0u32;
    for _ in 0..trials {
        let mut key = [0u8; 16];
        for c in key.chunks_mut(8) {
            c.copy_from_slice(&xorshift(&mut x).to_le_bytes());
        }
        let mut r = Rc4::new(&key);
        r.drop(pos - 1);
        if r.next_byte() == 0 {
            hits += 1;
        }
    }
    hits as f64 / trials as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_byte_is_biased_to_zero() {
        let n = 200_000;
        let p2 = zero_rate(2, n, 42);
        let p3 = zero_rate(3, n, 43);
        // 이론값: 2/256 = 0.0078, 균일 1/256 = 0.0039
        assert!(p2 > 0.0065, "p2 = {p2}");
        assert!(p3 < 0.0050, "p3 = {p3}");
    }
}
