//! 작은 소수체 GF(31) 와 선형계 풀이
pub const Q: u32 = 31;

pub fn add(a: u32, b: u32) -> u32 {
    (a + b) % Q
}
pub fn sub(a: u32, b: u32) -> u32 {
    (a + Q - b) % Q
}
pub fn mul(a: u32, b: u32) -> u32 {
    a * b % Q
}
/// 페르마 소정리: a^(q-2)
pub fn inv(a: u32) -> u32 {
    assert!(a != 0);
    (0..Q - 2).fold(1, |acc, _| mul(acc, a))
}

/// A·x = b 를 가우스 소거로 푼다. 해가 유일하지 않으면 None.
pub fn solve(mut a: Vec<Vec<u32>>, mut b: Vec<u32>) -> Option<Vec<u32>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).find(|&r| a[r][c] != 0)?;
        a.swap(c, p);
        b.swap(c, p);
        let iv = inv(a[c][c]);
        for j in 0..n {
            a[c][j] = mul(a[c][j], iv);
        }
        b[c] = mul(b[c], iv);
        for r in 0..n {
            let f = a[r][c];
            if r != c && f != 0 {
                for j in 0..n {
                    a[r][j] = sub(a[r][j], mul(f, a[c][j]));
                }
                b[r] = sub(b[r], mul(f, b[c]));
            }
        }
    }
    Some(b)
}

/// 정사각 행렬의 역 (열마다 solve)
pub fn inverse(m: &[Vec<u32>]) -> Option<Vec<Vec<u32>>> {
    let n = m.len();
    let mut cols = Vec::new();
    for j in 0..n {
        let e = (0..n).map(|i| (i == j) as u32).collect();
        cols.push(solve(m.to_vec(), e)?);
    }
    Some(
        (0..n)
            .map(|i| (0..n).map(|j| cols[j][i]).collect())
            .collect(),
    )
}

pub fn mat_vec(m: &[Vec<u32>], x: &[u32]) -> Vec<u32> {
    m.iter()
        .map(|r| r.iter().zip(x).fold(0, |s, (&a, &b)| add(s, mul(a, b))))
        .collect()
}
