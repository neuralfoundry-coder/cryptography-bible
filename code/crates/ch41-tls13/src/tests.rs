//! RFC 8448 3절(Simple 1-RTT Handshake) 트레이스로 검증.
use crate::record::{nonce, open, seal};
use crate::schedule::*;
use crate::unhex;
use crate::vectors::*;
use x25519_dalek::{PublicKey, StaticSecret};

fn h32(s: &str) -> [u8; 32] {
    unhex(s).try_into().unwrap()
}

/// 트레이스의 개인키로 ECDHE 비밀을 다시 계산한다.
fn ecdhe() -> [u8; 32] {
    let c = StaticSecret::from(h32(concat!(
        "49af42ba7f7994852d713ef2784bcbca",
        "a7911de26adc5642cb634540e7ea5005"
    )));
    let spub = PublicKey::from(h32(concat!(
        "c9828876112095fe66762bdbf7c672e1",
        "56d6cc253b833df1dd69b1b04e751f0f"
    )));
    c.diffie_hellman(&spub).to_bytes()
}

fn schedule() -> (KeySchedule, [u8; 32], [u8; 32]) {
    let (ch, sh) = (unhex(CLIENT_HELLO), unhex(SERVER_HELLO));
    let fl = unhex(SERVER_FLIGHT);
    let th_sh = transcript(&[&ch, &sh]);
    let th_sf = transcript(&[&ch, &sh, &fl]);
    (
        KeySchedule::new(None, &ecdhe(), &th_sh, &th_sf),
        th_sh,
        th_sf,
    )
}

#[test]
fn hkdf_label_bytes() {
    // "tls13 key", 길이 16, 빈 문맥
    assert_eq!(
        hkdf_label(16, "key", b""),
        unhex("001009746c733133206b657900")
    );
}

#[test]
fn shared_secret_and_transcripts() {
    assert_eq!(
        hex::encode(ecdhe()),
        "8bd4054fb55b9d63fdfbacf9f04b9f0d35e6d63f537563efd46272900f89492d"
    );
    let (_, a, b) = schedule();
    assert_eq!(
        hex::encode(a),
        "860c06edc07858ee8e78f0e7428c58edd6b43f2ca3e6e95f02ed063cf0e1cad8"
    );
    assert_eq!(
        hex::encode(b),
        "9608102a0f1ccc6db6250b7b7e417b1a000eaada3daae4777a7686c9ff83df13"
    );
}

#[test]
fn rfc8448_secrets() {
    let (ks, _, _) = schedule();
    let e = |x: &[u8; 32]| hex::encode(x);
    assert_eq!(
        e(&ks.early),
        "33ad0a1c607ec03b09e6cd9893680ce210adf300aa1f2660e1b22e10f170f92a"
    );
    assert_eq!(
        e(&ks.handshake),
        "1dc826e93606aa6fdc0aadc12f741b01046aa6b99f691ed221a9f0ca043fbeac"
    );
    assert_eq!(
        e(&ks.c_hs),
        "b3eddb126e067f35a780b3abf45e2d8f3b1a950738f52e9600746a0e27a55a21"
    );
    assert_eq!(
        e(&ks.s_hs),
        "b67b7d690cc16c4e75e54213cb2d37b4e9c912bcded9105d42befd59d391ad38"
    );
    assert_eq!(
        e(&ks.master),
        "18df06843d13a08bf2a449844c5f8a478001bc4d4c627984d5a41da8d0402919"
    );
    assert_eq!(
        e(&ks.c_ap),
        "9e40646ce79a7f9dc05af8889bce6552875afa0b06df0087f792ebb7c17504a5"
    );
    assert_eq!(
        e(&ks.s_ap),
        "a11af9f05531f856ad47116b45a950328204b4f44bfb6b3a4b4f1f3fcb631643"
    );
    assert_eq!(
        e(&ks.exporter),
        "fe22f881176eda18eb8f44529e6792c50c9a3f89452f68d8ae311b4309d3cf50"
    );
}

#[test]
fn rfc8448_traffic_keys() {
    let (ks, _, _) = schedule();
    let (k, iv) = traffic_keys(&ks.s_hs);
    assert_eq!(hex::encode(k), "3fce516009c21727d0f2e4e86ee403bc");
    assert_eq!(hex::encode(iv), "5d313eb2671276ee13000b30");
    let (k, iv) = traffic_keys(&ks.c_ap);
    assert_eq!(hex::encode(k), "17422dda596ed5d9acd890e3c63f5051");
    assert_eq!(hex::encode(iv), "5b78923dee08579033e523d9");
}

#[test]
fn rfc8448_server_finished() {
    let (ks, th_sh, _) = schedule();
    // 서버 Finished 의 전사: CH..CertificateVerify
    let fl = unhex(SERVER_FLIGHT);
    let cv_end = fl.len() - 36; // Finished 메시지 36바이트 제외
    let ch = unhex(CLIENT_HELLO);
    let sh = unhex(SERVER_HELLO);
    let th = transcript(&[&ch, &sh, &fl[..cv_end]]);
    assert_ne!(th, th_sh);
    let f = finished(&ks.s_hs, &th);
    assert_eq!(
        hex::encode(f),
        "9b9b141d906337fbd2cbdce71df4deda4ab42c309572cb7fffee5454b78f0718"
    );
    assert_eq!(&fl[cv_end + 4..], &f[..]);
}

#[test]
fn rfc8448_app_record() {
    let (ks, _, _) = schedule();
    let (k, iv) = traffic_keys(&ks.c_ap);
    let rec = unhex(concat!(
        "1703030043a23f7054b62c94d0affafe8228ba55cbefacea42f914aa66",
        "bcab3f2b9819a8a5b46b395bd54a9a20441e2b62974e1f5a6292a29770",
        "14bd1e3deae63aeebb21694915e4"
    ));
    let (ty, pt) = open(&k, &iv, 0, &rec).expect("복호화");
    assert_eq!(ty, 23); // application_data
    assert_eq!(pt, (0u8..50).collect::<Vec<_>>());
    // 같은 입력으로 다시 봉인하면 같은 바이트
    assert_eq!(seal(&k, &iv, 0, 23, &pt), rec);
    // 순서 번호가 틀리면 거부
    assert!(open(&k, &iv, 1, &rec).is_none());
    assert_ne!(nonce(&iv, 1), iv);
}

#[test]
fn key_update_changes_keys() {
    let (ks, _, _) = schedule();
    let next = next_traffic_secret(&ks.c_ap);
    assert_ne!(traffic_keys(&next).0, traffic_keys(&ks.c_ap).0);
}

#[test]
fn hybrid_roundtrip() {
    use crate::hybrid::*;
    let (st, cs) = client_share();
    assert_eq!(cs.len(), 1216);
    let (ss, k_server) = server_respond(&cs).unwrap();
    assert_eq!(ss.len(), 1120);
    let k_client = client_finish(&st, &ss).unwrap();
    assert_eq!(k_client, k_server);
    assert_eq!(k_client.len(), 64);
}

#[test]
fn rustls_in_memory() {
    let o = crate::real::handshake_in_memory();
    println!("{} {} {}", o.version, o.suite, o.group);
    assert_eq!(o.version, "TLSv1_3");
    // rustls 0.23 기본 그룹 1순위(aws-lc-rs)
    assert_eq!(o.group, "X25519MLKEM768");
    assert_eq!(o.echoed, b"GET / HTTP/1.1\r\n\r\n");
}
