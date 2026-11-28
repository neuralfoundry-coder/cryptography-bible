//! 폴라드 로 이산로그 (Pollard, 1978) + 플로이드 순환 탐지
use crate::arith::{inv_mod, mul_mod, pow_mod};

/// 걸음 상태: x = g^a · h^b
#[derive(Clone, Copy, PartialEq, Debug)]
struct State {
    x: u64,
    a: u64,
    b: u64,
}

/// 세 갈래 분할 걸음 함수
fn step(s: State, g: u64, h: u64, p: u64, n: u64) -> State {
    match s.x % 3 {
        0 => State {
            x: mul_mod(s.x, s.x, p),
            a: s.a * 2 % n,
            b: s.b * 2 % n,
        },
        1 => State {
            x: mul_mod(s.x, h, p),
            a: s.a,
            b: (s.b + 1) % n,
        },
        _ => State {
            x: mul_mod(s.x, g, p),
            a: (s.a + 1) % n,
            b: s.b,
        },
    }
}

/// 위수가 소수 n 인 g 에 대해 log_g h 를 구한다.
/// 반환: (x, 걸음 수)
pub fn rho(g: u64, h: u64, n: u64, p: u64) -> Option<(u64, u64)> {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut steps = 0;
    for _ in 0..20 {
        // 무작위 출발점 g^a0 · h^b0
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let (a0, b0) = (seed % n, (seed >> 32) % n);
        let x0 = mul_mod(pow_mod(g, a0, p), pow_mod(h, b0, p), p);
        let mut t = State {
            x: x0,
            a: a0,
            b: b0,
        };
        let mut r = t;
        loop {
            t = step(t, g, h, p, n);
            r = step(step(r, g, h, p, n), g, h, p, n);
            steps += 1;
            if t.x == r.x {
                break;
            }
        }
        // g^at h^bt = g^ar h^br → x(bt - br) = ar - at
        let db = (t.b + n - r.b) % n;
        if db == 0 {
            continue; // 쓸모없는 충돌: 다시 출발
        }
        let da = (r.a + n - t.a) % n;
        let x = mul_mod(da, inv_mod(db, n)?, n);
        if pow_mod(g, x, p) == h {
            return Some((x, steps));
        }
    }
    None
}
