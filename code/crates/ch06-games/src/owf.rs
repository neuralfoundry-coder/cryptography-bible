//! 일방향함수 후보 f(x) = SHA-256(x) 의 앞 t 비트.
//! 역상 찾기 비용이 2^t 에 비례함을 실험한다.
use sha2::{Digest, Sha256};

pub fn f_trunc(x: u64, t: u32) -> u64 {
    let h = Sha256::digest(x.to_le_bytes());
    let v = u64::from_be_bytes(h[..8].try_into().unwrap());
    v >> (64 - t)
}

/// 전수 조사로 역상을 찾고 시도 횟수를 돌려준다.
pub fn invert(y: u64, t: u32, start: u64) -> (u64, u64) {
    let mut x = start;
    let mut tries = 0;
    loop {
        tries += 1;
        if f_trunc(x, t) == y {
            return (x, tries);
        }
        x = x.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_grows_like_2_to_t() {
        for t in [8u32, 12, 16] {
            let mut total = 0u64;
            let trials = 40;
            for s in 0..trials {
                let y = f_trunc(1_000_000 + s, t);
                let (x, n) = invert(y, t, s << 40);
                assert_eq!(f_trunc(x, t), y);
                total += n;
            }
            let mean = total as f64 / trials as f64;
            let r = mean / 2f64.powi(t as i32);
            assert!(r > 0.4 && r < 2.0, "t={t} r={r}");
        }
    }
}
