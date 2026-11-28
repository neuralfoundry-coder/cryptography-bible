//! 6장: 게임 기반 안전성 실험.
pub mod cpa;
pub mod owf;
pub mod prg;
pub mod ro;

/// 실험용 OS 난수.
pub fn rand_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("OS 난수원 실패");
    b
}

/// 동전 하나.
pub fn coin() -> bool {
    rand_bytes::<1>()[0] & 1 == 1
}

/// 이점 Adv = |2·Pr[승] - 1| 을 추정한다.
pub fn advantage(wins: u32, trials: u32) -> f64 {
    (2.0 * wins as f64 / trials as f64 - 1.0).abs()
}
