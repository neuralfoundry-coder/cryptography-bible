//! 완전 비밀성을 정확한 정수 계산으로 검사한다.
//! Pr[M=m | C=c] = Pr[M=m] 은 나눗셈 없이
//! Pr[M=m, C=c] = Pr[M=m] * Pr[C=c] 로 비교할 수 있다.

/// enc(k, m) -> c. 키는 균등 분포, 평문 분포는 가중치 pm.
pub fn is_perfect<F>(nk: usize, pm: &[u64], nc: usize, enc: F) -> bool
where
    F: Fn(usize, usize) -> usize,
{
    let nm = pm.len();
    // joint[m][c] = pm[m] * (#k: enc(k,m)=c). 분모 sum(pm)*nk.
    let mut joint = vec![vec![0u64; nc]; nm];
    for (m, &w) in pm.iter().enumerate() {
        for k in 0..nk {
            joint[m][enc(k, m)] += w;
        }
    }
    let pc: Vec<u64> = (0..nc)
        .map(|c| (0..nm).map(|m| joint[m][c]).sum())
        .collect();
    // T = sum*nk 일 때 joint/T == (pm/sum)*(pc/T)
    // 양변에 sum*T 를 곱하면 joint*sum == pm*pc.
    let sum: u64 = pm.iter().sum();
    (0..nm).all(|m| (0..nc).all(|c| joint[m][c] * sum == pm[m] * pc[c]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // 치우친 평문 분포(어떤 분포여도 성립해야 한다).
    const PM: [u64; 26] = [
        8, 1, 3, 4, 13, 2, 2, 6, 7, 1, 1, 4, 2, 7, 8, 2, 1, 6, 6, 9, 3, 1,
        2, 1, 2, 1,
    ];

    #[test]
    fn shift_one_letter_is_perfect() {
        assert!(is_perfect(26, &PM, 26, |k, m| (m + k) % 26));
    }

    #[test]
    fn small_keyspace_is_not() {
        // 키가 13개뿐이면 |K| < |M| 이므로 완전 비밀성이 깨진다.
        assert!(!is_perfect(13, &PM, 26, |k, m| (m + k) % 26));
    }

    #[test]
    fn two_letters_one_shift_is_not() {
        // 두 글자에 같은 시프트: |K|=26 < |M|=676.
        let pm = vec![1u64; 676];
        let enc = |k: usize, m: usize| {
            let (a, b) = (m / 26, m % 26);
            ((a + k) % 26) * 26 + (b + k) % 26
        };
        assert!(!is_perfect(26, &pm, 676, enc));
    }

    #[test]
    fn otp_on_bytes_is_perfect() {
        let pm: Vec<u64> = (1..=256).collect();
        assert!(is_perfect(256, &pm, 256, |k, m| k ^ m));
    }
}
