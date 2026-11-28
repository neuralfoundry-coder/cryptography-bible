//! 정보 집합 복호(Prange, 1962): 비밀키 없이 공개 G' 만으로 평문 복구.
//! 오류가 없는 k 개 좌표를 고르면 그 열들로 만든 k×k 부분행렬을
//! 역변환해 m 을 바로 얻는다.
use crate::gf2::*;

/// 성공하면 (평문, 시도 횟수)
pub fn prange(
    g: &Matrix,
    c: &[u8],
    t: usize,
    rng: &mut Rng,
) -> (Vector, usize) {
    let (k, n) = (g.len(), g[0].len());
    for tries in 1.. {
        let cols: Vec<usize> = random_perm(n, rng)[..k].to_vec();
        let sub: Matrix = (0..k)
            .map(|i| cols.iter().map(|&j| g[i][j]).collect())
            .collect();
        let Some(inv) = inverse(&sub) else { continue };
        let c_i: Vector = cols.iter().map(|&j| c[j]).collect();
        let m = vec_mul(&c_i, &inv);
        if weight(&xor(&vec_mul(&m, g), c)) <= t {
            return (m, tries);
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mceliece::*;
    #[test]
    fn toy_mceliece_falls_to_isd() {
        let mut rng = Rng(2024);
        let (pk, _) = keygen(&mut rng);
        let msg = vec![1, 0, 1, 1];
        let c = encrypt(&pk, &msg, &mut rng);
        let (m, tries) = prange(&pk.g_pub, &c, pk.t, &mut rng);
        assert_eq!(m, msg);
        assert!(tries < 100);
    }
}
