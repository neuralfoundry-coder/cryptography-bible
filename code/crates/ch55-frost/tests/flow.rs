//! 딜러 없는 DKG → FROST 2-of-3 서명 → 검증 전체 흐름.
use ch55_frost::dkg::{self, Dealer};
use ch55_frost::frost::{self, KeyShare};
use ch55_frost::shamir;
use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT as G;
use curve25519_dalek::scalar::Scalar;
use rand::rngs::OsRng;

/// t-of-n DKG 를 돌려 키 몫 n 개를 만든다.
fn run_dkg(t: usize, n: u64) -> (Vec<KeyShare>, Vec<dkg::Round1>) {
    let (dealers, msgs): (Vec<_>, Vec<_>) =
        (1..=n).map(|i| Dealer::new(i, t, &mut OsRng)).unzip();
    assert!(msgs.iter().all(dkg::verify_pok));
    let mut out = Vec::new();
    for j in 1..=n {
        let got: Vec<Scalar> =
            dealers.iter().map(|d| d.share_for(j)).collect();
        for (m, s) in msgs.iter().zip(&got) {
            assert!(dkg::verify_share(m, j, s));
        }
        let (secret, group_pk) = dkg::finish(&msgs, &got);
        assert_eq!(secret * G, dkg::public_share(&msgs, j));
        out.push(KeyShare {
            id: j,
            secret,
            group_pk,
        });
    }
    (out, msgs)
}

#[test]
fn dkg_then_sign_2_of_3() {
    let (keys, msgs) = run_dkg(2, 3);
    let pk = keys[0].group_pk;
    let msg = b"transfer 1 BTC";
    // 참가자 1, 3 만 서명한다.
    let signers = [&keys[0], &keys[2]];
    let (nonces, list): (Vec<_>, Vec<_>) =
        signers.iter().map(|k| frost::commit(k, &mut OsRng)).unzip();
    let zs: Vec<Scalar> = signers
        .iter()
        .zip(nonces)
        .map(|(k, n)| frost::sign(k, n, &list, msg))
        .collect();
    for (k, z) in signers.iter().zip(&zs) {
        let pk_i = dkg::public_share(&msgs, k.id);
        assert!(frost::verify_share(k.id, &pk_i, z, &list, &pk, msg));
    }
    let sig = frost::aggregate(&list, &zs, &pk, msg);
    assert!(frost::verify(&pk, msg, &sig));
    assert!(!frost::verify(&pk, b"transfer 9 BTC", &sig));
    // 그룹 비밀키는 어디에도 없지만 몫 2개로 복원은 된다.
    let sk = shamir::combine(&[(1, keys[0].secret), (2, keys[1].secret)]);
    assert_eq!(sk * G, pk);
}

#[test]
fn bad_share_is_caught() {
    let (keys, msgs) = run_dkg(3, 5);
    let pk = keys[0].group_pk;
    let msg = b"hello";
    let signers = [&keys[1], &keys[2], &keys[4]];
    let (nonces, list): (Vec<_>, Vec<_>) =
        signers.iter().map(|k| frost::commit(k, &mut OsRng)).unzip();
    let mut zs: Vec<Scalar> = signers
        .iter()
        .zip(nonces)
        .map(|(k, n)| frost::sign(k, n, &list, msg))
        .collect();
    zs[1] += Scalar::ONE; // 참가자 3 이 몫을 조작
    let pk3 = dkg::public_share(&msgs, 3);
    assert!(!frost::verify_share(3, &pk3, &zs[1], &list, &pk, msg));
    let sig = frost::aggregate(&list, &zs, &pk, msg);
    assert!(!frost::verify(&pk, msg, &sig));
}

#[test]
fn dkg_detects_cheating_dealer() {
    let (d, m) = Dealer::new(1, 2, &mut OsRng);
    let bad = d.share_for(2) + Scalar::ONE;
    assert!(dkg::verify_share(&m, 2, &d.share_for(2)));
    assert!(!dkg::verify_share(&m, 2, &bad));
}
