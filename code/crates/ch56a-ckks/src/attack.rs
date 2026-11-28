//! 리-미치안치오 키 복구: 복호 결과가 위상을 드러내면
//! c1 * s = phase - c0 (mod q0) 라는 선형 연립방정식이 된다.
use crate::ckks::{Ckks, Ct};
use crate::encoding::{encode, C};
use crate::ring::{center, inv_mod, mul_mod, to_mod};

/// 공개된 복호값 z 와 암호문만으로 s 를 구한다.
pub fn recover_key(h: &Ckks, ct: &Ct, z: &[C]) -> Option<Vec<i128>> {
    let n = h.par.n;
    let q = h.par.q[0];
    // 1) 복호값을 다시 인코딩하면 위상 Delta m + e 가 정확히 나온다.
    let ph: Vec<i128> = encode(z)
        .iter()
        .map(|&x| (x * ct.scale).round() as i128)
        .collect();
    // 2) 네가사이클릭 행렬 A (A s = c1 * s) 와 우변.
    let c1 = &ct.c1.c[0];
    let mut a = vec![vec![0u64; n + 1]; n];
    for i in 0..n {
        for j in 0..n {
            // (c1 * s)_i = sum_j c1[i-j] s_j, 음수 첨자는 부호 반전.
            a[i][j] = if i >= j {
                c1[i - j]
            } else {
                (q - c1[n + i - j]) % q
            };
        }
        let c0 = ct.c0.c[0][i];
        a[i][n] = (to_mod(ph[i], q) + q - c0) % q;
    }
    // 3) 법 q 가우스 소거.
    for col in 0..n {
        let piv = (col..n).find(|&r| a[r][col] != 0)?;
        a.swap(col, piv);
        let inv = inv_mod(a[col][col], q);
        for x in a[col].iter_mut() {
            *x = mul_mod(*x, inv, q);
        }
        for r in 0..n {
            if r != col && a[r][col] != 0 {
                let f = a[r][col];
                for k in col..=n {
                    let t = mul_mod(f, a[col][k], q);
                    a[r][k] = (a[r][k] + q - t) % q;
                }
            }
        }
    }
    Some((0..n).map(|i| center(a[i][n], q)).collect())
}
