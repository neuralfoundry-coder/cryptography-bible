//! 두 번 쓴 패드(two-time pad)와 크립 드래깅.
//!
//! 같은 키로 두 메시지를 암호화하면
//! `c1 ^ c2 = m1 ^ m2` 가 되어 키가 사라진다.

/// 두 암호문을 XOR 한다(짧은 쪽 길이까지).
pub fn xor_ct(c1: &[u8], c2: &[u8]) -> Vec<u8> {
    c1.iter().zip(c2).map(|(a, b)| a ^ b).collect()
}

/// 바이트열이 "읽을 만한" 영어 텍스트인지 본다.
fn printable(s: &[u8]) -> bool {
    s.iter()
        .all(|&b| b.is_ascii_alphanumeric() || b" .,'-".contains(&b))
}

/// 크립 드래깅: 추측한 단어 `crib` 를 모든 위치에
/// 대 보고, 반대편 평문이 읽을 만한 위치를 모은다.
/// 반환값: (위치, 반대편 평문 조각)
pub fn crib_drag(x: &[u8], crib: &[u8]) -> Vec<(usize, String)> {
    if crib.len() > x.len() {
        return Vec::new();
    }
    (0..=x.len() - crib.len())
        .filter_map(|i| {
            let other: Vec<u8> = x[i..i + crib.len()]
                .iter()
                .zip(crib)
                .map(|(a, b)| a ^ b)
                .collect();
            printable(&other)
                .then(|| (i, String::from_utf8(other).unwrap()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::otp;

    #[test]
    fn two_time_pad_leaks() {
        let m1 = b"meet me at the north gate at ten";
        let m2 = b"send more troops to the west now";
        // 키는 아무 값이나 상관없다: XOR 하면 사라진다.
        let key: Vec<u8> =
            (0..32u8).map(|i| i.wrapping_mul(97) ^ 0x5c).collect();
        let c1 = otp(m1, &key);
        let c2 = otp(m2, &key);
        let x = xor_ct(&c1, &c2);
        assert_eq!(x, xor_ct(m1, m2));
        // " the " 를 끌고 다니면 m2 의 조각 "troop" 이 보인다.
        let hits = crib_drag(&x, b" the ");
        assert!(hits.iter().any(|(i, s)| *i == 10 && s == "troop"));
    }
}
