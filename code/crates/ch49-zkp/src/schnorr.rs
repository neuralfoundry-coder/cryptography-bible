//! 슈노르 시그마 프로토콜: "y = g^x 의 x 를 안다"
use crate::group::*;
use rand::Rng;

/// 증명자의 첫 메시지 상태 (커밋 t 와 비밀 난수 r)
pub struct Commit {
    pub t: u64,
    r: u64,
}

/// 1단계: 커밋 t = g^r
pub fn commit<R: Rng>(rng: &mut R) -> Commit {
    let r = rng.gen_range(1..Q);
    Commit {
        t: powm(G, r, P),
        r,
    }
}

/// 3단계: 응답 s = r + c·x mod q
pub fn respond(cm: &Commit, x: u64, c: u64) -> u64 {
    addm(cm.r, mulm(c % Q, x, Q), Q)
}

/// 검증: g^s == t · y^c
pub fn verify(y: u64, t: u64, c: u64, s: u64) -> bool {
    if !is_element(y) || !is_element(t) {
        return false;
    }
    powm(G, s, P) == mulm(t, powm(y, c % Q, P), P)
}

/// 시뮬레이터: x 없이 (t, c, s) 를 만든다.
/// s, c 를 먼저 고르고 t = g^s · y^(-c) 로 맞춘다.
pub fn simulate<R: Rng>(rng: &mut R, y: u64) -> (u64, u64, u64) {
    let c = rng.gen_range(0..Q);
    let s = rng.gen_range(0..Q);
    let yc = powm(y, c, P);
    let t = mulm(powm(G, s, P), invm(yc, P), P);
    (t, c, s)
}

/// 특수 건전성 추출기: 같은 t 에 대한 두 응답에서 x
/// x = (s1 - s2) / (c1 - c2) mod q
pub fn extract(c1: u64, s1: u64, c2: u64, s2: u64) -> u64 {
    let num = subm(s1, s2, Q);
    let den = subm(c1, c2, Q);
    mulm(num, invm(den, Q), Q)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    fn keypair(rng: &mut StdRng) -> (u64, u64) {
        let x = rng.gen_range(1..Q);
        (x, powm(G, x, P))
    }

    #[test]
    fn honest_run_accepts() {
        let mut rng = StdRng::seed_from_u64(49);
        let (x, y) = keypair(&mut rng);
        for _ in 0..20 {
            let cm = commit(&mut rng);
            let c = rng.gen_range(0..Q);
            let s = respond(&cm, x, c);
            assert!(verify(y, cm.t, c, s));
        }
    }

    #[test]
    fn wrong_secret_rejects() {
        let mut rng = StdRng::seed_from_u64(1);
        let (x, y) = keypair(&mut rng);
        let cm = commit(&mut rng);
        let s = respond(&cm, x + 1, 77);
        assert!(!verify(y, cm.t, 77, s));
    }

    #[test]
    fn simulated_transcripts_verify() {
        let mut rng = StdRng::seed_from_u64(2);
        let (_, y) = keypair(&mut rng);
        for _ in 0..20 {
            let (t, c, s) = simulate(&mut rng, y);
            assert!(verify(y, t, c, s));
        }
    }

    #[test]
    fn nonce_reuse_leaks_secret() {
        let mut rng = StdRng::seed_from_u64(3);
        let (x, _) = keypair(&mut rng);
        let cm = commit(&mut rng);
        let (c1, c2) = (1111, 2222);
        let s1 = respond(&cm, x, c1);
        let s2 = respond(&cm, x, c2);
        assert_eq!(extract(c1, s1, c2, s2), x);
    }
}
