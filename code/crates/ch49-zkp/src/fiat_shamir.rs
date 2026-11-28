//! 피아트–샤미르 변환: 도전 c 를 해시로 만든다.
use crate::group::*;
use crate::schnorr::{commit, respond};
use rand::Rng;
use sha2::{Digest, Sha256};

/// 비상호작용 증명 (t, s)
#[derive(Clone, Copy, Debug)]
pub struct Proof {
    pub t: u64,
    pub s: u64,
}

/// 강한 FS: 문맥·생성원·공개키·커밋을 모두 해시
pub fn challenge(ctx: &[u8], y: u64, t: u64) -> u64 {
    let mut h = Sha256::new();
    h.update(b"ch49-schnorr-v1");
    h.update((ctx.len() as u64).to_be_bytes());
    h.update(ctx);
    for v in [P, G, y, t] {
        h.update(v.to_be_bytes());
    }
    let d = h.finalize();
    let mut b = [0u8; 16];
    b.copy_from_slice(&d[..16]);
    (u128::from_be_bytes(b) % Q as u128) as u64
}

/// 약한 FS: 공개키 y 를 빠뜨린 잘못된 도전
pub fn weak_challenge(t: u64) -> u64 {
    let d = Sha256::digest(t.to_be_bytes());
    let mut b = [0u8; 16];
    b.copy_from_slice(&d[..16]);
    (u128::from_be_bytes(b) % Q as u128) as u64
}

pub fn prove<R: Rng>(rng: &mut R, ctx: &[u8], x: u64) -> Proof {
    let y = powm(G, x, P);
    let cm = commit(rng);
    let c = challenge(ctx, y, cm.t);
    Proof {
        t: cm.t,
        s: respond(&cm, x, c),
    }
}

pub fn verify(ctx: &[u8], y: u64, pf: &Proof) -> bool {
    let c = challenge(ctx, y, pf.t);
    crate::schnorr::verify(y, pf.t, c, pf.s)
}

/// 약한 FS 검증기 (y 를 해시하지 않는다)
pub fn weak_verify(y: u64, pf: &Proof) -> bool {
    let c = weak_challenge(pf.t);
    crate::schnorr::verify(y, pf.t, c, pf.s)
}

/// 약한 FS 위조: 아무 t, s 를 먼저 고르고
/// y = (g^s / t)^(1/c) 를 거꾸로 계산한다.
/// 공격자는 y 의 이산로그를 모르지만 증명은 통과한다.
pub fn forge_weak<R: Rng>(rng: &mut R) -> (u64, Proof) {
    let r = rng.gen_range(1..Q);
    let t = powm(G, r, P);
    let s = rng.gen_range(1..Q);
    let c = weak_challenge(t);
    // y = g^((s - r)/c): 지수를 계산했지만
    // 증명 '대상'을 증명 뒤에 고른 것이 핵심이다.
    let e = mulm(subm(s, r, Q), invm(c, Q), Q);
    let y = powm(G, e, P);
    (y, Proof { t, s })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn nizk_roundtrip() {
        let mut rng = StdRng::seed_from_u64(7);
        let x = rng.gen_range(1..Q);
        let y = powm(G, x, P);
        let pf = prove(&mut rng, b"login:alice", x);
        assert!(verify(b"login:alice", y, &pf));
        // 다른 문맥으로 재사용하면 실패
        assert!(!verify(b"login:bob", y, &pf));
    }

    #[test]
    fn weak_fs_is_forgeable() {
        let mut rng = StdRng::seed_from_u64(8);
        let (y, pf) = forge_weak(&mut rng);
        assert!(weak_verify(y, &pf));
        // 강한 FS 는 y 가 해시에 들어가 위조가 깨진다
        assert!(!verify(b"", y, &pf));
    }
}
