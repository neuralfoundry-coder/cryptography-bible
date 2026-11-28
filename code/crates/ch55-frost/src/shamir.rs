//! 샤미르 비밀 분산과 라그랑주 계수 (스칼라체 Z_l 위).
use curve25519_dalek::scalar::Scalar;
use rand::{CryptoRng, RngCore};

/// 계수 a_0..a_{t-1} 로 f(x) = a_0 + a_1 x + ... 를 계산한다.
pub fn eval(coeffs: &[Scalar], x: Scalar) -> Scalar {
    // 호너 방법: 높은 차수부터 곱하고 더한다.
    coeffs.iter().rev().fold(Scalar::ZERO, |acc, c| acc * x + c)
}

/// 비밀 s 를 (t, n) 으로 나눈다. 몫 i 는 f(i), i = 1..=n.
pub fn split<R: RngCore + CryptoRng>(
    s: Scalar,
    t: usize,
    n: u64,
    rng: &mut R,
) -> Vec<(u64, Scalar)> {
    let mut coeffs = vec![s];
    for _ in 1..t {
        coeffs.push(Scalar::random(rng));
    }
    (1..=n)
        .map(|i| (i, eval(&coeffs, Scalar::from(i))))
        .collect()
}

/// 참가자 집합 ids 에서 i 의 라그랑주 계수 lambda_i(0).
pub fn lagrange(i: u64, ids: &[u64]) -> Scalar {
    let xi = Scalar::from(i);
    let mut num = Scalar::ONE;
    let mut den = Scalar::ONE;
    for &j in ids.iter().filter(|&&j| j != i) {
        let xj = Scalar::from(j);
        num *= xj; // (0 - x_j) 의 부호는 분자·분모에서
        den *= xj - xi; // 함께 상쇄되도록 x_j/(x_j - x_i)
    }
    num * den.invert()
}

/// t 개 이상의 몫에서 f(0) 을 복원한다.
pub fn combine(shares: &[(u64, Scalar)]) -> Scalar {
    let ids: Vec<u64> = shares.iter().map(|s| s.0).collect();
    shares.iter().map(|&(i, y)| lagrange(i, &ids) * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::OsRng;

    #[test]
    fn any_t_shares_recover() {
        let s = Scalar::random(&mut OsRng);
        let sh = split(s, 3, 5, &mut OsRng);
        assert_eq!(combine(&sh[0..3]), s);
        assert_eq!(combine(&[sh[4], sh[1], sh[2]]), s);
        assert_eq!(combine(&sh), s); // n 개 전부도 된다
        assert_ne!(combine(&sh[0..2]), s); // t-1 개는 안 된다
    }
}
