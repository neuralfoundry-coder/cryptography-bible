#import "/theme/template.typ": *

= Noise 프레임워크와 WireGuard

#objectives(
  [Noise 프로토콜 프레임워크가 "핸드셰이크를 설계하는 언어"라는 관점을 이해한다.],
  [토큰(`e`, `s`, `ee`, `es`, `se`, `ss`, `psk`)과 메시지 패턴의 의미를 읽고, 각 패턴이 주는 인증·기밀성 성질을 판단한다.],
  [`CipherState`, `SymmetricState`, `HandshakeState` 세 객체로 이뤄진 Noise의 내부 상태 기계를 따라간다.],
  [Noise_XX와 Noise_IK의 메시지 흐름을 비교하고, 신원 은닉과 0-RTT의 대가를 안다.],
  [WireGuard가 Noise_IKpsk2 위에 쿠키, 타임스탬프, 타이머, 재전송 창을 얹어 어떻게 VPN을 만드는지 설명한다.],
  [Rust `snow` 크레이트로 XX·IK·IKpsk2 핸드셰이크를 실제로 돌려 보고, 재전송 창을 직접 구현한다.],
  [Noise와 WireGuard의 한계(신원 은닉, 키 손상 사칭, 양자 내성)와 대응 연구를 안다.],
)

#history[
  2015년 무렵 제이슨 도넨펠드(Jason A. Donenfeld)는 리눅스 VPN을 쓰다 지쳐 있었다. IPsec은 수십 개의 RFC와 수십만 줄의 코드, 끝없는 설정 조합으로 이뤄져 있었고, OpenVPN은 TLS 위에 자체 프레이밍을 얹은 사용자 공간 프로그램이었다. 그는 "몇 천 줄로 읽고 감사할 수 있는 VPN"을 목표로 했다. 마침 시그널의 공동 설계자 트레버 페린(Trevor Perrin)이 TLS의 복잡성에 대한 반성에서 출발해 *Noise 프로토콜 프레임워크*를 다듬고 있었다. 도넨펠드는 그 패턴 하나(IK)에 사전 공유 키를 섞은 Noise_IKpsk2를 골라 WireGuard를 만들었고, 2017년 NDSS에 논문을 발표했다. 리누스 토르발스는 2018년 메일링 리스트에서 OpenVPN과 IPsec의 코드에 비하면 WireGuard는 "예술 작품"이라고 썼고, WireGuard는 2020년 3월 리눅스 5.6에 정식으로 들어갔다. 암호 협상이 아예 없는, 단 하나의 고정된 암호군을 쓰는 프로토콜이 주류 커널에 들어간 것이다.
]

== 왜 또 하나의 핸드셰이크 프레임워크인가

41장에서 본 TLS는 인터넷의 범용 보안 계층이다. 그러나 범용성에는 비용이 있다. 암호군 협상, X.509 인증서 경로 검증, 확장 수십 개, 세션 재개, 버전 호환성 같은 기능은 코드 크기와 공격 면을 키운다. 실제로 TLS의 역사적 취약점 상당수(FREAK, Logjam, 다운그레이드, 재협상 공격)는 *협상 기능 자체*에서 나왔다.

한편 많은 시스템은 그런 범용성이 필요 없다. VPN 두 끝점, 메신저 앱과 그 서버, P2P 노드 둘은 서로의 공개키를 설정 파일이나 이전 연결로 이미 알거나, 적어도 같은 소프트웨어를 쓴다는 것을 안다. 이들에게 필요한 것은 "두 당사자가 디피–헬만(DH)으로 공유 키를 만들고, 그 과정을 해시로 묶고, 결과 키로 AEAD 채널을 연다"는 단순한 뼈대다.

Noise는 그 뼈대를 *정형화*한 것이다. 페린은 핸드셰이크를 몇 개의 기본 동작(토큰)의 나열로 표현하고, 그 나열을 기계적으로 실행하는 상태 기계를 정의했다. 프로토콜 설계자는 토큰 나열(패턴)과 암호 기본 요소(DH 함수, AEAD, 해시)만 고르면 된다. 결과물은 짧고, 분석하기 쉽고, 구현이 서로 호환된다.

#table(
  columns: (auto, 1fr, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*관점*], [*TLS 1.3*], [*Noise 기반 프로토콜*],
  [암호 협상], [암호군·그룹·서명 알고리즘을 매번 협상], [프로토콜 이름에 고정. 협상 없음],
  [신원], [X.509 인증서 체인, PKI], [원시 공개키(32바이트). 신뢰는 응용이 결정],
  [메시지 형식], [확장 가능한 TLV 구조], [고정 길이 필드의 단순 연결],
  [코드 크기], [수만–수십만 줄], [핵심 상태 기계는 수백 줄],
  [주요 사용처], [웹, API, 거의 모든 것], [WireGuard, WhatsApp, Lightning, libp2p, Slack Nebula 등],
)

이 표가 TLS가 나쁘다는 뜻은 아니다. 서로 모르는 수십억 개의 클라이언트와 서버를 잇는 웹에는 PKI와 협상이 필요하다. Noise는 *끝점의 정책이 고정된* 환경을 위한 도구다.

== Noise의 구성 요소

=== 프로토콜 이름

Noise 프로토콜은 이름 하나로 완전히 정해진다.

```text
Noise_XX_25519_ChaChaPoly_BLAKE2s
      ^^ ^^^^^ ^^^^^^^^^^ ^^^^^^^
      |    |       |         해시 함수
      |    |       AEAD (ChaCha20-Poly1305)
      |    DH 함수 (X25519)
      핸드셰이크 패턴
```

명세가 정의한 기본 요소는 DH로 `25519`(X25519)와 `448`(X448), AEAD로 `ChaChaPoly`와 `AESGCM`, 해시로 `SHA256`, `SHA512`, `BLAKE2s`, `BLAKE2b`다. 이 이름 문자열 자체가 핸드셰이크 해시의 초기값이 된다. 즉 두 당사자가 서로 다른 프로토콜을 쓰려 하면 첫 번째 암호화된 메시지에서 즉시 실패한다. 협상이 없는 대신 *불일치가 조용히 넘어갈 수도 없다*.

=== 토큰

핸드셰이크 메시지는 다음 토큰들의 나열이다. 소문자 `e`는 임시(ephemeral) 키, `s`는 정적(static) 키를 뜻한다.

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*토큰*], [*보내는 쪽이 하는 일*],
    [`e`], [새 임시 키 쌍을 만들고 공개키를 *평문으로* 보낸다. 해시 $h$ 에 섞는다.],
    [`s`], [자신의 정적 공개키를 보낸다. 이미 키가 있으면 *암호화해서* 보낸다(`EncryptAndHash`).],
    [`ee`], [$"DH"(e_"me", e_"peer")$ 결과를 체이닝 키에 섞는다(`MixKey`).],
    [`es`], [개시자의 `e`와 응답자의 `s` 사이 DH. 개시자는 $"DH"(e_i, s_r)$, 응답자는 $"DH"(s_r, e_i)$.],
    [`se`], [개시자의 `s`와 응답자의 `e` 사이 DH.],
    [`ss`], [두 정적 키 사이 DH.],
    [`psk`], [사전 공유 대칭 키를 섞는다(`MixKeyAndHash`).],
  ),
  caption: [Noise 토큰. 두 글자 토큰의 첫 글자는 항상 개시자, 둘째 글자는 응답자의 키를 가리킨다.],
)

두 글자 토큰의 읽는 법이 핵심이다. `es`는 "보내는 사람의 `e`, 받는 사람의 `s`"가 *아니라*, "개시자의 `e`, 응답자의 `s`"다. 그래서 응답자가 보내는 메시지에 `es`가 있어도 의미는 같다. 이 약속 덕분에 패턴을 보면 어떤 키 조합이 섞였는지 바로 알 수 있다.

=== 메시지 패턴

패턴은 사전 메시지(pre-message)와 메시지 줄들로 이뤄진다. 화살표 `->`는 개시자에서 응답자로, `<-`는 그 반대다. `...` 위의 줄은 핸드셰이크 전에 상대가 이미 아는 키다.

```text
XX:                       IK:
  -> e                      <- s
  <- e, ee, s, es           ...
  -> s, se                  -> e, es, s, ss
                            <- e, ee, se
```

패턴 이름의 두 글자는 각각 개시자와 응답자의 정적 키가 어떻게 전달되는지를 나타낸다.

- `N`: 정적 키 없음(No static key).
- `K`: 상대가 미리 앎(Known).
- `X`: 핸드셰이크 중에 전송(Xmitted).
- `I`: 개시자의 정적 키를 *즉시*(Immediately) 전송 — 첫 메시지에 실리므로 신원 은닉이 약하다.

그래서 `NN`은 익명 DH, `XX`는 양쪽 다 핸드셰이크 중 정적 키를 교환, `IK`는 개시자는 즉시 보내고 응답자 키는 미리 앎, `XK`는 응답자 키는 미리 알고 개시자 키는 나중에 보냄을 뜻한다. 명세는 12개의 기본 상호작용 패턴(NN, NK, NX, KN, KK, KX, XN, XK, XX, IN, IK, IX)과 3개의 일방향 패턴(N, K, X)을 정의한다. 일방향 패턴은 수신자가 응답하지 않는 파일 암호화나 메시지 봉인에 쓴다.

== 상태 기계: 세 개의 객체

Noise 명세의 아름다움은 위 토큰들이 단 세 개의 객체 위에서 기계적으로 실행된다는 점이다.

#figure(
  image("/figures/ch43/noise-state.svg", width: 92%),
  caption: [Noise 내부 상태의 계층. `HandshakeState`가 `SymmetricState`를, 그것이 다시 `CipherState`를 감싼다.],
)

=== CipherState

`CipherState`는 대칭 키 $k$ (없을 수도 있음)와 64비트 논스 카운터 $n$ 을 가진다. `EncryptWithAd(ad, p)`는 $k$ 가 있으면 $"AEAD"(k, n, "ad", p)$ 를 계산하고 $n$ 을 1 늘린다. $k$ 가 아직 없으면 평문을 그대로 돌려준다. 바로 이 "키가 없으면 평문" 규칙 덕분에, 첫 메시지의 `e`처럼 아직 DH가 없는 단계에서도 같은 코드가 동작한다.

ChaChaPoly의 96비트 논스는 32비트 0 뒤에 $n$ 을 리틀 엔디언 64비트로 붙여 만든다. AESGCM은 빅 엔디언을 쓴다. 논스가 메시지마다 1씩 늘어나므로 20장의 논스 재사용 문제는 구조적으로 일어나지 않는다. $n = 2^(64) - 1$ 은 예약되어 있어 그 전에 키를 바꿔야 한다.

=== SymmetricState

`SymmetricState`는 `CipherState`와 함께 *체이닝 키*(chaining key) $c k$ 와 *핸드셰이크 해시* $h$ 를 가진다.

#definition("SymmetricState의 연산")[
  - `InitializeSymmetric(name)`: 프로토콜 이름이 해시 길이 $"HASHLEN"$ 이하이면 0으로 채워 $h$ 로, 아니면 $h = H("name")$. $c k = h$.
  - `MixHash(data)`: $h <- H(h || "data")$.
  - `MixKey(ikm)`: $(c k, k) <- "HKDF"(c k, "ikm")$ 의 두 출력. $n <- 0$.
  - `MixKeyAndHash(ikm)`: HKDF로 세 출력 $(c k, t, k)$ 를 만들고 `MixHash(t)`. psk 처리에 쓴다.
  - `EncryptAndHash(p)`: $c = "EncryptWithAd"(h, p)$, `MixHash(c)`. 연관 데이터로 *지금까지의 전사 해시* $h$ 를 쓴다.
  - `Split()`: $(k_1, k_2) <- "HKDF"(c k, epsilon)$, 두 방향의 `CipherState`를 돌려준다.
]

여기서 두 가지 설계가 빛난다. 첫째, $h$ 는 핸드셰이크에서 오간 *모든 바이트*(프로토콜 이름, 프롤로그, 공개키, 암호문)를 누적한다. 그리고 모든 암호화가 $h$ 를 AAD로 쓴다. 따라서 중간자가 한 비트라도 바꾸면 그 다음 암호문의 태그 검증이 실패한다. TLS 1.3의 Finished 메시지가 하는 일을 Noise는 매 메시지마다 한다.

둘째, 체이닝 키 $c k$ 는 DH 결과가 나올 때마다 HKDF로 "누적"된다. 최종 세션 키는 $"ee"$, $"es"$, $"se"$ 등 *모든 DH 결과*에 의존한다. 그중 하나라도 공격자가 모르면 세션 키도 모른다. 이것이 Noise 보안 논증의 기본 직관이다.

여기서의 HKDF는 28장에서 본 RFC 5869 HKDF를 HMAC과 선택한 해시로 구성한 것이다. 명세는 $"HKDF"(c k, "ikm")$ 을 "$c k$ 를 솔트로, ikm을 입력으로 추출한 뒤 출력 2개 또는 3개를 확장"으로 정의한다.

=== HandshakeState

`HandshakeState`는 `SymmetricState`와 함께 네 개의 키 $s$, $e$, $r s$, $r e$ (내 정적·임시, 상대 정적·임시)와 남은 메시지 패턴을 가진다. `WriteMessage(payload)`는 다음 메시지 줄의 토큰을 순서대로 처리하고 마지막에 `EncryptAndHash(payload)`를 붙인다. `ReadMessage`는 그 역이다. 패턴이 끝나면 `Split()`으로 전송 단계로 넘어간다.

#definition("프롤로그(prologue)")[
  핸드셰이크 전에 두 당사자가 `MixHash(prologue)`로 섞는 임의의 바이트열. 전송되지는 않는다. 예컨대 상위 프로토콜이 협상한 버전 정보나 이전 단계의 메시지를 프롤로그에 넣으면, 공격자가 그것을 바꿨을 때 핸드셰이크가 실패한다. Noise가 "협상은 없지만 협상 결과를 묶을 수는 있게" 하는 장치다.
]

== Noise_XX: 서로 모르는 두 당사자

#figure(
  image("/figures/ch43/noise-xx.svg", width: 94%),
  caption: [Noise_XX 의 메시지 흐름. 세 번의 메시지로 상호 인증과 전방 안전성을 얻는다.],
)

XX는 가장 범용적인 패턴이다. 양쪽 모두 상대의 정적 키를 모르는 상태에서 시작해, 핸드셰이크 중 서로의 정적 키를 *암호화해서* 교환한다. 단계를 따라가 보자.

+ *`-> e`*: 개시자가 임시 키 $e_i$ 를 만들어 평문으로 보낸다. 이 메시지의 페이로드는 아직 키가 없으므로 평문이다.
+ *`<- e, ee, s, es`*: 응답자가 $e_r$ 를 보내고, $"DH"(e_i, e_r)$ 를 섞는다. 이제 키가 생겼으므로 자신의 정적 공개키 $s_r$ 를 *암호화해서* 보낸다. 이어 $"DH"(e_i, s_r)$ 를 섞는다. 개시자는 이것을 복호화하며 $s_r$ 을 알게 되고, `es`를 계산해 뒤이은 페이로드 태그가 통과하면 "상대가 $s_r$ 의 비밀키를 갖고 있다"는 것을 확인한다.
+ *`-> s, se`*: 개시자가 $s_i$ 를 암호화해 보내고 $"DH"(s_i, e_r)$ 를 섞는다. 응답자는 이를 통해 개시자를 인증한다.

메시지 크기를 세 보자(X25519, 태그 16바이트, 빈 페이로드). 첫 메시지는 `e` 32바이트뿐이다. 둘째는 `e` 32 + 암호화된 `s` 32+16 + 빈 페이로드의 태그 16 = 96바이트. 셋째는 암호화된 `s` 48 + 태그 16 = 64바이트. 아래 실습의 테스트가 정확히 이 값 `[32, 96, 64]`를 확인한다.

XX의 특징은 다음과 같다.

- *상호 인증*: 셋째 메시지 이후 양쪽이 서로의 정적 키 소유를 확인한다.
- *전방 안전성*: 세션 키는 `ee`에 의존하므로, 나중에 정적 키가 모두 유출되어도 과거 세션은 안전하다.
- *신원 은닉*: 응답자의 정적 키는 둘째 메시지에서 암호화되지만 *능동적* 공격자는 자기 $e$ 로 개시자 역할을 해서 응답자의 신원을 알아낼 수 있다. 개시자의 정적 키는 응답자를 인증한 *뒤*에 보내므로 능동 공격자에게도 숨겨진다.
- *왕복 비용*: 개시자가 데이터를 보내려면 1.5 RTT가 지나야 한다(셋째 메시지에 실어 보냄).

libp2p(IPFS, 이더리움 합의 계층 등)는 Noise_XX를 기본 보안 채널로 쓴다. 노드는 서로의 신원을 미리 모르지만, 핸드셰이크 페이로드에 libp2p 신원 키 서명을 실어 Noise 정적 키와 피어 ID를 묶는다.

== Noise_IK: 상대를 미리 알 때

#figure(
  image("/figures/ch43/noise-ik.svg", width: 94%),
  caption: [Noise_IK. 응답자의 정적 키를 미리 알면 첫 메시지부터 암호화된 데이터를 보낼 수 있다.],
)

개시자가 응답자의 정적 공개키를 이미 안다면(설정 파일, 지난번 XX 연결, 서버 키 고정), 첫 메시지에서 바로 `es`를 계산할 수 있다. 응답자의 키 $s_r$ 은 사전 메시지 `<- s`로 $h$ 에 미리 섞인다.

+ *`-> e, es, s, ss`*: 개시자가 $e_i$ 를 보내고 $"DH"(e_i, s_r)$ 로 키를 만든 뒤, 자기 정적 키를 암호화해 보내고 $"DH"(s_i, s_r)$ 를 섞는다. 페이로드는 이미 암호화된다.
+ *`<- e, ee, se`*: 응답자가 $e_r$ 을 보내고 `ee`, `se`를 섞는다. 이제 세션 키는 임시 키에도 의존하므로 전방 안전하다.

1 RTT 만에 상호 인증과 전방 안전한 채널이 생긴다. 대가는 무엇인가?

- *첫 페이로드의 약한 보장*: 첫 메시지의 페이로드는 `es`, `ss`로만 보호된다. 응답자의 정적 키 $s_r$ 이 나중에 유출되면 `es`가 깨지고, $s_i$ 까지 유출되면 첫 페이로드를 복호화할 수 있다. 즉 첫 페이로드는 응답자 키에 대해 전방 안전하지 않다. 또 공격자가 첫 메시지를 *재전송*하면 응답자는 같은 페이로드를 다시 받는다. TLS 1.3 0-RTT와 같은 문제다.
- *키 손상 사칭*(KCI, key compromise impersonation): 응답자의 비밀키 $s_r$ 을 훔친 공격자는 `es`와 `ss` 중 `es`는 계산할 수 있지만 `ss`는 $s_i$ 없이 계산할 수 없다. `ss` 덕분에 첫 메시지 단계에서도 개시자 사칭이 어렵다. 반대로 `ss`가 없는 패턴(예: `NK`)이라면 상황이 다르다. 이렇게 토큰 하나가 성질을 바꾼다.
- *개시자 신원 노출*: $s_i$ 는 `es`로 암호화되므로 수동 공격자에게는 숨겨지지만, $s_r$ 을 훔친 공격자는 과거 기록된 핸드셰이크에서 개시자 신원을 복원할 수 있다.

=== Noise Pipes와 폴백

WhatsApp은 2016년 종단간 암호화 백서에서 클라이언트–서버 연결에 *Noise Pipes*를 쓴다고 밝혔다. 첫 연결은 XX로 하고 서버 정적 키를 저장한다. 다음부터는 IK로 1-RTT 연결을 시도한다. 서버가 키를 바꿨다면 IK 첫 메시지를 복호화하지 못하므로, 서버는 받은 $e_i$ 를 재활용해 `XXfallback` 패턴으로 응답한다. 정상 경로는 빠르고, 예외 경로도 왕복을 크게 늘리지 않는다.

#table(
  columns: (auto, auto, auto, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*패턴*], [*메시지*], [*첫 데이터*], [*대표 사용처*],
  [NN], [2], [1 RTT], [익명 DH(인증은 상위 계층)],
  [NK], [2], [0-RTT], [클라이언트 익명, 서버 키 고정],
  [XK], [3], [1.5 RTT], [Lightning Network BOLT \#8 (개시자 신원 강력 은닉)],
  [XX], [3], [1.5 RTT], [libp2p, Noise Pipes 첫 연결],
  [IK], [2], [0-RTT], [WireGuard(IKpsk2), Noise Pipes 재연결],
  [KK], [2], [0-RTT], [서로 키를 아는 두 장치],
)

== 한 단계씩 따라가기: IK의 상태 변화

패턴을 읽는 것과 상태 기계가 실제로 무엇을 계산하는지 아는 것은 다르다. Noise_IK의 첫 메시지를 개시자 관점에서 한 줄씩 추적해 보자. 해시 길이는 BLAKE2s의 32바이트다.

#table(
  columns: (auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*단계*], [*동작*], [*상태 변화*],
  [초기화], [`InitializeSymmetric`], [이름이 32바이트를 넘으므로 $h = H("Noise_IK_25519_ChaChaPoly_BLAKE2s")$, $c k = h$, $k$ 없음],
  [프롤로그], [`MixHash(prologue)`], [$h <- H(h || "prologue")$ (비어 있어도 수행)],
  [사전 메시지 `<- s`], [`MixHash(s_r)`], [$h <- H(h || s_r)$ — 응답자 키를 전사에 고정],
  [`e`], [키 생성, 전송], [$h <- H(h || e_i)$, 와이어에 32바이트],
  [`es`], [`MixKey(DH(e_i, s_r))`], [$(c k, k) <- "HKDF"(c k, "dh")$, $n = 0$ — 이제 키가 있다],
  [`s`], [`EncryptAndHash(s_i)`], [$c = "AEAD"_k (0, h, s_i)$ 48바이트, $h <- H(h || c)$],
  [`ss`], [`MixKey(DH(s_i, s_r))`], [$c k$, $k$ 갱신, $n = 0$],
  [페이로드], [`EncryptAndHash(p)`], [$|p| + 16$ 바이트, $h$ 갱신],
)

몇 가지를 눈여겨보자. 첫째, `MixKey`마다 $n$ 이 0으로 돌아가지만 $k$ 도 새로 바뀌므로 $(k, n)$ 쌍은 반복되지 않는다. 둘째, 암호화된 정적 키의 AAD는 그 시점의 $h$ 이므로, 공격자가 $e_i$ 를 바꿔치면 $h$ 가 달라져 응답자의 복호화가 실패한다. 셋째, 응답자는 같은 계산을 거꾸로 한다. $e_i$ 를 읽어 $h$ 에 섞고, $"DH"(s_r, e_i)$ 를 계산해 같은 $k$ 를 얻고, 암호문을 복호화해 $s_i$ 를 얻은 뒤 $"DH"(s_r, s_i)$ 를 계산한다. 두 당사자의 상태는 완전히 같은 경로를 밟는다. 어느 한 바이트라도 어긋나면 다음 AEAD에서 멈춘다.

이 표는 Noise가 왜 "코드 수백 줄"로 구현되는지 보여 준다. 모든 패턴은 같은 여섯 가지 동작(MixHash, MixKey, EncryptAndHash, DecryptAndHash, DH, Split)의 서로 다른 나열일 뿐이다.

=== psk 수정자

`psk` 토큰은 패턴 이름 뒤의 *수정자*로 붙는다. `psk0`은 첫 메시지 맨 앞에, `pskN`($N >= 1$)은 $N$ 번째 메시지 맨 끝에 `psk` 토큰을 넣는다. psk가 들어간 핸드셰이크에서는 `e` 토큰도 `MixHash(e)`에 더해 `MixKey(e)`를 수행한다. psk가 섞이면 DH 전에도 암호화 키 $k$ 가 생기는데, 이 키가 psk에만 의존하면 같은 psk를 쓰는 여러 핸드셰이크에서 같은 $(k, n)$ 쌍이 재사용될 수 있다. 매번 새로운 임시 공개키를 섞어 두면 암호화 키가 세션마다 무작위화되어 이런 키·논스 재사용이 막힌다.

psk의 위치는 보장을 바꾼다. `psk0`이라면 첫 메시지부터 psk가 섞여 psk를 모르는 사람은 첫 페이로드를 읽을 수 없다. WireGuard가 고른 `psk2`는 둘째 메시지 끝에 섞으므로, 첫 메시지의 신원 정보 보호는 DH에만 의존하지만 최종 세션 키는 psk에 의존한다. 도넨펠드는 psk를 "양자 이후에도 남는 대칭 비밀"로 의도했으므로, 세션 키가 psk에 의존한다는 점이 중요했다.

=== Noise의 다른 쓰임새

#table(
  columns: (auto, auto, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*시스템*], [*패턴*], [*비고*],
  [WireGuard], [IKpsk2], [커널 VPN. 리눅스, 윈도, macOS, 안드로이드 등],
  [WhatsApp 클라이언트–서버], [Noise Pipes(XX, IK, XXfallback)], [메시지 종단간 암호화(시그널 프로토콜)와는 별도 계층],
  [Lightning Network], [XK (secp256k1, ChaChaPoly, SHA256)], [BOLT \#8. 노드 공개키는 미리 앎],
  [libp2p], [XX], [IPFS, 이더리움 합의 계층 노드 통신],
  [Slack Nebula], [IX], [오버레이 네트워크. 인증서는 Nebula 자체 형식],
  [I2P NTCP2], [XK 변형], [익명 네트워크의 TCP 전송],
)

Lightning이 secp256k1을 DH 함수로 쓰는 것에서 보듯, Noise는 정해진 기본 요소 밖의 함수도 같은 틀로 쓸 수 있다. 다만 그런 변형은 "Noise 호환"이 아니라 "Noise 기반"이며, 상호 운용성은 각 프로토콜 명세가 따로 정한다.

== 보안 성질을 읽는 법

Noise 명세는 각 패턴의 각 메시지 페이로드에 대해 *출처 인증 수준*(0–2)과 *수신자 기밀성 수준*(0–5)을 표로 제시한다. 숫자를 외울 필요는 없고, 그 밑에 있는 원리를 이해하면 된다.

#theorem("DH 조합으로 보는 직관")[
  메시지 페이로드를 보호하는 키는 그때까지 섞인 모든 DH 결과에 의존한다. 공격자가 그 키를 얻으려면 섞인 *모든* DH 결과를 계산할 수 있어야 한다. 따라서
  - `ee`가 섞였으면 전방 안전성: 임시 키는 핸드셰이크 뒤 지워지므로, 나중에 정적 키가 모두 유출되어도 `ee`는 복원되지 않는다.
  - `es`(또는 `se`)가 섞였으면 해당 정적 키 소유자만 복호화할 수 있다(수신자 기밀성), 그리고 그 메시지를 읽고 답한 쪽은 정적 키를 가졌음이 증명된다.
  - `ss`가 섞였으면 KCI 저항: 한쪽 정적 키만 훔친 공격자는 계산할 수 없다.
]

이런 성질들은 형식 검증 도구로 기계적으로 확인되었다. 코베이시(Kobeissi), 니콜라스(Nicolas), 바르가반(Bhargavan)의 Noise Explorer(2019)는 ProVerif로 모든 기본 패턴의 성질을 검증하고, 명세의 표가 맞음을 확인했다. 이런 검증 가능성이 Noise의 가장 큰 장점 가운데 하나다.

#warning[
  Noise는 *정적 공개키가 누구 것인지*는 말해 주지 않는다. "상대가 $s_r$ 의 비밀키를 가졌다"까지가 Noise의 보장이고, "$s_r$ 이 정말 우리 회사 VPN 서버의 키인가"는 응용의 몫이다. WireGuard는 설정 파일에 키를 적게 하고, libp2p는 피어 ID 서명을 싣고, WhatsApp은 서버 키를 앱에 넣는다. 정적 키 검증을 빠뜨린 Noise 구현은 누구와 안전한 채널을 만들었는지 모르는 셈이다.
]

== Rust 실습: snow로 핸드셰이크 돌리기

`snow`는 Noise 명세를 따르는 대표적 Rust 구현이다. 프로토콜 이름 문자열을 파싱해 `Builder`를 만들고, 정적 키와 (필요하면) 상대 공개키, psk를 넣어 개시자 또는 응답자 `HandshakeState`를 만든다. 핸드셰이크가 끝나면 `into_transport_mode()`로 `TransportState`를 얻는다.

#lab("Noise_XX 와 Noise_IK")[
  crate `ch43-noise` 는 `snow` 0.9 를 사용한다. `handshake.rs` 는 XX·IK 핸드셰이크와 전송 단계를, `wg.rs` 는 WireGuard 식 IKpsk2 와 재전송 창을 구현한다. 테스트는 `./scripts/ctest.sh ch43-noise` 로 실행한다.
]

#code-file("/code/crates/ch43-noise/src/handshake.rs")

코드를 짚어 보자.

- `step` 함수는 한쪽의 `write_message`와 다른 쪽의 `read_message`를 짝지은 것이다. 실제 네트워크라면 그 사이에 `wire[..n]`이 소켓으로 간다. snow는 출력 버퍼 크기를 호출자가 정하게 하며, Noise 메시지 최대 길이는 65535바이트다.
- `run_xx`는 세 번 `step`을 부른다. 메시지 방향이 패턴과 어긋나면(예: 응답자가 먼저 쓰기) snow는 오류를 돌려준다. 상태 기계가 패턴을 강제한다.
- `run_ik`에서 개시자만 `remote_public_key`를 설정한다. 응답자는 첫 메시지를 읽으며 개시자의 정적 키를 알게 된다.
- 테스트 `ik_wrong_responder_key_fails`는 개시자가 엉뚱한 응답자 키를 믿을 때 첫 메시지 복호화가 실패함을 보인다. 이것이 IK의 "응답자 인증"이다.
- `tampered_transport_rejected`는 전송 단계의 한 비트 변조가 AEAD 태그 검증에서 걸림을 보인다.

실행 결과:

```text
$ ./scripts/ctest.sh ch43-noise
running 6 tests
......
test result: ok. 6 passed; 0 failed
```

`xx_mutual_auth` 테스트는 `get_remote_static()`으로 서로의 정적 공개키를 확인한다. 실제 응용이라면 이 값을 허용 목록과 비교하는 것이 바로 앞의 경고가 말한 "정적 키 검증"이다.

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*snow API*], [*Noise 명세 대응*],
    [`Builder::new(params)`], [프로토콜 이름 → `InitializeSymmetric`],
    [`.prologue(bytes)`], [`MixHash(prologue)`],
    [`.local_private_key`, `.remote_public_key`], [$s$, $r s$ 와 사전 메시지],
    [`.psk(위치, 키)`], [`psk` 토큰 수정자],
    [`write_message` / `read_message`], [`WriteMessage` / `ReadMessage`],
    [`get_handshake_hash()`], [최종 $h$ — 채널 바인딩에 사용],
    [`into_transport_mode()`], [`Split()`],
    [`TransportState::rekey_outgoing()`], [`Rekey()`: $k <- "ENCRYPT"(k, 2^(64)-1, epsilon, 0^(32))$],
  ),
  caption: [snow API 와 Noise 명세의 대응],
)

`get_handshake_hash()`가 주는 최종 $h$ 는 핸드셰이크 전체를 요약하는 값이다. 상위 프로토콜이 이 값에 서명하거나 사용자에게 짧은 지문으로 보여 주면 *채널 바인딩*이 된다. 예컨대 Noise 채널 위에서 비밀번호 인증을 할 때 $h$ 를 함께 넣으면, 다른 채널로 인증 메시지를 옮기는 중계 공격을 막을 수 있다.

== WireGuard: Noise로 만든 VPN

WireGuard는 리눅스 커널의 가상 네트워크 인터페이스(`wg0`)로 동작한다. 사용자는 자기 비밀키와 상대 피어들의 공개키, 각 피어에 허용할 IP 대역(`AllowedIPs`), 끝점 주소를 설정한다. 이것이 전부다. 암호 선택지는 없다.

```text
[Interface]
PrivateKey = (base64 32바이트)
ListenPort = 51820

[Peer]
PublicKey  = (base64 32바이트)
PresharedKey = (선택, base64 32바이트)
AllowedIPs = 10.0.0.2/32
Endpoint   = 203.0.113.5:51820
```

=== 암호 키 라우팅

WireGuard의 핵심 개념은 *암호 키 라우팅*(cryptokey routing)이다. 송신 시에는 패킷의 목적지 IP로 `AllowedIPs`를 조회해 어느 피어(즉 어느 공개키)에게 암호화해 보낼지 정한다. 수신 시에는 복호화에 성공한 피어의 `AllowedIPs`에 내부 패킷의 출발지 IP가 들어 있는지 확인한다. 들어 있지 않으면 버린다. 그래서 "이 패킷이 10.0.0.2에서 왔다"는 사실이 곧 "10.0.0.2에 대응하는 공개키 소유자가 보냈다"는 사실과 같아진다. 방화벽 규칙을 IP가 아니라 *키*에 대해 쓰는 셈이다.

=== 핸드셰이크

#figure(
  image("/figures/ch43/wg-handshake.svg", width: 94%),
  caption: [WireGuard 의 1-RTT 핸드셰이크. 부하가 높을 때만 쿠키 왕복이 끼어든다.],
)

WireGuard의 핸드셰이크는 `Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s`이다. 프롤로그로 식별 문자열 `"WireGuard v1 zx2c4 Jason@zx2c4.com"`을 섞는다. `psk2`는 둘째 메시지 끝에 psk를 섞으라는 뜻이다. psk를 설정하지 않으면 32바이트 0을 쓴다.

개시 메시지(148바이트)에는 메시지 유형과 발신자 인덱스, 임시 공개키, 암호화된 정적 키, 그리고 암호화된 *TAI64N 타임스탬프*가 실린다. 응답 메시지(92바이트)에는 임시 공개키와 빈 페이로드의 태그가 실린다. 두 메시지 모두 끝에 `mac1`, `mac2` 필드가 붙는다.

#table(
  columns: (auto, 1fr),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*장치*], [*목적*],
  [TAI64N 타임스탬프], [IK 첫 메시지 재전송 방지. 응답자는 피어별로 가장 큰 타임스탬프를 기억하고 그보다 작거나 같으면 무시한다.],
  [`mac1`], [응답자 공개키에서 유도한 키로 계산한 MAC. 응답자 공개키를 모르는 사람의 패킷을 DH 계산 없이 즉시 버린다. 스캐너에게 WireGuard는 "닫힌 포트"처럼 보인다.],
  [`mac2` 와 쿠키], [부하가 높을 때 응답자는 핸드셰이크 대신 쿠키 응답을 보낸다. 쿠키는 개시자 IP에 묶인 값으로, 다음 시도의 `mac2`에 쓴다. 출발지 IP 위조 DoS를 막는다.],
  [수신자 인덱스], [전송 패킷이 어느 세션 키에 속하는지 찾는 32비트 무작위 값. 공개키 대신 써서 신원을 숨긴다.],
)

쿠키 응답은 XChaCha20-Poly1305로 암호화되며, 개시 메시지의 `mac1`을 AAD로 써서 위조된 쿠키 응답 주입을 막는다. 쿠키 비밀은 2분마다 바뀐다. 이 설계는 IKEv2의 쿠키(44장)에서 아이디어를 얻었지만, 쿠키 자체를 암호화해 중간 관찰자가 쿠키를 훔쳐 쓰지 못하게 한 점이 다르다.

=== 전송 데이터와 타이머

전송 패킷은 유형(4바이트), 수신자 인덱스(4바이트), 64비트 카운터, ChaCha20-Poly1305 암호문으로 이뤄진다. 카운터는 Noise의 논스 그대로다. UDP는 순서를 보장하지 않으므로 수신자는 *슬라이딩 창*으로 재전송을 막으면서 재정렬은 허용한다(아래 실습).

WireGuard에는 연결 상태나 협상 메시지가 없는 대신 몇 개의 상수 타이머가 있다.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*상수*], [*값*], [*의미*],
    [`REKEY_AFTER_TIME`], [120초], [세션 키가 이보다 오래되면 개시자가 새 핸드셰이크를 시작],
    [`REJECT_AFTER_TIME`], [180초], [이보다 오래된 키로는 송수신하지 않음],
    [`REKEY_AFTER_MESSAGES`], [$2^(60)$], [메시지 수 기준 재협상],
    [`REJECT_AFTER_MESSAGES`], [$2^(64) - 2^(13) - 1$], [카운터 한계 직전 차단],
    [`REKEY_TIMEOUT`], [5초], [핸드셰이크 응답이 없을 때 재시도 간격],
    [`KEEPALIVE_TIMEOUT`], [10초], [받기만 하고 보낼 것이 없을 때 빈 패킷 전송],
  ),
  caption: [WireGuard 의 주요 타이머(백서 기준)],
)

2분마다 새 핸드셰이크를 하므로 세션 키 수명이 짧고, 임시 키는 메모리에서 곧 지워진다. 전방 안전성이 분 단위로 갱신되는 셈이다. 사용자는 이런 동작을 전혀 신경 쓰지 않는다. "연결"이라는 개념 자체가 없고, 보낼 패킷이 생기면 필요할 때 핸드셰이크가 일어난다.

=== 침묵하는 프로토콜

WireGuard는 인증되지 않은 패킷에 *절대 응답하지 않는다*. `mac1`이 틀린 개시 메시지, 모르는 인덱스의 전송 패킷은 조용히 버려진다. 따라서 공격자는 포트 스캔으로 WireGuard의 존재를 알아내기 어렵고, 응답자의 CPU를 DH 계산으로 소진시키기도 어렵다. 이 "침묵" 원칙은 IPsec IKE 데몬이 인증 전에 많은 계산과 상태 할당을 하던 것과 대조된다.

=== 재전송 창 구현

#code-file("/code/crates/ch43-noise/src/wg.rs")

`ReplayWindow`는 지금까지 본 가장 큰 카운터 `top`과, `top`에서 0–63 떨어진 카운터를 받았는지 기록하는 64비트 비트맵이다. 새 카운터가 `top`보다 크면 비트맵을 밀고 기록한다. 작으면 창 안에서 아직 받지 않은 것만 허용한다. 창 밖의 오래된 카운터는 거부한다. 실제 WireGuard 구현(RFC 6479 방식)은 수천 비트의 창을 쓰지만 원리는 같다.

#warning[
  재전송 창은 반드시 *AEAD 검증에 성공한 뒤*에 갱신해야 한다. 검증 전에 카운터를 기록하면, 공격자가 아주 큰 카운터를 단 위조 패킷 하나로 창을 앞으로 밀어 정상 패킷을 모두 "너무 오래됨"으로 거부하게 만들 수 있다. 위 코드의 `accept`는 검증 후에 호출된다고 가정한다.
]

`ikpsk2` 함수와 `psk_must_match` 테스트는 psk가 다르면 *둘째 메시지*에서 실패함을 보인다. `psk2` 수정자가 둘째 메시지 끝에서 psk를 섞기 때문이다. 응답자는 첫 메시지를 정상적으로 처리하고, 개시자가 응답을 복호화하지 못한다.

== WireGuard의 형식 분석과 알려진 한계

WireGuard는 처음부터 형식 분석을 염두에 두고 설계되었다. 도넨펠드와 밀너(Milner)는 Tamarin 증명기로 핸드셰이크의 키 비밀성, 인증, 전방 안전성, KCI 저항을 기호적 모델에서 검증했다. 립(Lipp), 블랑셰(Blanchet), 바르가반은 2019년 CryptoVerif로 계산적 모델에서의 증명을 내놓았고, 다울링(Dowling)과 패터슨(Paterson)은 2018년 핸드셰이크에 대한 계산적 분석을 발표하며 키 확인 메시지 관련 미세한 이슈를 지적했다.

그럼에도 알려진 한계가 있다.

- *신원 은닉의 한계*: 응답자 정적 키가 유출되면 과거에 기록한 개시 메시지를 복호화해 개시자 신원(정적 공개키)을 알 수 있다.
- *고정 IP 상태*: 서버는 피어의 마지막 끝점 IP를 기억하므로, 프라이버시 측면에서 상용 VPN 업체들은 별도의 키 순환이나 이중 NAT 같은 장치를 덧붙였다.
- *양자 내성 부재*: 모든 DH가 X25519이므로, 오늘 기록한 트래픽을 미래의 양자 컴퓨터가 복호화할 수 있다(지금 수확, 나중 복호화). WireGuard는 이에 대한 완화책으로 psk를 제공한다. psk를 별도의 양자 내성 수단으로 배포하면 세션 키는 psk에 의존하므로 DH가 깨져도 안전하다.

=== 양자 내성 WireGuard

휠싱(Hülsing), 닝(Ning), 슈바베(Schwabe), 베버(Weber), 짐머만(Zimmermann)은 2021년 IEEE S&P에서 "Post-Quantum WireGuard"를 발표했다. DH 대신 KEM을 쓰도록 핸드셰이크를 재구성했는데, 정적 키 쪽에는 공개키가 크지만 암호문이 작은 Classic McEliece를, 임시 키 쪽에는 Saber 변형을 써서 개시 메시지가 UDP 패킷 하나에 들어가도록 했다. 이 연구를 바탕으로 한 *Rosenpass* 프로젝트는 WireGuard 옆에서 양자 내성 키 교환을 돌려 그 결과를 주기적으로 WireGuard의 psk 자리에 넣는 방식으로 배포되고 있다. WireGuard 코드를 바꾸지 않고 psk 슬롯만 활용하는 실용적 접근이다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*방식*], [*장점*], [*단점*],
    [수동 psk 배포], [WireGuard 그대로 사용], [키 배포·교체를 운영자가 관리],
    [Rosenpass 등 외부 PQ 교환 → psk], [자동 갱신, 하이브리드 보안], [별도 데몬·포트],
    [핸드셰이크 자체를 KEM화(PQWG)], [설계가 깔끔], [기존 WireGuard와 비호환],
  ),
  caption: [WireGuard 에 양자 내성을 더하는 방법],
)

Noise 쪽에서도 KEM 토큰을 추가하는 확장 제안(PQNoise, 안젤(Angel) 등 2022)이 있었다. DH의 `es`가 "상대 정적 키로의 암호화 + 공유 비밀"이라는 두 역할을 한 번에 하는 반면, KEM은 캡슐화 방향이 한쪽뿐이라 토큰 의미를 다시 정의해야 한다. 이것이 DH 기반 프로토콜을 KEM 기반으로 옮길 때 일반적으로 부딪히는 문제다(60장의 ML-KEM, 65장의 하이브리드 이행 참고).

== 공격과 함정

#warning[
  *정적 키를 임시 키처럼 쓰지 말 것.* Noise 구현에서 `e`를 생성하지 않고 고정값을 재사용하면 `ee`가 사실상 `ss`가 되어 전방 안전성이 사라진다. 특히 임베디드 기기에서 난수 생성기가 부팅 직후 엔트로피가 없어 같은 `e`를 만드는 사고가 반복되어 왔다(69장).
]

#warning[
  *핸드셰이크 페이로드의 보장 수준을 확인할 것.* IK·NK의 첫 페이로드는 재전송될 수 있고, 응답자 키 유출 시 전방 안전하지 않다. 결제 요청처럼 멱등이 아닌 명령을 첫 페이로드에 싣지 않는다. TLS 1.3 0-RTT와 같은 원칙이다.
]

#warning[
  *저차 점 검사.* X25519 DH 결과가 모두 0이 되는 저차 공개키를 받으면, 상대는 결과 키를 예측할 수 있다. Noise 명세는 이런 값을 거부하는 것을 허용(선택 사항)하며, WireGuard는 DH 결과가 0이면 핸드셰이크를 중단한다. 직접 Noise를 구현할 때도 이 검사를 넣는다(35–36장).
]

#warning[
  *재협상 타이머를 끄지 말 것.* 세션 키를 오래 쓰면 카운터 한계와 전방 안전성 창이 함께 커진다. WireGuard를 흉내 낸 자체 프로토콜들이 "연결 유지"를 위해 재키잉을 생략하는 일이 흔하다.
]

== 요약

- Noise는 DH와 해시, AEAD로 핸드셰이크를 짓는 *패턴 언어*이며, 프로토콜 이름 하나가 패턴과 암호 기본 요소를 완전히 정한다. 협상이 없다.
- 토큰 `e`, `s`는 공개키 전송, `ee`, `es`, `se`, `ss`는 DH 혼합, `psk`는 사전 공유 키 혼합이다. 두 글자 토큰은 항상 (개시자 키, 응답자 키) 순서로 읽는다.
- `SymmetricState`의 해시 $h$ 는 전사 전체를 누적해 모든 암호화의 AAD가 되고, 체이닝 키는 모든 DH 결과를 HKDF로 누적한다.
- XX는 정적 키를 모르는 상호 인증(1.5 RTT), IK는 응답자 키를 아는 경우의 1-RTT·0-RTT 패턴이다. 첫 페이로드의 보장은 약하다.
- WireGuard는 Noise_IKpsk2에 TAI64N 타임스탬프(재전송 방지), mac1·mac2·쿠키(DoS 방지), 암호 키 라우팅, 2분 주기 재협상을 더한 VPN이다. 인증되지 않은 패킷에는 응답하지 않는다.
- Noise와 WireGuard는 형식 검증되었지만 양자 내성이 없다. psk 슬롯(Rosenpass 등)과 KEM 기반 재설계(PQWG)가 대응책이다.

#exercises(
  [Noise_NN, Noise_NK, Noise_KK 패턴을 토큰으로 적고, 각 패턴의 첫 페이로드가 어떤 DH 결과로 보호되는지 표로 정리하라.],
  [XX 패턴에서 응답자의 정적 키가 능동 공격자에게 노출되는 이유를 설명하고, 응답자 신원을 더 강하게 숨기려면 어떤 패턴을 골라야 하는지 논하라.],
  [`handshake.rs` 에 `Noise_XK_25519_ChaChaPoly_BLAKE2s` 핸드셰이크를 추가하고 메시지 크기를 계산한 값과 비교하는 테스트를 작성하라.],
  [`Builder::prologue` 를 써서 개시자와 응답자의 프롤로그가 다를 때 몇 번째 메시지에서 실패하는지 실험하고, 그 이유를 $h$ 의 흐름으로 설명하라.],
  [IK 의 첫 메시지에서 `ss` 토큰을 없앤 가상의 패턴을 생각하라. 응답자 비밀키를 훔친 공격자가 무엇을 할 수 있게 되는가?],
  [WireGuard 가 TAI64N 타임스탬프 대신 카운터를 썼다면 응답자 재부팅 시 어떤 문제가 생기는가? 반대로 타임스탬프 방식의 약점(시계 조작)은 무엇인가?],
  [`ReplayWindow` 를 검증 전에 갱신하는 잘못된 구현에 대해, 위조 패킷 하나로 정상 트래픽을 차단하는 테스트를 작성하라.],
  [WireGuard `mac1` 이 응답자 공개키에서 유도된 키를 쓰는 이유를 설명하라. 공개키가 공개되어 있는데도 DoS 완화에 도움이 되는 까닭은 무엇인가?],
  [psk 를 양자 내성 KEM 결과로 2분마다 바꾸는 방식이 "하이브리드" 보안을 주는 이유를, 세션 키가 의존하는 입력들로 설명하라.],
)

=== 더 읽을거리

- T. Perrin, _The Noise Protocol Framework_, Revision 34, 2018. (noiseprotocol.org)
- J. A. Donenfeld, "WireGuard: Next Generation Kernel Network Tunnel", NDSS 2017.
- J. A. Donenfeld, K. Milner, "Formal Verification of the WireGuard Protocol", 기술 보고서, 2017.
- B. Lipp, B. Blanchet, K. Bhargavan, "A Mechanised Cryptographic Proof of the WireGuard Virtual Private Network Protocol", IEEE EuroS&P 2019.
- B. Dowling, K. G. Paterson, "A Cryptographic Analysis of the WireGuard Protocol", ACNS 2018.
- N. Kobeissi, G. Nicolas, K. Bhargavan, "Noise Explorer: Fully Automated Modeling and Verification for Arbitrary Noise Protocols", IEEE EuroS&P 2019.
- A. Hülsing, K.-C. Ning, P. Schwabe, F. Weber, P. R. Zimmermann, "Post-Quantum WireGuard", IEEE S&P 2021.
- WhatsApp, _WhatsApp Encryption Overview_ (기술 백서).
- `snow` 크레이트 문서, docs.rs/snow.
