//! 베를리캠프-매시 알고리즘 (GF(2))

/// 비트열 `s`를 생성하는 가장 짧은 LFSR 을 찾는다.
/// 반환: (선형 복잡도 L, 연결 다항식 계수 c[0..=L])
/// s[n] = c[1]s[n-1] + ... + c[L]s[n-L]
pub fn berlekamp_massey(s: &[u8]) -> (usize, Vec<u8>) {
    let n = s.len();
    let mut c = vec![0u8; n + 1];
    let mut b = vec![0u8; n + 1];
    c[0] = 1;
    b[0] = 1;
    let (mut l, mut m) = (0usize, 1usize);
    for i in 0..n {
        // 불일치 d = s[i] + sum c[j] s[i-j]
        let mut d = s[i];
        for j in 1..=l {
            d ^= c[j] & s[i - j];
        }
        if d == 0 {
            m += 1;
        } else if 2 * l <= i {
            let t = c.clone();
            for j in 0..=n - m {
                c[j + m] ^= b[j];
            }
            l = i + 1 - l;
            b = t;
            m = 1;
        } else {
            for j in 0..=n - m {
                c[j + m] ^= b[j];
            }
            m += 1;
        }
    }
    c.truncate(l + 1);
    (l, c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lfsr::Lfsr;

    #[test]
    fn recovers_16bit_lfsr_from_32_bits() {
        let taps = (1 << 0) | (1 << 2) | (1 << 3) | (1 << 5);
        let mut r = Lfsr::new(16, taps, 0xBEEF);
        let s: Vec<u8> = (0..32).map(|_| r.step()).collect();
        let (l, c) = berlekamp_massey(&s);
        assert_eq!(l, 16);
        // 복원한 점화식으로 이후 1000비트를 예측
        let mut seq = s.clone();
        for _ in 0..1000 {
            let k = seq.len();
            let mut v = 0;
            for j in 1..=l {
                v ^= c[j] & seq[k - j];
            }
            seq.push(v);
        }
        let mut r2 = Lfsr::new(16, taps, 0xBEEF);
        let truth: Vec<u8> = (0..1032).map(|_| r2.step()).collect();
        assert_eq!(seq, truth);
    }

    #[test]
    fn small_examples() {
        assert_eq!(berlekamp_massey(&[0, 0, 0, 0]).0, 0);
        assert_eq!(berlekamp_massey(&[0, 0, 0, 1]).0, 4);
        assert_eq!(berlekamp_massey(&[1, 1, 1, 1]).0, 1);
    }
}
