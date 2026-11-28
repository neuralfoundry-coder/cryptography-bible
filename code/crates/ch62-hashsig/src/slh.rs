//! RustCrypto `slh-dsa` 크레이트 (FIPS 205) 사용 예.
use slh_dsa::{ParameterSet, Sha2_128f, Sha2_128s, Signature};
use slh_dsa::{SigningKey, VerifyingKey};

/// 세 시드(각 n 바이트)로 결정적 키 생성
pub fn keygen<P: ParameterSet>(
    n: usize,
) -> (SigningKey<P>, VerifyingKey<P>) {
    let sk_seed = vec![1u8; n];
    let sk_prf = vec![2u8; n];
    let pk_seed = vec![3u8; n];
    let sk =
        SigningKey::<P>::slh_keygen_internal(&sk_seed, &sk_prf, &pk_seed);
    let vk = sk.as_ref().clone();
    (sk, vk)
}

/// opt_rand = None 이면 결정적 서명 (FIPS 205 허용 변형)
pub fn sign<P: ParameterSet>(
    sk: &SigningKey<P>,
    m: &[u8],
    ctx: &[u8],
) -> Signature<P> {
    sk.try_sign_with_context(m, ctx, None).unwrap()
}

pub fn verify<P: ParameterSet>(
    vk: &VerifyingKey<P>,
    m: &[u8],
    ctx: &[u8],
    sig: &Signature<P>,
) -> bool {
    vk.try_verify_with_context(m, ctx, sig).is_ok()
}

/// (공개키, 서명) 바이트 크기
pub fn sizes<P: ParameterSet>(n: usize) -> (usize, usize) {
    let (sk, vk) = keygen::<P>(n);
    (vk.to_vec().len(), sign(&sk, b"m", b"").to_vec().len())
}

pub fn demo() -> [(&'static str, usize, usize); 2] {
    let s = sizes::<Sha2_128s>(16);
    let f = sizes::<Sha2_128f>(16);
    [
        ("SLH-DSA-SHA2-128s", s.0, s.1),
        ("SLH-DSA-SHA2-128f", f.0, f.1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_128f() {
        let (sk, vk) = keygen::<Sha2_128f>(16);
        let sig = sign(&sk, b"firmware v2.1", b"ota");
        assert!(verify(&vk, b"firmware v2.1", b"ota", &sig));
        assert!(!verify(&vk, b"firmware v2.2", b"ota", &sig));
        assert!(!verify(&vk, b"firmware v2.1", b"", &sig));
    }

    #[test]
    fn fips205_sizes() {
        let t = demo();
        assert_eq!((t[0].1, t[0].2), (32, 7856));
        assert_eq!((t[1].1, t[1].2), (32, 17088));
    }
}
