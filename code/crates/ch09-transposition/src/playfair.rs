//! 플레이페어: 5×5 정사각형 이중자 치환 (J→I).

pub struct Square {
    grid: [u8; 25],
    pos: [usize; 26],
}

impl Square {
    pub fn new(key: &str) -> Self {
        let mut grid = [0u8; 25];
        let mut pos = [usize::MAX; 26];
        let mut n = 0;
        let src = key.bytes().chain(b'A'..=b'Z');
        for b in src {
            let mut b = b.to_ascii_uppercase();
            if !b.is_ascii_uppercase() {
                continue;
            }
            if b == b'J' {
                b = b'I';
            }
            if pos[(b - b'A') as usize] == usize::MAX {
                pos[(b - b'A') as usize] = n;
                grid[n] = b;
                n += 1;
            }
        }
        pos[(b'J' - b'A') as usize] = pos[(b'I' - b'A') as usize];
        Square { grid, pos }
    }

    fn rc(&self, b: u8) -> (usize, usize) {
        let p = self.pos[(b - b'A') as usize];
        (p / 5, p % 5)
    }

    fn at(&self, r: usize, c: usize) -> u8 {
        self.grid[r * 5 + c]
    }

    /// d = 1 이면 암호화, d = 4 이면 복호화(−1 mod 5).
    fn pair(&self, a: u8, b: u8, d: usize) -> [u8; 2] {
        let ((r1, c1), (r2, c2)) = (self.rc(a), self.rc(b));
        if r1 == r2 {
            [self.at(r1, (c1 + d) % 5), self.at(r2, (c2 + d) % 5)]
        } else if c1 == c2 {
            [self.at((r1 + d) % 5, c1), self.at((r2 + d) % 5, c2)]
        } else {
            [self.at(r1, c2), self.at(r2, c1)]
        }
    }
}

/// 평문을 이중자로 나눈다: 같은 글자 쌍 사이와 끝에 X.
pub fn digraphs(m: &str) -> Vec<[u8; 2]> {
    let v: Vec<u8> = crate::letters(m)
        .bytes()
        .map(|b| if b == b'J' { b'I' } else { b })
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let a = v[i];
        match v.get(i + 1) {
            Some(&b) if b != a => {
                out.push([a, b]);
                i += 2;
            }
            _ => {
                out.push([a, b'X']);
                i += 1;
            }
        }
    }
    out
}

pub fn encrypt(key: &str, m: &str) -> String {
    let sq = Square::new(key);
    let mut out = Vec::new();
    for [a, b] in digraphs(m) {
        out.extend(sq.pair(a, b, 1));
    }
    String::from_utf8(out).unwrap()
}

pub fn decrypt(key: &str, c: &str) -> String {
    let sq = Square::new(key);
    let c = c.as_bytes();
    let mut out = Vec::new();
    for p in c.chunks(2) {
        out.extend(sq.pair(p[0], p[1], 4));
    }
    String::from_utf8(out).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wikipedia_vector() {
        let key = "playfair example";
        let m = "Hide the gold in the tree stump";
        let c = encrypt(key, m);
        assert_eq!(c, "BMODZBXDNABEKUDMUIXMMOUVIF");
        assert_eq!(decrypt(key, &c), "HIDETHEGOLDINTHETREXESTUMP");
    }
}
