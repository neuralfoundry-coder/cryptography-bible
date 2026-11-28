//! 의사난수 생성기 구별 게임과 리덕션.
use crate::{coin, rand_bytes};
use sha2::{Digest, Sha256};

/// 나쁜 PRG: 선형 합동 생성기(LCG) 32비트 출력.
pub fn lcg_prg(seed: u32, n: usize) -> Vec<u32> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x
        })
        .collect()
}

/// 좋은 PRG 후보: SHA-256 카운터 모드.
pub fn sha_prg(seed: &[u8; 32], n: usize) -> Vec<u32> {
    (0..n)
        .map(|i| {
            let h = Sha256::new()
                .chain_update(seed)
                .chain_update((i as u64).to_le_bytes())
                .finalize();
            u32::from_le_bytes([h[0], h[1], h[2], h[3]])
        })
        .collect()
}

/// LCG 구별자: 점화식을 따르면 "PRG" 라고 답한다.
pub fn lcg_distinguisher(w: &[u32]) -> bool {
    w.windows(2).all(|p| {
        p[1] == p[0].wrapping_mul(1_664_525).wrapping_add(1_013_904_223)
    })
}

fn true_random(n: usize) -> Vec<u32> {
    (0..n).map(|_| u32::from_le_bytes(rand_bytes())).collect()
}

/// PRG 게임 한 판: b=1 이면 PRG 출력, b=0 이면 진짜 난수.
pub fn prg_round<F, D>(prg: F, dist: D) -> bool
where
    F: Fn() -> Vec<u32>,
    D: Fn(&[u32]) -> bool,
{
    let b = coin();
    let w = if b { prg() } else { true_random(4) };
    dist(&w) == b
}

/// 리덕션: 스트림 암호 c = m ⊕ G(s) 를 깨는 적 A 로
/// PRG 구별자 D 를 만든다(A 는 m0=0 암호문만 본다).
pub fn stream_attacker(c: &[u32]) -> bool {
    // m0 = 0 이면 c = G(s) 그대로다.
    !lcg_distinguisher(c) // true = "m1 을 암호화했다"
}

pub fn reduction_distinguisher(w: &[u32]) -> bool {
    // D 는 m0 = 0 을 w 로 "암호화"해 A 에게 건넨다.
    let c: Vec<u32> = w.iter().map(|x| x ^ 0).collect();
    // A 가 m0 라고 답하면 D 는 "PRG" 라고 답한다.
    !stream_attacker(&c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advantage;

    fn run<F, D>(prg: F, dist: D) -> f64
    where
        F: Fn() -> Vec<u32> + Copy,
        D: Fn(&[u32]) -> bool + Copy,
    {
        let n = 2000;
        let w = (0..n).filter(|_| prg_round(prg, dist)).count();
        advantage(w as u32, n)
    }

    #[test]
    fn lcg_is_broken() {
        let g = || lcg_prg(u32::from_le_bytes(rand_bytes()), 4);
        assert!(run(g, lcg_distinguisher) > 0.99);
        // 리덕션을 거친 구별자도 같은 이점을 가진다.
        assert!(run(g, reduction_distinguisher) > 0.99);
    }

    #[test]
    fn sha_prg_resists_lcg_test() {
        let g = || sha_prg(&rand_bytes(), 4);
        assert!(run(g, lcg_distinguisher) < 0.1);
    }
}
