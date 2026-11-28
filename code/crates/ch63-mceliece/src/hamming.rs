//! 해밍 [7,4,3] 부호: 1비트 오류 정정
use crate::gf2::{transpose, vec_mul, Matrix, Vector};

/// 체계적 생성 행렬 G = [I4 | A]
pub fn generator() -> Matrix {
    let a = [[1, 1, 0], [1, 0, 1], [0, 1, 1], [1, 1, 1]];
    (0..4)
        .map(|i| {
            let mut row: Vector = (0..4).map(|j| (i == j) as u8).collect();
            row.extend(a[i].iter().map(|&x| x as u8));
            row
        })
        .collect()
}

/// 검사 행렬 H = [A^T | I3], G·H^T = 0
pub fn parity_check() -> Matrix {
    let g = generator();
    let at: Matrix =
        transpose(&g.iter().map(|r| r[4..].to_vec()).collect());
    at.into_iter()
        .enumerate()
        .map(|(i, mut row)| {
            row.extend((0..3).map(|j| (i == j) as u8));
            row
        })
        .collect()
}

pub fn encode(m: &[u8]) -> Vector {
    vec_mul(m, &generator())
}

/// 신드롬 s = H·y^T
pub fn syndrome(y: &[u8]) -> Vector {
    vec_mul(y, &transpose(&parity_check()))
}

/// 신드롬이 H 의 j 번째 열과 같으면 j 번째 비트를 뒤집는다
pub fn decode(y: &[u8]) -> Vector {
    let s = syndrome(y);
    let mut c = y.to_vec();
    if s.iter().any(|&b| b == 1) {
        let h = parity_check();
        let j = (0..7).find(|&j| (0..3).all(|i| h[i][j] == s[i]));
        c[j.expect("해밍 부호의 열은 0 이 아닌 모든 신드롬")] ^= 1;
    }
    c[..4].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gf2::mat_mul;
    #[test]
    fn g_times_ht_is_zero() {
        let z = mat_mul(&generator(), &transpose(&parity_check()));
        assert!(z.iter().flatten().all(|&b| b == 0));
    }
    #[test]
    fn corrects_every_single_error() {
        for m in 0..16u8 {
            let msg: Vec<u8> = (0..4).map(|i| (m >> i) & 1).collect();
            let c = encode(&msg);
            assert_eq!(decode(&c), msg);
            for e in 0..7 {
                let mut y = c.clone();
                y[e] ^= 1;
                assert_eq!(decode(&y), msg);
            }
        }
    }
}
