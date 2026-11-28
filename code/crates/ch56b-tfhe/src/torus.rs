//! 토러스 T = R/Z 를 u32 로 표현한다: x 는 x / 2^32 를 뜻한다.
//! 덧셈·정수배는 wrapping 연산이 곧 mod 1 연산이다.
use rand::Rng;

pub type Torus = u32;

/// 표준편차 sigma(토러스 단위, 예: 2^-20)의 이산 가우스 잡음.
pub fn gaussian<R: Rng>(rng: &mut R, sigma: f64) -> Torus {
    // Box–Muller 변환
    let u1: f64 = rng.gen_range(f64::MIN_POSITIVE..1.0);
    let u2: f64 = rng.gen();
    let z =
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    let x = (z * sigma * 4294967296.0).round() as i64;
    x as Torus
}

/// 메시지 m (0 <= m < p) 을 패딩 비트 1개와 함께 부호화:
/// m * 2^32 / (2p). 위상의 최상위 비트는 0 으로 남는다.
pub fn encode(m: u64, p: u64) -> Torus {
    let delta = (1u64 << 32) / (2 * p);
    (m * delta) as Torus
}

/// 가장 가까운 칸으로 반올림해 메시지를 되찾는다.
pub fn decode(x: Torus, p: u64) -> u64 {
    let slots = 2 * p; // 패딩 포함 칸 수
    let v = ((x as u64) * slots + (1u64 << 31)) >> 32;
    v % slots
}

/// 토러스 원소를 부호 있는 정수 오차로 본다.
pub fn signed(x: Torus) -> i64 {
    x as i32 as i64
}
