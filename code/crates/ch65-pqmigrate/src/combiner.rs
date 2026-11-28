//! 일반 KEM 결합기 비교.
use hkdf::Hkdf;
use sha2::Sha256;
use sha3::{Digest, Sha3_256};

/// 나쁜 예: 두 비밀을 XOR. 한쪽 성분을 공격자가
/// 조종할 수 있으면 결합 결과도 조종된다.
pub fn xor_combiner(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let mut o = [0u8; 32];
    for i in 0..32 {
        o[i] = a[i] ^ b[i];
    }
    o
}

/// 단순 연접 + 해시 (TLS 하이브리드 방식과 같은 발상).
/// TLS에서는 트랜스크립트 해시가 암호문을 묶어 준다.
pub fn concat_kdf(ss1: &[u8], ss2: &[u8], ctx: &[u8]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(None, &[ss1, ss2].concat());
    let mut out = [0u8; 32];
    hk.expand(ctx, &mut out).unwrap();
    out
}

/// 길이 접두 인코딩: 경계가 모호하지 않게 한다.
fn lp(h: &mut Sha3_256, x: &[u8]) {
    h.update((x.len() as u32).to_be_bytes());
    h.update(x);
}

/// 일반 결합기 (KitchenSink형): 공유 비밀, 암호문,
/// 공개 키를 모두 길이 접두로 넣고 도메인 레이블을 붙인다.
pub fn kitchen_sink(
    label: &[u8],
    parts: &[(&[u8], &[u8], &[u8])],
) -> [u8; 32] {
    let mut h = Sha3_256::new();
    lp(&mut h, label);
    for (ss, ct, pk) in parts {
        lp(&mut h, ss);
        lp(&mut h, ct);
        lp(&mut h, pk);
    }
    h.finalize().into()
}
