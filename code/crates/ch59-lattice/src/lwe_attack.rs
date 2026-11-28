//! 오차가 없으면 LWE 는 연립일차방정식일 뿐이다.
//! 가우스 소거(mod q)로 비밀을 바로 복구한다.
use crate::regev::{modq, Q};

fn inv(a: i64) -> i64 {
    // 페르마: q 는 소수
    let (mut r, mut b, mut e) = (1i64, modq(a), Q - 2);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % Q;
        }
        b = b * b % Q;
        e >>= 1;
    }
    r
}

/// A (m x n, m >= n) 와 b = A s 에서 s 를 푼다. 실패 시 None.
pub fn solve(a: &[Vec<i64>], b: &[i64]) -> Option<Vec<i64>> {
    let n = a[0].len();
    let mut m: Vec<Vec<i64>> = a
        .iter()
        .zip(b)
        .map(|(r, &bi)| {
            let mut row = r.clone();
            row.push(bi);
            row
        })
        .collect();
    for col in 0..n {
        let p = (col..m.len()).find(|&i| modq(m[i][col]) != 0)?;
        m.swap(col, p);
        let iv = inv(m[col][col]);
        for x in m[col].iter_mut() {
            *x = modq(*x * iv);
        }
        for i in 0..m.len() {
            if i != col && m[i][col] != 0 {
                let f = m[i][col];
                let pivot = m[col].clone();
                for (x, y) in m[i].iter_mut().zip(&pivot) {
                    *x = modq(*x - f * y);
                }
            }
        }
    }
    Some((0..n).map(|i| m[i][n]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regev::{keygen, N};
    use crate::rng::Rng;

    #[test]
    fn no_error_means_broken() {
        let mut rng = Rng::new(1);
        let s: Vec<i64> =
            (0..N).map(|_| rng.below(Q as u64) as i64).collect();
        let a: Vec<Vec<i64>> = (0..N + 8)
            .map(|_| (0..N).map(|_| rng.below(Q as u64) as i64).collect())
            .collect();
        let b: Vec<i64> = a
            .iter()
            .map(|r| modq(r.iter().zip(&s).map(|(x, y)| x * y).sum()))
            .collect();
        assert_eq!(solve(&a, &b).unwrap(), s);
    }

    #[test]
    fn error_defeats_elimination() {
        // 같은 공격을 진짜 LWE 표본에 쓰면 엉뚱한 값이 나온다
        let mut rng = Rng::new(2);
        let (pk, sk) = keygen(&mut rng);
        let a: Vec<Vec<i64>> = pk.a.iter().map(|r| r.to_vec()).collect();
        let guess = solve(&a, &pk.b).unwrap();
        assert_ne!(guess, sk.s.to_vec());
    }
}
