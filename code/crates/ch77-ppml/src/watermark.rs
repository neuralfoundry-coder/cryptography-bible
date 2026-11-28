//! Kirchenbauer 외(2023) 녹색 목록 워터마크의 축소판
use crate::prg::TestRng;
use sha2::{Digest, Sha256};

pub const VOCAB: u32 = 1000;
pub const GAMMA: f64 = 0.25; // 녹색 비율

/// 직전 토큰과 비밀 키로 정해지는 녹색 여부
pub fn is_green(key: &[u8], prev: u32, tok: u32) -> bool {
    let mut h = Sha256::new();
    h.update(key);
    h.update(prev.to_le_bytes());
    h.update(tok.to_le_bytes());
    let d = h.finalize();
    let v = u32::from_le_bytes(d[..4].try_into().unwrap());
    (v as f64) < GAMMA * u32::MAX as f64
}

/// 장난감 언어모델: 후보 k 개를 뽑고(무작위 로짓 대용),
/// 워터마크가 켜지면 녹색 후보를 강하게 선호한다.
pub fn generate(
    key: Option<&[u8]>,
    len: usize,
    rng: &mut TestRng,
) -> Vec<u32> {
    let mut out = vec![0u32];
    for _ in 0..len {
        let prev = *out.last().unwrap();
        let cands: Vec<u32> = (0..4)
            .map(|_| (rng.next_u64() % VOCAB as u64) as u32)
            .collect();
        let pick = match key {
            Some(k) => cands
                .iter()
                .copied()
                .find(|&c| is_green(k, prev, c))
                .unwrap_or(cands[0]),
            None => cands[0],
        };
        out.push(pick);
    }
    out
}

/// 탐지 z 점수: (녹색 수 - γT) / sqrt(T γ (1-γ))
pub fn z_score(key: &[u8], toks: &[u32]) -> f64 {
    let t = (toks.len() - 1) as f64;
    let g = toks
        .windows(2)
        .filter(|w| is_green(key, w[0], w[1]))
        .count() as f64;
    (g - GAMMA * t) / (t * GAMMA * (1.0 - GAMMA)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_watermark() {
        let key = b"secret-wm-key";
        let mut rng = TestRng(5);
        let wm = generate(Some(key), 200, &mut rng);
        let plain = generate(None, 200, &mut rng);
        let (zw, zp) = (z_score(key, &wm), z_score(key, &plain));
        assert!(zw > 8.0, "zw={zw}");
        assert!(zp.abs() < 4.0, "zp={zp}");
        // 다른 키로는 탐지되지 않는다
        assert!(z_score(b"other", &wm).abs() < 4.0);
    }

    #[test]
    fn paraphrase_weakens() {
        let key = b"secret-wm-key";
        let mut rng = TestRng(8);
        let mut wm = generate(Some(key), 200, &mut rng);
        let z0 = z_score(key, &wm);
        // 토큰 절반을 다른 단어로 바꾸는 '패러프레이즈'
        for i in (1..wm.len()).step_by(2) {
            wm[i] = (rng.next_u64() % VOCAB as u64) as u32;
        }
        let z1 = z_score(key, &wm);
        assert!(z1 < z0 / 2.0, "z0={z0} z1={z1}");
    }
}
