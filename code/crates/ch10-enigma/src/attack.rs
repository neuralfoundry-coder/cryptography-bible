//! 리예프스키의 특성 사이클, 크립 배치, 위치 전수 조사.
use crate::machine::Enigma;

/// 시작 상태에서 i 번째 키 입력 때의 치환 (i = 1..).
pub fn perm_at(e: &Enigma, i: usize) -> [u8; 26] {
    let mut e = e.clone();
    for _ in 0..i {
        e.step();
    }
    core::array::from_fn(|x| e.map(x as u8))
}

/// 치환 p 의 사이클 길이(내림차순).
pub fn cycle_lengths(p: &[u8; 26]) -> Vec<usize> {
    let mut seen = [false; 26];
    let mut out = vec![];
    for s in 0..26 {
        let (mut x, mut n) = (s, 0);
        while !seen[x] {
            seen[x] = true;
            x = p[x] as usize;
            n += 1;
        }
        if n > 0 {
            out.push(n);
        }
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

/// 리예프스키의 AD, BE, CF: 지시자 1·4, 2·5, 3·6 번째
/// 치환의 합성. 사이클 구조가 그날의 "지문"이 된다.
pub fn characteristic(e: &Enigma) -> [Vec<usize>; 3] {
    [0, 1, 2].map(|k| {
        let a = perm_at(e, k + 1);
        let d = perm_at(e, k + 4);
        let ad: [u8; 26] = core::array::from_fn(|x| d[a[x] as usize]);
        cycle_lengths(&ad)
    })
}

/// 자기 자신으로 암호화되지 않는 성질로 크립 위치 후보를 고른다.
pub fn crib_positions(ct: &str, crib: &str) -> Vec<usize> {
    let (c, k) = (ct.as_bytes(), crib.as_bytes());
    (0..=c.len().saturating_sub(k.len()))
        .filter(|&o| k.iter().zip(&c[o..]).all(|(a, b)| a != b))
        .collect()
}

/// 회전자 순서·링·플러그를 안다고 할 때 시작 위치 17,576 가지를
/// 모두 시험한다. (봄브가 기계적으로 한 일의 축소판)
pub fn search_start(
    mk: impl Fn(&str) -> Enigma,
    ct: &str,
    crib: &str,
) -> Vec<String> {
    let mut hits = vec![];
    for a in b'A'..=b'Z' {
        for b in b'A'..=b'Z' {
            for c in b'A'..=b'Z' {
                let pos = String::from_utf8(vec![a, b, c]).unwrap();
                let mut e = mk(&pos);
                if e.process(&ct[..crib.len()]) == crib {
                    hits.push(pos);
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rotor::UKW_B;

    fn day(plugs: &str) -> Enigma {
        Enigma::new([3, 1, 2], UKW_B, "AAA", "KPZ", plugs)
    }

    #[test]
    fn cycles_come_in_pairs() {
        for v in characteristic(&day("AQ EW RT")) {
            let mut v = v.clone();
            while let Some(x) = v.pop() {
                let i = v.iter().position(|&y| y == x).unwrap();
                v.remove(i);
            }
        }
    }

    #[test]
    fn plugboard_does_not_change_characteristic() {
        let a = characteristic(&day(""));
        let b = characteristic(&day("AZ BY CX DW EV FU"));
        assert_eq!(a, b);
    }

    #[test]
    fn crib_filter() {
        let mut e = day("");
        let ct = e.process("XXXXWETTERBERICHTXXXX");
        let ps = crib_positions(&ct, "WETTERBERICHT");
        assert!(ps.contains(&4));
        assert!(ps.len() < 9);
    }

    #[test]
    fn brute_force_finds_start() {
        let mk = |p: &str| Enigma::new([3, 1, 2], UKW_B, "AAA", p, "");
        let ct = mk("QEV").process("KEINEBESONDERENEREIGNISSE");
        let hits = search_start(mk, &ct, "KEINEBESONDEREN");
        assert_eq!(hits, ["QEV"]);
    }
}
