//! 학습용 경로 검증 (RFC 5280 6장의 핵심만)
use x509_parser::extensions::GeneralName;
use x509_parser::prelude::*;

#[derive(Debug, PartialEq)]
pub enum PathError {
    Parse,
    NameMismatch(usize),
    BadSignature(usize),
    Expired(usize),
    NotCa(usize),
    PathLen(usize),
    UntrustedRoot,
    Hostname,
}

/// chain[0] = 말단, 마지막 = 신뢰 앵커(루트). 모두 DER.
pub fn verify_chain(
    chain: &[&[u8]],
    roots: &[&[u8]],
    host: &str,
    now: ASN1Time,
) -> Result<(), PathError> {
    let certs: Vec<X509Certificate> = chain
        .iter()
        .map(|d| parse_x509_certificate(d).map(|(_, c)| c))
        .collect::<Result<_, _>>()
        .map_err(|_| PathError::Parse)?;
    // 1. 마지막 인증서가 신뢰 저장소에 있는가
    let last = *chain.last().ok_or(PathError::Parse)?;
    if !roots.iter().any(|r| *r == last) {
        return Err(PathError::UntrustedRoot);
    }
    for (i, c) in certs.iter().enumerate() {
        // 2. 유효기간
        if !c.validity().is_valid_at(now) {
            return Err(PathError::Expired(i));
        }
        let issuer = certs.get(i + 1).unwrap_or(c); // 루트는 자기 서명
                                                    // 3. 이름 연결: issuer(i) == subject(i+1)
        if c.issuer() != issuer.subject() {
            return Err(PathError::NameMismatch(i));
        }
        // 4. 서명
        c.verify_signature(Some(issuer.public_key()))
            .map_err(|_| PathError::BadSignature(i))?;
        // 5. 발급자는 CA 이고 pathLen 을 지켜야 한다
        if i + 1 < certs.len() {
            let bc = issuer
                .basic_constraints()
                .ok()
                .flatten()
                .map(|e| e.value.clone());
            match bc {
                Some(b) if b.ca => {
                    // 발급자 아래에 있는 CA 개수 = i
                    if let Some(n) = b.path_len_constraint {
                        if (i as u32) > n {
                            return Err(PathError::PathLen(i + 1));
                        }
                    }
                }
                _ => return Err(PathError::NotCa(i + 1)),
            }
        }
    }
    // 6. 호스트 이름은 SAN 의 dNSName 과 비교
    let san = certs[0]
        .subject_alternative_name()
        .ok()
        .flatten()
        .ok_or(PathError::Hostname)?;
    let ok = san.value.general_names.iter().any(|g| {
        matches!(g, GeneralName::DNSName(d)
            if d.eq_ignore_ascii_case(host))
    });
    if ok {
        Ok(())
    } else {
        Err(PathError::Hostname)
    }
}
