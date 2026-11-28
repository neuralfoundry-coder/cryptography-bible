//! ITA2(국제 전신 부호 2호) 문자 모드 부호화.
//! 임펄스 1을 비트 0에 둔다. 블레츨리 표기:
//! '9'=공백, '3'=LF, '4'=CR, '/'=널, '5'=숫자, '8'=문자 전환.

const TABLE: [(char, &str); 32] = [
    ('A', "11000"),
    ('B', "10011"),
    ('C', "01110"),
    ('D', "10010"),
    ('E', "10000"),
    ('F', "10110"),
    ('G', "01011"),
    ('H', "00101"),
    ('I', "01100"),
    ('J', "11010"),
    ('K', "11110"),
    ('L', "01001"),
    ('M', "00111"),
    ('N', "00110"),
    ('O', "00011"),
    ('P', "01101"),
    ('Q', "11101"),
    ('R', "01010"),
    ('S', "10100"),
    ('T', "00001"),
    ('U', "11100"),
    ('V', "01111"),
    ('W', "11001"),
    ('X', "10111"),
    ('Y', "10101"),
    ('Z', "10001"),
    ('9', "00100"),
    ('3', "01000"),
    ('4', "00010"),
    ('/', "00000"),
    ('5', "11011"),
    ('8', "11111"),
];

fn bits(s: &str) -> u8 {
    s.bytes()
        .enumerate()
        .map(|(i, b)| ((b - b'0') as u8) << i)
        .sum()
}

/// 글자 하나를 5비트 부호로 바꾼다.
pub fn encode_char(c: char) -> Option<u8> {
    let c = if c == ' ' {
        '9'
    } else {
        c.to_ascii_uppercase()
    };
    TABLE.iter().find(|(k, _)| *k == c).map(|(_, s)| bits(s))
}

/// 5비트 부호를 글자로 되돌린다(블레츨리 표기).
pub fn decode_char(v: u8) -> char {
    TABLE
        .iter()
        .find(|(_, s)| bits(s) == v)
        .map(|(k, _)| *k)
        .unwrap_or('?')
}

/// 문자열을 부호열로. 표에 없는 글자는 건너뛴다.
pub fn encode(s: &str) -> Vec<u8> {
    s.chars().filter_map(encode_char).collect()
}

pub fn decode(v: &[u8]) -> String {
    v.iter().map(|&x| decode_char(x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let v = encode("TUNNY FISH");
        assert_eq!(decode(&v), "TUNNY9FISH");
        assert_eq!(encode_char('A'), Some(0b00011));
    }
}
