//! 실전: rsa 크레이트의 OAEP·PSS, 그리고 직접 구현과의 상호 운용
use crate::textbook::PrivateKey;
use rand::{CryptoRng, RngCore};
use rsa::{BigUint as RBig, Oaep, Pss, RsaPrivateKey, RsaPublicKey};
use sha2::{Digest, Sha256};

/// 우리 키(num-bigint)를 rsa 크레이트 키로 옮긴다.
pub fn to_crate_key(sk: &PrivateKey) -> RsaPrivateKey {
    let conv =
        |x: &num_bigint::BigUint| RBig::from_bytes_be(&x.to_bytes_be());
    let primes = vec![conv(&sk.p), conv(&sk.q)];
    let n = conv(&sk.n);
    RsaPrivateKey::from_components(n, conv(&sk.e), conv(&sk.d), primes)
        .expect("유효한 키")
}

pub fn oaep_encrypt<R: RngCore + CryptoRng>(
    pk: &RsaPublicKey,
    msg: &[u8],
    rng: &mut R,
) -> Vec<u8> {
    pk.encrypt(rng, Oaep::new::<Sha256>(), msg)
        .expect("길이 초과")
}

pub fn oaep_decrypt(sk: &RsaPrivateKey, ct: &[u8]) -> Option<Vec<u8>> {
    sk.decrypt(Oaep::new::<Sha256>(), ct).ok()
}

pub fn pss_sign<R: RngCore + CryptoRng>(
    sk: &RsaPrivateKey,
    msg: &[u8],
    rng: &mut R,
) -> Vec<u8> {
    let digest = Sha256::digest(msg);
    sk.sign_with_rng(rng, Pss::new::<Sha256>(), &digest)
        .unwrap()
}

pub fn pss_verify(pk: &RsaPublicKey, msg: &[u8], sig: &[u8]) -> bool {
    let digest = Sha256::digest(msg);
    pk.verify(Pss::new::<Sha256>(), &digest, sig).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{oaep, pss, textbook};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn crate_only_2048() {
        let mut rng = StdRng::seed_from_u64(2048);
        let sk = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let pk = RsaPublicKey::from(&sk);
        let ct = oaep_encrypt(&pk, b"secret", &mut rng);
        assert_eq!(ct.len(), 256);
        assert_eq!(oaep_decrypt(&sk, &ct).unwrap(), b"secret");
        let sig = pss_sign(&sk, b"msg", &mut rng);
        assert!(pss_verify(&pk, b"msg", &sig));
        assert!(!pss_verify(&pk, b"msg!", &sig));
    }

    #[test]
    fn interop_with_our_implementation() {
        let mut rng = StdRng::seed_from_u64(3131);
        let ours = textbook::generate(1024, &mut rng);
        let theirs = to_crate_key(&ours);
        let their_pk = RsaPublicKey::from(&theirs);
        // 크레이트가 암호화 → 우리가 복호
        let ct = oaep_encrypt(&their_pk, b"interop", &mut rng);
        let m = oaep::rsa_oaep_decrypt(&ours, &ct, b"").unwrap();
        assert_eq!(m, b"interop");
        // 우리가 암호화 → 크레이트가 복호
        let pk = ours.public();
        let ct = oaep::rsa_oaep_encrypt(&pk, b"back", b"", &mut rng);
        let m = oaep_decrypt(&theirs, &ct.unwrap()).unwrap();
        assert_eq!(m, b"back");
        // PSS 양방향
        let sig = pss::sign(&ours, b"doc", &mut rng);
        assert!(pss_verify(&their_pk, b"doc", &sig));
        let sig = pss_sign(&theirs, b"doc", &mut rng);
        assert!(pss::verify(&pk, b"doc", &sig));
    }
}
