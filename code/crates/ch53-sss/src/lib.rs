//! 53장: 샤미르 비밀 분산과 검증 가능 비밀 분산(VSS).
//! 학습용 구현이다. 실전에는 검증된 라이브러리를 쓴다.
pub mod feldman;
pub mod field;
pub mod pedersen;
pub mod shamir;

/// 학습용 결정적 난수기(SplitMix64). 실전에서는 OS 난수를 쓴다.
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
