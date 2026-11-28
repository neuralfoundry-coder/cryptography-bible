//! rustls 로 메모리 안에서 TLS 1.3 핸드셰이크를 돌린다.
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConnection, RootCertStore, ServerConnection};
use std::sync::Arc;

pub struct Outcome {
    pub version: String,
    pub suite: String,
    pub group: String,
    pub echoed: Vec<u8>,
}

/// 자체 서명 인증서를 만들고, 클라이언트·서버를 연결한다.
pub fn handshake_in_memory() -> Outcome {
    let ck = rcgen::generate_simple_self_signed(vec!["localhost".into()])
        .unwrap();
    let cert = CertificateDer::from(ck.cert.der().to_vec());
    let key = PrivateKeyDer::try_from(ck.key_pair.serialize_der()).unwrap();

    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).unwrap();
    let ccfg = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let scfg = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .unwrap();

    let name = "localhost".try_into().unwrap();
    let mut c = ClientConnection::new(Arc::new(ccfg), name).unwrap();
    let mut s = ServerConnection::new(Arc::new(scfg)).unwrap();

    // 응용 데이터는 핸드셰이크 뒤에 전송되도록 미리 써 둔다.
    use std::io::{Read, Write};
    c.writer().write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    while c.is_handshaking() || s.is_handshaking() || c.wants_write() {
        pump(&mut c, &mut s);
    }
    let mut got = Vec::new();
    let _ = s.reader().read_to_end(&mut got);

    Outcome {
        version: format!("{:?}", c.protocol_version().unwrap()),
        suite: format!(
            "{:?}",
            c.negotiated_cipher_suite().unwrap().suite()
        ),
        group: format!(
            "{:?}",
            c.negotiated_key_exchange_group().unwrap().name()
        ),
        echoed: got,
    }
}

/// 한쪽이 쓴 바이트를 다른 쪽에 넣는다(네트워크 대신).
fn pump(c: &mut ClientConnection, s: &mut ServerConnection) {
    let mut buf = Vec::new();
    while c.wants_write() {
        c.write_tls(&mut buf).unwrap();
    }
    let mut rd = &buf[..];
    while !rd.is_empty() {
        s.read_tls(&mut rd).unwrap();
    }
    s.process_new_packets().unwrap();
    buf.clear();
    while s.wants_write() {
        s.write_tls(&mut buf).unwrap();
    }
    let mut rd = &buf[..];
    while !rd.is_empty() {
        c.read_tls(&mut rd).unwrap();
    }
    c.process_new_packets().unwrap();
}
