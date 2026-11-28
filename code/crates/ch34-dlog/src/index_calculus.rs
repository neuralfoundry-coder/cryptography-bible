//! 장난감 지수 계산법 (안전 소수 p = 2q + 1, g 는 원시근)
use crate::arith::{inv_mod, mul_mod, pow_mod};

/// B 이하 소수들(인수 기저)
pub fn factor_base(b: u64) -> Vec<u64> {
    (2..=b).filter(|&n| (2..n).all(|d| n % d != 0)).collect()
}

/// n 이 인수 기저 위에서 매끄러우면 지수 벡터를 돌려준다.
fn smooth(mut n: u64, fb: &[u64]) -> Option<Vec<u64>> {
    let mut e = vec![0; fb.len()];
    for (i, &q) in fb.iter().enumerate() {
        while n % q == 0 {
            n /= q;
            e[i] += 1;
        }
    }
    (n == 1).then_some(e)
}

/// 법 q 가우스 소거. 행 = [e_1..e_t | k]. 풀리면 log 벡터.
fn solve_mod(rows: &mut [Vec<u64>], t: usize, q: u64) -> Option<Vec<u64>> {
    let mut r = 0;
    for c in 0..t {
        let piv = (r..rows.len()).find(|&i| rows[i][c] % q != 0)?;
        rows.swap(r, piv);
        let inv = inv_mod(rows[r][c], q)?;
        for v in rows[r].iter_mut() {
            *v = mul_mod(*v, inv, q);
        }
        for i in 0..rows.len() {
            let f = rows[i][c];
            if i != r && f != 0 {
                for j in 0..=t {
                    let s = mul_mod(f, rows[r][j], q);
                    rows[i][j] = (rows[i][j] + q - s) % q;
                }
            }
        }
        r += 1;
    }
    Some((0..t).map(|c| rows[c][t]).collect())
}

/// 단계 1·2: 관계식을 모아 인수 기저의 로그(mod q)를 구한다.
pub fn precompute(g: u64, p: u64, b: u64) -> (Vec<u64>, Vec<u64>, u64) {
    let q = (p - 1) / 2;
    let fb = factor_base(b);
    let t = fb.len();
    let mut rows = Vec::new();
    let mut k = 1u64;
    let mut tried = 0u64;
    loop {
        // 관계식 g^k = ∏ fb_i^e_i 를 모은다
        while rows.len() < t + 10 {
            let v = pow_mod(g, k, p);
            tried += 1;
            if let Some(mut e) = smooth(v, &fb) {
                e.iter_mut().for_each(|x| *x %= q);
                e.push(k % q);
                rows.push(e);
            }
            k = k * 7 + 13; // 결정적 '무작위' 지수
            k %= p - 1;
        }
        if let Some(logs) = solve_mod(&mut rows.clone(), t, q) {
            return (fb, logs, tried);
        }
        rows.truncate(t); // 계수 부족: 더 모은다
    }
}

/// 단계 3: h·g^s 가 매끄러워지는 s 를 찾아 log h 를 구한다.
pub fn dlog(g: u64, h: u64, p: u64, fb: &[u64], logs: &[u64]) -> u64 {
    let q = (p - 1) / 2;
    let mut s = 0u64;
    let mut hs = h % p;
    loop {
        if let Some(e) = smooth(hs, fb) {
            let mut x = 0;
            for (ei, li) in e.iter().zip(logs) {
                x = (x + mul_mod(*ei % q, *li, q)) % q;
            }
            // x mod q. mod 2 는 두 후보를 대입해 정한다.
            let x = (x + q - s % q) % q;
            return [x, x + q]
                .into_iter()
                .find(|&c| pow_mod(g, c, p) == h)
                .unwrap();
        }
        s += 1;
        hs = mul_mod(hs, g, p);
    }
}
