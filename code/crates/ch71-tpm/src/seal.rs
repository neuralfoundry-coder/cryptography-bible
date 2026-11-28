//! 봉인(sealing): PCR 값이 같을 때만 풀리는 비밀.
use crate::pcr::{composite, Hash, Tpm};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;

/// TPM 내부의 저장 루트 키(SRK) 시드라고 가정.
pub struct Srk(pub [u8; 32]);

fn key(srk: &Srk, policy: &Hash) -> Aes256Gcm {
    let hk = Hkdf::<Sha256>::new(Some(policy), &srk.0);
    let mut k = [0u8; 32];
    hk.expand(b"seal", &mut k).unwrap();
    Aes256Gcm::new(&k.into())
}

pub struct Blob {
    pub sel: Vec<usize>,
    pub policy: Hash,
    pub ct: Vec<u8>,
}

pub fn seal(srk: &Srk, policy: Hash, sel: &[usize], s: &[u8]) -> Blob {
    let n = Nonce::from_slice(&[0u8; 12]); // 키가 정책마다 다름
    let ct = key(srk, &policy).encrypt(n, s).unwrap();
    Blob {
        sel: sel.to_vec(),
        policy,
        ct,
    }
}

/// 현재 PCR 로 정책을 다시 계산해 일치할 때만 연다.
pub fn unseal(srk: &Srk, t: &Tpm, b: &Blob) -> Option<Vec<u8>> {
    let now = composite(&t.pcrs, &b.sel);
    if now != b.policy {
        return None;
    }
    let n = Nonce::from_slice(&[0u8; 12]);
    key(srk, &now).decrypt(n, b.ct.as_slice()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boot(k: &[u8]) -> Tpm {
        let mut t = Tpm::default();
        t.measure(0, "fw", b"fw");
        t.measure(4, "kernel", k);
        t
    }

    #[test]
    fn disk_key_released_only_to_good_boot() {
        let srk = Srk([9; 32]);
        let good = boot(b"linux");
        let pol = composite(&good.pcrs, &[0, 4]);
        let b = seal(&srk, pol, &[0, 4], b"volume master key");
        assert_eq!(unseal(&srk, &good, &b).unwrap(), b"volume master key");
        assert!(unseal(&srk, &boot(b"evil"), &b).is_none());
    }
}
