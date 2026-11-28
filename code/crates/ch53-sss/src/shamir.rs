//! 샤미르 (t, n) 비밀 분산: 분산(split)과 복원(combine).
use crate::field::{add_mod, inv_mod, mul_mod, sub_mod, Q};
use crate::Rng;

/// 몫 하나: 평가점 x 와 값 y = f(x).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub x: u64,
    pub y: u64,
}

/// 호너 법으로 다항식 f(x) = c0 + c1 x + ... 를 계산.
pub fn eval(coeffs: &[u64], x: u64) -> u64 {
    coeffs
        .iter()
        .rev()
        .fold(0, |acc, &c| add_mod(mul_mod(acc, x, Q), c, Q))
}

/// 임의 계수의 t-1차 다항식을 만들어 몫 n개를 돌려준다.
/// 계수도 함께 돌려주어 VSS 에서 커밋에 쓴다.
pub fn split_with_poly(
    secret: u64,
    t: usize,
    n: usize,
    rng: &mut Rng,
) -> (Vec<Share>, Vec<u64>) {
    assert!(1 <= t && t <= n && secret < Q);
    let mut coeffs = vec![secret];
    for _ in 1..t {
        coeffs.push(rng.next_u64() % Q);
    }
    let shares = (1..=n as u64)
        .map(|x| Share {
            x,
            y: eval(&coeffs, x),
        })
        .collect();
    (shares, coeffs)
}

pub fn split(secret: u64, t: usize, n: usize, rng: &mut Rng) -> Vec<Share> {
    split_with_poly(secret, t, n, rng).0
}

/// 점 x 에서의 라그랑주 계수 λ_i(x).
pub fn lagrange_at(xs: &[u64], i: usize, x: u64) -> u64 {
    let mut num = 1;
    let mut den = 1;
    for (j, &xj) in xs.iter().enumerate() {
        if j != i {
            num = mul_mod(num, sub_mod(x, xj, Q), Q);
            den = mul_mod(den, sub_mod(xs[i], xj, Q), Q);
        }
    }
    mul_mod(num, inv_mod(den, Q), Q)
}

/// 몫들로 f(x) 를 보간한다. x = 0 이면 비밀이다.
pub fn interpolate(shares: &[Share], x: u64) -> u64 {
    let xs: Vec<u64> = shares.iter().map(|s| s.x).collect();
    for i in 0..xs.len() {
        for j in i + 1..xs.len() {
            assert!(xs[i] != xs[j], "평가점이 겹친다");
        }
    }
    shares.iter().enumerate().fold(0, |acc, (i, s)| {
        add_mod(acc, mul_mod(s.y, lagrange_at(&xs, i, x), Q), Q)
    })
}

pub fn combine(shares: &[Share]) -> u64 {
    interpolate(shares, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_t_shares_recover() {
        let mut rng = Rng(53);
        let s = 123_456_789;
        let sh = split(s, 3, 5, &mut rng);
        for a in 0..5 {
            for b in a + 1..5 {
                for c in b + 1..5 {
                    let sub = [sh[a], sh[b], sh[c]];
                    assert_eq!(combine(&sub), s);
                }
            }
        }
    }

    #[test]
    fn fewer_shares_look_random() {
        // t-1 개 몫으로 보간하면 (낮은 차수 다항식이 되어)
        // 대개 엉뚱한 값이 나온다.
        let mut rng = Rng(7);
        let s = 42;
        let sh = split(s, 3, 5, &mut rng);
        assert_ne!(combine(&sh[..2]), s);
    }

    #[test]
    fn textbook_example_mod_small() {
        // f(x) = 1234 + 166x + 94x^2, 교과서 예제
        let c = [1234, 166, 94];
        let sh: Vec<Share> = [1u64, 2, 3]
            .iter()
            .map(|&x| Share { x, y: eval(&c, x) })
            .collect();
        assert_eq!(sh[0].y, 1494);
        assert_eq!(sh[1].y, 1942);
        assert_eq!(sh[2].y, 2578);
        assert_eq!(combine(&sh), 1234);
    }

    #[test]
    fn shares_are_additively_homomorphic() {
        let mut rng = Rng(1);
        let a = split(1000, 3, 5, &mut rng);
        let b = split(2345, 3, 5, &mut rng);
        let sum: Vec<Share> = a
            .iter()
            .zip(&b)
            .map(|(p, q)| Share {
                x: p.x,
                y: add_mod(p.y, q.y, Q),
            })
            .collect();
        assert_eq!(combine(&sum[1..4]), 3345);
    }
}
