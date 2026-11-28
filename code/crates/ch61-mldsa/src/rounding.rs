//! FIPS 204 의 반올림·힌트 함수 (알고리즘 35–40).
pub const Q: i32 = 8_380_417;
pub const D: u32 = 13;
/// ML-DSA-65/87 의 γ2
pub const GAMMA2: i32 = (Q - 1) / 32;

/// r = r1·2^d + r0, r0 ∈ (-2^(d-1), 2^(d-1)]
pub fn power2round(r: i32) -> (i32, i32) {
    let r = r.rem_euclid(Q);
    let r1 = (r + (1 << (D - 1)) - 1) >> D;
    (r1, r - (r1 << D))
}

/// 대칭 나머지 a mod± m ∈ (-m/2, m/2]
fn mod_pm(a: i32, m: i32) -> i32 {
    let r = a.rem_euclid(m);
    if r > m / 2 {
        r - m
    } else {
        r
    }
}

/// r = r1·2γ2 + r0. 경계 r - r0 = q-1 은 특별 처리.
pub fn decompose(r: i32, g2: i32) -> (i32, i32) {
    let r = r.rem_euclid(Q);
    let r0 = mod_pm(r, 2 * g2);
    if r - r0 == Q - 1 {
        (0, r0 - 1)
    } else {
        ((r - r0) / (2 * g2), r0)
    }
}

pub fn high_bits(r: i32, g2: i32) -> i32 {
    decompose(r, g2).0
}

pub fn low_bits(r: i32, g2: i32) -> i32 {
    decompose(r, g2).1
}

/// z 를 더하면 상위 비트가 바뀌는가?
pub fn make_hint(z: i32, r: i32, g2: i32) -> bool {
    high_bits(r, g2) != high_bits(r + z, g2)
}

/// 힌트로 r+z 의 상위 비트를 복원한다.
pub fn use_hint(h: bool, r: i32, g2: i32) -> i32 {
    let m = (Q - 1) / (2 * g2);
    let (r1, r0) = decompose(r, g2);
    match (h, r0 > 0) {
        (true, true) => (r1 + 1).rem_euclid(m),
        (true, false) => (r1 - 1).rem_euclid(m),
        _ => r1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toy::Rng;

    #[test]
    fn power2round_recombines() {
        let mut rng = Rng::new(5);
        for _ in 0..10000 {
            let r = (rng.next() % Q as u64) as i32;
            let (r1, r0) = power2round(r);
            assert_eq!((r1 << D) + r0, r);
            assert!(r0 > -(1 << 12) && r0 <= 1 << 12);
        }
    }

    #[test]
    fn decompose_edge() {
        // q-1 은 r1 = 0, r0 = -1 로 접힌다.
        assert_eq!(decompose(Q - 1, GAMMA2), (0, -1));
        let (r1, r0) = decompose(GAMMA2 + 1, GAMMA2);
        assert_eq!((r1, r0), (1, 1 - GAMMA2));
    }

    #[test]
    fn hint_recovers_high_bits() {
        let g44 = (Q - 1) / 88;
        let mut rng = Rng::new(11);
        for g2 in [GAMMA2, g44] {
            for _ in 0..20000 {
                let r = (rng.next() % Q as u64) as i32;
                let z = rng.range(g2 as i64) as i32;
                let h = make_hint(z, r, g2);
                let want = high_bits(r + z, g2);
                assert_eq!(use_hint(h, r, g2), want);
            }
        }
    }
}
