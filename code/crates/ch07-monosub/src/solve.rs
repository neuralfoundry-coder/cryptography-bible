//! 일반 치환 암호를 언덕 오르기(hill climbing)로 푼다.
use crate::classic::{normalize, Key};
use crate::freq::counts;

/// 바이그램 로그 확률 표 (가법 평활화).
pub struct Bigram([[f64; 26]; 26]);

impl Bigram {
    pub fn train(text: &str) -> Self {
        let v = normalize(text);
        let mut t = [[1.0f64; 26]; 26];
        for w in v.windows(2) {
            t[w[0] as usize][w[1] as usize] += 1.0;
        }
        let total = (v.len() + 676) as f64;
        for row in t.iter_mut() {
            for x in row.iter_mut() {
                *x = (*x / total).ln();
            }
        }
        Bigram(t)
    }

    /// 평문 후보의 로그 가능도.
    pub fn score(&self, p: &[u8]) -> f64 {
        p.windows(2)
            .map(|w| self.0[w[0] as usize][w[1] as usize])
            .sum()
    }
}

/// 작은 결정적 난수 생성기(xorshift64).
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn apply(dec: &Key, c: &[u8], out: &mut Vec<u8>) {
    out.clear();
    out.extend(c.iter().map(|&y| dec[y as usize]));
}

/// 빈도 순위로 초기 복호 키를 만든다.
pub fn initial_key(c: &[u8]) -> Key {
    const ORDER: &[u8; 26] = b"ETAOINSRHLDCUMFPGWYBVKXJQZ";
    let cnt = counts(c);
    let mut idx: Vec<usize> = (0..26).collect();
    idx.sort_by(|&a, &b| cnt[b].cmp(&cnt[a]));
    let mut dec = [0u8; 26];
    for (rank, &ci) in idx.iter().enumerate() {
        dec[ci] = ORDER[rank] - b'A';
    }
    dec
}

/// 복호 키(암호문자 -> 평문자)를 찾는다.
pub fn solve(c: &[u8], lm: &Bigram, restarts: usize) -> Key {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut buf = Vec::new();
    let mut best_key = initial_key(c);
    apply(&best_key, c, &mut buf);
    let mut best = lm.score(&buf);
    for r in 0..restarts {
        let mut key = best_key;
        if r > 0 {
            for _ in 0..3 {
                key.swap(rng.below(26), rng.below(26));
            }
        }
        apply(&key, c, &mut buf);
        let mut cur = lm.score(&buf);
        let mut stale = 0;
        while stale < 2000 {
            let (i, j) = (rng.below(26), rng.below(26));
            key.swap(i, j);
            apply(&key, c, &mut buf);
            let s = lm.score(&buf);
            if s > cur {
                cur = s;
                stale = 0;
            } else {
                key.swap(i, j);
                stale += 1;
            }
        }
        if cur > best {
            best = cur;
            best_key = key;
        }
    }
    best_key
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic::{keyword_key, sub_enc};
    use crate::corpus::SAMPLE;

    #[test]
    fn hill_climb_recovers_text() {
        let lm = Bigram::train(SAMPLE);
        let m = normalize(&SAMPLE[200..1400]);
        let key = keyword_key("CRYPTANALYSIS");
        let c = sub_enc(&m, &key);
        let dec = solve(&c, &lm, 20);
        let mut out = Vec::new();
        apply(&dec, &c, &mut out);
        let ok = out.iter().zip(&m).filter(|(a, b)| a == b).count();
        assert!(ok * 100 / m.len() >= 90, "ok={ok}/{}", m.len());
    }
}
