//! 54장: 다자간 계산(MPC) 학습용 구현.
//! - garble: 야오 가블드 회로 (point-and-permute)
//! - ot: 단순 OT (Chou–Orlandi 형태, 작은 군)
//! - millionaire: 가블드 비교 회로 + OT 로 백만장자 문제
//! - beaver: 가법 비밀 분산과 비버 삼중쌍 곱셈
pub mod beaver;
pub mod garble;
pub mod millionaire;
pub mod ot;

/// 학습용 결정적 난수기(SplitMix64).
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn label(&mut self) -> [u8; 16] {
        let mut l = [0u8; 16];
        l[..8].copy_from_slice(&self.next_u64().to_le_bytes());
        l[8..].copy_from_slice(&self.next_u64().to_le_bytes());
        l
    }
}
