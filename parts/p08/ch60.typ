#import "/theme/template.typ": *

= ML-KEM: 모듈 격자 키 캡슐화

#objectives(
  [키 캡슐화 메커니즘(KEM)의 인터페이스와 IND-CCA2 안전성을 이해한다.],
  [ML-KEM(FIPS 203)이 Module-LWE 위의 공개키 암호 K-PKE와 후지사키–오카모토(FO) 변환으로 이뤄짐을 안다.],
  [$q = 3329$, $n = 256$ 위의 NTT가 어떻게 다항식 곱셈을 빠르게 하는지 구현으로 확인한다.],
  [압축·복원, 중심 이항 분포, 바이트 인코딩 등 표준의 세부 부품을 구현한다.],
  [학습용 ML-KEM-768 전체를 직접 구현하고, RustCrypto `ml-kem` 크레이트와 바이트 단위로 교차 검증한다.],
  [KyberSlash, 컴파일러가 만든 분기, 재암호화 부채널 등 실제 구현 공격과 대책을 안다.],
)

#history[
  2017년 11월, NIST 양자 내성 암호 공모에 69개의 유효 후보가 접수되었다. 그 가운데 유럽과 북미 연구자들이 함께 낸 *CRYSTALS*(Cryptographic Suite for Algebraic Lattices) 묶음이 있었다. 키 교환용 *Kyber*와 서명용 *Dilithium*이다. 이름은 영화 「스타워즈」에서 광선검의 심장인 카이버 수정(kyber crystal)에서 따왔다. 세 라운드 5년의 공개 분석 끝에 2022년 7월 NIST는 Kyber를 유일한 범용 KEM으로 선정했고, 2024년 8월 13일 이를 *FIPS 203, ML-KEM*(Module-Lattice-Based Key-Encapsulation Mechanism)으로 공표했다.

  표준이 나오기도 전에 배포가 시작되었다. 구글 크롬은 2023년 8월 X25519와 Kyber768을 섞은 하이브리드 키 교환을 TLS에 켰고, 시그널은 같은 해 9월 PQXDH 프로토콜에 Kyber-1024를 넣었으며, 애플은 2024년 2월 iMessage의 PQ3 프로토콜을 발표했다. 2024년 말 크롬은 최종 표준에 맞춘 X25519MLKEM768로 옮겨 갔다. 오늘날 웹 트래픽 상당 부분이 이미 ML-KEM으로 보호된다. "지금 수집하고 나중에 해독하는"(harvest now, decrypt later) 공격자가 오늘 녹화한 트래픽을 미래의 양자 컴퓨터로 풀지 못하게 하려는 것이다.
]

59장에서 LWE와 그 구조 있는 변형인 Module-LWE를 배웠다. 이 장은 그 이론이 *실제 표준*으로 어떻게 조립되는지 본다. 핵심 부품은 네 가지다. Module-LWE 위의 공개키 암호(K-PKE), 다항식 곱셈을 빠르게 하는 수론적 변환(NTT), 암호문을 줄이는 압축, 그리고 선택 암호문 공격을 막는 FO 변환이다. 우리는 이 넷을 모두 Rust로 직접 구현하고, 마지막에는 RustCrypto의 `ml-kem` 크레이트와 같은 입력에서 *한 바이트도 다르지 않은* 출력을 내는지 확인한다.

== 키 캡슐화 메커니즘

공개키 암호로 키를 보내는 가장 직관적인 방법은 "대칭 키를 골라 상대의 공개키로 암호화한다"이다. 그러나 이 방식은 평문을 송신자가 고르게 되어 있어 패딩, 길이, 형식 같은 세부에서 실수가 잦았다(RSA PKCS\#1 v1.5의 블라이헨바허 공격, 32장). *KEM*은 인터페이스 자체를 바꿔, 송신자가 평문을 고르지 않고 *무작위 공유 비밀과 그 캡슐을 함께 생성*하게 한다.

#definition("KEM")[
  세 알고리즘으로 이뤄진다.
  - $sans("KeyGen")() -> ("ek", "dk")$: 캡슐화 키(공개)와 캡슐 해제 키(비밀).
  - $sans("Encaps")("ek") -> (K, c)$: 공유 비밀 $K$ 와 캡슐(암호문) $c$.
  - $sans("Decaps")("dk", c) -> K$: 캡슐에서 공유 비밀을 꺼낸다.
  정확성: $(K, c) <- sans("Encaps")("ek")$ 이면 (무시할 확률을 제외하고) $sans("Decaps")("dk", c) = K$.
]

KEM의 안전성 목표는 *IND-CCA2*다. 공격자는 $"ek"$ 와 도전 캡슐 $c^*$, 그리고 진짜 $K^*$ 또는 무작위 키 중 하나를 받는다. $c^*$ 이외의 어떤 캡슐이든 캡슐 해제 오라클에 넣어 볼 수 있지만, 받은 키가 진짜인지 구별할 수 없어야 한다. 키 교환은 보통 *일회용*(ephemeral) 키를 쓰므로 IND-CPA면 충분하다는 주장도 있지만, ML-KEM은 키 재사용, 정적 키, 하이브리드 결합 등 어떤 쓰임에서도 안전하도록 처음부터 IND-CCA2를 목표로 한다.

#figure(
  image("/figures/ch60/mlkem-flow.svg", width: 96%),
  caption: [ML-KEM-768의 메시지 흐름. 앨리스가 1184바이트 캡슐화 키를 보내고, 밥이 1088바이트 캡슐로 답하면 양쪽이 32바이트 공유 비밀을 얻는다.],
)

== 매개변수와 크기

ML-KEM은 모든 매개변수 집합에서 다항식 차수 $n = 256$ 과 법 $q = 3329$ 를 공유하고, 모듈 랭크 $k$ 와 잡음·압축 매개변수만 바꾼다.

#figure(
  table(
    columns: (auto, auto, auto, auto, auto, auto, auto, auto),
    inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    [*집합*], [$k$], [$eta_1$], [$eta_2$], [$(d_u, d_v)$], [*ek*], [*dk*], [*c*],
    [ML-KEM-512], [2], [3], [2], [(10, 4)], [800], [1632], [768],
    [ML-KEM-768], [3], [2], [2], [(10, 4)], [1184], [2400], [1088],
    [ML-KEM-1024], [4], [2], [2], [(11, 5)], [1568], [3168], [1568],
  ),
  caption: [FIPS 203의 매개변수 집합(크기는 바이트). 공유 비밀은 모두 32바이트다. NIST 안전성 범주는 차례로 1, 3, 5이다.],
)

비교하자면 X25519의 공개값은 32바이트다. ML-KEM-768은 한 방향으로 약 1KB를 더 보낸다. TLS 핸드셰이크에서 ClientHello가 한 패킷(대략 1200–1500바이트)을 넘어 두 패킷으로 나뉘는 일이 생기며, 일부 미들박스가 이를 제대로 처리하지 못하는 문제가 실제 배포 초기에 보고되었다. 계산 속도는 오히려 X25519보다 빠르거나 비슷하다. NTT 덕분이다.

$q = 3329$ 는 왜 골랐을까? $3329 = 13 dot 2^8 + 1$ 이어서 $q - 1$ 이 $256$ 으로 나누어떨어지고, 따라서 $ZZ_q$ 에 원시 $256$ 차 단위근(17)이 존재한다. 12비트에 들어가는 작은 소수라 16비트 정수 연산으로 충분하고, 오차와 압축을 감안한 복호 실패 확률이 충분히 작다. 1라운드 Kyber는 $q = 7681$ 을 썼는데, 2라운드에서 크기를 줄이려고 3329로 바꿨다.

복호 실패 확률은 Kyber 문서 기준으로 ML-KEM-512, 768, 1024가 각각 약 $2^(-139)$, $2^(-165)$, $2^(-175)$ 다. 모두 실패를 이용한 공격이 무의미할 만큼 작다.

== 다항식 환과 NTT

ML-KEM의 모든 계산은 $R_q = ZZ_q [X] slash (X^(256) + 1)$ 에서 일어난다. 두 다항식을 곱하는 교과서 방법은 계수 쌍 $256^2 = 65536$ 개를 곱하고, $X^(256) = -1$ 로 차수를 줄이는 것이다. 이것을 수만 번 반복하는 대신, ML-KEM은 *수론적 변환*(NTT, Number-Theoretic Transform)을 쓴다. NTT는 복소수 대신 $ZZ_q$ 의 단위근을 쓰는 이산 푸리에 변환이다(4장 맛보기 참고).

=== 중국인의 나머지 정리로 보는 NTT

NTT의 본질은 *다항식 환의 중국인의 나머지 정리*(CRT)다. $zeta = 17$ 은 $ZZ_(3329)$ 의 원시 256차 단위근이다($17^(128) equiv -1$). 그러면
$ X^(256) + 1 = X^(256) - zeta^(128) = (X^(128) - zeta^(64))(X^(128) + zeta^(64)) $
로 쪼개진다. $-zeta^(64) = zeta^(192)$ 이므로 두 인수는 같은 형태이고, 각각을 다시 반으로 쪼갤 수 있다. 일곱 번 쪼개면
$ X^(256) + 1 = product_(i=0)^(127) (X^2 - zeta^(2 "BitRev"_7 (i) + 1)) $
이 된다. CRT에 의해 $R_q$ 는 128개의 작은 환 $ZZ_q [X] slash (X^2 - gamma_i)$ 의 곱과 동형이다. 다항식 $f$ 의 NTT는 이 128개의 나머지 $f mod (X^2 - gamma_i)$ 들의 목록이다.

여기서 주의할 점이 있다. $q - 1 = 3328 = 2^8 dot 13$ 이라 $ZZ_q$ 에는 원시 512차 단위근이 없다. 그래서 $X^(256) + 1$ 을 1차 인수 256개로 완전히 쪼갤 수 없고, 2차 인수에서 멈춘다. 이것을 "불완전 NTT"라 부른다. 대가로 곱셈 마지막 단계에서 1차 다항식 두 개의 곱을 $X^2 = gamma_i$ 로 줄이는 *기본 곱셈*(base case multiply)이 필요하다.

$ (a_0 + a_1 X)(b_0 + b_1 X) equiv (a_0 b_0 + a_1 b_1 gamma) + (a_0 b_1 + a_1 b_0) X mod (X^2 - gamma) $

#figure(
  image("/figures/ch60/ntt-butterfly.svg", width: 96%),
  caption: [쿨리–터키(Cooley–Tukey) 나비와 $X^(256) + 1$ 의 7층 분해. 나비 하나가 인수 하나를 둘로 쪼개는 CRT 단계다.],
)

=== 나비 연산

한 층의 분해는 *나비*(butterfly) 연산 하나로 구현된다. $f = f_"lo" + X^(ell) f_"hi"$ 를 $X^(ell) - zeta$ 와 $X^(ell) + zeta$ 로 나눈 나머지는 각각 $f_"lo" + zeta f_"hi"$ 와 $f_"lo" - zeta f_"hi"$ 다. 계수별로 쓰면 $f[j] + zeta f[j + ell]$, $f[j] - zeta f[j + ell]$ 로, 곱셈 한 번과 덧셈·뺄셈 각 한 번이다. $ell = 128, 64, ..., 2$ 의 일곱 층에서 각각 128개의 나비를 수행하므로 곱셈은 $7 times 128 = 896$ 번이다. 두 다항식을 NTT하고($2 times 896$), 128번의 기본 곱셈(각 5번, 640)을 하고, 역 NTT(896)와 마지막 스케일링(256)을 하면 모두 3584번, 교과서 방법(65536번)의 약 18분의 1 곱셈으로 곱이 나온다. 더 중요한 점은 ML-KEM이 *행렬 $bold(A)$ 를 처음부터 NTT 영역에서 생성*하고 비밀 $bold(s)$ 도 NTT 영역으로 저장해, 변환 횟수 자체를 최소화한다는 것이다.

역변환은 젠틀먼–샌드(Gentleman–Sande) 나비 $(a, b) -> (a + b, zeta^(-1)(b - a))$ 를 거꾸로 수행하고 마지막에 $128^(-1) = 3303 mod q$ 를 곱한다. 우리 코드에서는 FIPS 203 알고리즘 10을 따라 $zeta^(-1)$ 대신 $zeta$ 표를 거꾸로 읽고 뺄셈 방향을 바꾼다($-zeta^(k) = zeta^(k) dot zeta^(128)$ 이라는 성질을 이용한다).

#code-file("/code/crates/ch60-mlkem/src/ntt.rs")

#lab("NTT 검증")[
  `ntt_mul_matches_schoolbook` 은 의사난수 다항식 두 개를 NTT 곱셈과 교과서 부호 순환 곱셈으로 각각 곱해 256개 계수가 모두 같음을 확인한다. `negacyclic_wrap` 은 $X^(255) dot X = -1$ 이 됨을 확인한다. 이 학습용 구현은 매번 `%` 로 나머지를 구한다. 실전 구현은 나눗셈을 피하려고 *몽고메리 축소*(Kyber 참조 구현은 $R = 2^(16)$)나 *배럿 축소*를 쓰고, 중간값이 $q$ 보다 커지는 것을 허용하는 *지연 축소*(lazy reduction)로 연산을 더 줄인다. AVX2 구현은 16개 계수를 한 번에 나비 연산한다.
]

== 샘플링과 인코딩

=== 행렬 생성: SampleNTT

공개 행렬 $bold(hat(A)) in R_q^(k times k)$ 는 키에 저장하지 않고 32바이트 시드 $rho$ 에서 매번 생성한다. 원소 $hat(A)[i][j]$ 는 $"SHAKE128"(rho || j || i)$ 의 출력을 3바이트씩 읽어 12비트 수 두 개 $d_1, d_2$ 로 나누고, $q$ 미만이면 받아들이는 *거부 샘플링*으로 만든다. $4096$ 중 $3329$ 가 받아들여지므로 효율은 약 81%다. 결과는 처음부터 NTT 영역의 균일 다항식으로 *해석*한다. 균일 분포는 NTT를 해도 균일하므로 굳이 변환할 필요가 없다.

=== 잡음: 중심 이항 분포

비밀과 오차는 $"CBD"_eta$ 로 뽑는다. 계수마다 비트 $2 eta$ 개를 읽어 앞 $eta$ 개의 합에서 뒤 $eta$ 개의 합을 뺀다. $eta = 2$ 면 값은 $-2$ 부터 $2$ 까지이고 확률은 $1:4:6:4:1$ 의 비율이다. 입력 비트는 $"PRF"_eta (s, N) = "SHAKE256"(s || N)$ 에서 $64 eta$ 바이트를 얻는다. 카운터 $N$ 을 하나씩 올리며 비밀 벡터, 오차 벡터를 차례로 뽑는 순서가 표준에 고정되어 있어, 같은 시드에서 모든 구현이 같은 키를 만든다.

#code-file("/code/crates/ch60-mlkem/src/sample.rs")

=== 압축

ML-KEM 암호문 크기를 결정하는 것은 *압축*이다. 계수 $x in ZZ_q$ 를 $d$ 비트로 줄이는 함수와 그 복원 함수는

$ "Compress"_d (x) = round(frac(2^d, q) x) mod 2^d, quad "Decompress"_d (y) = round(frac(q, 2^d) y) $

다. 복원값은 원래 값과 최대 $round(q slash 2^(d+1))$ 만큼 다르다. 이 오차는 LWE 오차와 *똑같은 역할*을 한다. 즉 압축은 정보를 버리는 동시에 잡음을 더하는 연산이며, 그 잡음까지 포함해 복호 실패 확률을 계산한다. ML-KEM-768은 $bold(u)$ 의 계수를 10비트, $v$ 의 계수를 4비트로 압축한다. 압축하지 않으면 암호문이 $4 times 256 times 12 slash 8 = 1536$ 바이트인데, 압축 후에는 $3 times 320 + 128 = 1088$ 바이트가 된다.

$d = 1$ 인 압축은 특별하다. $"Compress"_1 (x)$ 는 $x$ 가 $q slash 2$ 에 가까우면 1, $0$ 에 가까우면 0을 내므로 *복호 판정 그 자체*다. 59장의 레게브 암호에서 원을 둘로 나누던 판정과 같다. 반대로 $"Decompress"_1$ 은 비트 1을 $1665 approx q slash 2$ 로 올리는 *인코딩*이다.

#code-file("/code/crates/ch60-mlkem/src/compress.rs")

#lab("압축 오차의 상한")[
  `compression_error_bound` 테스트는 $d = 1, 4, 5, 10, 11$ 각각에 대해 $ZZ_q$ 의 모든 3329개 값을 압축·복원해 최대 오차가 $round(q slash 2^(d+1))$ 이하임을 전수 확인한다. $d = 4$ 이면 최대 오차가 약 104로, $q$ 의 3% 남짓이다. $v$ 를 4비트로 강하게 압축해도 복호가 되는 것은 이 오차와 LWE 오차의 합이 여전히 $q slash 4 approx 832$ 보다 거의 확실히 작기 때문이다. `one_bit_compression_is_decoding` 은 1비트 압축의 경계(832와 833, 2496과 2497)를 확인한다.
]

#warning[
  *나눗셈은 상수 시간이 아니다.* 위 `compress` 는 `num / Q` 로 나눗셈을 한다. 상수 $Q$ 로 나누는 경우 대부분의 컴파일러는 곱셈과 시프트로 바꾸지만, 그것이 *보장*되지는 않는다. 바로 이 지점이 뒤에서 다룰 KyberSlash 취약점의 원인이었다. 실전 코드는 $floor(x dot 2^d slash q)$ 를 미리 계산한 상수 곱과 시프트로 명시적으로 구현한다.
]

== K-PKE: 내부 공개키 암호

이제 부품을 조립한다. K-PKE는 59장 린드너–파이커트 방식의 모듈 버전이다. 모든 다항식 벡터 연산은 NTT 영역에서 하고, 덧셈 오차는 일반 영역에서 더한다.

#definition("K-PKE (FIPS 203 알고리즘 13–15, 요약)")[
  *KeyGen*$(d)$: $(rho, sigma) = G(d || k)$. $bold(hat(A)) <- "SampleNTT"(rho)$, $bold(s), bold(e) <- "CBD"_(eta_1)("PRF"(sigma, dot))$.
  $bold(hat(t)) = bold(hat(A)) circle.small hat(bold(s)) + hat(bold(e))$. $"ek" = "Encode"_(12)(bold(hat(t))) || rho$, $"dk" = "Encode"_(12)(hat(bold(s)))$.

  *Encrypt*$("ek", m, r)$: $bold(y) <- "CBD"_(eta_1)$, $bold(e)_1 <- "CBD"_(eta_2)$, $e_2 <- "CBD"_(eta_2)$ (모두 $"PRF"(r, dot)$에서).
  $bold(u) = "NTT"^(-1)(bold(hat(A))^T circle.small hat(bold(y))) + bold(e)_1$,
  $v = "NTT"^(-1)(bold(hat(t))^T circle.small hat(bold(y))) + e_2 + "Decompress"_1 (m)$.
  $c = "Encode"_(d_u)("Compress"_(d_u)(bold(u))) || "Encode"_(d_v)("Compress"_(d_v)(v))$.

  *Decrypt*$("dk", c)$: $w = v' - "NTT"^(-1)(hat(bold(s))^T circle.small "NTT"(bold(u)'))$. $m = "Encode"_1 ("Compress"_1 (w))$.
]

정확성을 확인하자. 압축 오차를 $bold(c)_u$, $c_v$ 라 하면 $bold(u)' = bold(A)^T bold(y) + bold(e)_1 + bold(c)_u$, $v' = bold(t)^T bold(y) + e_2 + "Decompress"_1 (m) + c_v$ 이고 $bold(t) = bold(A) bold(s) + bold(e)$ 이므로

$ w = v' - bold(s)^T bold(u)' = "Decompress"_1 (m) + underbrace(bold(e)^T bold(y) - bold(s)^T bold(e)_1 - bold(s)^T bold(c)_u + e_2 + c_v, "잡음") . $

$bold(t)^T bold(y) = bold(s)^T bold(A)^T bold(y) + bold(e)^T bold(y)$ 에서 큰 항 $bold(s)^T bold(A)^T bold(y)$ 가 정확히 소거된다. 남은 잡음은 작은 다항식들의 곱의 합이며, 그 계수 256개가 모두 $q slash 4$ 미만이면 1비트 압축이 $m$ 을 정확히 복원한다. 잡음 항 각각이 몇 개의 작은 값의 합인지 세면 분포를 정밀하게 계산할 수 있고, 그 꼬리 확률이 앞 절의 복호 실패 확률이다.

키 생성에서 $G(d || k)$ 처럼 $k$ 를 덧붙이는 것은 FIPS 203 최종본에서 추가된 *도메인 분리*다. 같은 시드 $d$ 로 ML-KEM-512와 ML-KEM-768 키를 만들어도 서로 무관한 키가 나오게 한다. 이 한 바이트 때문에 2023년 초안(FIPS 203 ipd) 기준 테스트 벡터와 최종본 벡터가 다르다.

#code-file("/code/crates/ch60-mlkem/src/kpke.rs")

`matrix` 함수의 인덱스 순서 $"SampleNTT"(rho || j || i)$ 와, 암호화에서 $bold(hat(A))$ 의 *전치*를 쓰기 위해 `a[j][i]` 로 열을 뽑는 부분은 구현자들이 가장 자주 틀리는 곳이다. 전치를 한쪽에서만 틀리면 왕복 테스트가 실패하지만, 인덱스 순서를 키 생성과 암호화에서 *똑같이* 틀리면 자기 자신과는 일관되므로 왕복 테스트를 *통과*하면서 다른 구현과의 상호 운용만 깨진다. 그래서 다음 절의 교차 검증이 중요하다.

== FO 변환: IND-CPA에서 IND-CCA2로

K-PKE는 IND-CPA일 뿐이다. 59장에서 본 것처럼 LWE 암호문은 가변적이어서, 공격자가 암호문을 조금 바꿔 복호 결과를 관찰하면 비밀 키가 샌다. 구체적으로 공격자가 $v$ 의 한 계수에 적당한 값을 더해 복호 결과가 "아슬아슬하게" 바뀌는지 보면, 그 계수의 잡음이 어느 쪽인지 알 수 있고, 이를 반복해 $bold(s)$ 를 복구한다. 이런 *키 재사용 공격*은 정적 키를 쓰는 모든 LWE 방식의 위협이다.

해법은 *후지사키–오카모토*(Fujisaki–Okamoto, 1999) 변환이다. 발상은 이렇다. 암호화의 무작위성 $r$ 을 메시지에서 *결정적으로 유도*한다. 그러면 수신자는 복호한 메시지로 암호화를 *다시 해 보고*, 받은 암호문과 정확히 같은지 검사할 수 있다. 정직하게 만들어진 암호문만 이 검사를 통과하므로, 변조된 암호문은 복호 오라클에서 아무 정보도 끌어내지 못한다.

ML-KEM은 호프하인츠(Hofheinz), 회벨만스(Hövelmanns), 킬츠(Kiltz)가 2017년 정리한 변형 가운데 *암묵적 거부*(implicit rejection) 방식을 쓴다.

#definition("ML-KEM (FIPS 203 알고리즘 16–18, 내부 함수)")[
  *KeyGen*$(d, z)$: $("ek", "dk"_"PKE") <- "K-PKE.KeyGen"(d)$. $"dk" = "dk"_"PKE" || "ek" || H("ek") || z$.

  *Encaps*$("ek")$: $m <- {0,1}^(256)$. $(K, r) = G(m || H("ek"))$. $c = "K-PKE.Encrypt"("ek", m, r)$. $(K, c)$ 반환.

  *Decaps*$("dk", c)$: $m' = "K-PKE.Decrypt"("dk"_"PKE", c)$. $(K', r') = G(m' || h)$. $overline(K) = J(z || c)$. $c' = "K-PKE.Encrypt"("ek", m', r')$. $c = c'$ 이면 $K'$, 아니면 $overline(K)$ 반환.
]

#figure(
  image("/figures/ch60/fo-decaps.svg", width: 98%),
  caption: [ML-KEM 캡슐 해제. 복호한 메시지로 다시 암호화해 원래 캡슐과 비교하고, 다르면 오류 대신 비밀 $z$ 로 만든 의사난수 키를 돌려준다.],
)

설계의 세부마다 이유가 있다.

- *$H("ek")$ 를 섞는 이유*: 공유 비밀을 특정 수신자의 공개 키에 묶는다. 같은 $m$ 이 다른 키로 캡슐화되어도 다른 $K$ 가 나오고, 다중 대상 공격에서 공격자의 이득을 줄인다.
- *암묵적 거부*: 검사에 실패해도 오류를 반환하지 않고 $J(z || c)$ 라는, 비밀 $z$ 없이는 예측할 수 없는 키를 돌려준다. 공격자 입장에서는 "거부되었는지"조차 알 수 없다. 이후 프로토콜 단계(예: TLS의 Finished 메시지 검증)에서 키가 맞지 않아 실패할 뿐이다. 명시적 오류 반환은 그 자체로 부채널(오라클)이 될 수 있다.
- *재암호화 비교는 상수 시간*: $c = c'$ 비교와 $K'$, $overline(K)$ 선택은 분기 없이 해야 한다. 비교에서 첫 불일치 위치나 선택 분기가 시간으로 드러나면 FO가 막으려던 바로 그 오라클이 되살아난다.

FIPS 203은 3라운드 Kyber와 몇 가지가 다르다. 3라운드 Kyber는 무작위 $m$ 을 한 번 더 해시했고($m <- H(m)$, 나쁜 난수기 대비), 최종 키를 $"KDF"(overline(K) || H(c))$ 로 유도했다. ML-KEM은 이 두 단계를 없애 단순화했고, 그래서 Kyber와 ML-KEM은 *상호 운용되지 않는다*. 크롬이 2024년 X25519Kyber768에서 X25519MLKEM768로 코드포인트를 바꿔야 했던 이유다.

FIPS 203은 또한 입력 검사를 요구한다. 캡슐화 키는 $"Encode"_(12)$ 된 계수가 모두 $q$ 미만이어야 하고(*모듈러스 검사*), 캡슐 해제 키는 저장된 $H("ek")$ 가 실제 $"ek"$ 의 해시와 같아야 한다(*해시 검사*). 우리 학습용 구현은 이 검사를 생략했다.

#code-file("/code/crates/ch60-mlkem/src/kem.rs")

#lab("암묵적 거부 관찰")[
  `kem_roundtrip_and_implicit_reject` 는 캡슐 한 비트를 뒤집은 뒤 캡슐 해제가 *실패하지 않고* 어떤 32바이트 키를 돌려주는 것, 그 키가 원래 $K$ 와 다르며 정확히 $J(z || c)$ 와 같다는 것을 확인한다. 우리 `decaps` 는 학습용이라 `if c2 == c` 로 분기한다. 실전 구현은 `subtle` 크레이트의 `ConstantTimeEq` 와 `ConditionallySelectable` 로 바이트 전체를 비교하고 마스크로 키를 고른다.
]

== 실전: ml-kem 크레이트와 교차 검증

실무에서는 직접 구현을 쓰지 않는다. RustCrypto의 `ml-kem` 크레이트는 FIPS 203을 순수 Rust로 구현하며, `KemCore` 트레이트의 `generate`, `Encapsulate`/`Decapsulate` 트레이트의 `encapsulate`, `decapsulate` 로 쓴다. 이 책이 쓰는 0.2 계열은 `rand_core` 0.6의 난수기를 받는다. 크레이트 문서가 밝히듯 *독립 감사를 받지 않은* 구현이므로, 규제 환경에서는 FIPS 140-3 검증 모듈(예: AWS-LC, BoringSSL 계열)을 쓰는 것이 일반적이다.

`deterministic` 기능을 켜면 시드 $(d, z)$ 와 메시지 $m$ 을 직접 넣는 결정적 함수를 쓸 수 있다. 이것으로 우리 학습용 구현과 크레이트를 *바이트 단위로 비교*한다. 4개의 시드 각각에 대해 캡슐화 키(1184바이트), 캡슐 해제 키(2400바이트), 캡슐(1088바이트), 공유 비밀(32바이트), 그리고 변조된 캡슐에 대한 암묵적 거부 키까지 모두 일치해야 통과한다.

#code-file("/code/crates/ch60-mlkem/src/real.rs")

```text
$ ./scripts/ctest.sh ch60-mlkem
running 13 tests
.............
test result: ok. 13 passed; 0 failed; 0 ignored
```

이 교차 검증은 공식 테스트 벡터를 대신하는 *차등 테스트*(differential testing)다. 키 생성의 도메인 분리 바이트, 행렬 인덱스 순서와 전치, CBD 비트 순서, 압축 반올림, 인코딩 비트 순서, FO의 해시 입력 순서 가운데 하나라도 틀리면 수천 바이트 중 어딘가가 달라진다. `ml-kem` 크레이트 자체는 저장소에서 NIST ACVP 서버의 키 생성·캡슐화 JSON 벡터로 검증되므로(배포 패키지에서는 해당 테스트 파일이 빠져 있다), 우리 구현은 간접적으로 공식 벡터에 연결된다. 더 엄밀히 하려면 NIST ACVP-Server 저장소의 `ML-KEM-keyGen-FIPS203`, `ML-KEM-encapDecap-FIPS203` 벡터를 내려받아 직접 비교하면 된다(연습문제).

== 하이브리드와 배치

ML-KEM은 아직 젊다. 59장에서 본 것처럼 격자 문제의 난도는 활발한 연구 대상이고, 구현 버그도 계속 나온다. 그래서 거의 모든 초기 배치는 고전 키 교환과 ML-KEM을 함께 쓰는 *하이브리드*를 택했다. 두 공유 비밀을 이어 붙여 KDF에 넣으면, 둘 중 하나만 안전해도 결과가 안전하다.

#table(
  columns: (auto, 1fr, auto),
  inset: 7pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*프로토콜/제품*], [*방식*], [*시기*],
  [TLS 1.3 (크롬, 파이어폭스, 클라우드플레어 등)], [X25519MLKEM768 (코드포인트 0x11EC)], [2024년 말부터 기본],
  [OpenSSH], [`mlkem768x25519-sha256`], [10.0(2025)에서 기본 키 교환],
  [시그널 PQXDH], [X25519 + Kyber-1024 (이후 ML-KEM으로)], [2023년],
  [애플 iMessage PQ3], [P-256 ECDH + Kyber-768/1024], [2024년],
  [미국 NSA CNSA 2.0], [ML-KEM-1024 단독 권고], [2030년대 초까지 전환],
)

== 구현 공격

ML-KEM의 수학은 튼튼하지만, 실제 사고는 거의 언제나 구현에서 일어났다.

=== KyberSlash

2023년 말부터 2024년 초에 걸쳐 번스타인 등 여러 연구자가 *KyberSlash*라 이름 붙인 타이밍 취약점을 공개했다. Kyber 참조 구현과 이를 복사한 많은 라이브러리가 압축 함수에서 비밀에 의존하는 값을 $q$ 로 *나누는* 코드를 썼다. 예를 들어 복호의 1비트 압축(`poly_tomsg`)에서 `(((x << 1) + KYBER_Q/2) / KYBER_Q) & 1` 과 같은 식이다. 많은 컴파일러는 상수 나눗셈을 곱셈으로 바꾸지만, 일부 플랫폼과 최적화 설정(예: 크기 최적화 `-Os`, 나눗셈 명령어가 있는 일부 ARM 코어)에서는 실제 나눗셈 명령어가 나오고, 그 실행 시간이 피연산자 값에 따라 달랐다. 공격자는 선택한 캡슐을 반복해 보내고 시간을 측정해 비밀 키를 복구할 수 있었고, 연구자들은 라즈베리 파이 등에서 실제 키 복구를 시연했다. KyberSlash1은 복호의 메시지 변환(`poly_tomsg`), KyberSlash2는 암호문 압축(`poly_compress`)에 있었다. 후자도 캡슐 해제 안의 재암호화에서 비밀에 의존하는 값을 다루므로 원격 공격 대상이 된다. 수정은 나눗셈을 명시적인 곱셈과 시프트로 바꾸는 것이었다.

=== 컴파일러가 만든 분기: Clangover

2024년 안툰 푸르날(Antoon Purnal)은 참조 구현의 메시지 인코딩(`poly_frommsg`)이 소스 코드상으로는 분기 없는 마스크 연산이었는데, 특정 버전의 Clang이 특정 최적화 수준에서 이를 *분기 명령어로 바꿔 버리는* 현상을 발견했다. 메시지 비트에 따라 분기가 갈리므로 타이밍으로 $m$ 이 새고, FO의 재암호화 과정과 결합해 비밀 키 복구까지 이어질 수 있었다. 이 사건은 "상수 시간 코드"가 소스 수준에서는 보장되지 않으며, 생성된 기계어를 검사하는 도구(예: 밸그린드 기반 비밀 추적, dudect 같은 통계 검사)가 필요함을 보여 준다.

#warning[
  *부채널 대책 체크리스트.*
  - 비밀 값으로 나누거나 나머지를 구하지 않는다. 상수 곱셈과 시프트, 몽고메리·배럿 축소를 쓴다.
  - 비밀 값으로 분기하거나 배열 인덱스를 고르지 않는다. 특히 FO의 비교·선택.
  - 컴파일된 바이너리를 상수 시간 검사 도구로 확인한다. 컴파일러 업데이트 후에도 다시 확인한다.
  - 거부 샘플링(SampleNTT)의 반복 횟수는 공개 값 $rho$ 에만 의존하므로 새어도 괜찮다. 무엇이 비밀이고 무엇이 공개인지 구분하는 것이 출발점이다.
]

=== 재암호화를 노리는 부채널과 오류 주입

FO 변환은 캡슐 해제 때마다 *공격자가 고른 캡슐*을 복호하고 다시 암호화한다. 이것이 부채널 공격자에게는 좋은 표적이다. 공격자는 복호 결과 $m'$ 이 특정 비트에서 0인지 1인지 갈리도록 캡슐을 만들고, 전력 소비나 전자기 방사로 재암호화 과정의 $m'$ 을 엿본다. 우에노(Ueno) 등은 2021년 공개하고 2022년 TCHES에 발표한 논문에서 이런 방식으로 여러 NIST 후보의 구현에서 수천 번 이하의 질의로 키를 복구했고, 이를 "재암호화의 저주"라 불렀다. 대책은 마스킹(비밀을 무작위 몫으로 나누어 계산)과 셔플링이지만 비용이 크다. 하드웨어 보안 모듈과 스마트카드는 이런 대책을 갖춘 구현을 써야 한다.

=== 그 밖의 함정

#warning[
  *결정적 API를 프로덕션에 쓰지 않는다.* `ml-kem` 의 `deterministic` 기능과 `encapsulate_deterministic` 은 테스트용이다. 캡슐화의 $m$ 이 예측 가능하면 공유 비밀이 그대로 노출된다. 실제 코드에서는 운영체제 난수기(`OsRng`)를 쓴다.
]

== 요약

- KEM은 송신자가 평문을 고르지 않고 무작위 공유 비밀과 캡슐을 함께 만드는 인터페이스다. ML-KEM은 IND-CCA2 안전한 KEM이다.
- ML-KEM은 $n = 256$, $q = 3329$ 의 Module-LWE 위에서, 모듈 랭크 $k = 2, 3, 4$ 로 세 가지 안전성 수준을 제공한다. ML-KEM-768의 공개 키는 1184바이트, 캡슐은 1088바이트다.
- NTT는 $X^(256) + 1$ 을 128개의 2차 인수로 쪼개는 CRT다. 일곱 층의 나비 연산과 128번의 기본 곱셈으로 다항식 곱을 계산한다.
- 압축은 암호문을 줄이면서 잡음을 더하는 연산이고, 1비트 압축은 복호 판정 그 자체다.
- FO 변환은 무작위성을 메시지에서 유도하고 재암호화 검사로 변조된 캡슐을 걸러 낸다. 실패 시 오류 대신 $J(z || c)$ 를 돌려주는 암묵적 거부를 쓴다.
- 학습용 구현을 `ml-kem` 크레이트와 바이트 단위로 교차 검증했다. 사소한 순서 하나만 틀려도 결과가 달라진다.
- KyberSlash(나눗셈 타이밍), Clangover(컴파일러가 만든 분기), 재암호화 부채널이 보여 주듯, 실제 위협은 구현에 있다. 상수 시간과 부채널 대책이 필수다.

#exercises(
  [$17^(128) equiv -1 mod 3329$ 을 확인하고, $17$ 이 원시 256차 단위근임을 보여라. 원시 512차 단위근이 없는 이유를 $q - 1$ 의 소인수분해로 설명하라.],
  [`ntt.rs` 의 NTT에 사용된 나비 연산 횟수와, 교과서 곱셈 대비 다항식 곱셈 한 번의 곱셈 횟수 비율을 정확히 계산하라(NTT 두 번 + 기본 곱셈 + 역 NTT).],
  [ML-KEM-512의 캡슐 크기 768바이트를 $k$, $d_u$, $d_v$ 로부터 유도하라. $d_u = 11$ 로 바꾸면 몇 바이트가 되는가?],
  [`compress.rs` 에서 나눗셈 `num / Q` 를 상수 곱셈과 시프트로 바꾼 버전을 작성하고, 모든 입력에서 결과가 같음을 전수 테스트로 확인하라.],
  [`kem.rs` 의 `decaps` 를 `subtle` 크레이트로 상수 시간 비교·선택하도록 고쳐라.],
  [FO 변환에서 $r$ 을 $m$ 에서 유도하지 않고 독립 무작위로 고르면 재암호화 검사를 할 수 없는 이유를 설명하라.],
  [NIST ACVP-Server 저장소의 ML-KEM 키 생성 벡터 하나를 골라 `kem::keygen` 출력과 비교하는 테스트를 추가하라. FIPS 203 초안 벡터와 최종본 벡터가 다른 이유는 무엇인가?],
  [암묵적 거부 대신 오류를 반환하는 명시적 거부를 쓰면, 시간 차이가 없어도 프로토콜 수준에서 어떤 정보가 새어 나갈 수 있는지 TLS를 예로 들어 논하라.],
  [X25519와 ML-KEM-768의 공유 비밀을 단순히 XOR해 결합하면 어떤 문제가 생길 수 있는가? 해시 결합에 캡슐과 공개값을 포함하는 이유를 설명하라.],
)

=== 더 읽을거리

- NIST, _FIPS 203: Module-Lattice-Based Key-Encapsulation Mechanism Standard_, 2024.
- J. Bos, L. Ducas, E. Kiltz, T. Lepoint, V. Lyubashevsky, J. M. Schanck, P. Schwabe, G. Seiler, D. Stehlé, "CRYSTALS-Kyber: a CCA-secure module-lattice-based KEM", IEEE EuroS&P 2018.
- R. Avanzi 외, _CRYSTALS-Kyber Algorithm Specifications and Supporting Documentation_ (NIST 3라운드 제출 문서), 2021.
- E. Fujisaki, T. Okamoto, "Secure Integration of Asymmetric and Symmetric Encryption Schemes", CRYPTO 1999.
- D. Hofheinz, K. Hövelmanns, E. Kiltz, "A Modular Analysis of the Fujisaki-Okamoto Transformation", TCC 2017.
- E. Alkim, L. Ducas, T. Pöppelmann, P. Schwabe, "Post-quantum key exchange — a new hope", USENIX Security 2016.
- D. J. Bernstein 외, "KyberSlash: Exploiting secret-dependent division timings in Kyber implementations", 2024.
- R. Ueno, K. Xagawa, Y. Tanaka, A. Ito, J. Takahashi, N. Homma, "Curse of Re-encryption: A Generic Power/EM Analysis on Post-Quantum KEMs", TCHES 2022.
- M. Barbosa 외, "X-Wing: The Hybrid KEM You've Been Looking For", 2024.
- RustCrypto `ml-kem` 크레이트 문서: https://docs.rs/ml-kem
