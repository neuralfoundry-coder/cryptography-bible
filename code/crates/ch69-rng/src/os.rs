//! OS 엔트로피: getrandom(2) / getentropy / BCryptGenRandom.
use getrandom::getrandom;

/// 커널 CSPRNG에서 32바이트 시드를 얻는다.
pub fn os_seed() -> [u8; 32] {
    let mut seed = [0u8; 32];
    // 실패는 드물지만 무시하면 안 된다: 0 시드로 진행 금지.
    getrandom(&mut seed).expect("OS RNG 실패");
    seed
}

/// 거부 표본추출로 [0, n) 균등 정수를 만든다.
pub fn uniform_below(n: u32) -> u32 {
    assert!(n > 0);
    // 2^32 를 n 으로 나눈 나머지만큼 아래쪽을 버린다.
    let zone = u32::MAX - (u32::MAX % n + 1) % n;
    loop {
        let mut b = [0u8; 4];
        getrandom(&mut b).expect("OS RNG 실패");
        let x = u32::from_le_bytes(b);
        if x <= zone {
            return x % n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_differ() {
        assert_ne!(os_seed(), os_seed());
    }

    #[test]
    fn uniform_in_range() {
        for n in [1, 2, 3, 6, 1000] {
            for _ in 0..200 {
                assert!(uniform_below(n) < n);
            }
        }
    }
}
