//! 장난감 슈노르 군: 안전 소수 p = 2q + 1 의
//! 위수 q 부분군(이차잉여군). 63비트라 안전하지 않다.

/// p = 2q + 1 (둘 다 소수)
pub const P: u64 = 9_223_372_036_854_771_239;
/// 부분군의 위수 q
pub const Q: u64 = 4_611_686_018_427_385_619;
/// 생성원 g = 2^2 (이차잉여이므로 위수 q)
pub const G: u64 = 4;

/// 법 m 곱셈 (u128 로 넘침 방지)
pub fn mulm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// 법 m 덧셈
pub fn addm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 + b as u128) % m as u128) as u64
}

/// 법 m 뺄셈
pub fn subm(a: u64, b: u64, m: u64) -> u64 {
    addm(a % m, m - b % m, m)
}

/// 제곱-곱셈 거듭제곱 a^e mod m
pub fn powm(mut a: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    a %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, a, m);
        }
        a = mulm(a, a, m);
        e >>= 1;
    }
    r
}

/// 소수 법 역원 (페르마)
pub fn invm(a: u64, m: u64) -> u64 {
    powm(a, m - 2, m)
}

/// 군 원소인지: 0 < y < p 이고 y^q = 1
pub fn is_element(y: u64) -> bool {
    y > 0 && y < P && powm(y, Q, P) == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_has_order_q() {
        assert_ne!(G, 1);
        assert_eq!(powm(G, Q, P), 1);
        assert_eq!(P, 2 * Q + 1);
    }

    #[test]
    fn inverse_works() {
        let a = 123_456_789;
        assert_eq!(mulm(a, invm(a, Q), Q), 1);
    }
}
