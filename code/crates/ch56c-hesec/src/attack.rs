//! IND-CPA^D 키 복구(Li–Micciancio 2021의 핵심 관찰).
//! 공격자는 암호문 c 와 그 복호값 m' 를 안다.
//! m' * Delta = c0 + c1*s (mod q) 이므로 c1*s = y 는
//! s 에 대한 N 개의 선형 방정식이다.
use crate::ckks::{Ciphertext, Params};
use crate::ring::{self, center, from_i64, inv};

/// 복호값에서 위상을 되살리고 c1*s = phase - c0 를 푼다.
pub fn recover_key(
    p: &Params,
    c: &Ciphertext,
    decrypted: &[f64],
) -> Option<Vec<i64>> {
    let n = p.n;
    // 1. 위상 복원: 복호 결과에 Delta 를 곱해 반올림.
    let y: Vec<u64> = decrypted
        .iter()
        .zip(&c.c0.0)
        .map(|(&m, &c0)| {
            let ph = from_i64((m * p.delta).round() as i64);
            ring::sub(ph, c0)
        })
        .collect();
    // 2. c1 의 음순환 행렬: (c1*s)_k = sum_j M[k][j] s_j
    let mut a = vec![vec![0u64; n + 1]; n];
    for (k, row) in a.iter_mut().enumerate() {
        for j in 0..n {
            row[j] = if j <= k {
                c.c1.0[k - j]
            } else {
                ring::sub(0, c.c1.0[n + k - j])
            };
        }
        row[n] = y[k];
    }
    // 3. Z_q 위의 가우스 소거.
    for col in 0..n {
        let piv = (col..n).find(|&r| a[r][col] != 0)?;
        a.swap(col, piv);
        let iv = inv(a[col][col]);
        for x in a[col].iter_mut() {
            *x = ring::mul(*x, iv);
        }
        for r in 0..n {
            if r != col && a[r][col] != 0 {
                let f = a[r][col];
                for j in col..=n {
                    let t = ring::mul(f, a[col][j]);
                    a[r][j] = ring::sub(a[r][j], t);
                }
            }
        }
    }
    Some(a.iter().map(|row| center(row[n])).collect())
}

/// 복구한 값이 정말 작은(삼진) 비밀키처럼 생겼는가.
pub fn looks_ternary(s: &[i64]) -> bool {
    s.iter().all(|x| x.abs() <= 1)
}

/// 복구값의 최대 비트 수(홍수 뒤에는 q 수준).
pub fn max_bits(s: &[i64]) -> u32 {
    let m = s.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0);
    64 - m.leading_zeros()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ckks::*;
    use rand::{rngs::StdRng, SeedableRng};

    fn setup() -> (Params, StdRng) {
        let p = Params {
            n: 32,
            delta: 2f64.powi(30),
        };
        (p, StdRng::seed_from_u64(56))
    }

    #[test]
    fn one_shared_decryption_leaks_key() {
        let (p, mut rng) = setup();
        let (sk, pk) = keygen(&p, &mut rng);
        // 피해자: 두 값을 암호화해 서버에서 더한 뒤 복호,
        // 결과(근사 실수)를 공격자와 "공유"한다.
        let m1: Vec<f64> = (0..32).map(|i| (i as f64).sin()).collect();
        let m2: Vec<f64> = (0..32).map(|i| (i as f64).cos()).collect();
        let c = add(
            &encrypt(&p, &pk, &m1, &mut rng),
            &encrypt(&p, &pk, &m2, &mut rng),
        );
        let out = decrypt(&p, &sk, &c);
        let s = recover_key(&p, &c, &out).unwrap();
        assert_eq!(s, sk.0);
    }

    #[test]
    fn noise_flooding_defeats_attack() {
        let (p, mut rng) = setup();
        let (sk, pk) = keygen(&p, &mut rng);
        let m: Vec<f64> = vec![0.5; 32];
        let c = encrypt(&p, &pk, &m, &mut rng);
        let out = decrypt_flooded(&p, &sk, &c, 20, &mut rng);
        // 정밀도는 여전히 약 10비트: |오차| < 2^-6
        for x in &out {
            assert!((x - 0.5).abs() < 1.0 / 64.0);
        }
        let s = recover_key(&p, &c, &out).unwrap();
        assert_ne!(s, sk.0);
        assert!(!looks_ternary(&s));
        assert!(max_bits(&s) > 50);
    }

    #[test]
    fn exact_rounding_hides_noise() {
        // BFV 처럼 m 을 반올림해 돌려주면 위상의 잡음이
        // 사라져 같은 선형 공격이 통하지 않는다.
        let (p, mut rng) = setup();
        let (sk, pk) = keygen(&p, &mut rng);
        let m: Vec<f64> = (0..32).map(|i| i as f64).collect();
        let c = encrypt(&p, &pk, &m, &mut rng);
        let out: Vec<f64> =
            decrypt(&p, &sk, &c).iter().map(|x| x.round()).collect();
        let s = recover_key(&p, &c, &out).unwrap();
        assert!(!looks_ternary(&s));
    }
}
