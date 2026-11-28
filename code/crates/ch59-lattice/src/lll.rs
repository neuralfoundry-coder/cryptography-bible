//! 교과서 LLL (델타 = 3/4). 정수 기저, 부동소수 그람–슈미트.
//! 작은 차원 학습용. 실전은 fplll 같은 라이브러리를 쓴다.

pub type Basis = Vec<Vec<i64>>;

fn dot_f(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 그람–슈미트: (b*, mu) 를 돌려준다.
pub fn gram_schmidt(b: &Basis) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let n = b.len();
    let mut bs: Vec<Vec<f64>> = Vec::with_capacity(n);
    let mut mu = vec![vec![0.0; n]; n];
    for i in 0..n {
        let mut v: Vec<f64> = b[i].iter().map(|&x| x as f64).collect();
        let bi: Vec<f64> = v.clone();
        for j in 0..i {
            mu[i][j] = dot_f(&bi, &bs[j]) / dot_f(&bs[j], &bs[j]);
            for (vk, bk) in v.iter_mut().zip(&bs[j]) {
                *vk -= mu[i][j] * bk;
            }
        }
        bs.push(v);
    }
    (bs, mu)
}

pub fn lll(mut b: Basis, delta: f64) -> Basis {
    let n = b.len();
    let mut k = 1;
    while k < n {
        // 1) 크기 축소: b_k 에서 b_j 의 정수배를 뺀다
        for j in (0..k).rev() {
            let (_, mu) = gram_schmidt(&b);
            let r = mu[k][j].round() as i64;
            if r != 0 {
                let bj = b[j].clone();
                for (x, y) in b[k].iter_mut().zip(&bj) {
                    *x -= r * y;
                }
            }
        }
        // 2) 로바스 조건 검사
        let (bs, mu) = gram_schmidt(&b);
        let lhs = dot_f(&bs[k], &bs[k]);
        let rhs =
            (delta - mu[k][k - 1].powi(2)) * dot_f(&bs[k - 1], &bs[k - 1]);
        if lhs >= rhs {
            k += 1;
        } else {
            b.swap(k, k - 1);
            k = (k - 1).max(1);
        }
    }
    b
}

pub fn norm2(v: &[i64]) -> i64 {
    v.iter().map(|x| x * x).sum()
}

/// 정수 행렬식 (작은 차원, 베어리스 소거)
pub fn det(b: &Basis) -> i128 {
    let n = b.len();
    let mut m: Vec<Vec<i128>> = b
        .iter()
        .map(|r| r.iter().map(|&x| x as i128).collect())
        .collect();
    let mut sign = 1i128;
    let mut prev = 1i128;
    for k in 0..n {
        if m[k][k] == 0 {
            match (k + 1..n).find(|&i| m[i][k] != 0) {
                Some(i) => {
                    m.swap(i, k);
                    sign = -sign;
                }
                None => return 0,
            }
        }
        for i in k + 1..n {
            for j in k + 1..n {
                m[i][j] = (m[i][j] * m[k][k] - m[i][k] * m[k][j]) / prev;
            }
        }
        prev = m[k][k];
    }
    sign * m[n - 1][n - 1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn check_reduced(b: &Basis, delta: f64) {
        let (bs, mu) = gram_schmidt(b);
        for i in 1..b.len() {
            for j in 0..i {
                assert!(mu[i][j].abs() <= 0.5 + 1e-9, "크기 축소");
            }
            let l = dot_f(&bs[i], &bs[i]);
            let r = (delta - mu[i][i - 1].powi(2))
                * dot_f(&bs[i - 1], &bs[i - 1]);
            assert!(l >= r - 1e-6, "로바스 조건");
        }
    }

    #[test]
    fn classic_3d_example() {
        let b = vec![vec![1, 1, 1], vec![-1, 0, 2], vec![3, 5, 6]];
        let r = lll(b.clone(), 0.75);
        check_reduced(&r, 0.75);
        assert_eq!(det(&b).abs(), det(&r).abs());
        assert_eq!(norm2(&r[0]), 1); // (0, 1, 0) 또는 부호 반대
    }

    #[test]
    fn hidden_short_basis_recovered() {
        // 짧은 기저 G 를 무작위 유니모듈러 U 로 섞은 B = U G 를
        // LLL 이 다시 짧게 만드는지 본다.
        let n = 6;
        let mut rng = Rng::new(59);
        let mut g: Basis = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| if i == j { 5 } else { rng.small(1) })
                    .collect()
            })
            .collect();
        for _ in 0..40 {
            let i = rng.below(n as u64) as usize;
            let j = rng.below(n as u64) as usize;
            if i != j {
                let c = rng.small(3);
                let gj = g[j].clone();
                for (x, y) in g[i].iter_mut().zip(&gj) {
                    *x += c * y;
                }
            }
        }
        let long = g.iter().map(|v| norm2(v)).max().unwrap();
        let r = lll(g.clone(), 0.99);
        check_reduced(&r, 0.99);
        assert_eq!(det(&g).abs(), det(&r).abs());
        let short = r.iter().map(|v| norm2(v)).max().unwrap();
        assert!(short * 10 < long, "{short} vs {long}");
        assert!(norm2(&r[0]) <= 30);
    }
}
