//! 재현 가능한 실험용 의사난수(SplitMix64). 암호용 아님!

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// [0, n) 균일 (작은 n 에서 편향은 무시할 만함)
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// [-b, b] 균일 정수 — 장난감 오차 분포
    pub fn small(&mut self, b: i64) -> i64 {
        self.below((2 * b + 1) as u64) as i64 - b
    }
}
