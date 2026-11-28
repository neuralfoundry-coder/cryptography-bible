//! Wycheproof 공식 벡터로 실전 크레이트를 검사한다.
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes128Gcm, Aes256Gcm, Nonce};
use ch72_verify::harness::{hx, run, Verdict};
use ch72_verify::macs;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

const HMAC: &str = include_str!("../data/hmac_sha256_test.json");
const GCM: &str = include_str!("../data/aes_gcm_test.json");
const ECDSA: &str =
    include_str!("../data/ecdsa_secp256r1_sha256_test.json");

fn v(b: bool) -> Verdict {
    if b {
        Verdict::Accept
    } else {
        Verdict::Reject
    }
}

fn hmac_with(f: fn(&[u8], &[u8], &[u8]) -> bool) -> usize {
    let r = run(HMAC, |_, t| {
        v(f(&hx(t, "key"), &hx(t, "msg"), &hx(t, "tag")))
    });
    println!("통과 {} 실패 {}", r.passed, r.failures.len());
    r.failures.len()
}

#[test]
fn hmac_correct_passes_all() {
    assert_eq!(hmac_with(macs::verify), 0);
}

#[test]
fn hmac_bugs_are_caught() {
    assert!(hmac_with(macs::verify_first_byte) > 0);
    // 놀랍게도 접두사 버그는 이 파일로는 안 잡힌다.
    // 빈 태그 벡터가 없기 때문 — props.rs 가 잡는다.
    assert_eq!(hmac_with(macs::verify_prefix), 0);
}

#[test]
fn aes_gcm() {
    let r = run(GCM, |g, t| {
        if g["ivSize"] != 96 {
            return Verdict::Skip;
        }
        let (k, n) = (hx(t, "key"), hx(t, "iv"));
        let mut ct = hx(t, "ct");
        ct.extend(hx(t, "tag"));
        let aad = hx(t, "aad");
        let p = Payload {
            msg: &ct,
            aad: &aad,
        };
        let n = Nonce::from_slice(&n);
        let out = match k.len() {
            16 => Aes128Gcm::new_from_slice(&k).unwrap().decrypt(n, p),
            32 => Aes256Gcm::new_from_slice(&k).unwrap().decrypt(n, p),
            _ => return Verdict::Skip,
        };
        v(out.map(|m| m == hx(t, "msg")).unwrap_or(false))
    });
    println!("GCM {} 통과, {} 건너뜀", r.passed, r.skipped);
    assert!(r.failures.is_empty(), "{:?}", r.failures);
}

#[test]
fn ecdsa_p256() {
    let r = run(ECDSA, |g, t| {
        let pk = hx(&g["publicKey"], "uncompressed");
        let Ok(vk) = VerifyingKey::from_sec1_bytes(&pk) else {
            return Verdict::Reject;
        };
        let Ok(sig) = Signature::from_der(&hx(t, "sig")) else {
            return Verdict::Reject;
        };
        v(vk.verify(&hx(t, "msg"), &sig).is_ok())
    });
    println!("ECDSA {} 통과", r.passed);
    assert!(r.failures.is_empty(), "{:?}", r.failures);
}
