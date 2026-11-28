use ch65_pqmigrate::agility::*;
use ch65_pqmigrate::combiner::*;
use ch65_pqmigrate::inventory::scan;
use ch65_pqmigrate::xwing::*;

fn h(s: &str) -> Vec<u8> {
    hex::decode(s.trim()).unwrap()
}

#[test]
fn xwing_draft_vector() {
    let seed: [u8; 32] =
        h(include_str!("data/seed.hex")).try_into().unwrap();
    let eseed: [u8; 64] =
        h(include_str!("data/eseed.hex")).try_into().unwrap();
    let k = expand(&seed);
    assert_eq!(k.pk.to_vec(), h(include_str!("data/pk.hex")));
    let (ss, ct) = encaps_derand(&k.pk, &eseed);
    assert_eq!(ct.to_vec(), h(include_str!("data/ct.hex")));
    assert_eq!(ss.to_vec(), h(include_str!("data/ss.hex")));
    assert_eq!(decaps(&ct, &k), ss);
}

#[test]
fn xwing_roundtrip_and_tamper() {
    let (_seed, k) = keygen();
    let (ss, mut ct) = encaps(&k.pk);
    assert_eq!(decaps(&ct, &k), ss);
    ct[1100] ^= 1; // X25519 부분 변조
    assert_ne!(decaps(&ct, &k), ss);
}

#[test]
fn xor_combiner_is_malleable() {
    let honest = [7u8; 32];
    let target = [0u8; 32];
    // 공격자가 둘째 성분을 honest로 맞추면 결과는 0이 된다.
    assert_eq!(xor_combiner(&honest, &honest), target);
    let a = kitchen_sink(b"L", &[(&honest, b"c1", b"p1")]);
    let b = kitchen_sink(b"L", &[(&honest, b"c1p", b"1")]);
    assert_ne!(a, b); // 길이 접두로 경계 모호성 제거
    let c = concat_kdf(&honest, &target, b"ctx");
    assert_eq!(c.len(), 32);
}

#[test]
fn policy_negotiation() {
    use KemId::*;
    let peer = [X25519, P256];
    assert_eq!(Policy::for_year(2026).negotiate(&peer), Some(X25519));
    assert_eq!(Policy::for_year(2032).negotiate(&peer), Some(X25519));
    assert_eq!(Policy::for_year(2035).negotiate(&peer), None);
    let peer2 = [X25519, X25519MlKem768];
    let k = Policy::for_year(2026).negotiate(&peer2).unwrap();
    assert!(pq_safe(k));
    let t = tag(XWing, b"ct");
    assert_eq!(untag(&t), Some((XWing, &b"ct"[..])));
}

#[test]
fn inventory_scan() {
    let src = "let k = RsaPrivateKey::new();\nuse ml_kem::MlKem768;";
    let f = scan(src);
    assert!(f.iter().any(|x| x.algo == "RSA" && x.quantum_vulnerable));
    assert!(f.iter().any(|x| x.line == 2 && !x.quantum_vulnerable));
}
