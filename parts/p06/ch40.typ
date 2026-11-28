#import "/theme/template.typ": *

= PKI와 X.509

#objectives(
  [공개키 기반 구조(PKI)가 해결하는 문제, 즉 "이 공개키가 정말 그 사람의 것인가"를 설명한다.],
  [X.509 v3 인증서의 구조(ASN.1/DER, TBSCertificate, 확장)를 필드 단위로 읽는다.],
  [RFC 5280의 인증 경로 검증 절차(이름 연결, 서명, 기간, 기본 제약, 키 용도, 이름 제약)를 이해하고 Rust로 구현한다.],
  [`rcgen`으로 루트·중간·말단 인증서를 발급하고 `x509-parser`로 파싱·검증한다.],
  [폐지 메커니즘(CRL, OCSP, 스테이플링, CRLite)의 장단점과 OCSP가 사라지는 이유를 안다.],
  [인증서 투명성(CT)과 ACME 자동 발급, 그리고 2026년 200일·2029년 47일로 가는 유효기간 단축의 배경을 이해한다.],
)

#history[
  2011년 여름, 네덜란드의 인증 기관(CA) 디지노타(DigiNotar)가 해킹당했다. 침입자는 `*.google.com`을 포함해 500장이 넘는 위조 인증서를 발급했고, 그중 구글 인증서는 이란에서 약 30만 명의 지메일 사용자를 대상으로 한 중간자 공격에 쓰였다. 발각의 계기는 구글 크롬이었다. 크롬은 구글 도메인에 대해 어떤 공개키가 정상인지 미리 *고정*(pinning)해 두었기에, 위조 인증서를 받은 이란 사용자의 브라우저가 경고를 띄웠고 한 사용자가 이를 포럼에 올렸다. 몇 주 뒤 모든 주요 브라우저가 디지노타의 루트를 제거했고, 네덜란드 정부 전자정부 인증서의 상당수가 그 루트 아래 있었기에 국가적 혼란이 이어졌다. 회사는 그해 9월 파산했다. 디지노타 사건은 PKI의 근본 약점, 즉 *수백 개의 CA 중 하나만 뚫려도 모든 도메인이 위험하다*는 사실을 드러냈고, 그 해답으로 구글이 제안한 것이 인증서 투명성(Certificate Transparency)이다.
]

== 공개키의 진위 문제

30장 이후 우리는 공개키 암호와 서명을 배웠다. 앨리스가 밥의 공개키를 알면 밥에게만 읽히는 메시지를 보낼 수 있고, 밥의 서명을 검증할 수 있다. 그런데 앨리스는 *그 공개키가 정말 밥의 것인지* 어떻게 아는가? 공격자 맬러리가 네트워크 중간에서 밥의 공개키 대신 자기 공개키를 건네면, 앨리스는 맬러리에게 비밀을 보내고 맬러리의 서명을 밥의 것으로 믿는다. 33장의 디피–헬만 키 교환이 인증 없이는 중간자 공격에 무력하다는 것도 같은 문제다.

해결 방법은 세 가지 계열이 있다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*방식*], [*원리*], [*예*],
    [대역 외 확인], [다른 채널로 공개키 지문을 직접 비교], [시그널 안전 번호, SSH 첫 접속 시 지문 확인],
    [최초 사용 시 신뢰(TOFU)], [처음 본 키를 기억하고 이후 바뀌면 경고], [SSH `known_hosts`],
    [신뢰의 웹], [아는 사람들이 서로의 키에 서명해 그물망을 이룸], [PGP],
    [계층적 PKI], [소수의 신뢰받는 CA가 "이 키는 이 이름의 것"이라고 서명], [웹 TLS, 코드 서명, 전자정부, S/MIME],
  ),
  caption: [공개키 진위 확인 방식],
)

웹처럼 수십억 명이 처음 보는 수억 개의 서버에 접속하는 환경에서는 대역 외 확인이나 신뢰의 웹이 확장되지 않는다. 그래서 웹은 *계층적 PKI*를 택했다. 브라우저와 운영체제는 수십 개 조직이 운영하는 약 150개 내외의 루트 인증서를 미리 내장하고, 그 루트가 직접 또는 중간 CA를 통해 서명한 인증서를 신뢰한다.

#definition("공개키 기반 구조(PKI)")[
  공개키와 그 소유자의 신원(이름)을 묶는 *인증서*를 발급·배포·검증·폐지하는 정책, 절차, 역할, 소프트웨어의 총체다. 핵심 역할은 다음과 같다.
  - *인증 기관(CA)*: 신원을 확인하고 인증서에 서명한다.
  - *등록 기관(RA)*: CA를 대신해 신원 확인을 수행한다(선택).
  - *신뢰 당사자(relying party)*: 인증서를 받아 검증하고 신뢰 여부를 결정한다(브라우저 등).
  - *신뢰 앵커(trust anchor)*: 신뢰 당사자가 검증 없이 믿는 출발점. 보통 자기 서명 루트 인증서.
  - *루트 프로그램*: 브라우저·OS 업체가 어떤 CA를 신뢰 앵커로 넣을지 결정하는 정책(크롬 루트 프로그램, 모질라 NSS, 애플, 마이크로소프트).
]

== X.509 인증서의 구조

X.509는 1988년 ITU-T가 X.500 디렉터리 체계의 일부로 정의한 인증서 형식이다. 원래는 전 세계 단일 디렉터리 트리의 "이름"에 공개키를 묶으려 했으나, 그 디렉터리는 끝내 만들어지지 않았고 인증서 형식만 살아남았다. 1996년 v3에서 *확장*(extension)이 도입되면서 인터넷에 맞게 진화했고, IETF의 RFC 5280(2008)이 인터넷용 프로파일을 정의한다.

=== ASN.1과 DER

X.509 인증서는 *ASN.1*(Abstract Syntax Notation One)로 구조를 정의하고 *DER*(Distinguished Encoding Rules)로 바이트열로 인코딩한다. DER은 모든 값을 *태그–길이–값*(TLV) 형태로 쓰며, 같은 값은 반드시 한 가지 방식으로만 인코딩되도록 규칙이 엄격하다(서명 대상이므로 결정적이어야 한다). 우리가 흔히 보는 `-----BEGIN CERTIFICATE-----` 텍스트는 DER을 Base64로 감싼 *PEM* 형식이다.

```text
Certificate ::= SEQUENCE {
    tbsCertificate       TBSCertificate,
    signatureAlgorithm   AlgorithmIdentifier,
    signatureValue       BIT STRING }

TBSCertificate ::= SEQUENCE {
    version         [0] EXPLICIT Version DEFAULT v1,
    serialNumber        CertificateSerialNumber,
    signature           AlgorithmIdentifier,
    issuer              Name,
    validity            Validity,
    subject             Name,
    subjectPublicKeyInfo SubjectPublicKeyInfo,
    issuerUniqueID  [1] IMPLICIT UniqueIdentifier OPTIONAL,
    subjectUniqueID [2] IMPLICIT UniqueIdentifier OPTIONAL,
    extensions      [3] EXPLICIT Extensions OPTIONAL }
```

서명은 `tbsCertificate`("서명될 인증서", to-be-signed)의 DER 바이트에 대해 계산한다. 즉 인증서 = (내용, 서명 알고리즘, 내용에 대한 발급자의 서명)이다.

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*필드*], [*의미와 주의점*],
    [version], [v3(값 2). 확장을 쓰려면 v3여야 한다],
    [serialNumber], [발급자 안에서 유일한 양의 정수. CA/B 포럼 규정상 최소 64비트의 CSPRNG 출력을 포함해야 한다(2008년 MD5 충돌 공격의 교훈)],
    [signature], [서명 알고리즘 OID. 바깥의 `signatureAlgorithm`과 같아야 한다],
    [issuer / subject], [X.500 구별 이름(DN): `C=KR, O=..., CN=...`. 웹에서 CN의 호스트 이름은 더 이상 쓰이지 않고 SAN이 쓰인다],
    [validity], [`notBefore`, `notAfter`. 2049년까지는 UTCTime, 2050년부터는 GeneralizedTime],
    [subjectPublicKeyInfo], [알고리즘 OID + 공개키 비트열. RSA, ECDSA P-256/P-384, Ed25519, 그리고 곧 ML-DSA],
    [extensions], [각 확장은 (OID, critical 플래그, 값). 모르는 critical 확장이 있으면 검증자는 거부해야 한다],
  ),
  caption: [TBSCertificate 의 필드],
)

=== 주요 확장

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*확장*], [*용도*],
    [basicConstraints], [`cA` 불리언과 `pathLenConstraint`. CA 인증서인지, 그 아래 중간 CA를 몇 단계까지 둘 수 있는지],
    [keyUsage], [`digitalSignature`, `keyEncipherment`, `keyCertSign`, `cRLSign` 등 키의 암호학적 용도],
    [extendedKeyUsage (EKU)], [`serverAuth`, `clientAuth`, `codeSigning`, `emailProtection` 등 응용 용도],
    [subjectAltName (SAN)], [`dNSName`, `iPAddress`, `rfc822Name`, `URI`. 웹 서버 이름 확인의 유일한 기준],
    [nameConstraints], [CA가 발급할 수 있는 이름 공간 제한(예: `.example.kr`만)],
    [authorityKeyIdentifier / subjectKeyIdentifier], [발급자 키와 주체 키의 식별자. 같은 이름의 CA가 여러 키를 가질 때 경로 구성을 돕는다],
    [authorityInfoAccess (AIA)], [발급자 인증서 URL(caIssuers)과 OCSP 응답자 URL],
    [cRLDistributionPoints], [CRL을 받을 URL],
    [certificatePolicies], [발급 정책 OID. DV(도메인 검증), OV(조직), EV(확장 검증) 구분],
    [SCT 목록], [인증서 투명성 로그의 서명된 포함 약속(OID 1.3.6.1.4.1.11129.2.4.2)],
  ),
  caption: [웹 PKI에서 중요한 X.509 v3 확장],
)

#warning[
  *CN과 SAN.* 과거에는 주체 DN의 CN(Common Name)에 호스트 이름을 넣었지만, RFC 6125와 CA/B 기본 요건은 SAN을 기준으로 한다. 크롬은 2017년(크롬 58)부터 SAN이 없는 인증서의 CN을 무시한다. 사설 PKI를 만들 때 SAN을 빠뜨려 "브라우저만 인증서를 거부한다"는 문제를 겪는 경우가 흔하다.
]

== 인증서 체인과 경로 검증

루트 CA의 개인키는 극도로 귀중하므로 오프라인 HSM에 보관하고, 일상적인 발급은 루트가 서명한 *중간 CA*(intermediate, issuing CA)가 한다. 그러면 루트 키는 몇 년에 한 번, 중간 CA 인증서에 서명할 때만 꺼낸다. 서버는 TLS 핸드셰이크에서 자신의 말단 인증서와 중간 CA 인증서를 함께 보내고, 클라이언트는 자기 루트 저장소의 루트까지 사슬을 잇는다.

#figure(
  image("/figures/ch40/chain.svg", width: 95%),
  caption: [인증서 체인. 각 인증서의 서명은 바로 위 인증서의 공개키로 검증되고, 맨 위의 루트는 신뢰 저장소에 있어야 한다.],
)

=== RFC 5280 경로 검증 알고리즘

RFC 5280 6장은 신뢰 앵커에서 말단까지 길이 $n$ 의 경로 $c_1, dots, c_n$ ($c_1$ 은 앵커가 서명한 인증서, $c_n$ 은 말단)을 받아 상태 변수를 갱신하며 검사하는 알고리즘을 정의한다. 핵심만 뽑으면 다음과 같다.

+ *서명*: $c_i$ 의 서명이 $c_(i-1)$ (또는 앵커)의 공개키로 검증된다.
+ *기간*: 검증 시각이 $c_i$ 의 `notBefore`와 `notAfter` 사이에 있다.
+ *이름 연결*: $c_i$ 의 issuer가 $c_(i-1)$ 의 subject와 같다.
+ *폐지*: $c_i$ 가 폐지되지 않았다(CRL, OCSP 등).
+ *CA 자격*: $c_1, dots, c_(n-1)$ 은 basicConstraints의 `cA = TRUE`이고 keyUsage에 `keyCertSign`이 있다.
+ *경로 길이*: 남은 경로 길이 카운터가 0 아래로 내려가지 않는다. 중간 CA의 `pathLenConstraint`는 *그 아래에 올 수 있는 (자기 발급이 아닌) 중간 CA의 최대 개수*다.
+ *이름 제약·정책*: nameConstraints가 있으면 하위 인증서의 이름이 허용 범위 안이어야 하고, 정책 제약을 처리한다.
+ *critical 확장*: 처리할 수 없는 critical 확장이 있으면 실패한다.
+ *말단 확인*(응용 계층, RFC 6125/9525): SAN의 dNSName이 접속한 호스트 이름과 일치하고, EKU에 `serverAuth`가 있다.

현실의 검증은 여기서 끝나지 않는다. 서버가 보낸 인증서들의 순서가 틀리거나, 중간 CA를 빠뜨리거나, 같은 이름의 중간 CA가 여러 루트와 *교차 서명*(cross-sign)되어 있어 경로가 여러 개일 수 있다. 그래서 실제 라이브러리는 후보들을 그래프로 보고 유효한 경로 하나를 찾는 *경로 구성*(path building)을 먼저 한다. 2020년 5월 섹티고(Sectigo)의 오래된 교차 서명 루트(AddTrust External CA Root)가 만료되었을 때, 경로 구성이 단순한 일부 OpenSSL 1.0 계열 클라이언트들이 다른 유효 경로가 있음에도 만료된 경로를 고집해 대규모 접속 장애가 났다. 2021년 9월 렛츠인크립트의 DST Root CA X3 만료 때도 비슷한 일이 반복되었다.

=== 이름 비교의 함정

이름 비교는 생각보다 어렵다. DN은 속성의 순서, 문자열 인코딩(PrintableString과 UTF8String), 대소문자 처리 규칙이 있고, 호스트 이름은 와일드카드(`*.example.com`은 `a.example.com`과 일치하지만 `a.b.example.com`이나 `example.com`과는 일치하지 않는다)와 국제화 도메인(퓨니코드 `xn--`)을 고려해야 한다. 2009년 목시 말린스파이크(Moxie Marlinspike)는 `www.paypal.com\0.attacker.com`처럼 CN 안에 *널 바이트*를 넣은 인증서를 정상 발급받았다. CA는 끝부분 `attacker.com`의 소유를 확인했지만, C 문자열로 비교하던 많은 클라이언트는 널 바이트에서 문자열이 끝난다고 보고 `www.paypal.com`으로 인식했다.

== Rust 실습: 인증서 발급과 체인 검증

이 장의 crate `ch40-pki`는 두 부분으로 이뤄진다.

- `issue.rs`: `rcgen`으로 루트 CA, 중간 CA, 말단 인증서를 만든다. 키는 기본값인 ECDSA P-256이다.
- `verify.rs`: `x509-parser`로 DER을 파싱하고 RFC 5280의 핵심 검사를 직접 구현한다.

실전에서는 경로 검증을 직접 구현하지 않는다. `rustls`가 쓰는 `rustls-webpki`(webpki), 또는 플랫폼 검증기(`rustls-platform-verifier`)를 쓴다. 여기서의 구현은 각 검사가 *왜* 필요한지 실패하는 테스트로 확인하기 위한 학습용이다.

#lab("rcgen으로 3단계 PKI 만들기")[
  루트는 `pathLen = 1`(아래에 중간 CA 하나까지), 중간 CA는 `pathLen = 0`(아래에 말단만)으로 둔다. 말단 인증서에는 SAN `DNS:shop.example`, EKU `serverAuth`, 그리고 2026년 3월 15일 이후의 최대치인 200일 이내의 유효기간을 준다.
]

#code-file("/code/crates/ch40-pki/src/issue.rs")

`rcgen` 0.13의 API에서 `self_signed`는 자기 서명 인증서를, `signed_by(&키, &발급자_인증서, &발급자_키)`는 발급자가 서명한 인증서를 만든다. 발급자 인증서를 받는 이유는 issuer 이름과 authorityKeyIdentifier를 채우기 위해서다. `not_before`를 하루(말단은 한 시간) 앞당긴 것은 관례다. 클라이언트의 시계가 조금 늦어도 "아직 유효하지 않음" 오류가 나지 않게 한다.

#lab("x509-parser로 경로 검증하기")[
  체인은 말단부터 루트 순서의 DER 목록으로 받는다. `x509-parser`의 `verify` 기능은 `verify_signature`로 서명을 검증한다(내부적으로 `ring`을 쓴다).
]

#code-file("/code/crates/ch40-pki/src/verify.rs")

`pathLen` 검사를 살펴보자. 체인 인덱스 $i$ 의 인증서를 발급한 것은 $i + 1$ 이다. 발급자 $i + 1$ 의 아래에 있는 CA의 개수는 인덱스 $1, dots, i$ 의 $i$ 개(말단 0번은 CA가 아니므로 제외)다. 이 수가 발급자의 `pathLenConstraint`를 넘으면 실패한다. 실제 RFC 5280은 자기 발급 인증서를 세지 않는 등 세부가 더 있다.

=== 테스트: 일부러 실패시키기

#code-file("/code/crates/ch40-pki/src/tests.rs")

#figure(
  table(
    columns: (auto, 1fr, auto),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*테스트*], [*상황*], [*기대 결과*],
    [`good_chain`], [정상 3단계 체인, 올바른 호스트 / 다른 호스트], [`Ok` / `Hostname`],
    [`untrusted_root`], [체인 자체는 올바르나 루트가 신뢰 저장소에 없음], [`UntrustedRoot`],
    [`leaf_cannot_issue`], [말단 인증서의 키로 다른 인증서를 서명(2002년 IE basicConstraints 버그의 재현)], [`NotCa(1)`],
    [`wrong_issuer_signature`], [이름은 같지만 키가 다른 "가짜" 중간 CA가 서명], [`BadSignature(0)`],
    [`expired_leaf`], [10일짜리 인증서를 30일 뒤 시각으로 검증], [`Expired(0)`],
    [`pathlen_violation`], [`pathLen = 0`인 중간 CA가 다시 중간 CA를 발급], [`PathLen(2)`],
    [`inspect_fields`], [버전, 발급자 DN 문자열, 남은 유효기간 ≤ 200일], [통과],
  ),
  caption: [`ch40-pki` 테스트 목록],
)

```text
$ ./scripts/ctest.sh ch40-pki
running 7 tests
.......
test result: ok. 7 passed; 0 failed; 0 ignored
```

`leaf_cannot_issue`는 역사적 버그의 재현이다. 2002년 목시 말린스파이크는 인터넷 익스플로러와 여러 클라이언트가 중간 인증서의 basicConstraints를 확인하지 않는다는 것을 공개했다. 누구나 정상 발급받은 말단 인증서의 키로 `www.bank.com` 인증서를 "발급"하면 브라우저가 믿었다. 우리 검증기에서 `basic_constraints` 검사를 지우면 이 테스트가 실패하는 것을 확인해 보라.

`wrong_issuer_signature`는 이름 연결만으로는 부족하다는 것을 보인다. issuer 이름은 누구나 쓸 수 있는 문자열에 불과하다. 신뢰를 실제로 잇는 것은 *서명*뿐이다.

== 폐지

인증서는 유효기간 동안 유효하다고 *주장*한다. 그런데 그 전에 개인키가 유출되거나(하트블리드 이후 수십만 장), CA가 잘못 발급했거나, 도메인 소유자가 바뀌면 인증서를 무효로 해야 한다. 이것이 폐지(revocation)이며, PKI에서 가장 오래 해결되지 않은 문제다.

=== CRL

*인증서 폐지 목록*(CRL)은 CA가 주기적으로 서명해 게시하는 "폐지된 일련번호와 폐지 시각"의 목록이다. 클라이언트는 인증서의 cRLDistributionPoints URL에서 CRL을 받아 확인한다. 단순하지만 목록이 커질 수 있고(하트블리드 직후 일부 CA의 CRL은 수 MB가 되었다), 클라이언트가 접속할 때마다 내려받기에는 무겁다.

=== OCSP와 스테이플링

*온라인 인증서 상태 프로토콜*(OCSP, RFC 6960)은 클라이언트가 CA의 응답자에게 "일련번호 X는 유효한가?"를 묻고 서명된 응답(good/revoked/unknown)을 받는 방식이다. 가볍지만 세 가지 문제가 있다.

- *프라이버시*: CA가 누가 어떤 사이트에 접속하는지 실시간으로 안다.
- *성능과 가용성*: 접속마다 추가 왕복이 생기고, 응답자가 다운되면 문제가 된다.
- *소프트 실패*: 그래서 대부분의 브라우저는 응답을 못 받으면 *그냥 통과*시켰다. 중간자 공격자는 OCSP 요청만 막으면 되므로, 폐지 확인이 공격자 앞에서 무력했다. 애덤 랭글리(Adam Langley)는 이를 "안전띠가 충돌 때만 끊어지는" 것에 비유했다.

*OCSP 스테이플링*(RFC 6066 상태 요청 확장)은 서버가 자기 인증서의 OCSP 응답을 미리 받아 핸드셰이크에 *붙여* 보낸다. 프라이버시와 성능 문제는 풀리지만, 서버가 스테이플을 안 보내면 여전히 소프트 실패다. 인증서에 "반드시 스테이플을 보낸다"고 선언하는 *OCSP Must-Staple* 확장(RFC 7633)이 있었으나 널리 쓰이지 않았다.

=== OCSP의 퇴장과 CRL의 귀환

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*시기*], [*변화*],
    [2012], [크롬이 온라인 폐지 확인을 기본적으로 끄고, 브라우저가 내려받는 축약 목록 CRLSets로 전환],
    [2020–], [모질라가 전체 폐지 정보를 블룸 필터 계열 자료구조로 압축해 배포하는 CRLite 개발·도입],
    [2023], [CA/B 포럼이 CRL 게시를 의무로, OCSP를 선택 사항으로 바꾸는 규정 채택(SC-063)],
    [2024.12], [렛츠인크립트가 프라이버시와 운영 부담을 이유로 OCSP 종료 계획 발표],
    [2025.5], [렛츠인크립트가 새 인증서에서 OCSP URL을 빼고 CRL URL만 포함],
    [2025.8.6], [렛츠인크립트 OCSP 응답자 서비스 종료],
  ),
  caption: [웹 PKI 폐지 메커니즘의 변화],
)

방향은 분명하다. 클라이언트가 접속할 때마다 묻는 대신, 브라우저 업체가 *모든 CA의 CRL을 모아 압축해 미리 배포*하고(CRLite, CRLSets), 근본적으로는 인증서 유효기간 자체를 짧게 만들어 폐지가 필요한 시간 창을 줄인다. 렛츠인크립트가 도입한 *6일짜리 단기 인증서*는 OCSP·CRL URL이 아예 없다. 폐지가 필요할 정도의 사고가 나도 며칠 안에 저절로 만료되기 때문이다.

== 인증서 투명성(CT)

디지노타 사건 이후 구글의 벤 로리(Ben Laurie)와 애덤 랭글리는 질문을 바꾸었다. CA가 잘못 발급하는 것을 *막을* 수 없다면, 적어도 *숨길 수 없게* 만들자. 모든 인증서를 공개된 *추가 전용 로그*(append-only log)에 기록하게 하면, 도메인 소유자는 자기 도메인에 대해 발급된 모든 인증서를 감시할 수 있다. 이것이 RFC 6962(2013)의 인증서 투명성이다.

=== 머클 트리 로그

CT 로그는 인증서들을 잎으로 하는 *머클 트리*(78장에서 투명성 로그 일반으로 다시 다룬다)를 유지하고, 주기적으로 루트 해시에 서명한 *서명된 트리 머리*(STH)를 공개한다. 두 가지 증명을 효율적으로 제공한다.

- *포함 증명*(inclusion proof): 특정 인증서가 트리에 들어 있다는 것을 $O(log n)$ 개 해시로 증명.
- *일관성 증명*(consistency proof): 크기 $m$ 의 옛 트리가 크기 $n$ 의 새 트리의 접두사라는 것(로그가 과거를 고치지 않았다는 것)을 $O(log n)$ 개 해시로 증명.

#lab("손 계산: 잎 4개 트리의 포함 증명")[
  인증서 $c_0, c_1, c_2, c_3$ 의 잎 해시를 $h_i = H(0"x00" || c_i)$, 내부 노드를 $H(0"x01" || L || R)$ 로 정의하면 $h_(01) = H(0"x01" || h_0 || h_1)$, $h_(23) = H(0"x01" || h_2 || h_3)$, 루트 $T = H(0"x01" || h_(01) || h_(23))$ 이다. $c_2$ 의 포함 증명은 형제 해시 두 개 $(h_3, h_(01))$ 뿐이다. 검증자는 $h_2$ 를 계산하고 $h_3$ 을 *오른쪽*에 붙여 $h_(23)$ 을, 다시 $h_(01)$ 을 *왼쪽*에 붙여 $T$ 를 만든 뒤 STH의 루트와 비교한다. 잎이 $n$ 개면 증명은 $ceil(log_2 n)$ 개 해시다. 수십억 장이 든 로그도 약 32개 해시(약 1KB)면 된다. 잎과 내부 노드에 다른 접두 바이트를 쓰는 것은, 내부 노드 값을 잎으로 위장하는 *2차 역상* 공격을 막기 위해서다.
]

로그 운영자가 부정을 저지르면(어떤 인증서를 특정 사용자에게만 숨기는 *분할 보기* 공격 등) 감시자(monitor)와 감사자(auditor)가 STH들을 비교해 들킨다.

=== SCT와 브라우저 정책

CA는 인증서를 발급하기 전에 *사전 인증서*(precertificate, 특수한 poison 확장을 넣어 실제로는 쓸 수 없는 인증서)를 여러 로그에 제출하고, 각 로그로부터 "최대 병합 지연(보통 24시간) 안에 기록하겠다"는 *서명된 인증서 타임스탬프*(SCT)를 받는다. 그 SCT들을 최종 인증서의 확장에 넣어 서명한다. 크롬(2018년 4월 이후 발급분)과 사파리는 SCT가 정해진 개수 이상 없는 공개 인증서를 거부한다.

#figure(
  image("/figures/ch40/acme-ct.svg", width: 98%),
  caption: [ACME를 이용한 자동 발급과 CT 로그 제출의 메시지 흐름],
)

CT는 실제로 효과를 냈다. 2015년 시만텍(Symantec)이 내부 테스트를 이유로 구글 도메인 인증서를 무단 발급한 사실이 CT를 통해 드러났고, 이후 조사에서 누적된 문제가 밝혀져 크롬과 모질라는 2018년까지 시만텍 계열 루트에 대한 신뢰를 단계적으로 철회했다. 오늘날에는 crt.sh 같은 검색 서비스로 누구나 도메인별 발급 이력을 볼 수 있다. 부작용도 있다. 내부용 호스트 이름(`staging-db.example.com`)이 공개 로그에 노출되므로 정찰 도구로 쓰인다.

로그 자체도 진화하고 있다. 원래의 RFC 6962 로그는 운영 부담이 커서, 2024년 이후 정적 파일로 트리 타일을 제공하는 *Static CT API*(Sunlight 등) 방식의 로그가 도입되고 있다.

== ACME: 발급의 자동화

2015년 말 서비스를 시작한 렛츠인크립트(Let's Encrypt, 비영리 ISRG 운영)는 웹 PKI를 바꿔 놓았다. 무료이고, *완전히 자동*이며, 유효기간이 90일이다. 그 자동화 프로토콜이 *ACME*(Automatic Certificate Management Environment, RFC 8555, 2019)다. 오늘날 공개 웹 인증서의 대부분이 ACME로 발급된다.

=== 도메인 검증 챌린지

ACME의 핵심은 "신청자가 정말 이 도메인을 통제하는가"를 기계적으로 확인하는 *챌린지*다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*챌린지*], [*방법*], [*특징*],
    [`http-01`], [`http://도메인/.well-known/acme-challenge/토큰`에 키 인가 문자열을 게시], [가장 쉬움. 80번 포트 필요, 와일드카드 불가],
    [`dns-01`], [`_acme-challenge.도메인` TXT 레코드에 값 게시], [와일드카드 가능. DNS API 자격 증명 필요],
    [`tls-alpn-01`], [443번 포트에서 ALPN `acme-tls/1`로 특수 인증서 제시], [TLS 종단 장치에서 처리],
  ),
  caption: [ACME 도메인 검증 방식],
)

키 인가 문자열은 토큰과 *ACME 계정 키의 지문*을 이은 것이다. 따라서 공격자가 토큰을 엿보더라도 자기 계정으로는 쓸 수 없다. ACME의 모든 요청은 계정 키로 서명한 JWS(JSON 웹 서명)이며, 재전송을 막기 위해 서버가 준 일회용 논스를 포함한다.

=== BGP 하이재킹과 다중 관점 검증

도메인 검증의 약점은 *CA가 보는 네트워크*가 공격받을 수 있다는 것이다. 2018년 연구는 BGP 경로 하이재킹으로 CA의 검증 트래픽만 공격자 서버로 끌어와 남의 도메인 인증서를 발급받을 수 있음을 보였다. 실제로 2018년 아마존 Route 53 DNS를 노린 BGP 하이재킹으로 암호화폐 사이트의 사용자들이 피해를 입었다. 대응으로 렛츠인크립트는 2020년부터 여러 지역의 서로 다른 네트워크에서 동시에 검증하는 *다중 관점 도메인 검증*(MPIC)을 해 왔고, CA/B 포럼은 2025년부터 이를 모든 공개 CA의 의무로 단계적으로 도입했다.

== 유효기간 단축: 398일에서 47일로

인증서 유효기간은 계속 짧아져 왔다. 짧을수록 키 유출이나 잘못된 발급의 피해 기간이 줄고, 폐지에 덜 의존하게 되며, 알고리즘 교체(SHA-1에서 SHA-256으로, 그리고 다가오는 양자 내성 서명으로)를 더 빨리 할 수 있다. 무엇보다 *자동화를 강제*한다. 1년에 한 번 사람이 갱신하는 조직은 갱신 절차를 잊어버리지만, 몇 주마다 갱신해야 하면 자동화할 수밖에 없다.

#figure(
  image("/figures/ch40/validity.svg", width: 95%),
  caption: [공개 TLS 인증서 최대 유효기간의 변화. 2026년 3월 15일부터 SC-081 일정이 적용된다.],
)

2025년 4월, CA/B 포럼은 애플이 제안한 투표안 *SC-081v3*를 통과시켰다. 일정은 다음과 같다.

#figure(
  table(
    columns: (auto, auto, auto),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*발급 시점*], [*최대 유효기간*], [*도메인 검증 재사용 기간*],
    [2026년 3월 15일 이전], [398일], [398일],
    [2026년 3월 15일부터], [200일], [200일],
    [2027년 3월 15일부터], [100일], [100일],
    [2029년 3월 15일부터], [47일], [10일],
  ),
  caption: [CA/B 포럼 SC-081v3의 유효기간 단축 일정],
)

이 책이 쓰인 2026년 말 현재 새로 발급되는 공개 TLS 인증서는 최대 200일(관행적으로 여유를 두어 199일)이다. 47일이라는 숫자는 한 달(최대 31일)에 갱신 여유 절반 달(15일)과 하루를 더한 값이다. 도메인 검증 결과를 재사용할 수 있는 기간도 10일로 줄어드므로, 2029년 이후에는 사실상 인증서를 받을 때마다 도메인 통제를 새로 증명해야 한다. 렛츠인크립트는 이와 별도로 6일짜리 단기 인증서 프로파일과 IP 주소 인증서를 내놓았고, ACME의 *갱신 정보*(ARI, RFC 9773) 확장으로 CA가 클라이언트에게 "언제 갱신하라"고 알려 대량 폐지 사태에도 자동으로 대응할 수 있게 했다.

#warning[
  유효기간 단축은 *수동 관리 인증서*에 직격탄이다. 로드밸런서, 사내 어플라이언스, IoT 장비, 인증서를 앱에 고정(pinning)한 모바일 앱처럼 갱신이 자동화되지 않은 곳에서 장애가 늘 것이다. 2026년 3월 이전에 발급된 398일짜리 인증서는 만료까지 쓸 수 있으므로, 실제 영향은 2026년 하반기부터 본격적으로 나타난다. 인증서 목록(인벤토리)을 만들고 ACME나 CA의 자동화 API로 옮기는 것이 대응이다.
]

== 루트 프로그램과 CA 불신

브라우저 루트 프로그램은 PKI의 실질적 규제 기관이다. CA는 CA/B 포럼의 기본 요건(Baseline Requirements)과 각 루트 프로그램의 정책을 지키고 매년 WebTrust나 ETSI 감사를 받아야 하며, 사고가 나면 공개 버그 트래커에 사고 보고서를 써야 한다. 신뢰를 잃은 CA는 *불신*(distrust)된다.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*연도*], [*CA*], [*사유와 조치*],
    [2011], [디지노타], [침해, 위조 인증서 500여 장. 모든 브라우저가 즉시 제거, 파산],
    [2015–2016], [CNNIC, WoSign·StartCom], [무단 중간 CA 발급, 백데이팅 등. 단계적 불신],
    [2017–2018], [시만텍], [반복적 오발급과 감독 부실. 크롬·모질라가 단계적 불신, 사업은 디지서트로 매각],
    [2024], [엔트러스트(Entrust)], [수년간 누적된 규정 위반과 미흡한 사고 대응. 크롬이 2024년 11월 이후 발급분 불신 결정],
    [2025], [청화텔레콤(Chunghwa), 넷록(NetLock)], [크롬이 규정 준수 문제를 이유로 2025년 8월 이후 발급분 불신 발표],
  ),
  caption: [대표적인 CA 불신 사례],
)

크롬의 불신 방식은 흥미롭다. 루트를 바로 제거하면 이미 발급된 수많은 정상 인증서가 한꺼번에 깨지므로, *특정 날짜 이후에 발급된* 인증서(정확히는 SCT 타임스탬프 기준)만 거부한다. 기존 인증서는 만료까지 쓰다가 자연스럽게 다른 CA로 옮겨 가게 된다. 이것 역시 유효기간이 짧을수록 빨리 끝난다.

크롬 루트 프로그램은 또한 루트 저장소를 *용도별로 분리*하는 방향을 밝혔다. 서버 인증(serverAuth)용 루트 계층은 클라이언트 인증 등 다른 용도와 섞이지 않는 전용 계층이어야 한다는 것이다. 이에 따라 주요 CA들은 공개 TLS 인증서에서 `clientAuth` EKU를 빼는 일정을 공지했다.

== 공격과 함정

#warning[
  *검증을 끄는 코드.* `curl -k`, 파이썬 `verify=False`, Rust `reqwest`의 `danger_accept_invalid_certs(true)`, 자바의 "모든 인증서를 믿는 TrustManager". 2012년 「세상에서 가장 위험한 코드」 논문은 수많은 결제 SDK와 앱이 SSL 검증을 사실상 끄고 있음을 보였다. 테스트용으로 넣은 우회가 배포까지 따라간다. 사설 CA가 필요하면 그 루트를 명시적으로 신뢰 저장소에 추가한다.
]

#warning[
  *해시 충돌과 인증서 위조.* 2008년 소티로프(Sotirov), 스티븐스(Stevens) 등은 MD5 *선택 접두사 충돌*로 정상 말단 인증서와 같은 서명을 갖는 *가짜 중간 CA 인증서*를 만들었다. 2012년 플레임(Flame) 악성코드는 같은 기법으로 마이크로소프트 코드 서명 인증서를 위조해 윈도 업데이트로 위장했다. 일련번호에 64비트 이상의 무작위성을 요구하는 규정은 공격자가 서명 대상을 예측하지 못하게 하려는 것이다. SHA-1도 2017년 SHAttered, 2020년 선택 접두사 충돌로 같은 길을 걸었다.
]

#warning[
  *파서 버그.* ASN.1/DER 파서는 공격 표면이 넓다. 길이 필드 처리 실수로 인한 메모리 오류, BER과 DER의 차이를 이용한 서명 우회(2006년 블라이헨바허의 RSA 서명 위조는 PKCS\#1 v1.5 패딩 *검증* 파서의 허술함을 이용했다), 같은 인증서를 서로 다른 라이브러리가 다르게 해석하는 문제가 반복된다. 메모리 안전 언어의 파서(`x509-parser`, `rustls-webpki`)와 퍼징이 도움이 된다.
]

#warning[
  *인증서 고정(pinning)의 양날.* 디지노타를 잡아낸 것은 고정이었지만, 웹 사이트가 HTTP 헤더로 고정을 선언하는 HPKP는 잘못 설정하면 사이트를 영구히 접속 불가로 만드는 "자살 버튼"이 되어 크롬 67(2018)에서 폐기 예고되고 크롬 72(2019)에서 제거되었다. 모바일 앱의 고정도 유효기간 단축 시대에는 키 교체를 어렵게 하므로, 고정한다면 말단이 아닌 CA 공개키에, 예비 키와 함께 한다.
]

== 양자 내성 PKI를 향해

인증서의 서명은 대부분 RSA와 ECDSA다. 쇼어 알고리즘을 실행할 양자 컴퓨터가 나오면 이들은 모두 깨진다. 키 교환은 "지금 수집하고 나중에 해독"하는 위협 때문에 이미 X25519MLKEM768 하이브리드로 옮겨 가고 있지만(크롬은 2024년부터 기본 적용했고 다른 주요 브라우저도 뒤따랐다), 인증은 실시간 위조가 필요하므로 상대적으로 시간 여유가 있다. 대신 크기 문제가 크다. ML-DSA-44 서명은 2420바이트, 공개키는 1312바이트로, ECDSA P-256(서명 약 72바이트, 공개키 65바이트)보다 수십 배 크다. 체인 하나에는 말단·중간 인증서의 서명과 공개키, SCT 서명 2~3개, OCSP 스테이플까지 들어가므로, 모두 ML-DSA로 바꾸면 핸드셰이크가 수십 KB로 불어난다.

그래서 IETF에서는 체인 대신 CA가 발급한 인증서들의 머클 트리 루트만 서명하고 개별 인증서에는 포함 증명만 담는 *머클 트리 인증서*(Merkle Tree Certificates) 같은 근본적 재설계가 논의되고 있다. CT의 머클 트리 아이디어가 인증서 자체로 들어오는 셈이다. 이 주제는 61장(ML-DSA)과 65장(양자 이후로의 이행)에서 다시 다룬다.

== 요약

- PKI는 공개키와 이름을 묶는 인증서를 발급·검증·폐지하는 체계다. 웹은 브라우저·OS가 내장한 루트 CA에서 시작하는 계층적 PKI를 쓴다.
- X.509 v3 인증서는 ASN.1로 정의되고 DER로 인코딩되며, 발급자가 TBSCertificate에 서명한다. 웹에서 중요한 확장은 basicConstraints, keyUsage, EKU, SAN, AIA, CRL 배포점, SCT다.
- RFC 5280 경로 검증은 서명·기간·이름 연결·CA 자격·pathLen·이름 제약·critical 확장·폐지를 확인하고, 응용 계층은 SAN과 호스트 이름을 비교한다. 이름은 연결 고리일 뿐이고 신뢰를 잇는 것은 서명이다.
- `rcgen`으로 루트·중간·말단을 발급하고 `x509-parser`로 각 검사를 구현해, 말단의 발급·가짜 중간 CA·만료·pathLen 위반을 테스트로 잡아냈다.
- 폐지는 소프트 실패 문제로 늘 취약했다. OCSP는 퇴장 중이고(렛츠인크립트 2025년 8월 종료), 브라우저 배포형 CRL(CRLite, CRLSets)과 짧은 유효기간이 대안이다.
- CT는 모든 공개 인증서를 머클 트리 로그에 기록해 오발급을 숨길 수 없게 한다. ACME는 도메인 검증과 발급을 자동화한다.
- CA/B 포럼 SC-081v3에 따라 공개 TLS 인증서의 최대 유효기간은 2026년 3월 200일, 2027년 3월 100일, 2029년 3월 47일로 줄고, 자동화가 사실상 의무가 된다.

#exercises(
  [`openssl x509 -in cert.pem -text -noout`으로 자주 쓰는 웹 사이트의 인증서를 열어, 이 장의 표에 나온 확장들을 찾아 각각의 값을 설명하라. SCT가 몇 개, 어떤 로그에서 왔는가?],
  [`verify_chain`에 keyUsage 검사(중간 CA는 `keyCertSign`, 말단은 `digitalSignature`)와 EKU `serverAuth` 검사를 추가하고, 이를 위반하는 인증서를 `rcgen`으로 만들어 테스트하라.],
  [와일드카드 SAN(`*.example.com`)을 지원하도록 호스트 이름 비교를 확장하라. `a.example.com`은 통과, `a.b.example.com`, `example.com`, `*.com` 형태의 인증서는 거부되어야 한다.],
  [nameConstraints가 `permitted: .example.kr`인 중간 CA를 만들고, 그 아래에서 `shop.example.com` 인증서를 발급했을 때 검증이 실패하도록 구현하라.],
  [CT 로그의 머클 트리에서 잎 8개짜리 트리의 포함 증명과, 크기 5에서 8로의 일관성 증명에 어떤 노드 해시가 필요한지 그림으로 그려라. 24장의 `sha2`로 RFC 6962의 잎 해시(`SHA256(0x00 || leaf)`)와 내부 노드 해시(`SHA256(0x01 || L || R)`)를 구현해 보라.],
  [OCSP의 "소프트 실패"가 왜 중간자 공격자 앞에서 무의미한지 공격 시나리오로 설명하고, OCSP Must-Staple과 단기 인증서가 각각 이 문제를 어떻게 다루는지 비교하라.],
  [유효기간 47일, 도메인 검증 재사용 10일 체제에서 수동 갱신하는 조직이 1년에 수행해야 하는 작업 횟수를 추정하고, ACME ARI가 대량 폐지 사태에서 어떤 도움을 주는지 설명하라.],
  [ML-DSA-44로 말단·중간 인증서를 모두 바꾸고 SCT 2개를 그대로 둔 체인의 대략적인 크기를 ECDSA P-256 체인과 비교 계산하라. TCP 초기 혼잡 윈도(약 14KB)와 비교하면 어떤 문제가 생기는가?],
)

=== 더 읽을거리

- RFC 5280, "Internet X.509 Public Key Infrastructure Certificate and CRL Profile," 2008.
- RFC 6962 / RFC 9162, "Certificate Transparency" (v1, v2).
- RFC 8555, "Automatic Certificate Management Environment (ACME)," 2019. RFC 9773, ACME Renewal Information.
- RFC 6960 (OCSP), RFC 9525 (TLS 서비스 신원 검증, RFC 6125 대체).
- CA/Browser Forum, "Baseline Requirements for the Issuance and Management of Publicly-Trusted TLS Server Certificates," 및 투표안 SC-081v3 (2025년 4월).
- Let's Encrypt, "Ending OCSP Support in 2025"(2024.12), "OCSP Service Has Reached End of Life"(2025.8).
- M. Georgiev 외, "The Most Dangerous Code in the World: Validating SSL Certificates in Non-Browser Software," ACM CCS 2012.
- M. Stevens 외, "Short Chosen-Prefix Collisions for MD5 and the Creation of a Rogue CA Certificate," CRYPTO 2009.
- `rcgen`, `x509-parser`, `rustls-webpki` 크레이트 문서.
