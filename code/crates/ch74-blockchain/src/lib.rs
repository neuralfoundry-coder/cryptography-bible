//! 74장: 블록체인 암호 실습.
pub mod merkle;
pub mod sig;
pub mod stealth;

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;
    use k256::ecdsa::SigningKey;

    #[test]
    fn rfc6962_vectors() {
        let e = hex!(
            "e3b0c44298fc1c149afbf4c8996fb924"
            "27ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(merkle::root(&[]), e);
        let one = hex!(
            "6e340b9cffb37a989ca544e6bb780a2c"
            "78901d3fb33738768511a30617afa01d"
        );
        assert_eq!(merkle::root(&[b""]), one);
    }

    #[test]
    fn proofs_all_sizes() {
        let data: Vec<Vec<u8>> = (0..13u8).map(|i| vec![i; 3]).collect();
        for n in 1..=13 {
            let lv: Vec<&[u8]> =
                data[..n].iter().map(|v| v.as_slice()).collect();
            let rt = merkle::root(&lv);
            for m in 0..n {
                let p = merkle::prove(&lv, m);
                assert!(merkle::verify(lv[m], m, n, &p, &rt));
                assert!(!merkle::verify(b"x", m, n, &p, &rt));
            }
        }
    }

    #[test]
    fn naive_duplication() {
        let h = |i: u8| [i; 32];
        let a = merkle::naive_root(&[h(1), h(2), h(3)]);
        let b = merkle::naive_root(&[h(1), h(2), h(3), h(3)]);
        assert_eq!(a, b); // 다른 거래 목록, 같은 뿌리
    }

    #[test]
    fn eth_address_of_key_one() {
        let mut k = [0u8; 32];
        k[31] = 1;
        let sk = SigningKey::from_bytes(&k.into()).unwrap();
        let a = sig::eth_address(sk.verifying_key());
        assert_eq!(a, hex!("7e5f4552091a69125d5dfcb7b8c2659029395bdf"));
    }

    #[test]
    fn ecrecover_and_low_s() {
        let sk = SigningKey::random(&mut rand_core::OsRng);
        let (s, id) = sig::sign_recoverable(&sk, b"transfer 1 ETH");
        assert!(sig::is_low_s(&s));
        let vk = sig::recover(b"transfer 1 ETH", &s, id);
        assert_eq!(&vk, sk.verifying_key());
    }

    #[test]
    fn schnorr_roundtrip() {
        use k256::schnorr::signature::Verifier;
        let sk = k256::schnorr::SigningKey::random(&mut rand_core::OsRng);
        let s = sig::schnorr_sign(&sk, b"taproot");
        assert!(sk.verifying_key().verify(b"taproot", &s).is_ok());
        assert_eq!(s.to_bytes().len(), 64);
        assert_eq!(sk.verifying_key().to_bytes().len(), 32);
    }

    #[test]
    fn stealth() {
        let bob = stealth::Recipient::new();
        let carol = stealth::Recipient::new();
        let (eph, p) = stealth::send(&bob.meta());
        assert!(bob.scan(&eph, &p));
        assert!(!carol.scan(&eph, &p));
        let k = bob.derive_key(&eph);
        assert_eq!(k256::ProjectivePoint::GENERATOR * k, p);
        let (_, p2) = stealth::send(&bob.meta());
        assert_ne!(p, p2); // 매번 새 주소
    }
}
