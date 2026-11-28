//! 비즈네르, 자동 키, 보퍼트 암호.

/// 대문자 A-Z만 0..26 값으로 남긴다.
pub fn normalize(s: &str) -> Vec<u8> {
    s.bytes()
        .filter(|b| b.is_ascii_alphabetic())
        .map(|b| b.to_ascii_uppercase() - b'A')
        .collect()
}

pub fn to_text(v: &[u8]) -> String {
    v.iter().map(|&x| (b'A' + x) as char).collect()
}

/// 비즈네르: c_i = m_i + k_(i mod L).
pub fn vigenere_enc(m: &[u8], k: &[u8]) -> Vec<u8> {
    let it = m.iter().zip(k.iter().cycle());
    it.map(|(&x, &y)| (x + y) % 26).collect()
}

pub fn vigenere_dec(c: &[u8], k: &[u8]) -> Vec<u8> {
    let it = c.iter().zip(k.iter().cycle());
    it.map(|(&x, &y)| (x + 26 - y) % 26).collect()
}

/// 자동 키: 키 뒤에 평문 자체를 이어 붙인다.
pub fn autokey_enc(m: &[u8], k: &[u8]) -> Vec<u8> {
    let stream = k.iter().chain(m.iter());
    m.iter().zip(stream).map(|(&x, &y)| (x + y) % 26).collect()
}

pub fn autokey_dec(c: &[u8], k: &[u8]) -> Vec<u8> {
    let mut m: Vec<u8> = Vec::with_capacity(c.len());
    for (i, &y) in c.iter().enumerate() {
        let s = if i < k.len() { k[i] } else { m[i - k.len()] };
        m.push((y + 26 - s) % 26);
    }
    m
}

/// 보퍼트: c = k - m (자기 역함수).
pub fn beaufort(m: &[u8], k: &[u8]) -> Vec<u8> {
    let it = m.iter().zip(k.iter().cycle());
    it.map(|(&x, &y)| (y + 26 - x) % 26).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vigenere_textbook() {
        let m = normalize("ATTACKATDAWN");
        let k = normalize("LEMON");
        let c = vigenere_enc(&m, &k);
        assert_eq!(to_text(&c), "LXFOPVEFRNHR");
        assert_eq!(vigenere_dec(&c, &k), m);
    }

    #[test]
    fn autokey_and_beaufort() {
        let m = normalize("ATTACKATDAWN");
        let k = normalize("QUEENLY");
        let c = autokey_enc(&m, &k);
        assert_eq!(to_text(&c), "QNXEPVYTWTWP");
        assert_eq!(autokey_dec(&c, &k), m);
        let b = beaufort(&m, &k);
        assert_eq!(beaufort(&b, &k), m);
    }
}
