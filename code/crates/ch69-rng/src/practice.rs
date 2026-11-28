//! 실전: rand / rand_chacha 사용법.
use rand::rngs::OsRng;
use rand::{Rng, RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;

/// 비밀 키는 OsRng 에서 직접 뽑는다.
pub fn new_key() -> [u8; 32] {
    let mut k = [0u8; 32];
    OsRng.fill_bytes(&mut k);
    k
}

/// 재현 가능한 시뮬레이션용: 고정 시드 ChaCha20.
pub fn reproducible(seed: [u8; 32], n: usize) -> Vec<u32> {
    let mut rng = ChaCha20Rng::from_seed(seed);
    (0..n).map(|_| rng.gen()).collect()
}

/// OS 시드로 초기화한 고속 CSPRNG.
pub fn fast_csprng() -> ChaCha20Rng {
    ChaCha20Rng::from_rng(OsRng).expect("OS RNG 실패")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let s = [7u8; 32];
        assert_eq!(reproducible(s, 8), reproducible(s, 8));
    }

    #[test]
    fn chacha20_zero_seed_kat() {
        // 키 0, 논스 0, 카운터 0 의 ChaCha20 키스트림
        // (RFC 7539 부록 A.1 테스트 벡터 #1) 첫 8바이트.
        let mut rng = ChaCha20Rng::from_seed([0u8; 32]);
        let mut b = [0u8; 8];
        rng.fill_bytes(&mut b);
        assert_eq!(hex::encode(b), "76b8e0ada0f13d90");
    }

    #[test]
    fn keys_unique() {
        assert_ne!(new_key(), new_key());
        let mut r = fast_csprng();
        let _: u64 = r.gen();
    }
}
