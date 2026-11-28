use crate::blake2b::blake2b;
use crate::blake3::{blake3, blake3_xof};
use blake2::digest::{Mac, Update, VariableOutput};

fn h(b: &[u8]) -> String {
    hex::encode(b)
}

#[test]
fn rfc7693_appendix_a() {
    // RFC 7693 부록 A: BLAKE2b-512("abc")
    assert_eq!(
        h(&blake2b(b"", b"abc", 64)),
        "ba80a53f981c4d0d6a2797b69f12f6e9\
         4c212f14685ac4b74b12bb6fdbffa2d1\
         7d87c5392aab792dc252d5de4533cc95\
         18d38aa8dbf1925ab92386edd4009923"
    );
}

#[test]
fn blake2b_matches_rustcrypto() {
    for len in [0usize, 1, 127, 128, 129, 255, 256, 1000] {
        let m: Vec<u8> = (0..len).map(|i| i as u8).collect();
        for nn in [20usize, 32, 64] {
            let mut x = blake2::Blake2bVar::new(nn).unwrap();
            x.update(&m);
            let mut want = vec![0u8; nn];
            x.finalize_variable(&mut want).unwrap();
            assert_eq!(blake2b(b"", &m, nn), want, "{len}/{nn}");
        }
        // 키 모드 (MAC)
        let key = [7u8; 32];
        let mut mac = blake2::Blake2bMac512::new_from_slice(&key).unwrap();
        Mac::update(&mut mac, &m);
        let want = mac.finalize().into_bytes();
        assert_eq!(blake2b(&key, &m, 64), want[..], "mac {len}");
    }
}

#[test]
fn blake3_empty_vector() {
    assert_eq!(
        h(&blake3(b"")),
        "af1349b9f5f9a1a6a0404dea36dcc949\
         9bcb25c9adc112b7cc9a93cae41f3262"
    );
}

#[test]
fn blake3_matches_official_crate() {
    // 청크 경계와 비대칭 트리를 모두 지나간다.
    let lens = [1usize, 63, 64, 65, 1023, 1024, 1025, 2048, 3073, 8193];
    for len in lens {
        let m: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        assert_eq!(blake3(&m), *blake3::hash(&m).as_bytes(), "{len}");
        let mut got = [0u8; 200];
        blake3_xof(&m, &mut got);
        let mut want = [0u8; 200];
        blake3::Hasher::new()
            .update(&m)
            .finalize_xof()
            .fill(&mut want);
        assert_eq!(got, want, "xof {len}");
    }
}
