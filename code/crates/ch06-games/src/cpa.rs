//! IND-CPA 게임: 결정적 암호는 진다.
use crate::{coin, rand_bytes};
use sha2::{Digest, Sha256};

/// 16바이트 결정적 "암호": 같은 평문 → 같은 암호문.
pub fn det_enc(k: &[u8; 16], m: &[u8; 16]) -> [u8; 16] {
    let h = Sha256::new().chain_update(k).chain_update(m).finalize();
    let mut c = [0u8; 16];
    for i in 0..16 {
        c[i] = m[i] ^ h[i]; // 복호 불가지만 게임엔 충분
    }
    c
}

/// 논스를 섞은 확률적 암호: c = (r, m ⊕ H(k‖r)).
pub fn rand_enc(k: &[u8; 16], m: &[u8; 16]) -> ([u8; 16], [u8; 16]) {
    let r: [u8; 16] = rand_bytes();
    let h = Sha256::new().chain_update(k).chain_update(r).finalize();
    let mut c = [0u8; 16];
    for i in 0..16 {
        c[i] = m[i] ^ h[i];
    }
    (r, c)
}

pub fn rand_dec(k: &[u8; 16], rc: &([u8; 16], [u8; 16])) -> [u8; 16] {
    let h = Sha256::new().chain_update(k).chain_update(rc.0).finalize();
    let mut m = [0u8; 16];
    for i in 0..16 {
        m[i] = rc.1[i] ^ h[i];
    }
    m
}

/// 결정적 암호에 대한 CPA 게임 한 판. 적이 이기면 true.
pub fn cpa_round_det() -> bool {
    let k: [u8; 16] = rand_bytes();
    let (m0, m1) = ([0u8; 16], [1u8; 16]);
    // 1) 적은 오라클에 m0 를 미리 물어 본다.
    let c0 = det_enc(&k, &m0);
    // 2) 도전자는 b 를 뽑아 m_b 를 암호화한다.
    let b = coin();
    let c = det_enc(&k, if b { &m1 } else { &m0 });
    // 3) 적은 c == c0 이면 0 이라고 답한다.
    let guess = c != c0;
    guess == b
}

/// 같은 공격을 확률적 암호에 적용한 한 판.
pub fn cpa_round_rand() -> bool {
    let k: [u8; 16] = rand_bytes();
    let (m0, m1) = ([0u8; 16], [1u8; 16]);
    let c0 = rand_enc(&k, &m0);
    let b = coin();
    let c = rand_enc(&k, if b { &m1 } else { &m0 });
    let guess = c.1 != c0.1;
    guess == b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advantage;

    #[test]
    fn deterministic_loses_cpa() {
        let n = 2000;
        let w = (0..n).filter(|_| cpa_round_det()).count() as u32;
        assert_eq!(advantage(w, n), 1.0);
    }

    #[test]
    fn randomized_resists_same_attack() {
        let n = 4000;
        let w = (0..n).filter(|_| cpa_round_rand()).count() as u32;
        assert!(advantage(w, n) < 0.1, "{}", advantage(w, n));
    }

    #[test]
    fn randomized_roundtrip() {
        let k: [u8; 16] = rand_bytes();
        let m = *b"YELLOW SUBMARINE";
        assert_eq!(rand_dec(&k, &rand_enc(&k, &m)), m);
    }
}
