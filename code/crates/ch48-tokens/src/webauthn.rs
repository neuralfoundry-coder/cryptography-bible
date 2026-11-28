//! WebAuthn 인증(assertion) 검증의 핵심 단계.
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Debug, PartialEq)]
pub enum Fail {
    Type,
    Challenge,
    Origin,
    RpId,
    UserPresent,
    Counter,
    Signature,
}

pub struct Stored {
    pub key: VerifyingKey,
    pub sign_count: u32,
}

/// 서버가 기대하는 값.
pub struct Expect<'a> {
    pub challenge_b64: &'a str,
    pub origin: &'a str,
    pub rp_id: &'a str,
    pub need_uv: bool,
}

pub fn verify_assertion(
    ex: &Expect,
    cred: &mut Stored,
    client_data_json: &[u8],
    auth_data: &[u8],
    sig_der: &[u8],
) -> Result<(), Fail> {
    let cd: Value =
        serde_json::from_slice(client_data_json).map_err(|_| Fail::Type)?;
    if cd["type"] != "webauthn.get" {
        return Err(Fail::Type);
    }
    if cd["challenge"] != ex.challenge_b64 {
        return Err(Fail::Challenge);
    }
    if cd["origin"] != ex.origin {
        return Err(Fail::Origin); // 피싱 차단의 핵심
    }
    if auth_data.len() < 37 {
        return Err(Fail::RpId);
    }
    let rp_hash = Sha256::digest(ex.rp_id.as_bytes());
    if auth_data[..32] != rp_hash[..] {
        return Err(Fail::RpId);
    }
    let flags = auth_data[32];
    if flags & 0x01 == 0 || (ex.need_uv && flags & 0x04 == 0) {
        return Err(Fail::UserPresent);
    }
    let cnt = u32::from_be_bytes(auth_data[33..37].try_into().unwrap());
    if (cnt != 0 || cred.sign_count != 0) && cnt <= cred.sign_count {
        return Err(Fail::Counter); // 복제 의심
    }
    // 서명 대상: authData || SHA-256(clientDataJSON)
    let mut msg = auth_data.to_vec();
    msg.extend_from_slice(&Sha256::digest(client_data_json));
    let sig = Signature::from_der(sig_der).map_err(|_| Fail::Signature)?;
    cred.key.verify(&msg, &sig).map_err(|_| Fail::Signature)?;
    cred.sign_count = cnt;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{signature::Signer, SigningKey};

    /// 인증기 흉내: authData 를 만들고 서명한다.
    fn authenticator(
        sk: &SigningKey,
        rp_id: &str,
        cnt: u32,
        cdj: &[u8],
    ) -> (Vec<u8>, Vec<u8>) {
        let mut ad = Sha256::digest(rp_id.as_bytes()).to_vec();
        ad.push(0x05); // UP | UV
        ad.extend_from_slice(&cnt.to_be_bytes());
        let mut m = ad.clone();
        m.extend_from_slice(&Sha256::digest(cdj));
        let s: Signature = sk.sign(&m);
        (ad, s.to_der().as_bytes().to_vec())
    }

    fn cdj(origin: &str) -> Vec<u8> {
        format!(
            r#"{{"type":"webauthn.get","challenge":"q0Zx",
            "origin":"{origin}","crossOrigin":false}}"#
        )
        .into_bytes()
    }

    #[test]
    fn login_and_phishing() {
        let sk = SigningKey::random(&mut rand::thread_rng());
        let mut cred = Stored {
            key: *sk.verifying_key(),
            sign_count: 0,
        };
        let ex = Expect {
            challenge_b64: "q0Zx",
            origin: "https://bank.example",
            rp_id: "bank.example",
            need_uv: true,
        };
        let c = cdj("https://bank.example");
        let (ad, s) = authenticator(&sk, "bank.example", 1, &c);
        assert_eq!(verify_assertion(&ex, &mut cred, &c, &ad, &s), Ok(()));
        // 재전송: 카운터가 늘지 않았다.
        let r = verify_assertion(&ex, &mut cred, &c, &ad, &s);
        assert_eq!(r, Err(Fail::Counter));
        // 피싱 사이트: 브라우저가 실제 origin 을 넣는다.
        let c2 = cdj("https://bank-example.evil");
        let (ad2, s2) = authenticator(&sk, "bank.example", 2, &c2);
        let r = verify_assertion(&ex, &mut cred, &c2, &ad2, &s2);
        assert_eq!(r, Err(Fail::Origin));
        // 피싱 사이트용 RP ID 로는 다른 키가 쓰인다.
        let c3 = cdj("https://bank.example");
        let (ad3, s3) = authenticator(&sk, "evil.example", 3, &c3);
        let r = verify_assertion(&ex, &mut cred, &c3, &ad3, &s3);
        assert_eq!(r, Err(Fail::RpId));
    }
}
