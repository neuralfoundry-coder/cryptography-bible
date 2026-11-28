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
