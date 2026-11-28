//! 봉투 암호화: DEK 로 데이터, KEK 로 DEK 를 감싼다.
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use zeroize::Zeroizing;

#[derive(Debug, PartialEq, Eq)]
pub enum EnvError {
    UnknownKek,
    KekNotUsable,
    Decrypt,
}

/// 저장되는 봉투. 평문 DEK 는 절대 들어가지 않는다.
#[derive(Clone, Debug)]
pub struct Envelope {
    pub kek_id: String,
    pub wrap_nonce: [u8; 12],
    pub wrapped_dek: Vec<u8>, // 32 + 16 태그
    pub data_nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("OS RNG");
    b
}

/// KEK 로 DEK 를 감싼다. AAD 에 kek_id 와 문맥을 묶는다.
pub fn wrap(
    kek: &[u8; 32],
    kek_id: &str,
    dek: &[u8; 32],
) -> ([u8; 12], Vec<u8>) {
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(kek));
    let n = random::<12>();
    let aad = format!("wrap|{kek_id}");
    let p = Payload {
        msg: dek,
        aad: aad.as_bytes(),
    };
    let w = c.encrypt(Nonce::from_slice(&n), p).unwrap();
    (n, w)
}

pub fn unwrap(
    kek: &[u8; 32],
    kek_id: &str,
    nonce: &[u8; 12],
    wrapped: &[u8],
) -> Result<Zeroizing<[u8; 32]>, EnvError> {
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(kek));
    let aad = format!("wrap|{kek_id}");
    let p = Payload {
        msg: wrapped,
        aad: aad.as_bytes(),
    };
    let d = c
        .decrypt(Nonce::from_slice(nonce), p)
        .map_err(|_| EnvError::Decrypt)?;
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&d);
    Ok(out)
}

/// 레코드 하나를 새 DEK 로 암호화한다.
pub fn seal_record(
    kek: &[u8; 32],
    kek_id: &str,
    aad: &[u8],
    msg: &[u8],
) -> Envelope {
    let dek = Zeroizing::new(random::<32>());
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&*dek));
    let dn = random::<12>();
    let ct = c
        .encrypt(Nonce::from_slice(&dn), Payload { msg, aad })
        .unwrap();
    let (wn, wd) = wrap(kek, kek_id, &dek);
    Envelope {
        kek_id: kek_id.into(),
        wrap_nonce: wn,
        wrapped_dek: wd,
        data_nonce: dn,
        ciphertext: ct,
    }
}

pub fn open_record(
    kek: &[u8; 32],
    env: &Envelope,
    aad: &[u8],
) -> Result<Vec<u8>, EnvError> {
    let dek = unwrap(kek, &env.kek_id, &env.wrap_nonce, &env.wrapped_dek)?;
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&*dek));
    let p = Payload {
        msg: &env.ciphertext,
        aad,
    };
    c.decrypt(Nonce::from_slice(&env.data_nonce), p)
        .map_err(|_| EnvError::Decrypt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_aad_binding() {
        let kek = random::<32>();
        let e = seal_record(&kek, "kek-1", b"user=42", b"secret");
        let m = open_record(&kek, &e, b"user=42").unwrap();
        assert_eq!(m, b"secret");
        // 다른 행으로 옮겨 붙이면 실패한다.
        assert!(open_record(&kek, &e, b"user=43").is_err());
    }

    #[test]
    fn kek_id_is_bound() {
        let kek = random::<32>();
        let mut e = seal_record(&kek, "kek-1", b"", b"x");
        e.kek_id = "kek-2".into();
        assert_eq!(open_record(&kek, &e, b""), Err(EnvError::Decrypt));
    }
}
