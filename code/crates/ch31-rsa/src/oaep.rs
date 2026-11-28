//! RSA-OAEP (RFC 8017 7.1), 해시는 SHA-256, MGF1-SHA-256
use crate::textbook::{decrypt_crt, encrypt, PrivateKey, PublicKey};
use num_bigint::BigUint;
use rand::RngCore;
use sha2::{Digest, Sha256};

pub const HLEN: usize = 32;

/// MGF1: seed || 카운터 를 해시해 원하는 길이의 마스크를 만든다.
pub fn mgf1(seed: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + HLEN);
    let mut counter: u32 = 0;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(seed);
        h.update(counter.to_be_bytes());
        out.extend_from_slice(&h.finalize());
        counter += 1;
    }
    out.truncate(len);
    out
}

pub fn xor_into(dst: &mut [u8], mask: &[u8]) {
    for (d, m) in dst.iter_mut().zip(mask) {
        *d ^= m;
    }
}

/// 정수를 길이 k 바이트 빅엔디언 문자열로 (I2OSP)
pub fn i2osp(x: &BigUint, k: usize) -> Option<Vec<u8>> {
    let b = x.to_bytes_be();
    if b.len() > k {
        return None;
    }
    let mut v = vec![0u8; k - b.len()];
    v.extend_from_slice(&b);
    Some(v)
}

/// EM = 0x00 || maskedSeed || maskedDB
pub fn encode(
    msg: &[u8],
    label: &[u8],
    k: usize,
    seed: &[u8; HLEN],
) -> Option<Vec<u8>> {
    if k < 2 * HLEN + 2 || msg.len() > k - 2 * HLEN - 2 {
        return None; // 메시지가 너무 길다
    }
    // DB = lHash || PS(0x00...) || 0x01 || M
    let mut db = Sha256::digest(label).to_vec();
    db.resize(k - HLEN - 2 - msg.len(), 0);
    db.push(0x01);
    db.extend_from_slice(msg);
    xor_into(&mut db, &mgf1(seed, db.len()));
    let mut masked_seed = seed.to_vec();
    xor_into(&mut masked_seed, &mgf1(&db, HLEN));
    let mut em = vec![0x00];
    em.extend(masked_seed);
    em.extend(db);
    Some(em)
}

/// 실패 원인을 구분하지 않고 None 하나만 돌려준다 (망거 공격 방지).
pub fn decode(em: &[u8], label: &[u8], k: usize) -> Option<Vec<u8>> {
    if em.len() != k || k < 2 * HLEN + 2 {
        return None;
    }
    let mut seed = em[1..1 + HLEN].to_vec();
    let mut db = em[1 + HLEN..].to_vec();
    xor_into(&mut seed, &mgf1(&db, HLEN));
    xor_into(&mut db, &mgf1(&seed, db.len()));
    let lhash = Sha256::digest(label);
    // 모든 검사를 끝까지 수행하고 결과만 OR 로 합친다.
    let mut bad = em[0] as u32;
    for i in 0..HLEN {
        bad |= (db[i] ^ lhash[i]) as u32;
    }
    let (mut idx, mut found) = (0usize, 0u32);
    for (i, &b) in db[HLEN..].iter().enumerate() {
        let one = (b == 0x01) as u32;
        let zero = (b == 0x00) as u32;
        let first = one & (1 - found);
        idx |= i * first as usize;
        bad |= (1 - found) & (1 - one) & (1 - zero);
        found |= one;
    }
    if bad != 0 || found == 0 {
        return None;
    }
    Some(db[HLEN + idx + 1..].to_vec())
}

pub fn modulus_len(n: &BigUint) -> usize {
    ((n.bits() + 7) / 8) as usize
}

pub fn rsa_oaep_encrypt<R: RngCore>(
    pk: &PublicKey,
    msg: &[u8],
    label: &[u8],
    rng: &mut R,
) -> Option<Vec<u8>> {
    let k = modulus_len(&pk.n);
    let mut seed = [0u8; HLEN];
    rng.fill_bytes(&mut seed);
    let em = encode(msg, label, k, &seed)?;
    let c = encrypt(pk, &BigUint::from_bytes_be(&em));
    i2osp(&c, k)
}

pub fn rsa_oaep_decrypt(
    sk: &PrivateKey,
    ct: &[u8],
    label: &[u8],
) -> Option<Vec<u8>> {
    let k = modulus_len(&sk.n);
    let c = BigUint::from_bytes_be(ct);
    if ct.len() != k || c >= sk.n {
        return None;
    }
    let em = i2osp(&decrypt_crt(sk, &c), k)?;
    decode(&em, label, k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textbook::generate;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn encode_decode_roundtrip() {
        let seed = [7u8; HLEN];
        let em = encode(b"hello", b"", 128, &seed).unwrap();
        assert_eq!(em.len(), 128);
        assert_eq!(em[0], 0);
        assert_eq!(decode(&em, b"", 128).unwrap(), b"hello");
        assert!(decode(&em, b"other label", 128).is_none());
    }

    #[test]
    fn length_limit() {
        // k=128: 최대 128 - 66 = 62 바이트
        let seed = [0u8; HLEN];
        assert!(encode(&[1u8; 62], b"", 128, &seed).is_some());
        assert!(encode(&[1u8; 63], b"", 128, &seed).is_none());
    }

    #[test]
    fn rsa_oaep_roundtrip_and_randomized() {
        let mut rng = StdRng::seed_from_u64(310);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let c1 = rsa_oaep_encrypt(&pk, b"attack", b"", &mut rng).unwrap();
        let c2 = rsa_oaep_encrypt(&pk, b"attack", b"", &mut rng).unwrap();
        assert_ne!(c1, c2); // 확률적 암호화
        let m = rsa_oaep_decrypt(&sk, &c1, b"").unwrap();
        assert_eq!(m, b"attack");
        let mut bad = c1.clone();
        bad[50] ^= 1;
        assert!(rsa_oaep_decrypt(&sk, &bad, b"").is_none());
    }
}
