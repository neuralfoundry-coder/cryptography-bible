//! RustCrypto `ml-dsa` 크레이트 사용 예.
use ml_dsa::{
    EncodedVerifyingKey, KeyExport, Keypair, MlDsa44, MlDsa65, MlDsa87,
    MlDsaParams, Signature, SigningKey, VerifyingKey,
};

/// 32바이트 시드 ξ 에서 키 쌍을 만든다 (ML-DSA.KeyGen_internal).
pub fn keygen<P: MlDsaParams>(
    seed: [u8; 32],
) -> (SigningKey<P>, VerifyingKey<P>) {
    let sk = SigningKey::<P>::from_seed(&seed.into());
    let vk = sk.verifying_key();
    (sk, vk)
}

/// 결정적 변형으로 맥락 문자열 ctx 와 함께 서명.
pub fn sign<P: MlDsaParams>(
    sk: &SigningKey<P>,
    msg: &[u8],
    ctx: &[u8],
) -> Signature<P> {
    sk.expanded_key()
        .sign_deterministic(msg, ctx)
        .expect("ctx 는 255바이트 이하")
}

pub fn verify<P: MlDsaParams>(
    vk: &VerifyingKey<P>,
    msg: &[u8],
    ctx: &[u8],
    sig: &Signature<P>,
) -> bool {
    vk.verify_with_context(msg, ctx, sig)
}

/// (공개키, 서명, 시드) 바이트 크기
pub fn sizes<P: MlDsaParams>() -> (usize, usize, usize) {
    let (sk, vk) = keygen::<P>([0u8; 32]);
    let sig = sign(&sk, b"x", b"");
    let pk_len = vk.encode().len();
    let _ = sk.to_bytes(); // 시드 형식 내보내기
    (pk_len, sig.encode().len(), 32)
}

/// 공개키 직렬화 왕복
pub fn vk_roundtrip<P: MlDsaParams>(vk: &VerifyingKey<P>) -> bool {
    let enc: EncodedVerifyingKey<P> = vk.encode();
    VerifyingKey::<P>::decode(&enc) == *vk
}

/// 세 매개변수 집합의 크기 표
pub fn size_table() -> [(&'static str, usize, usize); 3] {
    let a = sizes::<MlDsa44>();
    let b = sizes::<MlDsa65>();
    let c = sizes::<MlDsa87>();
    [
        ("ML-DSA-44", a.0, a.1),
        ("ML-DSA-65", b.0, b.1),
        ("ML-DSA-87", c.0, c.1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_and_tamper() {
        let (sk, vk) = keygen::<MlDsa65>([42u8; 32]);
        let msg = b"transfer 100 KRW to Bob";
        let sig = sign(&sk, msg, b"bank-v1");
        assert!(verify(&vk, msg, b"bank-v1", &sig));
        // 메시지, 맥락, 서명 한 비트만 바뀌어도 실패
        assert!(!verify(&vk, b"transfer 900 KRW to Bob", b"bank-v1", &sig));
        assert!(!verify(&vk, msg, b"bank-v2", &sig));
        let mut bytes = sig.encode();
        bytes[100] ^= 1;
        if let Some(bad) = Signature::<MlDsa65>::decode(&bytes) {
            assert!(!verify(&vk, msg, b"bank-v1", &bad));
        }
    }

    #[test]
    fn deterministic_and_seeded() {
        let (sk1, vk1) = keygen::<MlDsa44>([1u8; 32]);
        let (_, vk2) = keygen::<MlDsa44>([1u8; 32]);
        assert!(vk1 == vk2); // 같은 시드 → 같은 키
        let s1 = sign(&sk1, b"m", b"");
        let s2 = sign(&sk1, b"m", b"");
        assert_eq!(s1.encode(), s2.encode()); // 결정적
        assert!(vk_roundtrip(&vk1));
    }

    #[test]
    fn fips204_sizes() {
        let t = size_table();
        assert_eq!((t[0].1, t[0].2), (1312, 2420));
        assert_eq!((t[1].1, t[1].2), (1952, 3309));
        assert_eq!((t[2].1, t[2].2), (2592, 4627));
        for (name, pk, sig) in t {
            println!("{name}: pk {pk} B, sig {sig} B");
        }
    }
}
