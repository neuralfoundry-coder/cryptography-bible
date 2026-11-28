//! 1장 실습: 시저 암호, 일회용 패드(OTP),
//! 빈도 분석으로 깨기.

pub mod twotime;

/// 시저 암호: 알파벳을 `k`칸 민다.
/// 알파벳이 아닌 문자는 그대로 둔다.
pub fn caesar(text: &str, k: u8) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + k) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + k) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

/// 일회용 패드: 메시지와 같은 길이의 키로 XOR한다.
/// 암호화와 복호화가 같은 연산이다.
pub fn otp(data: &[u8], key: &[u8]) -> Vec<u8> {
    assert_eq!(
        data.len(),
        key.len(),
        "OTP 키는 메시지와 길이가 같아야 한다"
    );
    data.iter().zip(key).map(|(d, k)| d ^ k).collect()
}

/// 영어 알파벳 기대 빈도(%, a..z).
const EN_FREQ: [f64; 26] = [
    8.2, 1.5, 2.8, 4.3, 12.7, 2.2, 2.0, 6.1, 7.0, 0.15, 0.77, 4.0, 2.4,
    6.7, 7.5, 1.9, 0.095, 6.0, 6.3, 9.1, 2.8, 0.98, 2.4, 0.15, 2.0, 0.074,
];

/// 카이제곱 통계량으로 26개 키 후보에 점수를
/// 매겨 가장 그럴듯한 키를 찾는다.
pub fn break_caesar(ct: &str) -> u8 {
    (0..26u8)
        .min_by(|&a, &b| {
            chi2(&caesar(ct, 26 - a)).total_cmp(&chi2(&caesar(ct, 26 - b)))
        })
        .unwrap()
}

/// 전수 조사: 26개 후보를 모두 복호화해 돌려준다.
pub fn brute_force(ct: &str) -> Vec<(u8, String)> {
    (0..26u8).map(|k| (k, caesar(ct, (26 - k) % 26))).collect()
}

/// 영어 빈도와의 카이제곱 거리(작을수록 영어답다).
pub fn chi2(s: &str) -> f64 {
    let mut cnt = [0usize; 26];
    for c in s.chars().filter(|c| c.is_ascii_alphabetic()) {
        cnt[(c.to_ascii_lowercase() as u8 - b'a') as usize] += 1;
    }
    let n: usize = cnt.iter().sum();
    cnt.iter()
        .zip(EN_FREQ)
        .map(|(&o, p)| {
            let e = n as f64 * p / 100.0;
            (o as f64 - e).powi(2) / e
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    const MSG: &str = "Attack at dawn. The legions will cross \
        the river before the enemy wakes.";

    #[test]
    fn caesar_roundtrip() {
        assert_eq!(caesar("Veni, vidi, vici", 3), "Yhql, ylgl, ylfl");
        assert_eq!(caesar(&caesar(MSG, 7), 19), MSG);
    }

    #[test]
    fn frequency_analysis_breaks_caesar() {
        assert_eq!(break_caesar(&caesar(MSG, 11)), 11);
    }

    #[test]
    fn brute_force_contains_plaintext() {
        let ct = caesar(MSG, 5);
        let all = brute_force(&ct);
        assert_eq!(all.len(), 26);
        assert_eq!(all[5].1, MSG);
    }

    #[test]
    fn otp_is_involution() {
        let key = [0x3a, 0x91, 0x0c, 0xff, 0x42];
        let ct = otp(b"HELLO", &key);
        assert_eq!(otp(&ct, &key), b"HELLO");
    }
}
