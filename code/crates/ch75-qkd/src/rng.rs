//! 재현 가능한 시뮬레이션용 xorshift64* 난수.
//! 암호용이 아니다(몬테카를로 전용).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// 공정한 동전 한 번.
    pub fn bit(&mut self) -> bool {
        self.next_u64() >> 63 == 1
    }
    /// [0, 1) 균등 실수.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}
