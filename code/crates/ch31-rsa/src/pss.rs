//! RSASSA-PSS (RFC 8017 8.1, 9.1) — SHA-256, 솔트 32바이트
use crate::oaep::{i2osp, mgf1, modulus_len, xor_into, HLEN};
use crate::textbook::{decrypt_crt, PrivateKey, PublicKey};
use num_bigint::BigUint;
use rand::RngCore;
use sha2::{Digest, Sha256};

pub const SLEN: usize = 32;

fn h_prime(mhash: &[u8], salt: &[u8]) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update([0u8; 8]); // M' = 0x00*8 || mHash || salt
    h.update(mhash);
    h.update(salt);
    h.finalize().to_vec()
}

/// EM = maskedDB || H || 0xbc
pub fn encode(
    mhash: &[u8],
    em_bits: usize,
    salt: &[u8],
) -> Option<Vec<u8>> {
    let em_len = em_bits.div_ceil(8);
    if em_len < HLEN + salt.len() + 2 {
        return None;
    }
    let h = h_prime(mhash, salt);
    let mut db = vec![0u8; em_len - salt.len() - HLEN - 2];
    db.push(0x01);
    db.extend_from_slice(salt);
    xor_into(&mut db, &mgf1(&h, em_len - HLEN - 1));
    db[0] &= 0xff >> (8 * em_len - em_bits); // 최상위 비트 지우기
    db.extend(h);
    db.push(0xbc);
    Some(db)
}

pub fn verify_em(mhash: &[u8], em: &[u8], em_bits: usize) -> bool {
    let em_len = em_bits.div_ceil(8);
    if em.len() != em_len || em_len < HLEN + SLEN + 2 {
        return false;
    }
    if em[em_len - 1] != 0xbc {
        return false;
    }
    let zbits = 8 * em_len - em_bits;
    let (masked, rest) = em.split_at(em_len - HLEN - 1);
    let h = &rest[..HLEN];
    if masked[0] & !(0xffu8 >> zbits) != 0 {
        return false;
    }
    let mut db = masked.to_vec();
    xor_into(&mut db, &mgf1(h, db.len()));
    db[0] &= 0xff >> zbits;
    let ps = em_len - HLEN - SLEN - 2;
    if db[..ps].iter().any(|&b| b != 0) || db[ps] != 0x01 {
        return false;
    }
    h_prime(mhash, &db[ps + 1..]) == h
}

pub fn sign<R: RngCore>(
    sk: &PrivateKey,
    msg: &[u8],
    rng: &mut R,
) -> Vec<u8> {
    let mut salt = [0u8; SLEN];
    rng.fill_bytes(&mut salt);
    let em_bits = sk.n.bits() as usize - 1;
    let em = encode(&Sha256::digest(msg), em_bits, &salt).unwrap();
    let s = decrypt_crt(sk, &BigUint::from_bytes_be(&em));
    i2osp(&s, modulus_len(&sk.n)).unwrap()
}

pub fn verify(pk: &PublicKey, msg: &[u8], sig: &[u8]) -> bool {
    let k = modulus_len(&pk.n);
    let s = BigUint::from_bytes_be(sig);
    if sig.len() != k || s >= pk.n {
        return false;
    }
    let em_bits = pk.n.bits() as usize - 1;
    let m = s.modpow(&pk.e, &pk.n);
    match i2osp(&m, em_bits.div_ceil(8)) {
        Some(em) => verify_em(&Sha256::digest(msg), &em, em_bits),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textbook::generate;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn pss_sign_verify() {
        let mut rng = StdRng::seed_from_u64(311);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let s1 = sign(&sk, b"pay 100", &mut rng);
        let s2 = sign(&sk, b"pay 100", &mut rng);
        assert_ne!(s1, s2); // 솔트 덕분에 매번 다르다
        assert!(verify(&pk, b"pay 100", &s1));
        assert!(verify(&pk, b"pay 100", &s2));
        assert!(!verify(&pk, b"pay 900", &s1));
    }
}
