//! 적분(Square) 공격: 3라운드 영합(zero-sum) 성질로 K5 전체 복구.
//! 한 니블만 16값을 모두 돌면 U4의 XOR 합이 0이 된다.
use crate::spn::{encrypt, perm, s_inv, subst, Rng, S};

/// 16개 평문 집합(니블 1이 전부, 나머지 상수)의 암호문.
pub fn chosen_set(k: &[u16; 5], rest: u16) -> [u16; 16] {
    core::array::from_fn(|v| encrypt(k, (v as u16) << 12 | rest & 0x0FFF))
}

/// 3라운드 뒤 U4 값의 XOR 합 (공격자는 모르는 중간값, 검증용).
pub fn u4_sum(k: &[u16; 5], rest: u16) -> u16 {
    (0..16u16).fold(0, |acc, v| {
        let mut x = v << 12 | rest & 0x0FFF;
        for key in &k[..3] {
            x = perm(subst(x ^ key, &S));
        }
        acc ^ x ^ k[3]
    })
}

/// 니블별로 K5 후보를 걸러 남은 값이 하나가 될 때까지 집합을 더 쓴다.
pub fn attack(k: &[u16; 5], rng: &mut Rng) -> (u16, usize) {
    let inv = s_inv();
    let mut alive = [[true; 16]; 4];
    let mut sets = 0;
    while alive.iter().any(|a| a.iter().filter(|&&b| b).count() > 1) {
        let cts = chosen_set(k, rng.next() as u16);
        sets += 1;
        for (nib, cand) in alive.iter_mut().enumerate() {
            let sh = 4 * nib;
            for (g, ok) in cand.iter_mut().enumerate() {
                let sum = cts.iter().fold(0u8, |a, &c| {
                    a ^ inv[((c >> sh) as usize & 0xF) ^ g]
                });
                *ok &= sum == 0;
            }
        }
    }
    let key = (0..4).fold(0u16, |acc, nib| {
        let g = alive[nib].iter().position(|&b| b).unwrap();
        acc | (g as u16) << (4 * nib)
    });
    (key, sets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_sum_holds_after_three_rounds() {
        let mut rng = Rng(42);
        for _ in 0..100 {
            let k = rng.key();
            assert_eq!(u4_sum(&k, rng.next() as u16), 0);
        }
    }

    #[test]
    fn recovers_full_k5() {
        let mut rng = Rng(7);
        for _ in 0..10 {
            let k = rng.key();
            let (got, sets) = attack(&k, &mut rng);
            assert_eq!(got, k[4]);
            assert!(sets < 20);
        }
    }
}
