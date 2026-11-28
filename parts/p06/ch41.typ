#import "/theme/template.typ": *

= TLS 1.3

#objectives(
  [TLS 1.2까지의 설계가 남긴 문제와, TLS 1.3이 무엇을 *빼서* 안전해졌는지 설명한다.],
  [1-RTT 전체 핸드셰이크의 메시지 순서와 각 메시지가 보호받는 키를 시퀀스 도식으로 읽는다.],
  [HKDF-Extract/Expand-Label/Derive-Secret 로 이뤄진 키 스케줄을 단계별로 따라가고, RFC 8448 트레이스 값으로 직접 검증한다.],
  [레코드 계층의 논스 구성, 내부 콘텐츠 유형, 패딩, 키 갱신(KeyUpdate)을 이해한다.],
  [PSK 재개, 0-RTT 조기 데이터의 재전송 위험과 대책을 안다.],
  [ECH(Encrypted Client Hello)가 SNI 를 어떻게 숨기는지, 하이브리드 PQ 키 교환 X25519MLKEM768 이 어떻게 조립되고 얼마나 배치되었는지 안다.],
  [rustls 로 실제 TLS 1.3 연결을 메모리 안에서 맺어 보고 협상 결과를 확인한다.],
)

#history[
  2014년 4월, 오픈SSL의 하트비트(Heartbeat) 확장에서 길이 검사 하나가 빠진 버그가 공개되었다. *하트블리드*(Heartbleed)라 불린 이 버그는 서버 메모리를 한 번에 64KB씩 흘려, 개인키와 세션 쿠키를 그대로 노출했다. 같은 해 가을에는 SSL 3.0의 CBC 패딩을 노린 *푸들*(POODLE)이, 이듬해에는 수출용 약한 암호군으로 강등시키는 *프리크*(FREAK)와 *로그잼*(Logjam)이 뒤따랐다. 2016년의 *드라운*(DROWN)은 SSLv2를 아직 켜 둔 서버 하나가 같은 RSA 키를 쓰는 TLS 서버 전체를 위험에 빠뜨릴 수 있음을 보였다.

  이 공격들은 대부분 "새로운 수학"이 아니었다. 오래된 선택지, 협상 가능한 약한 옵션, 서명되지 않은 협상 메시지처럼 *남겨 둔 것*이 문제였다. IETF TLS 작업 그룹은 2014년부터 4년, 28개의 초안을 거쳐 2018년 8월 RFC 8446, TLS 1.3을 내놓았다. 그 설계 철학은 한 문장으로 요약된다. "선택지를 줄여라."
]

== TLS 1.2 이전의 유산과 TLS 1.3의 결단

TLS(Transport Layer Security)는 넷스케이프의 SSL 2.0(1995)과 3.0(1996)에서 출발해 TLS 1.0(1999), 1.1(2006), 1.2(2008)로 이어졌다. 각 버전은 이전 버전과의 호환을 유지하며 기능을 *덧붙였다*. 그 결과 TLS 1.2 서버는 수백 개의 암호군(cipher suite)을 협상할 수 있었고, 그중 상당수는 깨졌거나 깨질 수 있는 것이었다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*항목*], [*TLS 1.2*], [*TLS 1.3*],
    [키 교환], [정적 RSA, 정적 DH, DHE, ECDHE], [(EC)DHE 와 PSK 만. 정적 RSA 제거 → 항상 전방향 안전성],
    [대칭 암호], [RC4, 3DES, CBC+HMAC, GCM, ...], [AEAD 만 (AES-GCM, ChaCha20-Poly1305, AES-CCM)],
    [해시/PRF], [MD5/SHA-1 조합, TLS PRF], [HKDF (SHA-256/SHA-384)],
    [압축], [허용(CRIME 공격)], [제거],
    [재협상], [허용(삼중 핸드셰이크 공격)], [제거. 대신 KeyUpdate 와 사후 인증],
    [핸드셰이크 왕복], [2-RTT], [1-RTT, 재개 시 0-RTT 선택],
    [인증서 암호화], [평문 전송], [핸드셰이크 키로 암호화],
    [협상 서명 범위], [ServerKeyExchange 만 서명], [CertificateVerify 가 전사 전체에 서명],
    [DH 그룹], [서버가 임의 소수 전송 가능], [이름 있는 그룹만 (RFC 7919 FFDHE, 곡선)],
  ),
  caption: [TLS 1.2 와 TLS 1.3 의 주요 차이. TLS 1.3 은 대부분 "제거"로 안전해졌다.],
)

표의 오른쪽 열을 읽으면 TLS 1.3이 *더한 것*보다 *뺀 것*이 훨씬 많다는 사실이 보인다. 정적 RSA 키 교환이 사라졌다는 것은 서버의 장기 개인키가 훗날 유출되어도 과거 트래픽을 풀 수 없다는 뜻이다(전방향 안전성, forward secrecy). CBC 모드와 MAC-then-Encrypt가 사라졌으니 패딩 오라클과 Lucky Thirteen 계열 공격은 원천적으로 불가능하다(19·20장). 압축이 사라졌으니 CRIME이 없고, 재협상이 사라졌으니 2009년 재협상 공격과 2014년 삼중 핸드셰이크(Triple Handshake) 공격의 무대가 없다.

=== 협상의 무결성

TLS 1.2까지 가장 근본적인 약점은 *협상 자체가 제대로 인증되지 않는다*는 점이었다. 프리크와 로그잼은 중간자가 ClientHello 의 암호군 목록을 바꿔 서버가 512비트 수출용 키를 쓰게 만들었다. 서버의 서명은 DH 파라미터만 덮었지, "클라이언트가 원래 무엇을 제안했는지"는 덮지 않았다. Finished 메시지가 전사(transcript)를 MAC으로 확인하긴 했지만, 약한 키로 만든 MAC은 공격자가 실시간으로 위조할 수 있었다.

TLS 1.3은 서버의 CertificateVerify 서명이 ClientHello 부터 Certificate 까지의 *전사 해시 전체*를 덮게 했다. 중간자가 ClientHello 의 한 바이트라도 바꾸면 서버 서명이 클라이언트 쪽 전사와 맞지 않는다. 여기에 더해, TLS 1.3 서버가 낮은 버전을 협상할 때 ServerHello.random 의 마지막 8바이트에 `DOWNGRD` 로 시작하는 표식을 심도록 했다. 서명된 random 에 표식이 있으니, 공격자가 버전을 TLS 1.2로 낮추는 공격은 TLS 1.3을 지원하는 클라이언트가 탐지한다.

#definition("전사 해시 (transcript hash)")[
  핸드셰이크 메시지 $M_1, M_2, dots, M_k$ (레코드 헤더를 뺀 핸드셰이크 구조체 그대로) 를 순서대로 이어 붙인 것의 해시
  $ "TH"(M_1, dots, M_k) = H(M_1 || M_2 || dots.c || M_k) $
  를 말한다. $H$ 는 협상된 암호군의 해시(SHA-256 또는 SHA-384)다. TLS 1.3의 모든 비밀 유도와 서명, Finished 는 어떤 범위의 전사 해시에 묶여 있다.
]

=== 버전 협상과 미들박스

TLS 1.3 ClientHello 는 기묘하게도 `legacy_version` 필드에 TLS 1.2(0x0303)를 적는다. 실제 버전은 `supported_versions` 확장에 들어간다. 초안 단계에서 버전 필드에 0x0304 를 적었더니, 인터넷 곳곳의 방화벽·프록시(미들박스)가 모르는 버전이라며 연결을 끊어 버렸기 때문이다. 같은 이유로 TLS 1.3은 의미 없는 `ChangeCipherSpec` 레코드를 보내는 "미들박스 호환 모드"와 32바이트 `legacy_session_id` 를 남겨 두었다. 프로토콜이 진화하지 못하고 굳어 버리는 이런 현상을 *골화*(ossification)라 부르고, 이를 막으려고 구글은 무작위 가짜 값을 확장·버전 목록에 섞어 보내는 GREASE(RFC 8701)를 도입했다. 구현이 모르는 값을 무시하는 습관을 강제하는 것이다.

== 1-RTT 핸드셰이크

TLS 1.3의 기본 핸드셰이크는 한 번의 왕복으로 끝난다. 비결은 클라이언트가 서버의 선택을 *추측*해서 첫 메시지에 키 공유(key share)를 미리 넣는 것이다. 대부분의 서버가 X25519 를 받아들이므로 추측은 거의 항상 맞는다.

#figure(
  image("/figures/ch41/handshake.svg", width: 96%),
  caption: [TLS 1.3 전체 1-RTT 핸드셰이크. ServerHello 이후의 모든 핸드셰이크 메시지는 암호화된다.],
)

메시지를 하나씩 보자.

+ *ClientHello*: 32바이트 난수, 지원 암호군(예: `TLS_AES_128_GCM_SHA256`), `supported_groups`(X25519MLKEM768, X25519, secp256r1 ...), 그중 일부에 대한 `key_share`, `signature_algorithms`, 서버 이름 `server_name`(SNI), ALPN(예: h2, http/1.1)을 담는다. TLS 1.3 암호군 이름에는 키 교환과 서명 알고리즘이 빠져 있다. 그것들은 별도 확장으로 독립 협상된다.
+ *ServerHello*: 서버가 고른 암호군과 자신의 `key_share` 를 보낸다. 이 순간 양쪽은 ECDHE 공유 비밀을 계산할 수 있고, 여기서 *핸드셰이크 트래픽 키*가 나온다. ServerHello 는 평문으로 가는 마지막 메시지다.
+ *EncryptedExtensions*: ALPN 결과처럼 암호 설정과 무관한 응답. TLS 1.2에서는 ServerHello 에 평문으로 실렸던 것들이다.
+ *CertificateRequest*(선택): 클라이언트 인증서(mTLS)를 요구할 때.
+ *Certificate*: 서버 인증서 체인. 이제 암호화되므로 수동 관찰자는 어느 회사의 인증서인지 볼 수 없다.
+ *CertificateVerify*: 서버 서명. 서명 대상은 64개의 공백(0x20) 바이트, 문맥 문자열 "TLS 1.3, server CertificateVerify", 0x00, 그리고 전사 해시를 이어 붙인 것이다. 앞의 공백 64바이트는 TLS 1.2의 서명 입력과 겹치지 않게 만드는 *영역 분리*(domain separation)장치다.
+ *Finished*: 전사 해시에 대한 HMAC. 핸드셰이크 전체의 키 확인(key confirmation) 역할을 한다.
+ 클라이언트도 (요청받았다면 인증서와 CertificateVerify 를 보낸 뒤) 자신의 *Finished* 를 보낸다.

서버는 자신의 Finished 를 보낸 직후부터 응용 데이터를 보낼 수 있다. 아직 클라이언트를 인증하지 못한 상태이므로 이를 0.5-RTT 데이터라 부른다. 클라이언트는 서버 Finished 를 검증하는 즉시, 자신의 Finished 와 함께 첫 요청을 실어 보낸다. 결국 HTTP 요청이 첫 바이트부터 1-RTT 안에 나간다. TLS 1.2 + TCP 에서 3-RTT 이던 것이 TLS 1.3 + TCP 에서 2-RTT, QUIC(RFC 9001)에서는 1-RTT가 되었다.

=== HelloRetryRequest

클라이언트의 추측이 틀리면? 예컨대 클라이언트가 X25519 공유만 보냈는데 서버는 P-256만 받는다면, 서버는 ServerHello 와 같은 형식이지만 random 필드에 정해진 마법 값(SHA-256("HelloRetryRequest"))을 넣은 *HelloRetryRequest*(HRR)를 보낸다. 클라이언트는 요구받은 그룹으로 ClientHello 를 다시 보낸다. 한 왕복이 늘어난다. 이때 첫 ClientHello 는 전사에서 특별한 `message_hash` 메시지로 대체되어, 서버가 상태를 기억하지 않고도(쿠키 확장과 함께) 이어 갈 수 있다.

HRR은 하이브리드 PQ 시대에 다시 중요해졌다. ML-KEM 키 공유는 1KB가 넘어, 클라이언트가 여러 그룹의 공유를 한꺼번에 보내기 부담스럽기 때문이다. 크롬과 파이어폭스는 X25519MLKEM768 과 X25519 공유를 함께 보내 HRR을 피하는 전략을 쓴다.

=== 인증은 서명으로만

TLS 1.2의 RSA 키 교환에서는 서버가 "프리마스터 비밀을 복호화할 수 있다"는 사실로 암묵적으로 인증되었다. TLS 1.3에서 서버 인증은 오직 CertificateVerify *서명*이다. 이 단순화는 블라이헨바허(Bleichenbacher) 패딩 오라클(32장)을 키 교환에서 몰아냈다. RSA 서명도 PKCS\#1 v1.5 대신 RSA-PSS 만 허용된다(인증서 체인 안의 서명은 예외). 2017년 ROBOT 공격이 여전히 TLS 1.2 서버들의 RSA 키 교환에서 블라이헨바허 오라클을 찾아낸 것을 생각하면, 이 결정이 얼마나 옳았는지 알 수 있다.

== 키 스케줄

TLS 1.3의 키 스케줄(key schedule)은 크라프치크(Krawczyk)의 HKDF(28장)를 축으로, 세 단계의 *추출(Extract)* 과 여러 번의 *확장(Expand)* 으로 이뤄진다. 핵심 아이디어는 "새로운 비밀 재료(PSK, ECDHE)가 들어올 때마다 Extract 로 섞고, 용도별 키는 전사 해시와 라벨로 구분해 Expand 로 뽑는다"이다.

#figure(
  image("/figures/ch41/schedule.svg", width: 96%),
  caption: [TLS 1.3 키 스케줄(RFC 8446 7.1절). 세 번의 HKDF-Extract 가 Early, Handshake, Master Secret 을 만들고, 각 단계에서 용도별 비밀이 갈라져 나온다.],
)

#definition("HKDF-Expand-Label 과 Derive-Secret")[
  $ "Expand-Label"(S, L, C, n) = "HKDF-Expand"(S, "HkdfLabel", n) $
  여기서 HkdfLabel 은 다음 구조체를 직렬화한 바이트열이다.
  - 2바이트 출력 길이 $n$
  - 1바이트 길이 접두를 가진 라벨 "tls13 " $||$ $L$
  - 1바이트 길이 접두를 가진 문맥 $C$

  $ "Derive-Secret"(S, L, M) = "Expand-Label"(S, L, "TH"(M), "Hash.length") $
]

라벨 앞의 `"tls13 "` 은 다른 프로토콜(예: QUIC 의 "quic key", DTLS 1.3 의 "dtls13")과의 영역 분리다. 예를 들어 길이 16의 "key" 라벨, 빈 문맥이면 HkdfLabel 은 `00 10 | 09 | "tls13 key" | 00` 의 13바이트가 된다. RFC 8448에 나오는 `001009746c733133206b657900` 이 바로 그것이다.

=== 세 단계

+ *Early Secret* $= "Extract"(0, "PSK")$. PSK가 없으면 IKM 도 0이다. 여기서 재개용 바인더 키와 0-RTT 키가 나온다.
+ *Handshake Secret* $= "Extract"("Derive-Secret"("Early", "derived", ""), "(EC)DHE")$. ECDHE 공유 비밀이 들어오는 자리다. 여기서 `c hs traffic`, `s hs traffic` 이 CH..SH 전사로 유도된다.
+ *Master Secret* $= "Extract"("Derive-Secret"("HS", "derived", ""), 0)$. 새 재료는 없지만 단계 분리를 위해 한 번 더 추출한다. 여기서 응용 트래픽 비밀(`c ap traffic`, `s ap traffic`), 내보내기 비밀(`exp master`), 재개 비밀(`res master`)이 나온다.

"derived" 단계는 이상해 보인다. 왜 직전 비밀을 그대로 솔트로 쓰지 않고 한 번 더 Expand 하는가? 이는 증명의 깔끔함을 위한 것이다. 한 비밀이 "솔트로 쓰이는 값"과 "트래픽 비밀을 유도하는 키"의 두 역할을 동시에 하지 않도록 분리한다. TLS 1.3은 표준화 *전에* 여러 연구 팀이 형식 분석을 했다는 점에서 이전 버전과 다르다. 다울링(Dowling), 피슐린(Fischlin), 귄터(Günther), 스테빌라(Stebila)의 계산적 증명, Tamarin 을 이용한 크레머스(Cremers) 팀의 기호적 분석, miTLS/Project Everest 의 검증된 구현이 초안 설계에 직접 피드백을 주었다.

#theorem("키 스케줄의 안전성 직관")[
  HKDF-Extract 가 (PSK 또는 ECDHE 중 *적어도 하나*가 공격자에게 비밀이면) 랜덤 추출기, HKDF-Expand 가 PRF 로 동작한다고 가정하자. 그러면 각 트래픽 비밀은 공격자에게 균등 난수와 구별되지 않으며, 서로 다른 라벨·전사에서 나온 비밀들은 서로 독립이다. 전사 해시가 충돌 저항이면, 서로 다른 핸드셰이크의 키는 서로 무관하다.
]

이 성질 덕분에 하이브리드 PQ 키 교환이 "그냥 IKM 을 이어 붙이는 것"만으로 안전할 수 있다. 뒤에서 다시 본다.

=== 트래픽 키와 Finished

각 트래픽 비밀 $S$ 에서 AEAD 키와 IV를 뽑는다.

$ "key" = "Expand-Label"(S, "key", "", "key_length"), quad "iv" = "Expand-Label"(S, "iv", "", 12) $

Finished 값은 기반 키(서버는 `s hs traffic`, 클라이언트는 `c hs traffic`)에서 *finished_key* 를 뽑아 전사 해시에 HMAC 을 건 것이다.

$ "finished_key" = "Expand-Label"("base", "finished", "", "Hash.length") $
$ "verify_data" = "HMAC"("finished_key", "TH"("ClientHello" dots "CertificateVerify")) $

=== RFC 8448: 손으로 따라가는 트레이스

RFC 8448(Thomson, 2019)은 TLS 1.3 핸드셰이크 몇 가지의 *모든 중간값*을 바이트 단위로 공개한 문서다. 개인키, 메시지 원문, 모든 HKDF 입력과 출력, 레코드 암호문까지 나와 있어 구현을 단계별로 디버깅할 수 있다. 3절 "Simple 1-RTT Handshake"의 주요 값을 정리하면 다음과 같다(앞 8바이트만).

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*단계*], [*입력*], [*출력(앞 8바이트)*],
    [ECDHE], [클라이언트 개인키 `49af42ba...`, 서버 공개키 `c9828876...`], [`8bd4054fb55b9d63`],
    [Early Secret], [Extract(0, 0)], [`33ad0a1c607ec03b`],
    [derived], [Derive-Secret(early, "derived", "")], [`6f2615a108c702c5`],
    [Handshake Secret], [Extract(derived, ECDHE)], [`1dc826e93606aa6f`],
    [TH(CH..SH)], [ClientHello 196B + ServerHello 90B], [`860c06edc07858ee`],
    [c hs traffic], [Derive-Secret(HS, ., TH)], [`b3eddb126e067f35`],
    [s hs traffic], [Derive-Secret(HS, ., TH)], [`b67b7d690cc16c4e`],
    [Master Secret], [Extract(derived', 0)], [`18df06843d13a08b`],
    [TH(CH..SF)], [+ 서버 암호화 비행 657B], [`9608102a0f1ccc6d`],
    [c ap traffic], [Derive-Secret(MS, ., TH)], [`9e40646ce79a7f9d`],
    [s ap traffic], [Derive-Secret(MS, ., TH)], [`a11af9f05531f856`],
    [서버 hs key / iv], [Expand-Label(s hs, "key"/"iv")], [`3fce516009c21727` / `5d313eb2671276ee`],
    [서버 Finished], [HMAC(finished_key, TH(CH..CV))], [`9b9b141d906337fb`],
  ),
  caption: [RFC 8448 3절 트레이스의 키 스케줄 값. 아래 Rust 구현이 이 값들을 모두 재현한다.],
)

여기서 "빈 문자열의 SHA-256" `e3b0c442...` 이 "derived" 단계의 문맥으로 계속 등장한다는 점을 눈여겨보자. 트레이스를 처음 따라가는 사람이 가장 많이 틀리는 곳이 바로 이 지점이다. 문맥을 "빈 바이트열"로 넣으면 안 되고 "빈 바이트열의 *해시*"를 넣어야 한다.

== Rust 실습: 키 스케줄을 RFC 8448 로 검증하기

#lab("ch41-tls13: HKDF 로 TLS 1.3 키 스케줄 구현")[
  `code/crates/ch41-tls13` 은 다음 모듈로 이뤄진다.
  - `schedule.rs`: HkdfLabel 직렬화, Expand-Label, Derive-Secret, 키 스케줄 전체, 트래픽 키, Finished, KeyUpdate.
  - `record.rs`: 레코드 논스 구성과 AES-128-GCM 봉인/개봉.
  - `hybrid.rs`: X25519MLKEM768 키 공유 조립(ml-kem, x25519-dalek).
  - `real.rs`: rustls 로 메모리 안 TLS 1.3 핸드셰이크.
  - `vectors.rs`: RFC 8448 의 ClientHello, ServerHello, 서버 암호화 비행 원문 바이트.
  HKDF 는 RustCrypto 의 `hkdf` 크레이트를 쓰고, *TLS 고유의 부분*(라벨 형식, 단계 구성)만 직접 구현한다.
]

먼저 키 스케줄 본체다. `hkdf` 크레이트의 `extract` 와 `from_prk` + `expand` 가 RFC 5869 의 두 단계에 정확히 대응한다.

#code-file("/code/crates/ch41-tls13/src/schedule.rs")

`KeySchedule::new` 는 그림의 세로축을 그대로 옮긴 것이다. 입력은 PSK(선택), ECDHE 공유 비밀, 그리고 두 전사 해시뿐이다. 실제 구현은 핸드셰이크가 진행되면서 단계별로 계산하지만, 학습용으로는 한 번에 계산하는 편이 구조가 잘 보인다.

다음은 레코드 계층이다. 논스 구성과 내부 콘텐츠 유형 처리를 다음 절에서 자세히 설명한다.

#code-file("/code/crates/ch41-tls13/src/record.rs")

테스트는 RFC 8448 트레이스의 개인키로 X25519 공유 비밀을 *다시 계산*하고, 원문 메시지에서 전사 해시를 *다시 계산*한 뒤, 모든 중간값을 트레이스와 비교한다. 마지막으로 클라이언트의 첫 응용 데이터 레코드(0부터 49까지의 바이트 50개)를 실제로 복호화하고, 같은 입력으로 다시 봉인해 바이트 단위로 같은지 확인한다.

테스트 파일 전체는 저장소의 `src/tests.rs` 에 있다. 핵심 부분만 옮기면 다음과 같다.

```rust
fn schedule() -> (KeySchedule, [u8; 32], [u8; 32]) {
    let (ch, sh) = (unhex(CLIENT_HELLO), unhex(SERVER_HELLO));
    let fl = unhex(SERVER_FLIGHT);
    let th_sh = transcript(&[&ch, &sh]);
    let th_sf = transcript(&[&ch, &sh, &fl]);
    (KeySchedule::new(None, &ecdhe(), &th_sh, &th_sf), th_sh, th_sf)
}

#[test]
fn rfc8448_app_record() {
    let (ks, _, _) = schedule();
    let (k, iv) = traffic_keys(&ks.c_ap);
    let rec = unhex(/* 클라이언트 첫 응용 레코드 72바이트 */);
    let (ty, pt) = open(&k, &iv, 0, &rec).expect("복호화");
    assert_eq!(ty, 23); // application_data
    assert_eq!(pt, (0u8..50).collect::<Vec<_>>());
    assert_eq!(seal(&k, &iv, 0, 23, &pt), rec);
    assert!(open(&k, &iv, 1, &rec).is_none());
}
```

```text
$ ./scripts/ctest.sh ch41-tls13
running 9 tests
test tests::hkdf_label_bytes ... ok
test tests::shared_secret_and_transcripts ... ok
test tests::rfc8448_secrets ... ok
test tests::rfc8448_traffic_keys ... ok
test tests::rfc8448_server_finished ... ok
test tests::rfc8448_app_record ... ok
test tests::key_update_changes_keys ... ok
test tests::hybrid_roundtrip ... ok
test tests::rustls_in_memory ... ok
test result: ok. 9 passed; 0 failed
```

`rfc8448_server_finished` 테스트는 서버 암호화 비행(EncryptedExtensions, Certificate, CertificateVerify, Finished 를 이은 657바이트)에서 마지막 Finished 메시지 36바이트(4바이트 헤더 + 32바이트 값)를 떼어 전사를 만들고, 직접 계산한 HMAC 이 비행 안의 Finished 값과 일치하는지 본다. 이 테스트가 통과하면 "핸드셰이크 메시지 헤더까지 전사에 넣는다"는 규칙을 제대로 이해한 것이다.

== 레코드 계층

핸드셰이크가 끝나면 모든 데이터는 *레코드*(record)로 쪼개져 AEAD 로 보호된다. TLS 1.3 레코드의 바깥 모양은 TLS 1.2와 같다.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*필드*], [*크기*], [*내용*],
    [opaque_type], [1], [항상 23(application_data). 진짜 유형은 숨긴다],
    [legacy_record_version], [2], [항상 0x0303],
    [length], [2], [암호문 길이 ($<= 2^(14) + 256$)],
    [encrypted_record], [가변], [AEAD(내용 $||$ 진짜 유형 $||$ 0 패딩) + 16바이트 태그],
  ),
  caption: [TLS 1.3 보호 레코드(TLSCiphertext). 헤더 5바이트가 AEAD 의 연관 데이터다.],
)

=== 논스: 보내지 않는 순서 번호

TLS 1.3은 64비트 순서 번호를 왼쪽에 0을 채워 12바이트로 만든 뒤, 트래픽 키와 함께 유도된 IV 와 XOR 해 논스를 만든다. 순서 번호는 전송되지 않는다. 양쪽이 같은 순서로 레코드를 세기 때문이다. 레코드가 사라지거나 재정렬되거나 재전송되면 수신 측의 순서 번호가 맞지 않아 AEAD 검증이 실패한다. 우리 테스트에서 `open(&k, &iv, 1, &rec)` 이 실패하는 것이 그 예다. 20장에서 본 TLS 1.2 GCM의 "명시적 논스" 사고가 구조적으로 불가능해졌다.

=== 내부 콘텐츠 유형과 패딩

평문 뒤에 진짜 콘텐츠 유형(handshake=22, application_data=23, alert=21) 1바이트를 붙이고, 그 뒤에 원하는 만큼 0을 덧붙일 수 있다. 수신자는 끝에서부터 0이 아닌 첫 바이트를 찾아 그것을 유형으로 읽는다. 바깥 헤더는 항상 "응용 데이터"라고 거짓말을 하므로, 관찰자는 이 레코드가 핸드셰이크인지 경보(alert)인지 데이터인지 알 수 없다. 0 패딩은 길이를 감추는 데 쓴다. 다만 *어떤 패딩 정책*을 쓸지는 표준이 정하지 않으므로, 실제로 길이를 감추는 구현은 드물다. 웹 페이지 크기만으로 어떤 페이지를 보는지 알아내는 트래픽 분석은 TLS 1.3에서도 여전히 가능하다.

=== 키 한도와 KeyUpdate

AES-GCM 은 같은 키로 너무 많은 블록을 암호화하면 안전성 여유가 줄어든다. RFC 8446 5.5절은 AES-GCM 키 하나로 대략 $2^(24.5)$ 개의 전체 크기 레코드를 보낸 뒤 키를 바꾸라고 권고한다(ChaCha20-Poly1305는 순서 번호 공간이 한도). 키 교체는 *KeyUpdate* 핸드셰이크 메시지로 한다.

$ S_(n+1) = "Expand-Label"(S_n, "traffic upd", "", "Hash.length") $

새 비밀에서 새 키와 IV 를 뽑고, 순서 번호를 0으로 돌린다. 옛 비밀은 즉시 지운다. 이렇게 하면 현재 키가 유출되어도 그 이전 트래픽은 보호된다(한 방향 래칫). 42장 시그널의 대칭 래칫과 같은 아이디어지만, 새 DH 가 섞이지 않으므로 유출 *이후*의 트래픽은 보호하지 못한다(사후 보안, post-compromise security 없음).

== 재개와 PSK, 그리고 0-RTT

TLS 1.3은 세션 재개(resumption)도 PSK 하나로 통일했다. 핸드셰이크가 끝난 뒤 서버는 언제든 *NewSessionTicket* 을 보낸다. 티켓에는 서버만 해독할 수 있는 상태(또는 데이터베이스 키)와 논스가 들어 있고, 양쪽은 다음 PSK를 계산한다.

$ "PSK" = "Expand-Label"("res master", "resumption", "ticket_nonce", "Hash.length") $

RFC 8448 트레이스에서 논스 `00 00` 으로 계산한 PSK는 `4ecd0eb6...` 이며, 4절 "Resumed 0-RTT Handshake"가 이 PSK로 시작한다.

다음 연결에서 클라이언트는 `pre_shared_key` 확장에 티켓 식별자와 *바인더*(binder)를 넣는다. 바인더는 Early Secret 에서 유도한 `binder_key` 로 ClientHello 앞부분(바인더 자신 제외)의 전사에 건 HMAC 이다. 바인더는 이 ClientHello 를 만든 사람이 정말 PSK를 가졌음을 증명하고, PSK를 ClientHello 내용에 묶는다.

PSK 모드는 둘이다. `psk_ke` 는 PSK만 쓰고 ECDHE 를 생략하는 모드로, 빠르지만 PSK(즉 티켓 키)가 유출되면 전방향 안전성이 없다. `psk_dhe_ke` 는 PSK 와 함께 새 ECDHE 를 섞는다. 브라우저는 거의 언제나 `psk_dhe_ke` 를 쓴다.

=== 0-RTT 조기 데이터

PSK가 있으면 클라이언트는 첫 비행에 응용 데이터를 곧바로 실을 수 있다. `c e traffic` 비밀은 Early Secret 과 ClientHello 전사만으로 유도되므로 서버 응답을 기다릴 필요가 없다. 이것이 *0-RTT*(early data)다. 지연이 중요한 모바일·원거리 연결에서 효과가 크다.

#figure(
  image("/figures/ch41/zero-rtt.svg", width: 94%),
  caption: [0-RTT 재전송 공격. 공격자가 첫 비행을 복사해 다른 서버 인스턴스에 보내면 같은 조기 데이터가 다시 처리될 수 있다.],
)

대가는 두 가지다.

- *재전송(replay) 위험*: 조기 데이터는 서버가 새로 만든 난수에 의존하지 않는다. 공격자가 첫 비행을 녹화해 다시 보내면, 서버는 같은 키로 같은 요청을 또 복호화한다. 분산된 서버들이 상태를 공유하지 않는다면 막기 어렵다.
- *약한 전방향 안전성*: 조기 데이터는 PSK에서만 유도되므로, 티켓 암호화 키가 유출되면 과거 조기 데이터가 노출된다.

RFC 8446 8절은 단일 사용 티켓, ClientHello 기록(strike register), 시간 창 검사 같은 재전송 방어를 설명하지만, *완전한 방어는 응용 계층의 몫*이라고 명시한다. 그래서 실전 규칙은 단순하다. *멱등(idempotent) 요청만 0-RTT로 보낸다.* HTTP 는 RFC 8470으로 `Early-Data: 1` 헤더와 `425 Too Early` 상태 코드를 정의해, 백엔드가 "이 요청은 재전송될 수 있다"는 사실을 알고 거절할 수 있게 했다. 클라우드플레어 같은 CDN은 0-RTT를 GET 요청에만 허용하는 식으로 운용한다.

#warning[
  0-RTT를 켤 때 "TLS 가 재전송을 막아 주겠지"라고 생각하면 안 된다. 1-RTT 데이터는 서버 난수 덕분에 재전송이 불가능하지만 0-RTT 데이터는 그렇지 않다. 송금, 주문, 로그아웃 같은 상태 변경 요청이 조기 데이터로 처리되지 않게 서버 프레임워크 설정을 확인하라. rustls 도 서버의 `max_early_data_size` 기본값이 0이어서 명시적으로 켜야 한다.
]

== ECH: 서버 이름 숨기기

TLS 1.3은 인증서까지 암호화했지만 ClientHello 는 여전히 평문이다. 특히 SNI 확장은 "어느 사이트에 접속하는가"를 그대로 드러낸다. 같은 IP에 수만 개 사이트가 있는 CDN 환경에서는 SNI가 거의 유일한 단서이므로, 검열 장비와 망 사업자는 SNI를 보고 연결을 차단하거나 기록한다.

초기 시도인 ESNI(Encrypted SNI)는 SNI만 암호화했지만 다른 확장(ALPN 등)으로 정보가 샜다. 그 후속인 *ECH*(Encrypted Client Hello)는 ClientHello 전체를 둘로 나눈다.

- *ClientHelloOuter*: 평문. SNI에는 CDN 의 공개 이름(예: `cloudflare-ech.com`)을 적는다.
- *ClientHelloInner*: 진짜 SNI와 ALPN 등을 담고, HPKE(RFC 9180)로 암호화되어 Outer 의 `encrypted_client_hello` 확장에 들어간다.

클라이언트는 서버의 HPKE 공개키(ECHConfig)를 DNS의 HTTPS 리소스 레코드(RFC 9460, ECH 용 키는 RFC 9848)에서 얻는다. DNS 질의 자체가 노출되면 의미가 없으므로 ECH는 DoH(DNS over HTTPS) 같은 암호화 DNS 와 함께 써야 한다. 앞단 서버(client-facing server)는 Inner 를 복호화해 실제 백엔드로 넘긴다. 복호화에 실패하거나 클라이언트의 설정이 낡았으면, 서버는 Outer 로 공개 이름에 대한 핸드셰이크를 끝내면서 새 ECHConfig 를 돌려주고, 클라이언트는 재시도한다.

ECH 는 GREASE 와도 짝을 이룬다. ECH 를 쓰지 않는 클라이언트도 가짜 ECH 확장을 보내면, 관찰자는 누가 진짜 ECH를 쓰는지 구별할 수 없다. 파이어폭스와 크롬은 2023년경부터 ECH를 지원하기 시작했고, ECH 초안은 2026년 RFC 9849로 발행되었다. 다만 ECH를 차단하는 국가도 있다. 러시아는 2024년 말 클라우드플레어의 ECH 연결을 차단한 것으로 보도되었다. 기술이 아무리 좋아도 "숨기는 사람들이 충분히 많아야" 효과가 있다는, 익명성 기술의 오래된 교훈이다.

== 하이브리드 PQ 키 교환: X25519MLKEM768

양자 컴퓨터가 나타나면 쇼어(Shor) 알고리즘이 ECDHE 를 깨뜨린다. 지금 TLS 트래픽을 녹화해 두었다가 나중에 해독하는 *지금 수집, 나중에 해독*(harvest now, decrypt later) 공격을 막으려면 키 교환은 *지금* 양자 내성을 가져야 한다. 반면 인증(서명)은 연결 시점에만 안전하면 되므로 덜 급하다. 이 비대칭 때문에 TLS 의 PQ 전환은 키 교환부터 시작되었다.

=== 조립 방법

하이브리드 그룹은 기존 TLS 1.3 구조를 하나도 바꾸지 않는다. 새로운 `NamedGroup` 코드 하나(X25519MLKEM768 은 0x11EC)를 정의하고, key_share 의 내용과 공유 비밀을 *이어 붙이기*로 정의할 뿐이다.

#figure(
  image("/figures/ch41/hybrid.svg", width: 96%),
  caption: [X25519MLKEM768 의 키 공유와 공유 비밀 구성. ML-KEM 부분이 앞에 온다.],
)

- 클라이언트 공유 = ML-KEM-768 캡슐화 키(1184바이트) $||$ X25519 공개키(32바이트)
- 서버 공유 = ML-KEM-768 암호문(1088바이트) $||$ X25519 공개키(32바이트)
- 공유 비밀 = ML-KEM 공유 비밀(32) $||$ X25519 공유 비밀(32), 이것이 Handshake Secret 의 IKM 으로 들어간다.

ML-KEM 은 KEM 이라서 "서버 공개키"가 없다. 대신 서버는 클라이언트의 캡슐화 키로 *캡슐화*한 암호문을 보낸다. ECDHE 처럼 양쪽이 대칭적이지 않다는 점만 다르다. 이어 붙인 IKM 이 안전한 이유는 키 스케줄 절의 정리에 있다. HKDF-Extract 는 입력의 *일부*만 비밀이어도 출력이 균등해 보이므로, ML-KEM 과 X25519 중 하나라도 버티면 Handshake Secret 은 안전하다. 그리고 두 공유가 모두 전사 해시에 들어가므로, 공격자가 한쪽 공유만 바꿔치기하는 공격도 Finished 에서 걸린다.

한 가지 미묘한 점은 순서다. 초기 실험 그룹 X25519Kyber768Draft00 은 X25519 를 앞에 두었으나, 표준 그룹은 FIPS 승인 알고리즘(ML-KEM)을 앞에 둔다. 이는 NIST SP 800-56C 가 승인된 비밀을 앞쪽에 두는 결합을 허용하기 때문이라고 초안은 설명한다. 이 그룹들을 정의한 IETF 문서 draft-ietf-tls-ecdhe-mlkem 은 X25519MLKEM768, SecP256r1MLKEM768, SecP384r1MLKEM1024 세 그룹을 정의하며, 2026년 RFC 10024로 발행되었다.

우리 crate 의 `hybrid.rs` 는 이 조립을 그대로 구현한다. `ml-kem` 크레이트(FIPS 203 구현)와 `x25519-dalek` 을 쓴다.

#code-file("/code/crates/ch41-tls13/src/hybrid.rs")

`server_respond` 에서 `was_contributory()` 검사에 주목하라. 공격자가 위수가 작은 점을 X25519 공개키로 보내면 공유 비밀이 0이 되는데, RFC 8446 7.4.2절은 이 경우 연결을 중단하라고 요구한다. 하이브리드에서도 마찬가지다. 또한 길이 검사가 엄격해야 한다. 하이브리드 공유의 길이가 맞지 않으면 즉시 `illegal_parameter` 경보로 끊는다.

=== 배치 현황 (2025–2026)

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*시점*], [*사건*],
    [2016], [구글이 크롬 카나리에서 NewHope 하이브리드 실험 (CECPQ1)],
    [2019], [구글·클라우드플레어의 CECPQ2 실험 (HRSS, SIKE)],
    [2022년 10월], [클라우드플레어가 사실상 모든 고객 도메인에 PQ 하이브리드 활성화 (당시 Kyber 초안)],
    [2023], [크롬이 데스크톱의 일부에서 X25519Kyber768 단계적 적용],
    [2024년 4월], [크롬 124 데스크톱 기본 활성화],
    [2024년 8월], [FIPS 203(ML-KEM) 발행. Go 표준 라이브러리 기본 활성화],
    [2024년 10–11월], [파이어폭스 132 데스크톱 기본 활성화(ML-KEM), 크롬 131 에서 Kyber 를 ML-KEM(X25519MLKEM768) 으로 전환],
    [2025년 4월], [OpenSSL 기본 활성화(3.5 계열)],
    [2025년 9월], [애플 iOS·iPadOS·macOS 26 에서 기본 활성화. 클라우드플레어로 오는 사람 트래픽의 과반이 PQ 보호],
    [2025년 말], [클라우드플레어 연말 결산 기준 사람 트래픽의 약 52% 가 PQ 보호],
    [2026], [draft-ietf-tls-ecdhe-mlkem 이 RFC 10024 로 발행],
  ),
  caption: [TLS 하이브리드 PQ 키 교환의 배치 연표(클라우드플레어 블로그·IETF 데이터트래커 기준).],
)

클라이언트 쪽은 빠르게 전환되었지만 서버 쪽은 느리다. 클라우드플레어의 2025년 측정에 따르면, 상위 10만 도메인 가운데 PQ 키 교환을 지원하는 비율은 2025년 9월 약 39%로 반년 전 28%에서 늘었고, 클라우드플레어가 뒤쪽 원본 서버(origin)로 연결할 때 PQ를 지원하는 원본은 3.7% 정도였다. 비용은 생각보다 작다. 하이브리드는 클라이언트→서버로 약 1.2KB, 서버→클라이언트로 약 1.1KB를 더하고, 크롬은 핸드셰이크가 약 4% 느려지는 것으로 측정했다.

더 큰 문제는 *골화*였다. ClientHello 가 1.2KB 이상 커지면서 TCP 패킷 하나에 들어가지 않게 되자, ClientHello 가 한 패킷이라고 가정한 일부 미들박스와 서버가 연결을 끊었다. 크롬 팀은 이 문제를 추적해 업체들에 수정을 요청해야 했다. 표준이 허용하는 일을 실제 인터넷이 허용하지 않는 경우가 여전히 많다는 증거다.

=== PQ 인증은 아직

키 교환과 달리 PQ *서명*(ML-DSA, SLH-DSA)의 TLS 적용은 더디다. ML-DSA-44 공개키는 1312바이트, 서명은 2420바이트로, 인증서 체인(보통 서명 5개 이상, 공개키 2개 이상)에 넣으면 핸드셰이크가 십수 KB로 불어난다. 이를 줄이려는 시도로 KEMTLS, 인증서 압축(RFC 8879), 중간 인증서 생략, 머클 트리 인증서(Merkle Tree Certificates) 같은 연구·초안이 진행 중이다. 40장의 PKI 논의와 이어지는 주제다.

== rustls 로 실제 연결 맺기

학습용 구현은 키 스케줄만 다뤘다. 실제 TLS 스택에는 상태 기계, 확장 파싱, 인증서 검증, 경보 처리, 버퍼 관리 등 훨씬 많은 것이 필요하다. Rust 생태계의 대표 TLS 구현 *rustls* 는 메모리 안전한 언어로 쓰였고, TLS 1.2 와 1.3 만 지원하며, 오래된 기능(재협상, 압축, RC4, CBC 정적 RSA 등)을 처음부터 구현하지 않았다. 0.23 버전부터 기본 암호 공급자(provider)는 AWS 의 `aws-lc-rs` 이며, `ring` 등 다른 공급자로 바꿀 수 있다.

`real.rs` 는 rcgen 으로 `localhost` 용 자체 서명 인증서를 만들고, 클라이언트와 서버를 소켓 없이 메모리 버퍼로 연결한다. rustls 는 I/O 를 직접 하지 않는 "상태 기계" 설계여서 이런 일이 쉽다. `write_tls` 로 내보낼 바이트를 꺼내고 `read_tls` + `process_new_packets` 로 받은 바이트를 넣으면 된다.

#code-file("/code/crates/ch41-tls13/src/real.rs")

```text
$ cargo test -q rustls -- --nocapture
TLSv1_3 TLS13_AES_256_GCM_SHA384 X25519MLKEM768
```

출력을 보면 세 가지를 알 수 있다. 첫째, 버전은 TLS 1.3이다. 둘째, 암호군은 AES-256-GCM 이다. 셋째, 아무 설정도 하지 않았는데 키 교환 그룹은 *X25519MLKEM768* 이다. 이 실습에 쓴 rustls 0.23.46 의 기본 공급자는 하이브리드 그룹을 첫 순위로 제안한다. 2026년의 TLS 라이브러리에서 PQ 키 교환은 더 이상 특별한 옵션이 아니라 기본값이다.

실전에서는 이 상태 기계를 직접 펌프하지 않고 `tokio-rustls`, `hyper-rustls`, `reqwest` 같은 상위 크레이트를 쓴다. 그러나 메모리 안 핸드셰이크는 단위 테스트, 퍼징, 프로토콜 동작 학습에 아주 유용하다.

== 공격과 함정

TLS 1.3은 프로토콜 수준의 알려진 공격 대부분을 설계로 막았다. 그렇다고 모든 위험이 사라진 것은 아니다.

#warning[
  *Selfie 공격 (2019)*: PSK를 양방향으로 공유하는 대칭 설정(예: 두 노드가 같은 외부 PSK 사용)에서, 공격자가 앨리스의 메시지를 앨리스 자신에게 되돌려 보내면 앨리스가 자신을 상대로 핸드셰이크를 완료하는 반사(reflection) 공격이 가능하다. 외부 PSK 는 역할(클라이언트/서버)과 상대방 식별자에 묶어서 써야 한다(RFC 9257, 9258 지침).
]

#warning[
  *다운그레이드는 여전히 클라이언트 몫*: TLS 1.3 은 버전 다운그레이드 표식을 정의하지만, 클라이언트가 "TLS 1.3 실패 시 TLS 1.2 로 재시도"하는 *응용 계층 폴백*을 구현하면 소용없다. 2014년 푸들이 바로 이 폴백을 이용했다. 폴백이 꼭 필요하면 TLS_FALLBACK_SCSV(RFC 7507)를 보내야 한다.
]

#warning[
  *인증서 검증 생략*: TLS 보안의 절반은 인증서 검증이다. "테스트용으로" 검증을 끈 코드(`danger_accept_invalid_certs`, Python 의 `verify=False`)가 실서비스에 남는 사고는 지금도 흔하다. 2012년 한 연구(Georgiev 외, "The Most Dangerous Code in the World")는 수많은 비브라우저 소프트웨어가 SSL 인증서를 제대로 검증하지 않음을 보였다. rustls 는 검증을 끄려면 `dangerous()` 라는 이름의 API를 거치게 만들어 이런 실수를 눈에 띄게 한다.
]

이 밖에 기억할 함정을 정리한다.

- *전사 해시 범위 착오*: Derive-Secret 마다 전사 범위가 다르다. 응용 비밀은 서버 Finished 까지, 재개 비밀은 클라이언트 Finished 까지다. RFC 8448 트레이스는 이런 착오를 즉시 드러낸다.
- *해시 길이 고정 실수*: `TLS_AES_256_GCM_SHA384` 에서는 모든 비밀이 48바이트다. SHA-256 을 하드코딩하면 이 암호군에서만 조용히 실패한다.
- *KeyUpdate 미구현*: 장시간 연결(데이터베이스 복제, VPN 유사 터널)은 AEAD 한도에 도달할 수 있다. 상대가 보낸 KeyUpdate 를 처리하지 못하는 구현은 연결이 끊긴다.
- *0-RTT 재전송*: 앞에서 본 대로, 응용이 멱등성을 보장해야 한다.
- *SNI 와 HTTP Host 불일치*: 앞단(TLS 종단)과 백엔드가 SNI와 Host 헤더를 따로 해석하면, 다른 도메인의 인증서로 맺은 연결로 남의 가상 호스트에 접근하는 도메인 프론팅(domain fronting) 류의 혼동이 생긴다.
- *구현 버그*: 프로토콜이 안전해도 파서와 상태 기계는 버그를 낳는다. 2015년 연구(Beurdouche 외, "A Messy State of the Union")는 여러 TLS 구현의 상태 기계가 메시지 순서 검사를 잘못해, 예컨대 ServerKeyExchange 를 건너뛰어도 받아들이는(SKIP-TLS) 문제를 찾아냈다. 메모리 안전한 언어, 퍼징, 형식 검증된 구현(HACL\*, miTLS, s2n-tls 의 증명)이 그래서 중요하다.

#table(
  columns: (auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*공격*], [*연도*], [*TLS 1.3 에서*],
  [BEAST], [2011], [CBC 제거로 불가],
  [CRIME / BREACH], [2012/2013], [TLS 압축 제거(BREACH 는 HTTP 압축이라 여전히 응용 문제)],
  [Lucky Thirteen], [2013], [MtE CBC 제거로 불가],
  [RC4 편향], [2013/2015], [RC4 제거],
  [Triple Handshake], [2014], [재협상 제거, 전사 기반 키 유도],
  [POODLE], [2014], [SSL 3.0 및 CBC 제거],
  [FREAK / Logjam], [2015], [수출 암호 제거, 이름 있는 그룹만, 전사 서명],
  [SLOTH], [2016], [MD5/SHA-1 서명 해시 제거],
  [DROWN / ROBOT], [2016/2017], [RSA 키 교환 제거],
  [Raccoon], [2020], [DH 비밀의 선행 0 제거 규칙 차이 해소(TLS 1.3 은 패딩된 고정 길이)],
)

== 요약

- TLS 1.3(RFC 8446)은 정적 RSA, CBC, 압축, 재협상, 약한 해시를 *제거*해 지난 10년의 공격 대부분을 구조적으로 막았다.
- 1-RTT 핸드셰이크에서 클라이언트는 키 공유를 추측해 미리 보내고, ServerHello 이후 모든 핸드셰이크 메시지는 암호화된다. 서버 인증은 전사 전체에 대한 CertificateVerify 서명이다.
- 키 스케줄은 HKDF 를 세 번 Extract(Early, Handshake, Master)하고, 라벨과 전사 해시로 구분된 Derive-Secret 으로 용도별 비밀을 뽑는다. RFC 8448 트레이스로 모든 단계를 검증할 수 있다.
- 레코드 논스는 IV 와 암묵적 순서 번호의 XOR 이며, 진짜 콘텐츠 유형은 암호문 안에 숨는다. KeyUpdate 는 한 방향 래칫으로 키를 바꾼다.
- PSK 재개와 0-RTT는 지연을 줄이지만, 조기 데이터는 재전송될 수 있으므로 멱등 요청에만 써야 한다.
- ECH 는 HPKE 로 ClientHelloInner 를 암호화해 SNI 를 숨기며, 2026년 RFC 9849로 표준화되었다.
- X25519MLKEM768 은 ML-KEM-768 과 X25519 의 공유를 이어 붙인 하이브리드 그룹으로, 2025년 말 주요 브라우저·OS·라이브러리의 기본값이 되었고, rustls 0.23 도 기본으로 협상한다.

#exercises(
  [`TLS_AES_256_GCM_SHA384` 암호군을 지원하도록 `schedule.rs` 를 해시 함수에 대해 제네릭하게 바꿔라. 비밀 길이와 "빈 해시"가 어떻게 달라지는가?],
  [RFC 8448 3절에서 클라이언트 Finished 값(`a8ec436d...`)을 계산하는 테스트를 추가하라. 전사의 범위는 어디까지인가?],
  [`res master` 와 `resumption` 라벨을 이용해 RFC 8448 의 재개 PSK `4ecd0eb6...` 을 재현하라. 필요한 전사 해시는 트레이스에 `209145a9...` 로 주어져 있다.],
  [레코드 순서 번호를 전송하지 않는 설계가 TCP 위에서는 잘 작동하지만 UDP 위의 DTLS 1.3 이나 QUIC 에서는 왜 그대로 쓸 수 없는지 설명하고, 두 프로토콜이 어떻게 해결했는지 조사하라.],
  [0-RTT 데이터로 `POST /transfer` 가 처리되는 서버에서, 공격자가 할 수 있는 일을 단계별로 기술하라. 단일 사용 티켓만으로 막을 수 없는 경우는 무엇인가(분산 서버를 고려하라)?],
  [하이브리드 공유 비밀을 $K_"PQ" || K_"EC"$ 대신 $K_"PQ" xor K_"EC"$ 로 정의하면 어떤 문제가 생길 수 있는가? 한쪽 공유를 공격자가 고를 수 있는 상황을 생각하라.],
  [`real.rs` 의 클라이언트 설정에서 키 교환 그룹을 X25519 하나로 제한하고, 협상 결과가 바뀌는지 확인하라. (힌트: 공급자의 `kx_groups` 를 바꾼 `CryptoProvider` 로 `builder_with_provider` 를 호출한다.)],
  [CertificateVerify 서명 입력 앞에 64바이트 공백과 문맥 문자열을 넣는 이유를, 서명을 다른 프로토콜이나 다른 역할(클라이언트/서버)에 재사용하는 공격으로 설명하라.],
  [ECH 를 쓰더라도 관찰자가 여전히 알 수 있는 정보(IP 주소, 트래픽 패턴, DNS 등)를 나열하고, 각각을 줄이는 방법을 제시하라.],
)

=== 더 읽을거리

- E. Rescorla, _RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3_, 2018.
- M. Thomson, _RFC 8448: Example Handshake Traces for TLS 1.3_, 2019.
- H. Krawczyk, P. Eronen, _RFC 5869: HMAC-based Extract-and-Expand Key Derivation Function (HKDF)_, 2010.
- E. Rescorla, K. Oku, N. Sullivan, C. A. Wood, _RFC 9849: TLS Encrypted Client Hello_, 2026.
- R. Barnes 외, _RFC 9180: Hybrid Public Key Encryption_, 2022.
- K. Kwiatkowski, P. Kampanakis, B. Westerbaan, D. Stebila, "Post-quantum hybrid ECDHE-MLKEM Key Agreement for TLSv1.3" (draft-ietf-tls-ecdhe-mlkem, RFC 10024).
- B. Dowling, M. Fischlin, F. Günther, D. Stebila, "A Cryptographic Analysis of the TLS 1.3 Handshake Protocol", _Journal of Cryptology_, 2021.
- C. Cremers, M. Horvat, J. Hoyland, S. Scott, T. van der Merwe, "A Comprehensive Symbolic Analysis of TLS 1.3", ACM CCS 2017.
- M. Thomson, M. Nottingham, W. Tarreau, _RFC 8470: Using Early Data in HTTP_, 2018.
- Cloudflare 블로그, "State of the post-quantum Internet in 2025", 2025.
- rustls 문서: https://docs.rs/rustls
