#import "/theme/template.typ": *

= SSH, IPsec/IKEv2, QUIC 보안

#objectives(
  [SSH-2의 세 계층(전송, 사용자 인증, 연결)과 키 교환·호스트 키 검증의 흐름을 이해한다.],
  [SSH 이진 패킷 프로토콜의 암묵적 순서 번호가 무엇을 지키고 무엇을 놓쳤는지, Terrapin 공격으로 배운다.],
  [OpenSSH가 sntrup761x25519를 거쳐 mlkem768x25519-sha256을 기본 키 교환으로 채택한 과정과 하이브리드 결합 방식을 안다.],
  [IPsec의 ESP와 IKEv2 교환, 쿠키·재전송 방지, 다중 키 교환(RFC 9370) 확장을 설명한다.],
  [QUIC이 TLS 1.3을 어떻게 품는지, Initial 키·헤더 보호·주소 검증·0-RTT의 보안 의미를 안다.],
  [Rust로 RFC 9001 Initial 키 유도를 공식 벡터로 검증하고, Terrapin 접두부 잘라내기를 모형으로 재현한다.],
  [세 프로토콜을 비교하며 "보안 채널 설계"의 공통 교훈을 정리한다.],
)

#history[
  1995년 봄, 헬싱키 공과대학의 연구원 타투 윌뢰넨(Tatu Ylönen)은 학교 네트워크에서 패스워드 스니핑 공격이 일어나 수천 개의 계정 정보가 유출된 사건을 겪었다. 당시 원격 접속은 텔넷과 rlogin이었고, 비밀번호는 평문으로 흘렀다. 그는 몇 달 만에 암호화된 원격 셸 프로그램을 만들어 7월에 공개했고, 이것이 SSH다. 연말까지 50개국 2만 명이 쓰기 시작했다. 그 뒤 SSH-1의 설계 결함(CRC-32 기반 무결성 등)이 드러나 IETF가 SSH-2를 새로 설계했고, 2006년 RFC 4251–4254로 표준화되었다. 그리고 거의 20년 뒤인 2023년 12월, 루르 대학교 보훔의 연구자들은 SSH-2의 가장 기본적인 패킷 계층에서 아무도 몰랐던 구멍 Terrapin을 발표했다. 오래되고 검증된 프로토콜도 "검증되지 않은 가정" 하나를 품고 있을 수 있다는 교훈이었다.
]

== 보안 채널의 공통 뼈대

41–43장에서 TLS와 Noise를 보았다. 이 장의 세 프로토콜도 모두 같은 뼈대를 가진다.

+ *협상*: 지원하는 알고리즘을 교환하고 공통 집합을 고른다.
+ *키 교환*: (EC)DH 또는 KEM으로 공유 비밀을 만든다.
+ *인증*: 서명 또는 MAC으로 상대 신원과 *전사*(transcript)를 묶는다.
+ *키 유도*: 공유 비밀과 전사 해시에서 방향별 키를 만든다.
+ *레코드 보호*: AEAD(또는 암호화+MAC)와 순서 번호로 데이터를 보호한다.
+ *재협상·키 갱신*: 일정 시간이나 데이터량마다 키를 바꾼다.

차이는 각 단계의 세부와 *단계 사이의 이음매*에 있다. 이 장에서 볼 공격 대부분은 이음매, 특히 "협상 메시지가 인증 범위에 정말 다 들어갔는가", "순서 번호가 처음부터 끝까지 연속인가" 같은 곳에서 나온다.

#table(
  columns: (auto, 1fr, 1fr, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*항목*], [*SSH-2*], [*IPsec (IKEv2+ESP)*], [*QUIC*],
  [계층], [TCP 위 응용 계층], [IP 계층(커널)], [UDP 위 전송 계층],
  [키 교환], [자체 KEX (DH, ECDH, 하이브리드 KEM)], [IKEv2 (UDP 500/4500)], [TLS 1.3 핸드셰이크 내장],
  [서버 인증], [호스트 키 서명, TOFU 또는 인증서], [인증서, PSK, EAP], [X.509 (TLS)],
  [레코드 보호], [암호화+MAC 또는 AEAD, 암묵적 순서 번호], [ESP: AEAD, 명시적 순서 번호], [AEAD + 헤더 보호, 패킷 번호],
  [대표 표준], [RFC 4251–4254], [RFC 7296, 4303], [RFC 9000, 9001],
)

== SSH-2의 구조

#figure(
  image("/figures/ch44/ssh-layers.svg", width: 90%),
  caption: [SSH 프로토콜의 계층. 모든 상위 메시지는 이진 패킷 프로토콜 위에서 운반된다.],
)

=== 전송 계층과 키 교환

연결이 열리면 양쪽은 먼저 `SSH-2.0-OpenSSH_10.0` 같은 *버전 문자열*을 평문으로 주고받는다. 이어 `SSH_MSG_KEXINIT`을 교환하는데, 여기에는 무작위 쿠키 16바이트와 함께 키 교환, 호스트 키, 암호, MAC, 압축 알고리즘의 선호 목록이 실린다. 각 범주에서 *클라이언트 목록의 앞쪽부터* 서버도 지원하는 첫 알고리즘이 선택된다.

키 교환(예: `curve25519-sha256`)에서 클라이언트는 임시 공개키 $Q_C$ 를, 서버는 $Q_S$, 호스트 공개키 $K_S$, 그리고 *교환 해시* $H$ 에 대한 서명을 보낸다.

$ H = "HASH"(V_C || V_S || I_C || I_S || K_S || Q_C || Q_S || K) $

여기서 $V$ 는 버전 문자열, $I$ 는 KEXINIT 페이로드 전체, $K$ 는 공유 비밀이다. 서버가 $H$ 에 서명하므로 협상 내용과 키 교환 값이 모두 서버 호스트 키에 묶인다. 첫 연결의 $H$ 는 *세션 식별자* $"session_id"$ 가 되어 이후 재협상에서도 유지된다. 방향별 IV, 암호 키, MAC 키는 $"HASH"(K || H || X || "session_id")$ 형태로 유도하며, $X$ 는 문자 `'A'`–`'F'`다.

=== 호스트 키 검증

$H$ 에 대한 서명은 "이 서버가 $K_S$ 의 비밀키를 가졌다"는 것만 증명한다. $K_S$ 가 정말 그 서버의 키인지는 별도로 확인해야 한다. OpenSSH의 기본은 *TOFU*(trust on first use)다. 처음 접속할 때 지문을 보여 주고 사용자가 승인하면 `~/.ssh/known_hosts`에 저장한다. 이후 키가 바뀌면 커다란 경고를 띄운다.

TOFU의 약점은 첫 접속이다. 대안으로 DNS의 `SSHFP` 레코드(DNSSEC 필요), OpenSSH 인증서(CA가 호스트 키에 서명, `@cert-authority` 줄), 그리고 구성 관리 도구로 `known_hosts`를 미리 배포하는 방법이 있다. 대규모 서버 군을 운영하는 조직에서는 OpenSSH 인증서가 사실상 표준이다. X.509가 아닌 OpenSSH 자체 형식이며, 유효 기간과 허용 주체(principal)를 담는다.

=== 사용자 인증과 연결 계층

키 교환이 끝나면 클라이언트는 `ssh-userauth` 서비스를 요청한다. `publickey` 방식에서는 사용자의 서명 대상에 `session_id`가 들어간다. 그래서 서명은 이 연결에만 유효하며, 악성 서버가 받은 서명을 다른 서버에 중계해도 소용없다. 이것이 SSH의 *채널 바인딩*이다. `password` 방식은 암호화된 채널 안에서 비밀번호를 그대로 보내므로, 호스트 키 검증을 건너뛰면 중간자가 비밀번호를 그대로 얻는다.

연결 계층은 하나의 SSH 연결 위에 여러 *채널*(셸, 명령 실행, 포트 포워딩, 에이전트 포워딩)을 다중화한다. 에이전트 포워딩은 원격 서버가 로컬 `ssh-agent`에 서명 요청을 보낼 수 있게 하므로, 원격 서버의 루트 사용자는 연결이 유지되는 동안 사용자 키로 서명할 수 있다. 키가 유출되지는 않지만 *사용*은 된다는 점을 기억해야 한다.

== 이진 패킷 프로토콜과 순서 번호

모든 SSH 메시지는 다음 형식의 패킷에 실린다.

```text
uint32  packet_length
byte    padding_length
byte[]  payload
byte[]  random padding (4~255바이트)
byte[]  mac
```

MAC은 원래 RFC 4253에서 $"MAC"(k, "seq" || "평문 패킷")$ 으로 정의된 Encrypt-and-MAC이었다. 여기서 $"seq"$ 는 *전송되지 않는* 32비트 순서 번호로, 첫 패킷부터 0으로 시작해 패킷마다 1씩 늘어나며 *키 교환 뒤에도 재설정되지 않는다*. 순서 번호가 MAC에 들어가므로 패킷을 지우거나 재정렬하거나 재전송하면 MAC이 맞지 않는다. 적어도 설계자들은 그렇게 생각했다.

20장에서 본 대로 Encrypt-and-MAC은 일반적으로 안전하지 않고, CBC 모드 SSH는 2009년 알브레히트(Albrecht), 패터슨(Paterson), 왓슨(Watson)의 평문 복구 공격(길이 필드를 이용)을 겪었다. 그래서 OpenSSH는 두 가지 새 방식을 도입했다.

- *`hmac-sha2-256-etm@openssh.com` 등 EtM MAC*: 길이 필드는 평문으로 두고, 나머지를 암호화한 뒤 $"MAC"("seq" || "길이" || "암호문")$ 을 계산한다.
- *`chacha20-poly1305@openssh.com`*: 키 두 개를 쓴다. $K_1$ 으로 4바이트 길이 필드만 따로 암호화하고, $K_2$ 로 페이로드를 암호화하고 Poly1305 태그를 계산한다. ChaCha20의 논스는 순서 번호다.

두 방식 모두 순서 번호에 의존해 패킷 순서를 보장한다. 그리고 바로 이 점이 Terrapin의 표적이었다.

== Terrapin 공격 (CVE-2023-48795)

#figure(
  image("/figures/ch44/terrapin.svg", width: 94%),
  caption: [Terrapin 공격. 평문 구간에 IGNORE 를 끼워 수신자 번호를 하나 앞당기고, 암호화 구간 첫 패킷을 지워 번호를 다시 맞춘다.],
)

파비안 보이머(Fabian Bäumer), 마르쿠스 브링크만(Marcus Brinkmann), 외르크 슈벵크(Jörg Schwenk)는 2023년 12월 Terrapin을 공개하고 2024년 USENIX Security에서 발표했다. 핵심 관찰은 단순하다.

+ 키 교환 중의 패킷(KEXINIT 등)도 순서 번호를 증가시키지만, 이들은 *아직 MAC으로 보호되지 않는다*.
+ 교환 해시 $H$ 는 KEXINIT과 키 교환 값만 포함하고, 그 사이에 끼어든 다른 메시지(예: `SSH_MSG_IGNORE`)는 포함하지 않는다.
+ 따라서 중간자는 NEWKEYS 전 평문 구간에 IGNORE 패킷을 하나 끼워, 수신자의 순서 번호를 송신자보다 하나 앞서게 만들 수 있다. 이것은 아무 검사에도 걸리지 않는다.
+ 암호화가 시작된 뒤 중간자는 *첫 번째 보호 패킷을 지운다*. 그러면 송신자가 다음 패킷에 쓰는 번호와 수신자가 기대하는 번호가 다시 일치한다. MAC은 통과한다.

결과는 *접두부 잘라내기*(prefix truncation)다. 보안 채널의 처음 몇 패킷을 아무도 모르게 지울 수 있다. 공격자는 무엇을 지우는가? 서버가 NEWKEYS 직후 보내는 `SSH_MSG_EXT_INFO`(RFC 8308)다. 이 메시지는 `server-sig-algs`(서버가 받는 사용자 서명 알고리즘 목록)를 알리고, OpenSSH 9.5에서는 키 입력 타이밍 난독화와 관련된 `ping` 확장도 알린다. EXT_INFO를 지우면 클라이언트는 더 약한 서명 알고리즘으로 떨어지거나 키 입력 타이밍 보호를 끈다.

=== 어떤 모드가 취약한가

공격이 성립하려면 "삭제된 패킷 다음 패킷"이 여전히 복호화되고 검증되어야 한다.

- *`chacha20-poly1305@openssh.com`*: 패킷마다 순서 번호로 키 스트림을 새로 만들므로 이전 패킷과 상태가 연결되지 않는다. 그대로 취약하다.
- *CBC + EtM MAC*: CBC는 앞 블록과 체인되므로 첫 패킷을 지우면 다음 패킷 첫 블록이 깨진다. 그러나 확률적으로 성공할 수 있는 변형이 있어 역시 취약하다.
- *CTR + EtM*: 카운터 상태가 패킷 간에 이어지므로 실질적으로 공격이 어렵다.
- *AES-GCM(RFC 5647)*: 논스가 순서 번호가 아니라 *자체 카운터*로 키 교환 시점부터 시작하므로 영향받지 않는다.

연구진의 인터넷 스캔에서 공개 SSH 서버의 대다수가 취약한 모드를 지원하고 있었다. 또 Python AsyncSSH 구현에서는 같은 원리를 써서 사용자 인증 상태 기계를 혼동시키는 더 심각한 공격(CVE-2023-46445, CVE-2023-46446)을 보였다.

=== 수정: strict kex

OpenSSH 9.6(2023년 12월 18일)은 *strict kex* 확장을 도입했다. 클라이언트는 KEXINIT의 알고리즘 목록에 의사(pseudo) 알고리즘 `kex-strict-c-v00@openssh.com`을, 서버는 `kex-strict-s-v00@openssh.com`을 넣는다. 양쪽이 모두 광고하면 다음 두 규칙이 켜진다.

+ 첫 키 교환 동안 키 교환에 필요한 메시지 외의 메시지(IGNORE, DEBUG 등)를 받으면 연결을 끊는다.
+ 각 `NEWKEYS` 직후 순서 번호를 0으로 재설정한다.

규칙 1만으로도 공격의 첫 단계가 막히고, 규칙 2는 평문 구간의 조작이 암호화 구간의 번호에 영향을 주지 못하게 한다. 중요한 점은 *양쪽이 모두* 지원해야 효과가 있다는 것이다. 서버만 패치하면 오래된 클라이언트와의 연결은 여전히 취약하다. 대부분의 SSH 구현(PuTTY, libssh, Paramiko, golang.org/x/crypto 등)이 같은 확장을 채택했다.

=== Rust 실습: Terrapin 모형

#lab("Terrapin 접두부 잘라내기")[
  crate `ch44-secchan` 의 `terrapin.rs` 는 SSH 패킷 계층을 극도로 단순화한 모형이다. 보호된 패킷의 MAC 은 HMAC-SHA256(키, 순서 번호 || 내용)이다. 서버→클라이언트 방향에서 공격자가 IGNORE 를 끼우고 첫 보호 패킷을 지운다. strict 모드를 끄면 공격이 성공하고, 켜면 실패한다.
]

#code-file("/code/crates/ch44-secchan/src/terrapin.rs")

`attack(false)`에서 클라이언트는 평문 구간에서 패킷 4개(KEXINIT, KEX 응답, IGNORE, NEWKEYS)를 받아 수신 번호가 4가 된다. 서버는 3개만 보냈으므로 송신 번호는 3이다. 서버는 EXT_INFO를 번호 3으로, USERAUTH 응답을 번호 4로 보호한다. 공격자가 EXT_INFO를 지우면 클라이언트는 번호 4를 기대하며 USERAUTH 패킷을 받아 MAC 검증에 성공한다. 테스트 `terrapin_succeeds_without_strict`가 이것을 확인한다. strict 모드에서는 평문 구간의 IGNORE부터 거부되고, 설령 통과하더라도 NEWKEYS에서 양쪽 번호가 0으로 재설정되므로 번호가 어긋난다.

```text
$ ./scripts/ctest.sh ch44-secchan
running 3 tests
...
test result: ok. 3 passed; 0 failed
```

모형은 실제 SSH보다 훨씬 단순하다(암호화 없음, 패킷 형식 없음). 그러나 공격의 본질, 즉 "암묵적 순서 번호가 인증되지 않은 구간과 인증된 구간에 걸쳐 이어진다"는 점은 그대로 담았다. TLS 1.3이 핸드셰이크 이후 레코드 번호를 키마다 0부터 시작하는 것, Noise가 `MixKey`마다 $n$ 을 0으로 돌리는 것과 비교해 보라.

#warning[
  Terrapin의 교훈은 *전사 인증의 범위*다. SSH의 교환 해시는 협상 메시지를 포함했지만 그 사이에 끼어들 수 있는 *다른 모든 메시지*는 포함하지 않았다. 안전한 설계는 핸드셰이크 중 오간 모든 바이트를 전사에 넣거나(TLS 1.3, Noise), 예상 밖 메시지를 거부한다(strict kex). "중요한 메시지만 해시하면 된다"는 가정은 위험하다.
]

=== SSH 설정 강화 실전

이론을 운영으로 옮겨 보자. 최신 OpenSSH는 기본값이 이미 좋지만, 오래된 장비와 섞여 있는 환경에서는 명시적 설정이 필요하다.

```text
# /etc/ssh/sshd_config (예시)
KexAlgorithms mlkem768x25519-sha256,sntrup761x25519-sha512,curve25519-sha256
Ciphers aes256-gcm@openssh.com,aes128-gcm@openssh.com,chacha20-poly1305@openssh.com
MACs hmac-sha2-256-etm@openssh.com,hmac-sha2-512-etm@openssh.com
HostKeyAlgorithms ssh-ed25519,rsa-sha2-512,rsa-sha2-256
PasswordAuthentication no
PermitRootLogin prohibit-password
AllowAgentForwarding no
```

#table(
  columns: (auto, 1fr, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*범주*], [*권장*], [*피할 것*],
  [키 교환], [`mlkem768x25519-sha256`, `sntrup761x25519-sha512`, `curve25519-sha256`], [`diffie-hellman-group1-sha1`, `group14-sha1`, 작은 group-exchange],
  [호스트 키], [Ed25519, `rsa-sha2-*`(3072비트 이상)], [`ssh-rsa`(SHA-1 서명), DSA],
  [암호], [AES-GCM, ChaCha20-Poly1305(strict kex 지원 시)], [CBC 모드, 3DES, arcfour],
  [MAC], [`-etm@openssh.com` 계열], [`hmac-md5`, `hmac-sha1`, `umac-64`],
  [사용자 인증], [공개키(가능하면 FIDO 보안 키 `sk-ssh-ed25519`)], [비밀번호 단독],
)

`ssh-rsa`라는 이름은 키 형식이 아니라 *SHA-1 기반 RSA 서명*을 뜻한다는 점이 혼동을 부른다. 같은 RSA 키로 `rsa-sha2-256`/`rsa-sha2-512` 서명(RFC 8332)을 쓸 수 있으므로 키를 바꿀 필요는 없다. SHA-1 선택 접두부 충돌(24장의 SHAmbles, 2020)이 실용화된 뒤 OpenSSH 8.8은 `ssh-rsa` 서명을 기본으로 껐다.

FIDO 보안 키 기반 사용자 키(`ecdsa-sk`, `ed25519-sk`, OpenSSH 8.2부터)는 비밀키가 하드웨어를 떠나지 않고, 서명할 때마다 사용자 접촉을 요구할 수 있다. 앞에서 본 에이전트 포워딩 위험도 줄여 준다. 원격 서버가 서명을 요청해도 사용자가 키를 만지지 않으면 서명이 나가지 않는다.

외부 도구 `ssh-audit`은 서버에 접속해 KEXINIT을 받아 보고 취약한 알고리즘과 strict kex 지원 여부를 알려 준다. Terrapin 공개 직후 연구진도 비슷한 스캐너를 배포했다.

== OpenSSH의 양자 내성 키 교환

지금 수확, 나중 복호화(harvest now, decrypt later) 위협에 대해 OpenSSH는 주요 프로토콜 구현 가운데 가장 일찍 움직였다.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*버전*], [*시기*], [*변화*],
    [8.5], [2021년 3월], [`sntrup761x25519-sha512@openssh.com` 추가(실험적)],
    [9.0], [2022년 4월], [sntrup761x25519 를 기본 키 교환으로 채택],
    [9.6], [2023년 12월], [Terrapin 대응 strict kex],
    [9.9], [2024년 9월], [`mlkem768x25519-sha256` 추가],
    [10.0], [2025년 4월 9일], [`mlkem768x25519-sha256` 을 기본으로. 서버 기본 목록에서 유한체 DH(`diffie-hellman-group*`) 제외],
    [10.1], [2025년], [양자 내성이 아닌 키 교환이 선택되면 경고 표시(`WarnWeakCrypto`로 끌 수 있음)],
  ),
  caption: [OpenSSH 키 교환의 양자 내성 전환],
)

sntrup761은 NIST 공모에 참여했던 NTRU Prime의 격자 KEM이다. NIST가 ML-KEM(FIPS 203, 2024년 8월)을 표준화하자 OpenSSH는 ML-KEM-768과 X25519의 하이브리드를 추가하고 이듬해 기본으로 바꿨다. 릴리스 노트는 이 방식이 NIST 표준이며 이전 기본값보다 상당히 빠르다고 밝혔다.

=== 하이브리드 결합

`mlkem768x25519-sha256`에서 클라이언트는 ML-KEM-768 캡슐화 키(1184바이트)와 X25519 공개키(32바이트)를 이어 붙여 보낸다. 서버는 ML-KEM 캡슐화로 암호문(1088바이트)과 공유 비밀 $K_"PQ"$ 를 만들고, X25519 공개키를 붙여 보낸다. 양쪽은 X25519 공유 비밀 $K_"CL"$ 를 계산하고 다음처럼 결합한다.

$ K = "SHA-256"(K_"PQ" || K_"CL") $

이 $K$ 가 기존 SSH 키 교환의 공유 비밀 자리에 들어가 교환 해시 $H$ 와 세션 키를 만든다. 공격자가 세션 키를 얻으려면 ML-KEM과 X25519를 *둘 다* 깨야 한다. ML-KEM에 아직 알려지지 않은 약점이 있더라도 X25519 수준의 고전 보안은 남고, 양자 컴퓨터가 X25519를 깨더라도 ML-KEM이 남는다. 이것이 57장에서 다룰 하이브리드 KEM의 기본 논리다.

한편 *호스트 키와 사용자 키 서명*은 여전히 Ed25519, ECDSA, RSA 같은 고전 알고리즘이다. 서명은 연결이 일어나는 시점에만 안전하면 되므로(기록된 서명을 나중에 깨도 과거 세션 키는 나오지 않는다) 키 교환보다 덜 시급하다. 그래도 양자 컴퓨터가 등장한 이후의 실시간 중간자 공격을 막으려면 결국 ML-DSA 같은 양자 내성 서명이 필요하다.

#warning[
  `ssh -Q kex`로 클라이언트가 지원하는 키 교환을, `ssh -vv`의 `kex: algorithm:` 줄로 실제 협상 결과를 확인할 수 있다. 서버가 오래된 OpenSSH라면 클라이언트가 최신이어도 고전 ECDH로 떨어진다. 하이브리드 키 교환의 보호를 받으려면 *양쪽 모두* 업그레이드해야 한다.
]

=== 암호와 무관한 SSH 사고들

SSH 보안이 암호 설계만으로 결정되지는 않는다. 2024년에는 두 사건이 이를 상기시켰다.

- *xz 백도어(CVE-2024-3094)*: 2024년 3월 마이크로소프트의 안드레스 프로인트(Andres Freund)는 sshd가 평소보다 눈에 띄게 느려진 것(그의 시스템에서 `sshd -h` 실행이 약 0.01초에서 0.5초로)을 추적하다가, 압축 라이브러리 xz/liblzma에 수년에 걸친 사회공학으로 심어진 백도어를 발견했다. 일부 리눅스 배포판의 sshd는 systemd 알림을 위해 libsystemd를 거쳐 liblzma를 불러오는데, 백도어는 이 경로로 sshd의 RSA 공개키 검증 함수를 가로채 특정 공격자 키로 서명된 명령을 실행하게 했다. 프로토콜은 완벽했지만 *공급망*이 뚫렸다.
- *regreSSHion(CVE-2024-6387)*: 2024년 7월 Qualys는 OpenSSH sshd의 시그널 처리기 경쟁 조건으로 glibc 기반 리눅스에서 원격 루트 코드 실행이 가능함을 보였다. 2006년에 고쳤던 버그가 2020년 리팩터링에서 되살아난 회귀였다.

== IPsec: 네트워크 계층의 보안

IPsec은 IP 패킷 자체를 보호한다. 응용은 아무것도 바꾸지 않아도 되고, 지사 간 VPN이나 클라우드 VPC 연결, 휴대폰 망의 내부 구간처럼 *네트워크 전체를 잇는* 용도에 쓰인다. 구성 요소는 세 가지다.

- *보안 연관*(SA, security association): 한 방향의 보호 매개변수(알고리즘, 키, 순서 번호, 수명). SPI(security parameter index)라는 32비트 값으로 식별한다.
- *ESP*(Encapsulating Security Payload, RFC 4303): 패킷을 암호화하고 인증한다. 오늘날 AH(인증만, RFC 4302)는 거의 쓰이지 않는다.
- *IKE*(Internet Key Exchange): SA를 협상하고 키를 만든다. 현재 버전은 IKEv2(RFC 7296)다.

=== ESP

ESP 패킷은 SPI(4바이트), *명시적* 순서 번호(4바이트, 확장 시 64비트 중 하위 32비트), IV, 암호문, 패딩, 다음 헤더, 무결성 검사값(ICV)으로 이뤄진다. 터널 모드에서는 원래 IP 패킷 전체가 암호문 안에 들어가고 바깥에 새 IP 헤더가 붙는다. 수신자는 SSH와 달리 *순서 번호를 패킷에서 읽고* 재전송 창(기본 폭 32 또는 64)으로 검사한다. 43장 WireGuard의 창과 같은 원리다.

ESP에서 AEAD(AES-GCM, RFC 4106; ChaCha20-Poly1305, RFC 7634)를 쓸 때 AAD는 SPI와 순서 번호다. 과거에는 ESP를 *암호화만, 인증 없이* 설정하는 것이 허용되었고, 데겐(Degabriele)과 패터슨은 2007년 이런 설정의 리눅스 IPsec에서 평문을 복구하는 공격을 보였다. 이후 RFC 8221은 암호화만 하는 ESP를 쓰지 말라고 권고한다.

=== IKEv2 교환

#figure(
  image("/figures/ch44/ikev2.svg", width: 94%),
  caption: [IKEv2 의 초기 교환. 2 왕복으로 IKE SA 와 첫 CHILD SA 가 만들어진다. 선택적 IKE_INTERMEDIATE 로 추가 키 교환을 섞을 수 있다.],
)

IKEv2는 4개 메시지(2 왕복)로 IKE SA와 첫 CHILD SA(실제 ESP SA)를 만든다.

+ *IKE_SA_INIT*: 개시자는 제안 목록(SAi1), DH 공개값(KEi), 논스(Ni)를 보낸다. 응답자는 선택한 제안, 자기 DH 값, 논스로 답한다. 양쪽은 $"SKEYSEED" = "prf"(N_i || N_r, g^(i r))$ 를 계산하고, 여기서 `SK_d`(CHILD SA 키 유도용), `SK_ai/ar`(무결성), `SK_ei/er`(암호화), `SK_pi/pr`(AUTH 계산용)을 유도한다.
+ *IKE_AUTH*: 이후 모든 페이로드는 `SK{...}`로 암호화된다. 양쪽은 신원(IDi/IDr), 인증서, *AUTH* 페이로드를 보낸다. AUTH는 *자신이 보낸 첫 메시지 전체*와 상대 논스, 자기 ID의 prf 값에 대한 서명(또는 PSK 기반 MAC)이다. 그래서 IKE_SA_INIT의 협상 내용이 인증에 묶인다. 트래픽 선택자(TSi/TSr)는 이 SA로 보호할 IP 대역을 정한다.

IKEv1(RFC 2409)은 메인 모드, 공격적 모드, 빠른 모드, 네 가지 인증 방식 등 조합이 너무 많아 분석과 구현이 어려웠다. 공격적 모드의 PSK 인증은 오프라인 사전 공격을 허용했다. 펠슈(Felsch), 그로테(Grothe), 슈벵크, 체클리(Czubak), 슈말츠(Szymanek)는 2018년 USENIX Security에서 IKEv1의 RSA 암호화 인증 모드에서 블라이헨바허 오라클을 찾아, 같은 RSA 키를 IKEv2와 공유하는 장비에서 IKEv2 인증까지 우회할 수 있음을 보였다. 키 재사용이 프로토콜 버전의 경계를 넘어 피해를 옮긴 사례다.

=== DoS 방지 쿠키

IKE_SA_INIT 첫 메시지만 받고도 응답자는 DH 계산과 상태 할당을 해야 한다. 출발지 IP를 위조한 대량 요청에 취약하다. 그래서 IKEv2 응답자는 부하가 높을 때 *쿠키*(COOKIE 알림)만 돌려보내고 상태를 만들지 않는다. 쿠키는 $"prf"("비밀", N_i || "IP"_i || "SPI"_i)$ 형태라서 상태 없이 검증할 수 있다. 개시자가 쿠키를 붙여 다시 보내면 그 IP에서 실제로 응답을 받았음이 증명된다. RFC 8019는 여기에 *퍼즐*(작업 증명)을 더했다. WireGuard의 mac2·쿠키(43장)와 QUIC의 Retry(아래)도 같은 아이디어다.

=== 양자 내성 IKEv2

IKEv2 메시지는 UDP로 운반되므로 큰 KEM 공개키를 넣으면 IP 단편화 문제가 생긴다. IETF는 두 단계로 해결했다.

- *RFC 9242 IKE_INTERMEDIATE*: IKE_SA_INIT과 IKE_AUTH 사이에 암호화된 중간 교환을 둔다. 이 메시지들은 이미 암호화되어 IKE 자체 단편화(RFC 7383)를 쓸 수 있다. 중간 교환 내용은 AUTH 계산에 포함된다.
- *RFC 9370 다중 키 교환*: IKE_SA_INIT의 고전 DH에 더해 최대 7개의 추가 키 교환(ADDKE)을 협상하고, 각 IKE_INTERMEDIATE에서 수행해 그 결과를 차례로 SKEYSEED에 섞는다.

이 틀 위에 ML-KEM을 IKEv2 키 교환 방식으로 등록하는 IETF 작업이 진행되어, 주요 IPsec 구현(strongSwan 등)이 ML-KEM 추가 키 교환을 지원하고 있다. 이전에는 RFC 8784가 *양자 내성 PSK*(PPK)를 SKEYSEED에 섞는 방법을 정의했는데, WireGuard의 psk와 같은 발상이다.

== QUIC: TLS를 품은 전송 프로토콜

#figure(
  image("/figures/ch44/quic-layers.svg", width: 90%),
  caption: [TCP+TLS 스택과 QUIC 스택. QUIC 은 신뢰성·혼잡 제어와 TLS 1.3 핸드셰이크를 한 계층에 합쳤다.],
)

QUIC은 구글이 2012년경 실험을 시작해 크롬과 자사 서버에 배포한 뒤, IETF가 2021년 5월 RFC 9000(전송), 9001(TLS 사용), 9002(손실 복구)로 표준화한 UDP 기반 전송 프로토콜이다. HTTP/3(RFC 9114)이 그 위에서 돈다. 보안 측면의 특징은 다음과 같다.

- TLS 1.3 *레코드 계층은 쓰지 않는다*. TLS 핸드셰이크 메시지만 QUIC의 CRYPTO 프레임으로 나르고, TLS가 내놓는 비밀로 QUIC이 스스로 패킷을 보호한다.
- 전송 계층 헤더(패킷 번호, 확인 응답, 흐름 제어)까지 대부분 암호화·인증된다. TCP에서는 중간 장비가 헤더를 읽고 고칠 수 있었지만, QUIC에서는 그럴 수 없다. 이는 *프로토콜 경직화*(ossification)를 막기 위한 의도적 선택이다.
- 연결은 IP·포트가 아니라 *연결 ID*로 식별되므로 와이파이에서 LTE로 바뀌어도 이어진다(연결 이동).

=== 패킷 보호 단계

QUIC에는 네 가지 암호화 수준이 있다. Initial, 0-RTT, Handshake, 1-RTT(애플리케이션)다. 각 수준은 TLS 1.3의 대응 비밀에서 `HKDF-Expand-Label`로 `quic key`, `quic iv`, `quic hp` 키를 유도한다. 패킷 논스는 TLS 1.3과 같이 IV와 패킷 번호의 XOR이고, AAD는 QUIC 헤더 전체다.

*Initial* 수준은 특별하다. 아직 아무 비밀도 없으므로, 클라이언트가 고른 *목적지 연결 ID*와 버전별 고정 솔트에서 키를 유도한다.

$ "initial_secret" = "HKDF-Extract"("salt", "DCID") $

솔트는 공개되어 있고 DCID는 패킷에 평문으로 실리므로, *누구나* Initial 패킷을 복호화할 수 있다. Initial 보호의 목적은 기밀성이 아니라, 경로 밖 공격자가 패킷을 위조하지 못하게 하고(경로상 DCID를 봐야 함) 중간 장비가 내용을 함부로 고치지 못하게 하는 것이다. 클라이언트 Hello의 SNI도 Initial 패킷 안에 있으므로 관찰자가 볼 수 있다. 이를 숨기려면 TLS의 ECH(41장)가 필요하다.

#lab("QUIC Initial 키 유도 (RFC 9001 부록 A)")[
  `quic.rs` 는 RFC 9001 5.2절의 Initial 키 유도를 `hkdf` 와 `sha2` 크레이트로 구현하고, 부록 A.1 의 공식 테스트 벡터(DCID `0x8394c8f03e515708`)로 클라이언트·서버의 비밀, 키, IV, 헤더 보호 키를 모두 검증한다.
]

#code-file("/code/crates/ch44-secchan/src/quic.rs")

`expand_label`은 TLS 1.3의 `HkdfLabel` 구조(2바이트 길이, `"tls13 "` 접두사가 붙은 레이블, 빈 컨텍스트)를 그대로 만든다. 레이블 `client in`, `server in`이 두 방향의 Initial 비밀을, `quic key`, `quic iv`, `quic hp`가 각각 AEAD 키(AES-128-GCM이므로 16바이트), 12바이트 IV, 16바이트 헤더 보호 키를 만든다. 테스트가 통과한다는 것은 이 몇 줄이 실제 QUIC 구현과 비트 단위로 같은 키를 만든다는 뜻이다. Wireshark가 키 로그 없이도 QUIC Initial 패킷을 해독해 보여 주는 이유가 바로 이것이다.

QUIC v2(RFC 9369)는 솔트와 레이블(`quicv2 key` 등)만 바꾼 버전이다. 기능은 같지만, 중간 장비가 v1의 고정값에 의존해 굳어지는 것을 막기 위해 만들었다.

=== 헤더 보호

패킷 번호는 AEAD의 논스 입력이므로 암호화할 수 없을 것 같지만, 그대로 두면 관찰자가 연결 이동 전후의 패킷을 번호로 연결할 수 있다. QUIC은 *헤더 보호*를 따로 한다. 암호문의 일부(패킷 번호 필드 뒤 4바이트 위치부터 16바이트)를 표본으로 `hp` 키로 AES-ECB(또는 ChaCha20)를 돌려 마스크를 만들고, 첫 바이트의 일부 비트와 패킷 번호 바이트를 XOR한다. 수신자는 표본으로 마스크를 다시 만들어 헤더를 복원한 뒤 AEAD를 연다. 헤더 보호 자체는 인증을 주지 않지만, 복원된 헤더가 AEAD의 AAD로 검증되므로 변조는 결국 걸린다.

=== 주소 검증과 증폭 방지

UDP는 출발지 주소를 위조하기 쉽다. 공격자가 피해자 IP로 Initial을 보내면 서버의 큰 인증서 체인이 피해자에게 쏟아지는 *반사·증폭 공격*이 된다. QUIC은 두 가지로 막는다.

- *3배 한도*: 주소가 검증되기 전까지 서버는 받은 바이트의 3배까지만 보낼 수 있다. 그래서 클라이언트의 첫 Initial 패킷은 최소 1200바이트로 *패딩*되어야 한다.
- *Retry*: 서버는 상태를 만들지 않고 주소 검증 토큰을 담은 Retry 패킷을 보낼 수 있다. Retry에는 고정 키로 계산한 *무결성 태그*가 붙어, 경로 밖 공격자가 가짜 Retry를 주입하지 못하게 한다. IKEv2 쿠키, WireGuard mac2와 같은 계열이다.

=== 0-RTT와 키 갱신

TLS 1.3 세션 재개로 QUIC 클라이언트는 첫 비행에 0-RTT 데이터를 실을 수 있다. 41장에서 보았듯 0-RTT 데이터는 *재전송될 수 있고* 전방 안전성이 약하다. HTTP/3에서는 GET처럼 멱등인 요청만 0-RTT로 보내야 한다(RFC 8470의 `Early-Data` 헤더와 425 응답).

1-RTT 단계에서는 TLS의 KeyUpdate 메시지 대신 짧은 헤더의 *키 단계*(key phase) 비트를 뒤집어 다음 세대 키로 바꾼다. 새 비밀은 `HKDF-Expand-Label(old, "quic ku", "", 32)`이다. 엔드포인트는 AEAD 한도(AES-GCM의 경우 RFC 9001이 권고하는 패킷 수 한도)에 닿기 전에 키를 갱신해야 한다.

#warning[
  QUIC의 *상태 없는 리셋*(stateless reset)은 서버가 연결 상태를 잃었을 때 클라이언트에게 연결 종료를 알리는 장치다. 리셋 토큰이 유출되면 제3자가 연결을 끊을 수 있으므로, 토큰은 연결 ID마다 비밀 키로 유도하고 암호화된 채널로만 전달한다. 또 0-RTT 수락 여부와 세션 티켓 재사용 정책은 서버 군 전체에서 일관되어야 한다. 그렇지 않으면 재전송 공격의 창이 커진다.
]

== 무엇을 쓸 것인가: 원격 접속과 VPN 선택

같은 "두 지점 사이 보안 채널"이라도 용도에 따라 적합한 프로토콜이 다르다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*상황*], [*권장*], [*이유*],
    [서버 관리, 파일 전송], [SSH (OpenSSH 10 이상)], [사용자 인증·채널 다중화가 내장, 하이브리드 PQ 기본],
    [소수 장치 간 사설망, 원격 근무 VPN], [WireGuard], [설정이 단순, 공격 면이 작음, 빠름],
    [이기종 장비 간 사이트 VPN, 규제 환경], [IPsec/IKEv2], [라우터·방화벽·클라우드 게이트웨이 표준 지원, FIPS 인증 구현 풍부],
    [웹·API, 모바일 앱], [HTTPS over QUIC/HTTP/3 또는 TLS 1.3], [중간 장비 통과, 연결 이동, 0-RTT],
    [UDP 프록시·VPN 대체], [MASQUE (CONNECT-UDP, RFC 9298)], [HTTP/3 위에서 UDP를 터널링해 일반 웹 트래픽과 구별 어려움],
  ),
  caption: [보안 채널 프로토콜 선택 지침],
)

IPsec은 설정 조합이 많다는 단점이 있지만, 하드웨어 가속과 기존 장비 지원이라는 압도적 장점이 있다. 반대로 WireGuard는 알고리즘 협상이 없어서, 만약 ChaCha20-Poly1305나 X25519에 문제가 생기면 *프로토콜 버전 자체*를 바꿔야 한다. 이것을 단점으로 볼 수도 있지만, 도넨펠드는 "협상 기능이 없으니 다운그레이드 공격도 없다"고 답한다. 암호 민첩성(crypto agility)과 단순성 사이의 오래된 긴장이다.

MASQUE는 IETF가 HTTP/3 위에서 UDP와 IP 패킷을 프록시하기 위해 만든 틀로, 애플의 iCloud 비공개 릴레이 같은 서비스가 이 계열 기술을 쓴다. VPN도 결국 "QUIC 위의 또 하나의 응용"이 되어 가는 흐름을 보여 준다.

== 세 프로토콜에서 얻는 교훈

#table(
  columns: (auto, 1fr, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*교훈*], [*실패 사례*], [*올바른 설계*],
  [전사를 전부 인증하라], [SSH Terrapin(끼워 넣은 메시지가 해시 밖)], [TLS 1.3 전사 해시, Noise의 $h$, SSH strict kex],
  [순서 번호는 키마다 새로], [SSH의 연속 번호], [TLS 1.3, QUIC, Noise, strict kex 재설정],
  [암호화만 하는 모드를 없애라], [암호화 전용 ESP 공격], [AEAD 필수(RFC 8221, TLS 1.3)],
  [키를 프로토콜 간 공유하지 마라], [IKEv1 오라클로 IKEv2 우회], [용도·버전별 별도 키],
  [인증 전 비용을 줄여라], [IKE DoS, UDP 증폭], [쿠키, Retry, mac1/mac2, 3배 한도],
  [하이브리드로 전환하라], [지금 수확, 나중 복호화], [mlkem768x25519, RFC 9370, X25519MLKEM768],
  [암호 밖도 지켜라], [xz 백도어, regreSSHion], [공급망 검증, 권한 분리, 메모리 안전 언어],
)

보안 채널 설계는 이제 성숙한 분야지만, 사례들은 "검증된 구성 요소의 조합"이 여전히 틈을 남긴다는 것을 보여 준다. 새 프로토콜은 TLS 1.3이나 Noise처럼 처음부터 형식 분석을 염두에 두고 설계하고, 오래된 프로토콜은 Terrapin 같은 발견에 대응해 계속 고쳐 가야 한다.

== 요약

- SSH-2는 전송·사용자 인증·연결의 세 계층으로 이뤄지며, 교환 해시 $H$ 에 대한 호스트 키 서명으로 협상과 키 교환을 묶는다. 호스트 키 신뢰는 TOFU, SSHFP, OpenSSH 인증서로 정한다.
- SSH 이진 패킷 프로토콜은 전송하지 않는 연속 순서 번호를 MAC·논스에 넣어 순서를 보장한다. Terrapin(CVE-2023-48795)은 평문 구간에 IGNORE를 끼우고 첫 보호 패킷을 지워 EXT_INFO를 잘라내는 공격이며, chacha20-poly1305와 CBC-EtM 모드에 영향을 준다. OpenSSH 9.6의 strict kex가 양쪽 모두에서 켜지면 막힌다.
- OpenSSH는 9.0에서 sntrup761x25519, 10.0(2025년 4월)에서 mlkem768x25519-sha256을 기본 키 교환으로 채택했다. 공유 비밀은 $"SHA-256"(K_"PQ" || K_"CL")$ 로 결합한다.
- IPsec은 ESP로 IP 패킷을 보호하고 IKEv2로 SA를 협상한다. AUTH 페이로드가 첫 메시지 전체를 인증하며, 쿠키로 DoS를 줄이고, RFC 9242·9370으로 ML-KEM 같은 추가 키 교환을 섞는다.
- QUIC은 TLS 1.3 핸드셰이크를 품고 패킷을 직접 보호한다. Initial 키는 공개 정보에서 유도되어 기밀성이 없고, 헤더 보호·3배 증폭 한도·Retry·키 단계 비트가 QUIC 고유의 보안 장치다.

#exercises(
  [SSH 교환 해시 $H$ 의 각 입력($V_C$, $V_S$, $I_C$, $I_S$, $K_S$, $Q_C$, $Q_S$, $K$)을 하나씩 빼면 어떤 공격이 가능해지는지 논하라.],
  [`terrapin.rs` 의 모형에서 strict 규칙 1(예상 밖 메시지 거부)만 켜고 규칙 2(번호 재설정)는 끈 경우, 그리고 그 반대의 경우 각각 공격이 막히는지 테스트로 확인하라.],
  [Terrapin 이 AES-GCM(RFC 5647) 모드에 영향을 주지 않는 이유를 논스 구성의 관점에서 설명하라.],
  [`mlkem768x25519-sha256` 에서 $K = "SHA-256"(K_"PQ" || K_"CL")$ 대신 $K = K_"PQ" xor K_"CL"$ 을 쓴다면 어떤 위험이 있는가?],
  [IKEv2 AUTH 페이로드가 "자신이 보낸 첫 메시지"를 서명하는 것이 다운그레이드 공격을 어떻게 막는지 설명하라.],
  [`quic.rs` 에 QUIC v2(RFC 9369)의 솔트와 레이블을 추가하고, RFC 9369 부록의 테스트 벡터로 검증하라.],
  [QUIC Initial 패킷이 누구나 복호화할 수 있는데도 보호하는 이유를 세 가지 들어라.],
  [QUIC 클라이언트의 첫 Initial 이 1200바이트 이상이어야 하는 이유를 증폭 한도와 연결해 계산으로 설명하라(서버 첫 비행이 약 4KB 라고 가정).],
  [SSH 에이전트 포워딩의 위험을 설명하고, `ProxyJump` 가 이를 어떻게 피하는지 비교하라.],
)

=== 더 읽을거리

- T. Ylonen, C. Lonvick, _RFC 4251–4254: The Secure Shell (SSH) Protocol_, 2006.
- F. Bäumer, M. Brinkmann, J. Schwenk, "Terrapin Attack: Breaking SSH Channel Integrity By Sequence Number Manipulation", USENIX Security 2024. (terrapin-attack.com)
- OpenSSH 릴리스 노트 9.6, 9.9, 10.0 및 "Post-Quantum Cryptography" 안내 페이지(openssh.com/pq.html).
- M. R. Albrecht, K. G. Paterson, G. J. Watson, "Plaintext Recovery Attacks Against SSH", IEEE S&P 2009.
- C. Kaufman 외, _RFC 7296: Internet Key Exchange Protocol Version 2 (IKEv2)_, 2014.
- V. Smyslov, _RFC 9242: Intermediate Exchange in IKEv2_, 2022; C. Tjhai 외, _RFC 9370: Multiple Key Exchanges in IKEv2_, 2023.
- D. Felsch, M. Grothe, J. Schwenk, A. Czubak, M. Szymanek, "The Dangers of Key Reuse: Practical Attacks on IPsec IKE", USENIX Security 2018.
- J. Iyengar, M. Thomson, _RFC 9000: QUIC_, 2021; M. Thomson, S. Turner, _RFC 9001: Using TLS to Secure QUIC_, 2021.
- M. Duke, _RFC 9369: QUIC Version 2_, 2023.
