//! 회전자와 반사판 배선 (에니그마 I, 회전자 I–V).

/// (배선, 노치 글자). 배선 i 번째 글자 = 입력 i 의 출력.
pub const ROTORS: [(&str, u8); 5] = [
    ("EKMFLGDQVZNTOWYHXUSPAIBRCJ", b'Q'),
    ("AJDKSIRUXBLHWTMCQGZNPYFVOE", b'E'),
    ("BDFHJLCPRTXVZNYEIWGAKMUSQO", b'V'),
    ("ESOVPZJAYQUIRHXLNFTGKDCMWB", b'J'),
    ("VZBRGITYUPSDNHLXAWMJQOFECK", b'Z'),
];
pub const UKW_B: &str = "YRUHQSLDPXNGOKMIEBFZCWVJAT";
pub const UKW_C: &str = "FVPJIAOYEDRZXWGCTKUQSBNMHL";

#[derive(Clone)]
pub struct Rotor {
    fwd: [u8; 26],
    bwd: [u8; 26],
    notch: u8,
    pub pos: u8,
    pub ring: u8,
}

impl Rotor {
    /// `n` 은 1–5 (로마 숫자 I–V).
    pub fn new(n: usize, pos: u8, ring: u8) -> Self {
        let (w, notch) = ROTORS[n - 1];
        let mut fwd = [0; 26];
        let mut bwd = [0; 26];
        for (i, b) in w.bytes().enumerate() {
            fwd[i] = b - b'A';
            bwd[(b - b'A') as usize] = i as u8;
        }
        Rotor {
            fwd,
            bwd,
            notch: notch - b'A',
            pos,
            ring,
        }
    }

    pub fn at_notch(&self) -> bool {
        self.pos == self.notch
    }

    pub fn step(&mut self) {
        self.pos = (self.pos + 1) % 26;
    }

    /// 회전 오프셋을 반영해 한 방향으로 통과.
    fn pass(&self, x: u8, table: &[u8; 26]) -> u8 {
        let s = (self.pos + 26 - self.ring) % 26;
        let y = table[((x + s) % 26) as usize];
        (y + 26 - s) % 26
    }

    pub fn forward(&self, x: u8) -> u8 {
        self.pass(x, &self.fwd)
    }

    pub fn backward(&self, x: u8) -> u8 {
        self.pass(x, &self.bwd)
    }
}

/// 문자열 배선을 0–25 표로.
pub fn table(w: &str) -> [u8; 26] {
    let mut t = [0; 26];
    for (i, b) in w.bytes().enumerate() {
        t[i] = b - b'A';
    }
    t
}
