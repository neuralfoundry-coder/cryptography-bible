use crate::issue::*;
use crate::verify::*;
use x509_parser::prelude::*;

fn now() -> ASN1Time {
    ASN1Time::now()
}

#[test]
fn good_chain() {
    let root = root_ca();
    let ica = intermediate(&root);
    let ee = leaf(&ica, "shop.example", 199);
    let chain = [ee.cert.der(), ica.cert.der(), root.cert.der()];
    let chain: Vec<&[u8]> = chain.iter().map(|d| d.as_ref()).collect();
    let roots = [root.cert.der().as_ref()];
    assert_eq!(verify_chain(&chain, &roots, "shop.example", now()), Ok(()));
    let bad = verify_chain(&chain, &roots, "evil.example", now());
    assert_eq!(bad, Err(PathError::Hostname));
}

#[test]
fn untrusted_root() {
    let root = root_ca();
    let other = root_ca();
    let ee = leaf(&root, "a.example", 90);
    let chain = [ee.cert.der().as_ref(), root.cert.der().as_ref()];
    let roots = [other.cert.der().as_ref()];
    let r = verify_chain(&chain, &roots, "a.example", now());
    assert_eq!(r, Err(PathError::UntrustedRoot));
}

#[test]
fn leaf_cannot_issue() {
    let root = root_ca();
    let ee = leaf(&root, "a.example", 90);
    let fake = leaf(&ee, "bank.example", 90); // 말단이 서명
    let c = [fake.cert.der(), ee.cert.der(), root.cert.der()];
    let c: Vec<&[u8]> = c.iter().map(|d| d.as_ref()).collect();
    let roots = [root.cert.der().as_ref()];
    let r = verify_chain(&c, &roots, "bank.example", now());
    assert_eq!(r, Err(PathError::NotCa(1)));
}

#[test]
fn wrong_issuer_signature() {
    let root = root_ca();
    let ica = intermediate(&root);
    let rogue = intermediate(&root); // 같은 이름, 다른 키
    let ee = leaf(&rogue, "a.example", 90);
    let c = [ee.cert.der(), ica.cert.der(), root.cert.der()];
    let c: Vec<&[u8]> = c.iter().map(|d| d.as_ref()).collect();
    let roots = [root.cert.der().as_ref()];
    let r = verify_chain(&c, &roots, "a.example", now());
    assert_eq!(r, Err(PathError::BadSignature(0)));
}

#[test]
fn expired_leaf() {
    let root = root_ca();
    let ee = leaf(&root, "a.example", 10);
    let c = [ee.cert.der().as_ref(), root.cert.der().as_ref()];
    let roots = [root.cert.der().as_ref()];
    let later =
        ASN1Time::from_timestamp(now().timestamp() + 30 * 86400).unwrap();
    let r = verify_chain(&c, &roots, "a.example", later);
    assert_eq!(r, Err(PathError::Expired(0)));
}

#[test]
fn pathlen_violation() {
    let root = root_ca(); // pathLen = 1
    let i1 = intermediate(&root); // pathLen = 0
    let i2 = intermediate(&i1); // pathLen 0 위반
    let ee = leaf(&i2, "a.example", 90);
    let c = [ee.cert.der(), i2.cert.der(), i1.cert.der(), root.cert.der()];
    let c: Vec<&[u8]> = c.iter().map(|d| d.as_ref()).collect();
    let roots = [root.cert.der().as_ref()];
    let r = verify_chain(&c, &roots, "a.example", now());
    assert_eq!(r, Err(PathError::PathLen(2)));
}

#[test]
fn inspect_fields() {
    let root = root_ca();
    let ee = leaf(&root, "shop.example", 199);
    let (_, c) = parse_x509_certificate(ee.cert.der()).unwrap();
    assert_eq!(c.version(), X509Version::V3);
    assert_eq!(c.issuer().to_string(), "CN=Book Root CA");
    let secs = c.validity().time_to_expiration().unwrap();
    assert!(secs.whole_days() <= 200);
}
