//! GF(2) 위 벡터·행렬 (원소는 0/1 u8)
pub type Vector = Vec<u8>;
pub type Matrix = Vec<Vec<u8>>;

/// 학습용 의사난수 (xorshift64). 암호용 아님.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// 행벡터 v 와 행렬 m 의 곱 v·m
pub fn vec_mul(v: &[u8], m: &Matrix) -> Vector {
    let cols = m[0].len();
    let mut out = vec![0u8; cols];
    for (i, &bit) in v.iter().enumerate() {
        if bit == 1 {
            for j in 0..cols {
                out[j] ^= m[i][j];
            }
        }
    }
    out
}

pub fn mat_mul(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter().map(|row| vec_mul(row, b)).collect()
}

pub fn xor(a: &[u8], b: &[u8]) -> Vector {
    a.iter().zip(b).map(|(x, y)| x ^ y).collect()
}

pub fn weight(v: &[u8]) -> usize {
    v.iter().filter(|&&b| b == 1).count()
}

pub fn identity(n: usize) -> Matrix {
    (0..n)
        .map(|i| (0..n).map(|j| (i == j) as u8).collect())
        .collect()
}

/// 가우스 소거로 역행렬. 특이 행렬이면 None.
pub fn inverse(m: &Matrix) -> Option<Matrix> {
    let n = m.len();
    let mut a = m.clone();
    let mut inv = identity(n);
    for c in 0..n {
        let p = (c..n).find(|&r| a[r][c] == 1)?;
        a.swap(c, p);
        inv.swap(c, p);
        for r in 0..n {
            if r != c && a[r][c] == 1 {
                let (ar, ir) = (a[c].clone(), inv[c].clone());
                a[r] = xor(&a[r], &ar);
                inv[r] = xor(&inv[r], &ir);
            }
        }
    }
    Some(inv)
}

/// 무작위 가역 n×n 행렬
pub fn random_invertible(n: usize, rng: &mut Rng) -> Matrix {
    loop {
        let m: Matrix = (0..n)
            .map(|_| (0..n).map(|_| (rng.next() & 1) as u8).collect())
            .collect();
        if inverse(&m).is_some() {
            return m;
        }
    }
}

/// 무작위 순열 (Fisher–Yates). perm[i] = i 번째 열이 갈 곳
pub fn random_perm(n: usize, rng: &mut Rng) -> Vec<usize> {
    let mut p: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        p.swap(i, rng.below(i + 1));
    }
    p
}

/// 순열을 행렬로: 행 i 의 perm[i] 열에 1
pub fn perm_matrix(p: &[usize]) -> Matrix {
    let n = p.len();
    (0..n)
        .map(|i| (0..n).map(|j| (p[i] == j) as u8).collect())
        .collect()
}

pub fn transpose(m: &Matrix) -> Matrix {
    (0..m[0].len())
        .map(|j| m.iter().map(|r| r[j]).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_roundtrip() {
        let mut rng = Rng(7);
        for _ in 0..20 {
            let m = random_invertible(6, &mut rng);
            let i = inverse(&m).unwrap();
            assert_eq!(mat_mul(&m, &i), identity(6));
        }
    }
}
