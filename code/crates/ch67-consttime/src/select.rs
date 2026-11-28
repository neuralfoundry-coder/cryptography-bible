//! subtle 크레이트로 만드는 상수 시간 타입
use subtle::{
    Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater,
    CtOption,
};

/// 작은 체 원소 (mod P). 내부 값은 항상 P 미만.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fe(u32);

pub const P: u32 = 65_521; // 2^16 미만 최대 소수

impl Fe {
    pub fn new(x: u32) -> Self {
        Fe(reduce_once(x % P))
    }
    pub fn value(self) -> u32 {
        self.0
    }
    pub fn add(self, o: Fe) -> Fe {
        Fe(reduce_once(self.0 + o.0))
    }
    pub fn mul(self, o: Fe) -> Fe {
        // 데모 단순화를 위해 공개 상수 P 로 나머지를 쓴다.
        // 실전 코드는 몽고메리/바렛 축약을 쓴다(barrett.rs).
        Fe(((self.0 as u64 * o.0 as u64) % P as u64) as u32)
    }
}

/// x < 2P 를 [0, P) 로: 뺀 뒤 빌림 비트로 되돌린다.
fn reduce_once(x: u32) -> u32 {
    let (d, borrow) = x.overflowing_sub(P);
    let back = Choice::from(borrow as u8);
    u32::conditional_select(&d, &x, back)
}

impl ConditionallySelectable for Fe {
    fn conditional_select(a: &Self, b: &Self, c: Choice) -> Self {
        Fe(u32::conditional_select(&a.0, &b.0, c))
    }
}

impl ConstantTimeEq for Fe {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.0.ct_eq(&other.0)
    }
}

/// 몽고메리 사다리: 지수의 모든 비트에서 같은 연산을 한다.
pub fn ladder_pow(base: Fe, exp: u32) -> Fe {
    let mut r0 = Fe(1);
    let mut r1 = base;
    for i in (0..32).rev() {
        let bit = Choice::from(((exp >> i) & 1) as u8);
        Fe::conditional_swap(&mut r0, &mut r1, bit);
        r1 = r0.mul(r1);
        r0 = r0.mul(r0);
        Fe::conditional_swap(&mut r0, &mut r1, bit);
    }
    r0
}

/// 역원: 페르마 소정리 x^(P-2). 0 이면 None (CtOption).
pub fn invert(x: Fe) -> CtOption<Fe> {
    let inv = ladder_pow(x, P - 2);
    let nonzero = !x.ct_eq(&Fe(0));
    CtOption::new(inv, nonzero)
}

/// 상수 시간 최대값.
pub fn ct_max(a: u32, b: u32) -> u32 {
    u32::conditional_select(&b, &a, a.ct_gt(&b))
}

/// 태그 검증: 결과는 Choice 로 끝까지 들고 간다.
pub fn verify_tag(expected: &[u8; 16], got: &[u8; 16]) -> Choice {
    expected.ct_eq(got)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_pow(b: u32, e: u32) -> u32 {
        let mut r = 1u64;
        for _ in 0..e {
            r = r * b as u64 % P as u64;
        }
        r as u32
    }

    #[test]
    fn ladder_matches_naive() {
        for &(b, e) in &[(2, 0), (2, 10), (3, 1000), (65_520, 7)] {
            let got = ladder_pow(Fe::new(b), e).value();
            assert_eq!(got, naive_pow(b, e));
        }
    }

    #[test]
    fn inverse_and_ctoption() {
        let x = Fe::new(12_345);
        let inv = invert(x).unwrap();
        assert_eq!(x.mul(inv).value(), 1);
        assert!(bool::from(invert(Fe::new(0)).is_none()));
        let fallback = invert(Fe::new(0)).unwrap_or(Fe(0));
        assert_eq!(fallback.value(), 0);
    }

    #[test]
    fn select_and_max() {
        assert_eq!(ct_max(3, 9), 9);
        assert_eq!(ct_max(9, 3), 9);
        assert_eq!(Fe::new(P + 5).value(), 5);
        assert_eq!(Fe::new(P - 1).add(Fe::new(2)).value(), 1);
        let t = [7u8; 16];
        assert!(bool::from(verify_tag(&t, &t)));
        let mut u = t;
        u[15] ^= 1;
        assert!(!bool::from(verify_tag(&t, &u)));
    }
}
