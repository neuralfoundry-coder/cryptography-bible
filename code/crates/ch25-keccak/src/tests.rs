use crate::keccak::*;
use crate::sponge::*;
use sha3::digest::{Digest, ExtendableOutput, Update, XofReader};

fn h(b: &[u8]) -> String {
    hex::encode(b)
}

#[test]
fn round_constants_match_lfsr() {
    for (ir, &rc) in RC.iter().enumerate() {
        assert_eq!(rc_from_lfsr(ir), rc, "RC[{ir}]");
    }
}

#[test]
fn keccak_f_zero_state() {
    // KeccakF-1600 IntermediateValues: 0 상태 첫 레인
    let mut a = [0u64; 25];
    keccak_f(&mut a);
    assert_eq!(a[0], 0xF1258F7940E1DDE7);
    assert_eq!(a[1], 0x84D5CCF933C0478A);
}

#[test]
fn fips202_sha3_vectors() {
    assert_eq!(
        h(&sha3::<32>(b"")),
        "a7ffc6f8bf1ed76651c14756a061d662\
         f580ff4de43b49fa82d80a4b80f8434a"
    );
    assert_eq!(
        h(&sha3::<32>(b"abc")),
        "3a985da74fe225b2045c172d6bd390bd\
         855f086e3e9d525b46bfe24511431532"
    );
    assert_eq!(
        h(&sha3::<28>(b"abc")),
        "e642824c3f8cf24ad09234ee7d3c766f\
         c9a3a5168d0c94ad73b46fdf"
    );
    assert_eq!(
        h(&sha3::<64>(b"abc")),
        "b751850b1a57168a5693cd924b6b096e\
         08f621827444f70d884f5d0240d2712e\
         10e116e9192af3c91a7ec57647e39340\
         57340b4cf408d5a56592f8274eec53f0"
    );
}

#[test]
fn fips202_shake_vectors() {
    let mut o = [0u8; 32];
    shake128(b"", &mut o);
    assert_eq!(
        h(&o),
        "7f9c2ba4e88f827d616045507605853e\
         d73b8093f6efbc88eb1a6eacfa66ef26"
    );
}

#[test]
fn ethereum_keccak256() {
    assert_eq!(
        h(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0\
         e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn sp800_185_cshake_sample() {
    let mut o = [0u8; 32];
    cshake128(&[0, 1, 2, 3], b"", b"Email Signature", &mut o);
    assert_eq!(
        h(&o),
        "c1c36925b6409a04f1b504fcbca9d82b\
         4017277cb5ed2b2065fc1d3814d5aaf5"
    );
}

#[test]
fn matches_rustcrypto_on_many_lengths() {
    // 레이트 경계(135, 136, 137 ...)를 모두 지나간다.
    for len in 0..400usize {
        let m: Vec<u8> = (0..len).map(|i| i as u8).collect();
        let r = sha3::Sha3_256::digest(&m);
        assert_eq!(sha3::<32>(&m)[..], r[..], "len {len}");

        let mut x = sha3::Shake256::default();
        x.update(&m);
        let mut want = [0u8; 300];
        x.finalize_xof().read(&mut want);
        let mut got = [0u8; 300];
        shake256(&m, &mut got);
        assert_eq!(got, want, "shake len {len}");
    }
}

#[test]
fn xof_prefix_property() {
    // XOF 출력은 길이와 무관하게 앞부분이 같다.
    let mut a = [0u8; 16];
    let mut b = [0u8; 64];
    shake128(b"prefix", &mut a);
    shake128(b"prefix", &mut b);
    assert_eq!(a, b[..16]);
}

#[test]
fn turboshake_matches_rustcrypto() {
    for d in [0x01u8, 0x06, 0x0b, 0x1f, 0x7f] {
        let m = b"TurboSHAKE test";
        let mut got = [0u8; 64];
        turboshake128(m, d, &mut got);
        let mut x =
            sha3::TurboShake128::from_core(sha3::TurboShake128Core::new(d));
        x.update(m);
        let mut want = [0u8; 64];
        x.finalize_xof().read(&mut want);
        assert_eq!(got, want, "D = {d:#x}");
    }
}
