//! 학습용 SPAKE2 (RFC 9382 구조, Ristretto255 그룹).
//! RFC 9382 의 공식 묶음(P-256 등)과는 그룹·M/N 상수가
//! 달라 상호 운용되지 않는다. 실전 사용 금지.
use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT as G;
use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use rand::rngs::OsRng;
use sha2::{Digest, Sha512};

/// 이산로그를 아무도 모르는 고정 점 M, N (해시-투-그룹).
pub fn m_point() -> RistrettoPoint {
    RistrettoPoint::hash_from_bytes::<Sha512>(b"book SPAKE2 M")
}
pub fn n_point() -> RistrettoPoint {
    RistrettoPoint::hash_from_bytes::<Sha512>(b"book SPAKE2 N")
}

/// 비밀번호 → 스칼라 w. 실전에서는 메모리 하드 함수를 쓴다.
pub fn password_scalar(pw: &[u8]) -> Scalar {
    Scalar::hash_from_bytes::<Sha512>(pw)
}

/// 한쪽 참가자의 진행 상태.
pub struct Party {
    x: Scalar,
    w: Scalar,
    is_a: bool,
    pub msg: [u8; 32],
}

impl Party {
    /// A 는 pA = x·G + w·M, B 는 pB = y·G + w·N 을 보낸다.
    pub fn start(pw: &[u8], is_a: bool) -> Party {
        let w = password_scalar(pw);
        let x = Scalar::random(&mut OsRng);
        let blind = if is_a { m_point() } else { n_point() };
        let p = x * G + w * blind;
        let msg = p.compress().to_bytes();
        Party { x, w, is_a, msg }
    }

    /// 상대 메시지로 공유 원소 K 를 구하고 전사본을 해시한다.
    pub fn finish(&self, peer: &[u8; 32]) -> Option<[u8; 64]> {
        let q = curve25519_dalek::ristretto::CompressedRistretto(*peer)
            .decompress()?;
        let unblind = if self.is_a { n_point() } else { m_point() };
        // K = x·(pB − w·N) = x·y·G
        let k = self.x * (q - self.w * unblind);
        let (pa, pb) = if self.is_a {
            (self.msg, *peer)
        } else {
            (*peer, self.msg)
        };
        let mut h = Sha512::new();
        for part in [&pa[..], &pb[..], k.compress().as_bytes()] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part);
        }
        h.update(self.w.as_bytes());
        Some(h.finalize().into())
    }
}

/// 공격자 관점: 기록한 전사본에 대해 후보 비밀번호를
/// 시험해 볼 수 있을까? x 를 모르므로 K 를 못 구한다.
/// 대신 능동 공격자는 한 번의 접속에 한 후보만 시험한다.
pub fn online_guess(guess: &[u8], victim_b: &Party) -> bool {
    let attacker = Party::start(guess, true);
    let ka = attacker.finish(&victim_b.msg);
    let kb = victim_b.finish(&attacker.msg);
    ka.is_some() && ka == kb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_password_same_key() {
        let a = Party::start(b"correct horse", true);
        let b = Party::start(b"correct horse", false);
        let ka = a.finish(&b.msg).unwrap();
        let kb = b.finish(&a.msg).unwrap();
        assert_eq!(ka, kb);
    }

    #[test]
    fn different_password_different_key() {
        let a = Party::start(b"correct horse", true);
        let b = Party::start(b"battery staple", false);
        assert_ne!(a.finish(&b.msg), b.finish(&a.msg));
    }

    #[test]
    fn one_guess_per_session() {
        let b = Party::start(b"1234", false);
        assert!(!online_guess(b"0000", &b));
        assert!(online_guess(b"1234", &b));
    }

    #[test]
    fn messages_look_random() {
        // 같은 비밀번호라도 매번 다른 메시지가 나간다.
        let a1 = Party::start(b"pw", true);
        let a2 = Party::start(b"pw", true);
        assert_ne!(a1.msg, a2.msg);
    }
}
