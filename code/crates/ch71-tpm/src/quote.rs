//! 원격 증명: 증명 키(AK)로 서명한 quote 와 검증자.
use crate::pcr::{composite, replay, Event, Hash, Tpm};
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};

pub struct Quote {
    pub nonce: [u8; 32],
    pub sel: Vec<usize>,
    pub digest: Hash,
    pub sig: Signature,
}

fn body(nonce: &[u8; 32], sel: &[usize], d: &Hash) -> Vec<u8> {
    // 실제 TPMS_ATTEST 를 단순화: 마커 || nonce || sel || d
    let mut b = b"TPM2QUOTE".to_vec();
    b.extend(nonce);
    b.extend(sel.iter().map(|&i| i as u8));
    b.extend(d);
    b
}

/// TPM 안: AK 는 TPM 밖으로 나가지 않는다.
pub fn quote(
    t: &Tpm,
    ak: &SigningKey,
    n: [u8; 32],
    sel: &[usize],
) -> Quote {
    let digest = composite(&t.pcrs, sel);
    let sig = ak.sign(&body(&n, sel, &digest));
    Quote {
        nonce: n,
        sel: sel.to_vec(),
        digest,
        sig,
    }
}

#[derive(Debug, PartialEq)]
pub enum Fail {
    BadSig,
    StaleNonce,
    LogMismatch,
    Policy(String),
}

/// 검증자: 서명 → 신선도 → 로그 재생 → 정책.
pub fn verify(
    q: &Quote,
    ak: &VerifyingKey,
    nonce: &[u8; 32],
    log: &[Event],
    allowed: &[Hash],
) -> Result<(), Fail> {
    ak.verify(&body(&q.nonce, &q.sel, &q.digest), &q.sig)
        .map_err(|_| Fail::BadSig)?;
    if &q.nonce != nonce {
        return Err(Fail::StaleNonce);
    }
    if composite(&replay(log), &q.sel) != q.digest {
        return Err(Fail::LogMismatch);
    }
    for e in log.iter().filter(|e| q.sel.contains(&e.pcr)) {
        if !allowed.contains(&e.digest) {
            return Err(Fail::Policy(e.desc.clone()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcr::sha256;
    use rand_core::OsRng;

    fn setup(k: &[u8]) -> (Tpm, SigningKey) {
        let mut t = Tpm::default();
        t.measure(0, "fw", b"fw v1.2");
        t.measure(4, "kernel", k);
        (t, SigningKey::random(&mut OsRng))
    }

    fn golden() -> Vec<Hash> {
        vec![sha256(b"fw v1.2"), sha256(b"linux 6.12")]
    }

    #[test]
    fn honest_platform_passes() {
        let (t, ak) = setup(b"linux 6.12");
        let q = quote(&t, &ak, [7; 32], &[0, 4]);
        let r = verify(&q, ak.verifying_key(), &[7; 32], &t.log, &golden());
        assert_eq!(r, Ok(()));
    }

    #[test]
    fn replay_attack_rejected() {
        let (t, ak) = setup(b"linux 6.12");
        let old = quote(&t, &ak, [1; 32], &[0, 4]);
        let r =
            verify(&old, ak.verifying_key(), &[2; 32], &t.log, &golden());
        assert_eq!(r, Err(Fail::StaleNonce));
    }

    #[test]
    fn lying_log_rejected() {
        // 악성 커널로 부팅한 뒤 정상 로그를 내민다.
        let (bad, ak) = setup(b"rootkit");
        let (good, _) = setup(b"linux 6.12");
        let q = quote(&bad, &ak, [3; 32], &[0, 4]);
        let r =
            verify(&q, ak.verifying_key(), &[3; 32], &good.log, &golden());
        assert_eq!(r, Err(Fail::LogMismatch));
    }

    #[test]
    fn honest_log_but_unknown_kernel() {
        let (bad, ak) = setup(b"rootkit");
        let q = quote(&bad, &ak, [3; 32], &[0, 4]);
        let r =
            verify(&q, ak.verifying_key(), &[3; 32], &bad.log, &golden());
        assert_eq!(r, Err(Fail::Policy("kernel".into())));
    }
}
