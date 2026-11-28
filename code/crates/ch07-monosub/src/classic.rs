//! 시저, 아핀, 키워드 치환 암호.

/// 대문자 A-Z만 남기고 나머지는 버린다.
pub fn normalize(s: &str) -> Vec<u8> {
    s.bytes()
        .filter(|b| b.is_ascii_alphabetic())
        .map(|b| b.to_ascii_uppercase() - b'A')
        .collect()
}

/// 0..26 값을 문자열로 바꾼다.
pub fn to_text(v: &[u8]) -> String {
    v.iter().map(|&x| (b'A' + x) as char).collect()
}

/// 시저 암호: c = m + k mod 26.
pub fn caesar(m: &[u8], k: u8) -> Vec<u8> {
    m.iter().map(|&x| (x + k % 26) % 26).collect()
}

/// 모듈러 26 역원 (없으면 None).
pub fn inv26(a: u8) -> Option<u8> {
    (1..26u8).find(|&x| (a as u16 * x as u16) % 26 == 1)
}

/// 아핀 암호: c = a*m + b mod 26. gcd(a,26)=1 필요.
pub fn affine_enc(m: &[u8], a: u8, b: u8) -> Option<Vec<u8>> {
    inv26(a)?;
    let f = |x: u8| ((a as u16 * x as u16 + b as u16) % 26) as u8;
    Some(m.iter().map(|&x| f(x)).collect())
}

/// 아핀 복호: m = a^-1 (c - b) mod 26.
pub fn affine_dec(c: &[u8], a: u8, b: u8) -> Option<Vec<u8>> {
    let ai = inv26(a)? as u16;
    let f = |y: u8| ((ai * ((y + 26 - b % 26) % 26) as u16) % 26) as u8;
    Some(c.iter().map(|&y| f(y)).collect())
}

/// 일반 치환 키: key[p] = 암호문자.
pub type Key = [u8; 26];

/// 키워드로 치환 알파벳을 만든다(중복 제거 후 나머지).
pub fn keyword_key(word: &str) -> Key {
    let mut seen = [false; 26];
    let mut out = Vec::with_capacity(26);
    let rest = 0..26u8;
    for x in normalize(word).into_iter().chain(rest) {
        if !seen[x as usize] {
            seen[x as usize] = true;
            out.push(x);
        }
    }
    out.try_into().unwrap()
}

/// 치환 암호화.
pub fn sub_enc(m: &[u8], key: &Key) -> Vec<u8> {
    m.iter().map(|&x| key[x as usize]).collect()
}

/// 역치환 키를 만든다.
pub fn invert(key: &Key) -> Key {
    let mut inv = [0u8; 26];
    for (p, &c) in key.iter().enumerate() {
        inv[c as usize] = p as u8;
    }
    inv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caesar_classic() {
        let m = normalize("Veni vidi vici");
        assert_eq!(to_text(&caesar(&m, 3)), "YHQLYLGLYLFL");
        assert_eq!(caesar(&caesar(&m, 3), 23), m);
    }

    #[test]
    fn affine_roundtrip() {
        let m = normalize("affine cipher");
        let c = affine_enc(&m, 5, 8).unwrap();
        assert_eq!(to_text(&c), "IHHWVCSWFRCP");
        assert_eq!(affine_dec(&c, 5, 8).unwrap(), m);
        assert!(affine_enc(&m, 13, 1).is_none());
        let n = (1..26).filter(|&a| inv26(a).is_some()).count();
        assert_eq!(n * 26, 312);
    }

    #[test]
    fn keyword_alphabet() {
        let k = keyword_key("ZEBRAS");
        assert_eq!(to_text(&k), "ZEBRASCDFGHIJKLMNOPQTUVWXY");
        let m = normalize("flee at once");
        let c = sub_enc(&m, &k);
        assert_eq!(to_text(&c), "SIAAZQLKBA");
        assert_eq!(sub_enc(&c, &invert(&k)), m);
    }
}
