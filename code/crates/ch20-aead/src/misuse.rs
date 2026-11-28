//! 논스 재사용의 결과: 평문 XOR 노출과 GCM-SIV 의 저항성.
#[cfg(test)]
mod tests {
    use crate::gcm::seal;

    #[test]
    fn nonce_reuse_leaks_xor() {
        let (k, n) = ([1u8; 16], [2u8; 12]);
        let p1 = b"transfer $100 to alice";
        let p2 = b"transfer $999 to mallo";
        let (c1, _) = seal(&k, &n, b"", p1);
        let (c2, _) = seal(&k, &n, b"", p2);
        for i in 0..p1.len() {
            assert_eq!(c1[i] ^ c2[i], p1[i] ^ p2[i]);
        }
    }

    #[test]
    fn gcm_siv_is_deterministic_only() {
        use aes_gcm_siv::aead::{Aead, KeyInit};
        use aes_gcm_siv::Aes256GcmSiv;
        let c = Aes256GcmSiv::new(&[7u8; 32].into());
        let n = [0u8; 12].into();
        let a = c.encrypt(&n, &b"same"[..]).unwrap();
        let b = c.encrypt(&n, &b"same"[..]).unwrap();
        let d = c.encrypt(&n, &b"diff"[..]).unwrap();
        assert_eq!(a, b); // 같은 입력이면 같다는 사실만 샌다
        assert_ne!(a[..4], d[..4]); // 키스트림이 공유되지 않음
        assert_ne!(
            a[..4]
                .iter()
                .zip(&d[..4])
                .map(|(x, y)| x ^ y)
                .collect::<Vec<_>>(),
            b"same"
                .iter()
                .zip(b"diff")
                .map(|(x, y)| x ^ y)
                .collect::<Vec<_>>()
        );
    }
}
