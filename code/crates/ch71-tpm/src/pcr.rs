//! PCR 뱅크와 확장(extend), 이벤트 로그 재생.
use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

pub fn sha256(data: &[u8]) -> Hash {
    Sha256::digest(data).into()
}

/// PCR_new = H(PCR_old || measurement)
pub fn extend(pcr: &Hash, m: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update(pcr);
    h.update(m);
    h.finalize().into()
}

/// 이벤트 로그 한 줄: 어느 PCR 에 무엇을 측정했나.
#[derive(Clone, Debug)]
pub struct Event {
    pub pcr: usize,
    pub desc: String,
    pub digest: Hash,
}

/// SHA-256 뱅크 하나(PCR 0..23). 리셋 시 모두 0.
pub struct Tpm {
    pub pcrs: [Hash; 24],
    pub log: Vec<Event>,
}

impl Default for Tpm {
    fn default() -> Self {
        Tpm {
            pcrs: [[0; 32]; 24],
            log: Vec::new(),
        }
    }
}

impl Tpm {
    /// 부팅 단계가 다음 단계를 실행하기 *전에* 부른다.
    pub fn measure(&mut self, pcr: usize, desc: &str, img: &[u8]) {
        let d = sha256(img);
        self.pcrs[pcr] = extend(&self.pcrs[pcr], &d);
        self.log.push(Event {
            pcr,
            desc: desc.into(),
            digest: d,
        });
    }
}

/// 검증자 측: 로그만으로 PCR 값을 다시 계산한다.
pub fn replay(log: &[Event]) -> [Hash; 24] {
    let mut p = [[0u8; 32]; 24];
    for e in log {
        p[e.pcr] = extend(&p[e.pcr], &e.digest);
    }
    p
}

/// 선택한 PCR 들을 이어 붙여 해시한 값(TPM2 의
/// pcrDigest 와 같은 방식).
pub fn composite(p: &[Hash; 24], sel: &[usize]) -> Hash {
    let mut h = Sha256::new();
    for &i in sel {
        h.update(p[i]);
    }
    h.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boot(kernel: &[u8]) -> Tpm {
        let mut t = Tpm::default();
        t.measure(0, "UEFI firmware", b"fw v1.2");
        t.measure(4, "bootloader", b"grub 2.12");
        t.measure(4, "kernel", kernel);
        t.measure(7, "secure boot db", b"db: vendor ca");
        t
    }

    #[test]
    fn replay_matches() {
        let t = boot(b"linux 6.12");
        assert_eq!(replay(&t.log), t.pcrs);
    }

    #[test]
    fn order_matters() {
        let a = extend(&extend(&[0; 32], &[1; 32]), &[2; 32]);
        let b = extend(&extend(&[0; 32], &[2; 32]), &[1; 32]);
        assert_ne!(a, b);
    }

    #[test]
    fn tampered_kernel_changes_pcr4_only() {
        let (g, e) = (boot(b"linux 6.12"), boot(b"evil"));
        assert_eq!(g.pcrs[0], e.pcrs[0]);
        assert_ne!(g.pcrs[4], e.pcrs[4]);
    }

    #[test]
    fn known_first_extend() {
        // PCR0 = H(0^32 || H(""))
        let h = hex::encode(extend(&[0; 32], &sha256(b"")));
        let mut v = vec![0u8; 32];
        v.extend(sha256(b""));
        assert_eq!(h, hex::encode(sha256(&v)));
    }
}
