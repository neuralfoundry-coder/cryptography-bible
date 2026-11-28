//! 베노나식 공격: 같은 패드를 두 번 쓴 두 암호문의
//! xor 위에서 크립(crib, 추정 평문)을 밀어 본다.

/// c1 xor c2 를 계산한다(길이는 짧은 쪽).
pub fn xor(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b).map(|(x, y)| x ^ y).collect()
}

fn plausible(s: &[u8]) -> bool {
    s.iter().all(|&b| b.is_ascii_uppercase() || b == b' ')
}

/// 크립을 모든 위치에 대 보고, 상대 평문 조각이
/// 그럴듯한(대문자와 공백뿐인) 위치를 모은다.
pub fn crib_drag(x: &[u8], crib: &[u8]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    if crib.len() > x.len() {
        return out;
    }
    for i in 0..=x.len() - crib.len() {
        let piece = xor(&x[i..i + crib.len()], crib);
        if plausible(&piece) {
            out.push((i, String::from_utf8(piece).unwrap()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lorenz::Rng;

    #[test]
    fn reused_pad_leaks() {
        let p1 = b"MEETING WITH ANTENNA AT NOON TODAY";
        let p2 = b"CABLE FROM MOSCOW ABOUT LIBERAL IS";
        let mut r = Rng(1945);
        let pad: Vec<u8> = (0..p1.len()).map(|_| r.next() as u8).collect();
        let c1 = xor(p1, &pad);
        let c2 = xor(p2, &pad);
        let x = xor(&c1, &c2);
        let hits = crib_drag(&x, b"MOSCOW");
        assert!(hits.contains(&(11, "H ANTE".to_string())));
    }
}
