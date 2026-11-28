//! 차분 공격: 3라운드 특성으로 K5의 니블 2, 4를 복구한다.
use crate::spn::{encrypt, s_inv, Rng};

/// 입력 차분 0x0B00 -> U4 차분 0x0606, 확률 27/1024 (Heys).
pub const DP: u16 = 0x0B00;
pub const DU4: u16 = 0x0606;

/// 후보 부분키(니블2, 니블4) 8비트마다 개수를 센다.
pub fn attack(k: &[u16; 5], pairs: usize, rng: &mut Rng) -> [u32; 256] {
    let inv = s_inv();
    let mut count = [0u32; 256];
    for _ in 0..pairs {
        let p = rng.next() as u16;
        let (c1, c2) = (encrypt(k, p), encrypt(k, p ^ DP));
        // 거르기: 니블 1, 3의 암호문 차분은 0이어야 한다
        if (c1 ^ c2) & 0xF0F0 != 0 {
            continue;
        }
        for g in 0..256u16 {
            let sub = (g >> 4) << 8 | (g & 0xF);
            let (v1, v2) = (c1 ^ sub, c2 ^ sub);
            let n2 = inv[(v1 >> 8 & 0xF) as usize]
                ^ inv[(v2 >> 8 & 0xF) as usize];
            let n4 = inv[(v1 & 0xF) as usize] ^ inv[(v2 & 0xF) as usize];
            if (n2 as u16) << 8 | n4 as u16 == DU4 {
                count[g as usize] += 1;
            }
        }
    }
    count
}

pub fn best(count: &[u32; 256]) -> u8 {
    (0..256).max_by_key(|&g| count[g]).unwrap() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_k5_nibbles_2_and_4() {
        let mut rng = Rng(0x2026_1128);
        for _ in 0..5 {
            let k = rng.key();
            let truth = ((k[4] >> 8 & 0xF) << 4 | (k[4] & 0xF)) as u8;
            let c = attack(&k, 5000, &mut rng);
            assert_eq!(best(&c), truth);
        }
    }
}
