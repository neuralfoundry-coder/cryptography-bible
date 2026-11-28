//! 에니그마 기계: 플러그보드 → 회전자 3개 → 반사판.
use crate::rotor::{table, Rotor};

#[derive(Clone)]
pub struct Enigma {
    /// [왼쪽, 가운데, 오른쪽]
    pub rotors: [Rotor; 3],
    ukw: [u8; 26],
    plug: [u8; 26],
}

fn idx(c: u8) -> u8 {
    c.to_ascii_uppercase() - b'A'
}

impl Enigma {
    /// order: 예 [1,2,3] = I-II-III, rings/pos: "AAA",
    /// plugs: "AB CD ..." (최대 13쌍).
    pub fn new(
        order: [usize; 3],
        ukw: &str,
        rings: &str,
        pos: &str,
        plugs: &str,
    ) -> Self {
        let (r, p) = (rings.as_bytes(), pos.as_bytes());
        let rotors =
            [0, 1, 2].map(|i| Rotor::new(order[i], idx(p[i]), idx(r[i])));
        let mut plug: [u8; 26] = core::array::from_fn(|i| i as u8);
        for pair in plugs.split_whitespace() {
            let b = pair.as_bytes();
            let (a, c) = (idx(b[0]), idx(b[1]));
            plug[a as usize] = c;
            plug[c as usize] = a;
        }
        Enigma {
            rotors,
            ukw: table(ukw),
            plug,
        }
    }

    /// 키를 누를 때마다 먼저 회전자가 움직인다.
    /// 가운데 회전자가 노치에 있으면 자신과 왼쪽이
    /// 함께 돈다(이중 스테핑).
    pub fn step(&mut self) {
        let [l, m, r] = &mut self.rotors;
        if m.at_notch() {
            m.step();
            l.step();
        } else if r.at_notch() {
            m.step();
        }
        r.step();
    }

    /// 회전 없이 현재 위치의 치환만 계산.
    pub fn map(&self, x: u8) -> u8 {
        let mut c = self.plug[x as usize];
        for r in self.rotors.iter().rev() {
            c = r.forward(c);
        }
        c = self.ukw[c as usize];
        for r in self.rotors.iter() {
            c = r.backward(c);
        }
        self.plug[c as usize]
    }

    pub fn press(&mut self, x: u8) -> u8 {
        self.step();
        self.map(x)
    }

    /// A–Z 만 처리하고 나머지는 버린다.
    pub fn process(&mut self, text: &str) -> String {
        text.bytes()
            .filter(|b| b.is_ascii_alphabetic())
            .map(|b| (b'A' + self.press(idx(b))) as char)
            .collect()
    }

    pub fn window(&self) -> String {
        self.rotors.iter().map(|r| (b'A' + r.pos) as char).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rotor::UKW_B;

    #[test]
    fn standard_vector() {
        let mut e = Enigma::new([1, 2, 3], UKW_B, "AAA", "AAA", "");
        assert_eq!(e.process("AAAAA"), "BDZGO");
    }

    #[test]
    fn double_stepping() {
        let mut e = Enigma::new([1, 2, 3], UKW_B, "AAA", "ADU", "");
        let mut seen = vec![];
        for _ in 0..4 {
            e.step();
            seen.push(e.window());
        }
        assert_eq!(seen, ["ADV", "AEW", "BFX", "BFY"]);
    }

    #[test]
    fn reciprocal_and_no_fixed_point() {
        let set =
            || Enigma::new([2, 4, 5], UKW_B, "BUL", "BLA", "AV BS CG DL");
        let m = "WETTERVORHERSAGEBISKAYA";
        let c = set().process(m);
        assert_eq!(set().process(&c), m);
        assert!(m.bytes().zip(c.bytes()).all(|(a, b)| a != b));
    }
}
