//! 최소 JWS(Compact) 구현: HS256, RS256.
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine;
use hmac::{Hmac, Mac};
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::Value;
use sha2::Sha256;

pub fn b64(d: &[u8]) -> String {
    B64.encode(d)
}

pub fn unb64(s: &str) -> Option<Vec<u8>> {
    B64.decode(s).ok()
}

pub fn hmac256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut m = Hmac::<Sha256>::new_from_slice(key).unwrap();
    m.update(msg);
    m.finalize().into_bytes().to_vec()
}

/// 헤더·페이로드 원문 바이트를 그대로 받아 서명한다.
pub fn sign_hs256(key: &[u8], header: &[u8], payload: &[u8]) -> String {
    let input = format!("{}.{}", b64(header), b64(payload));
    let sig = hmac256(key, input.as_bytes());
    format!("{input}.{}", b64(&sig))
}

pub fn sign_rs256(k: &RsaPrivateKey, payload: &[u8]) -> String {
    let h = br#"{"alg":"RS256","typ":"JWT"}"#;
    let input = format!("{}.{}", b64(h), b64(payload));
    let sk = SigningKey::<Sha256>::new(k.clone());
    let sig = sk.sign(input.as_bytes()).to_vec();
    format!("{input}.{}", b64(&sig))
}

/// 토큰을 세 조각으로 나누고 헤더를 JSON 으로 푼다.
pub fn split(t: &str) -> Option<(Value, Vec<u8>, &str, Vec<u8>)> {
    let mut it = t.split('.');
    let (h, p, s) = (it.next()?, it.next()?, it.next()?);
    if it.next().is_some() {
        return None;
    }
    let hv = serde_json::from_slice(&unb64(h)?).ok()?;
    let input = &t[..h.len() + 1 + p.len()];
    Some((hv, unb64(p)?, input, unb64(s)?))
}

/// 안전한 검증: 알고리즘은 키가 정하고
/// 헤더의 alg 는 그 값과 일치하는지만 본다.
pub fn verify_rs256(pk: &RsaPublicKey, t: &str) -> Option<Vec<u8>> {
    let (h, payload, input, sig) = split(t)?;
    if h["alg"] != "RS256" {
        return None;
    }
    let vk = VerifyingKey::<Sha256>::new(pk.clone());
    let sig = Signature::try_from(sig.as_slice()).ok()?;
    vk.verify(input.as_bytes(), &sig).ok()?;
    Some(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc7515_a1_hs256() {
        let k = unb64(
            "AyM1SysPpbyDfgZld3umj1qzKObwVMkoqQ-EstJQLr_T-\
             1qS0gZH75aKtMN3Yj0iPS4hcgUuTwjAzZr1Z9CAow",
        )
        .unwrap();
        let h = b"{\"typ\":\"JWT\",\r\n \"alg\":\"HS256\"}";
        let p = b"{\"iss\":\"joe\",\r\n \
                  \"exp\":1300819380,\r\n \
                  \"http://example.com/is_root\":true}";
        let t = sign_hs256(&k, h, p);
        let sig = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(t.rsplit('.').next().unwrap(), sig);
    }
}
