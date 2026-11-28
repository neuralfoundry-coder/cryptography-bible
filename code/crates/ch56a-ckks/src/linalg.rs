//! SIMD 연산: 슬롯 합, 행렬-벡터 곱(대각/BSGS), 다항 근사.
use crate::ckks::{Ckks, Ct, Keys};
use crate::encoding::C;

/// 회전과 덧셈 log2(n) 번으로 모든 슬롯에 합을 모은다.
pub fn sum_slots(h: &Ckks, a: &Ct, keys: &Keys) -> Ct {
    let mut r = a.clone();
    let mut k = 1;
    while k < h.par.n / 2 {
        let t = h.rotate(&r, k, keys);
        r = h.add(&r, &t);
        k *= 2;
    }
    r
}

/// 대각 k: d_k[j] = M[j][(j+k) mod n].
pub fn diagonal(m: &[Vec<f64>], k: usize) -> Vec<C> {
    let n = m.len();
    (0..n).map(|j| C::new(m[j][(j + k) % n], 0.0)).collect()
}

/// 할레비-쇼프 대각 방법: y = sum_k d_k * rot(x, k).
/// 반환: (암호문, 사용한 회전 수).
pub fn matvec_diag(
    h: &Ckks,
    m: &[Vec<f64>],
    x: &Ct,
    keys: &Keys,
) -> (Ct, usize) {
    let n = m.len();
    let mut acc: Option<Ct> = None;
    let mut rots = 0;
    for k in 0..n {
        let xr = if k == 0 {
            x.clone()
        } else {
            rots += 1;
            h.rotate(x, k, keys)
        };
        let t = h.mul_plain(&xr, &diagonal(m, k));
        acc = Some(match acc {
            None => t,
            Some(a) => h.add(&a, &t),
        });
    }
    (acc.unwrap(), rots)
}

/// 아기걸음-거인걸음: k = n1*j + i.
/// rot(x,i) 는 n1-1 번, 바깥 회전은 n2-1 번만 한다.
pub fn matvec_bsgs(
    h: &Ckks,
    m: &[Vec<f64>],
    x: &Ct,
    keys: &Keys,
    n1: usize,
) -> (Ct, usize) {
    let n = m.len();
    let n2 = n / n1;
    let mut rots = 0;
    let baby: Vec<Ct> = (0..n1)
        .map(|i| {
            if i > 0 {
                rots += 1;
            }
            h.rotate(x, i, keys)
        })
        .collect();
    let mut acc: Option<Ct> = None;
    for j in 0..n2 {
        let mut inner: Option<Ct> = None;
        for (i, b) in baby.iter().enumerate() {
            let d = diagonal(m, n1 * j + i);
            // 평문 대각을 미리 오른쪽으로 n1*j 회전.
            let s = n1 * j;
            let dr: Vec<C> = (0..n).map(|t| d[(t + n - s) % n]).collect();
            let t = h.mul_plain(b, &dr);
            inner = Some(match inner {
                None => t,
                Some(a) => h.add(&a, &t),
            });
        }
        let mut g = inner.unwrap();
        if j > 0 {
            rots += 1;
            g = h.rotate(&g, n1 * j, keys);
        }
        acc = Some(match acc {
            None => g,
            Some(a) => h.add(&a, &g),
        });
    }
    (acc.unwrap(), rots)
}

/// [-b, b] 에서 f 의 체비쇼프 보간 계수 (체비쇼프 노드 d+1 개).
pub fn cheb_coeffs(f: impl Fn(f64) -> f64, d: usize, b: f64) -> Vec<f64> {
    use std::f64::consts::PI;
    let m = d + 1;
    let mut c = vec![0.0; m];
    for (k, ck) in c.iter_mut().enumerate() {
        let mut s = 0.0;
        for j in 0..m {
            let th = PI * (j as f64 + 0.5) / m as f64;
            s += f(b * th.cos()) * (k as f64 * th).cos();
        }
        *ck = 2.0 * s / m as f64;
    }
    c[0] /= 2.0;
    c
}

/// 체비쇼프 계수 -> x 의 거듭제곱 계수 (t = x/b).
pub fn cheb_to_power(c: &[f64], b: f64) -> Vec<f64> {
    let m = c.len();
    let mut t = vec![vec![0.0; m]; m];
    t[0][0] = 1.0;
    if m > 1 {
        t[1][1] = 1.0;
    }
    for k in 2..m {
        for i in 0..m {
            let up = if i > 0 { 2.0 * t[k - 1][i - 1] } else { 0.0 };
            t[k][i] = up - t[k - 2][i];
        }
    }
    let mut p = vec![0.0; m];
    for k in 0..m {
        for i in 0..m {
            p[i] += c[k] * t[k][i];
        }
    }
    for (i, pi) in p.iter_mut().enumerate() {
        *pi /= b.powi(i as i32);
    }
    p
}

/// 거듭제곱을 이진 분할로 만들어 깊이 ceil(log2 d) + 1 로 평가.
pub fn eval_poly(h: &Ckks, x: &Ct, p: &[f64], keys: &Keys) -> Ct {
    let d = p.len() - 1;
    let mut pw: Vec<Option<Ct>> = vec![None; d + 1];
    pw[1] = Some(x.clone());
    for k in 2..=d {
        let hi = 1 << (usize::BITS - 1 - (k - 1).leading_zeros());
        let (a, b) = (pw[hi].clone().unwrap(), pw[k - hi].clone().unwrap());
        let l = a.level.min(b.level);
        let (a, b) = (h.drop_to(&a, l), h.drop_to(&b, l));
        pw[k] = Some(h.rescale(&h.mul(&a, &b, keys)));
    }
    let terms: Vec<Ct> = (1..=d)
        .map(|k| h.mul_const(pw[k].as_ref().unwrap(), p[k]))
        .collect();
    let lmin = terms.iter().map(|t| t.level).min().unwrap();
    let mut acc = h.drop_to(&terms[0], lmin);
    for t in &terms[1..] {
        // 척도 차이(q_i 가 Delta 와 조금 다름)는 무시할 만큼 작다.
        let mut t = h.drop_to(t, lmin);
        t.scale = acc.scale;
        acc = h.add(&acc, &t);
    }
    h.add_const(&acc, p[0])
}

/// EvalMod 의 핵심 근사: [t]_q ~ (q/2pi) sin(2pi t/q).
pub fn sine_mod(t: f64, q: f64) -> f64 {
    use std::f64::consts::PI;
    q / (2.0 * PI) * (2.0 * PI * t / q).sin()
}
