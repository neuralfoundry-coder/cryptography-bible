//! 선형 공격 (마쓰이 알고리즘 2): K5의 니블 2, 4 복구.
//! 근사식: U4[6]^U4[8]^U4[14]^U4[16]^P[5]^P[7]^P[8] = 0,
//! 편향 |1/32| (Heys).
use crate::spn::{encrypt, s_inv, Rng};

/// 왼쪽부터 i번째(1..16) 비트.
fn bit(x: u16, i: u32) -> u16 {
    (x >> (16 - i)) & 1
}

/// 각 후보의 |#(식=0) - N/2| 를 돌려준다.
pub fn attack(k: &[u16; 5], n: usize, rng: &mut Rng) -> [i64; 256] {
    let inv = s_inv();
    let mut cnt = [0i64; 256];
    let data: Vec<(u16, u16)> = (0..n)
        .map(|_| {
            let p = rng.next() as u16;
            (p, encrypt(k, p))
        })
        .collect();
    for g in 0..256u16 {
        let sub = (g >> 4) << 8 | (g & 0xF);
        for &(p, c) in &data {
            let v = c ^ sub;
            let u = (inv[(v >> 8 & 0xF) as usize] as u16) << 8
                | inv[(v & 0xF) as usize] as u16;
            let e = bit(u, 6)
                ^ bit(u, 8)
                ^ bit(u, 14)
                ^ bit(u, 16)
                ^ bit(p, 5)
                ^ bit(p, 7)
                ^ bit(p, 8);
            if e == 0 {
                cnt[g as usize] += 1;
            }
        }
        cnt[g as usize] = (cnt[g as usize] - n as i64 / 2).abs();
    }
    cnt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matsui_alg2_recovers_subkey() {
        let mut rng = Rng(0xC0FFEE);
        for _ in 0..3 {
            let k = rng.key();
            let truth = (k[4] >> 8 & 0xF) << 4 | (k[4] & 0xF);
            let c = attack(&k, 20000, &mut rng);
            let g = (0..256).max_by_key(|&g| c[g]).unwrap();
            assert_eq!(g as u16, truth);
        }
    }
}
