//! 73장: 오용 저항 API 설계 실습.
pub mod bad;
pub mod ecdsa_zero;
pub mod good;
pub mod gotofail;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_api_nonce_reuse_leaks_xor() {
        let k = [7u8; 32];
        let n = [0u8; 12];
        let a = bad::encrypt(&k, &n, b"attack at dawn!!");
        let b = bad::encrypt(&k, &n, b"retreat at nine!");
        let x: Vec<u8> =
            a.iter().zip(&b).take(16).map(|(p, q)| p ^ q).collect();
        let y: Vec<u8> = b"attack at dawn!!"
            .iter()
            .zip(b"retreat at nine!")
            .map(|(p, q)| p ^ q)
            .collect();
        assert_eq!(x, y); // 평문 XOR 이 그대로 새어 나온다
    }

    #[test]
    fn bad_api_ignored_bool() {
        let (pt, ok) =
            bad::decrypt(&[1; 32], &[0; 12], b"garbage-garbage-garbage");
        assert!(!ok);
        assert!(pt.is_empty()); // 무시하면 빈 평문이 "성공"처럼 보인다
        assert!(bad::tag_eq_leaky(b"ab", b"ab"));
    }

    #[test]
    fn good_api_roundtrip_and_tamper() {
        let k = good::SecretKey::generate();
        let b1 = good::seal(&k, b"user=42", b"hello");
        let b2 = good::seal(&k, b"user=42", b"hello");
        assert_ne!(b1, b2); // 논스가 매번 다르다
        assert_eq!(good::open(&k, b"user=42", &b1).unwrap(), b"hello");
        assert_eq!(good::open(&k, b"user=43", &b1), Err(good::OpenError));
        let mut raw = b1.as_bytes().to_vec();
        raw[30] ^= 1;
        let t = good::SealedBox::from_bytes(raw);
        assert_eq!(good::open(&k, b"user=42", &t), Err(good::OpenError));
        let short = good::SealedBox::from_bytes(vec![0; 5]);
        assert!(good::open(&k, b"", &short).is_err());
    }

    #[test]
    fn typestate() {
        let tag = [9u8; 32];
        let u = good::Unverified::new(b"data".to_vec(), tag);
        assert!(u.verify(&[8u8; 32]).is_err());
        let u = good::Unverified::new(b"data".to_vec(), tag);
        assert_eq!(u.verify(&tag).unwrap().data(), b"data");
    }

    #[test]
    fn goto_fail() {
        // 서명이 틀렸는데 C 식 코드는 0(성공)을 돌려준다.
        assert_eq!(gotofail::verify_c_style(true, false, true), 0);
        assert_eq!(gotofail::verify_c_style(true, false, false), -2);
        assert_eq!(
            gotofail::verify_rust(true, false),
            Err(gotofail::Err::BadSig)
        );
        assert!(gotofail::verify_rust(true, true).is_ok());
    }

    #[test]
    fn psychic_signatures() {
        assert!(ecdsa_zero::toy_verify_buggy(0, 0, 12345));
        assert!(!ecdsa_zero::toy_verify_fixed(0, 0, 12345));
        assert!(ecdsa_zero::toy_verify_fixed(5, 3, 5));
        assert!(!ecdsa_zero::try_zero_signature());
    }
}
