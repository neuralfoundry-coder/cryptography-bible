//! 차분 테스트 대상: p = 2^61 - 1 위의 빠른 곱셈.
//! 메르센 소수라서 2^61 ≡ 1 을 이용해 나눗셈 없이
//! 줄인다. 참조 구현은 u128 의 % 연산이다.
pub const P: u64 = (1 << 61) - 1;

/// 참조(느리지만 자명하게 옳은) 구현.
pub fn mul_ref(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

/// 최적화 구현: 상위·하위 61비트를 더해 줄인다.
pub fn mul_fast(a: u64, b: u64) -> u64 {
    let x = a as u128 * b as u128;
    let lo = (x as u64) & P;
    let hi = (x >> 61) as u64;
    reduce(lo + hi)
}

fn reduce(s: u64) -> u64 {
    let s = (s & P) + (s >> 61);
    if s >= P {
        s - P
    } else {
        s
    }
}

/// 버그 있는 변형: 마지막 조건부 뺄셈을 빠뜨렸다.
/// 결과가 P 와 같아지는 드문 경우에만 틀린다.
pub fn mul_buggy(a: u64, b: u64) -> u64 {
    let x = a as u128 * b as u128;
    let lo = (x as u64) & P;
    let hi = (x >> 61) as u64;
    let s = lo + hi;
    (s & P) + (s >> 61)
}
