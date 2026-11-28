//! 봉투 암호화: KEK 가 DEK 를 감싸고,
//! DEK 가 데이터를 암호화한다.
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::{rngs::OsRng, RngCore};
use std::collections::HashMap;

/// 디스크에 저장되는 봉투 한 통.
#[derive(Clone, Debug)]
pub struct Envelope {
    pub kek_id: String,
    pub wrapped_dek: Vec<u8>, // nonce(12) || ct || tag
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    UnknownKek,
    Crypto,
}

/// 장난감 KMS. 실제로는 HSM 안에 KEK 가
/// 있고 밖으로 나오지 않는다.
#[derive(Default)]
pub struct ToyKms {
    keks: HashMap<String, [u8; 32]>,
}

fn seal(key: &[u8; 32], aad: &[u8], pt: &[u8]) -> Vec<u8> {
    let c = Aes256Gcm::new(key.into());
    let mut n = [0u8; 12];
    OsRng.fill_bytes(&mut n);
    let ct = c
        .encrypt(Nonce::from_slice(&n), Payload { msg: pt, aad })
        .expect("seal");
    [n.as_slice(), &ct].concat()
}

fn open(key: &[u8; 32], aad: &[u8], blob: &[u8]) -> Result<Vec<u8>, Error> {
    if blob.len() < 12 {
        return Err(Error::Crypto);
    }
    let (n, ct) = blob.split_at(12);
    let c = Aes256Gcm::new(key.into());
    let p = Payload { msg: ct, aad };
    c.decrypt(Nonce::from_slice(n), p)
        .map_err(|_| Error::Crypto)
}

impl ToyKms {
    pub fn create_kek(&mut self, id: &str) {
        let mut k = [0u8; 32];
        OsRng.fill_bytes(&mut k);
        self.keks.insert(id.to_string(), k);
    }

    /// GenerateDataKey: 평문 DEK 와 감싼 DEK 를 함께 준다.
    pub fn generate_data_key(
        &self,
        id: &str,
        ctx: &[u8],
    ) -> Result<([u8; 32], Vec<u8>), Error> {
        let kek = self.keks.get(id).ok_or(Error::UnknownKek)?;
        let mut dek = [0u8; 32];
        OsRng.fill_bytes(&mut dek);
        Ok((dek, seal(kek, ctx, &dek)))
    }

    /// Decrypt: 감싼 DEK 를 풀어 준다. ctx 가 다르면 실패.
    pub fn unwrap(
        &self,
        id: &str,
        ctx: &[u8],
        wrapped: &[u8],
    ) -> Result<[u8; 32], Error> {
        let kek = self.keks.get(id).ok_or(Error::UnknownKek)?;
        let v = open(kek, ctx, wrapped)?;
        v.try_into().map_err(|_| Error::Crypto)
    }
}

/// 레코드 하나를 봉투로 암호화한다.
pub fn encrypt_record(
    kms: &ToyKms,
    kek_id: &str,
    ctx: &[u8],
    data: &[u8],
) -> Result<Envelope, Error> {
    let (dek, wrapped_dek) = kms.generate_data_key(kek_id, ctx)?;
    let blob = seal(&dek, ctx, data);
    // 평문 DEK 는 여기서 버려진다(실전: zeroize).
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&blob[..12]);
    Ok(Envelope {
        kek_id: kek_id.to_string(),
        wrapped_dek,
        nonce,
        ciphertext: blob[12..].to_vec(),
    })
}

pub fn decrypt_record(
    kms: &ToyKms,
    ctx: &[u8],
    env: &Envelope,
) -> Result<Vec<u8>, Error> {
    let dek = kms.unwrap(&env.kek_id, ctx, &env.wrapped_dek)?;
    let blob = [env.nonce.as_slice(), &env.ciphertext].concat();
    open(&dek, ctx, &blob)
}

/// KEK 교체: 데이터는 건드리지 않고 DEK 만 다시 감싼다.
pub fn rewrap(
    kms: &ToyKms,
    new_id: &str,
    ctx: &[u8],
    env: &mut Envelope,
) -> Result<(), Error> {
    let dek = kms.unwrap(&env.kek_id, ctx, &env.wrapped_dek)?;
    let kek = kms.keks.get(new_id).ok_or(Error::UnknownKek)?;
    env.wrapped_dek = seal(kek, ctx, &dek);
    env.kek_id = new_id.to_string();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_rotation() {
        let mut kms = ToyKms::default();
        kms.create_kek("kek-2025");
        kms.create_kek("kek-2026");
        let ctx = b"table=users;row=42";
        let mut e =
            encrypt_record(&kms, "kek-2025", ctx, b"secret").unwrap();
        let before = e.ciphertext.clone();
        rewrap(&kms, "kek-2026", ctx, &mut e).unwrap();
        assert_eq!(e.ciphertext, before); // 데이터 불변
        assert_eq!(decrypt_record(&kms, ctx, &e).unwrap(), b"secret");
    }

    #[test]
    fn context_binding() {
        let mut kms = ToyKms::default();
        kms.create_kek("k");
        let e = encrypt_record(&kms, "k", b"row=42", b"x").unwrap();
        // 다른 행으로 옮겨 붙이면 풀리지 않는다.
        let r = decrypt_record(&kms, b"row=43", &e);
        assert_eq!(r, Err(Error::Crypto));
    }
}
