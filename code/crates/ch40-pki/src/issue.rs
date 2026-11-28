//! 루트 CA → 중간 CA → 말단(leaf) 인증서 발급
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DnType,
    ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose,
};
use time::{Duration, OffsetDateTime};

pub struct Node {
    pub cert: Certificate,
    pub key: KeyPair,
}

fn ca_params(cn: &str, pathlen: u8, days: i64) -> CertificateParams {
    let mut p = CertificateParams::default();
    p.distinguished_name.push(DnType::CommonName, cn);
    p.is_ca = IsCa::Ca(BasicConstraints::Constrained(pathlen));
    p.key_usages =
        vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let now = OffsetDateTime::now_utc();
    p.not_before = now - Duration::days(1);
    p.not_after = now + Duration::days(days);
    p
}

pub fn root_ca() -> Node {
    let key = KeyPair::generate().unwrap(); // 기본: ECDSA P-256
    let cert = ca_params("Book Root CA", 1, 3650)
        .self_signed(&key)
        .unwrap();
    Node { cert, key }
}

pub fn intermediate(root: &Node) -> Node {
    let key = KeyPair::generate().unwrap();
    let cert = ca_params("Book Issuing CA", 0, 1825)
        .signed_by(&key, &root.cert, &root.key)
        .unwrap();
    Node { cert, key }
}

/// 말단 인증서. days 는 유효기간(2026년 3월부터 최대 200일).
pub fn leaf(ca: &Node, host: &str, days: i64) -> Node {
    let key = KeyPair::generate().unwrap();
    let mut p = CertificateParams::new(vec![host.into()]).unwrap();
    p.distinguished_name.push(DnType::CommonName, host);
    p.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    p.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let now = OffsetDateTime::now_utc();
    p.not_before = now - Duration::hours(1);
    p.not_after = now + Duration::days(days);
    let cert = p.signed_by(&key, &ca.cert, &ca.key).unwrap();
    Node { cert, key }
}
