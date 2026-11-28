#import "/theme/template.typ": *

#supplement-chapter("56B", 56)[
= TFHE와 프로그래머블 부트스트래핑

#objectives(
  [토러스 $TT = RR slash ZZ$ 위의 LWE, GLWE, GGSW 암호문이 무엇을 담고 서로 어떻게 연결되는지 설명한다.],
  [가젯 분해와 외부곱이 "잡음을 곱하지 않고 더하는" 원리를 이해하고, 외부곱으로 CMux를 만든다.],
  [법 전환 → 블라인드 회전 → 표본 추출 → 키 전환으로 이어지는 부트스트래핑 파이프라인을 단계별로 따라간다.],
  [테스트 다항식을 설계해 임의의 룩업 테이블(LUT)을 동형으로 평가하고, 패딩 비트와 음순환성의 관계를 안다.],
  [부울 게이트, 이변수 LUT, 기수(radix)·CRT 정수 연산을 PBS 위에 쌓는 방법을 안다.],
  [다중 비트 PBS, 트리 기반 PBS, 다중 값 PBS 같은 가속 기법의 아이디어를 안다.],
  [Rust로 장난감 TFHE를 직접 구현해 3비트 LUT, NAND 사슬, 8비트 덧셈을 동형으로 계산하고, tfhe-rs·Concrete의 사용법을 익힌다.],
)

#history[
  2014년 겨울, 레오 뒤카(Léo Ducas)와 다니엘레 미치안초(Daniele Micciancio)는 한 가지 질문에 매달렸다. 젠트리의 부트스트래핑은 왜 이렇게 느린가? 당시 HElib의 부트스트래핑은 수 분이 걸렸고, 그 사이에 수천 개의 슬롯을 한꺼번에 새로 고치는 "도매" 방식이었다. 두 사람은 반대로 갔다. 암호문 하나에 비트 하나만 담고, 게이트 하나를 계산할 때마다 부트스트래핑을 하되 그것을 1초 안에 끝내자. 2015년 유로크립트에 실린 FHEW("Fastest Homomorphic Encryption in the West")는 NAND 게이트 하나와 부트스트래핑을 합쳐 1초 남짓에 해냈다.

  이듬해 일라리아 칠로티(Ilaria Chillotti), 니콜라 가마(Nicolas Gama), 마리야 게오르기에바(Mariya Georgieva), 말리카 이자바셴(Malika Izabachène)은 같은 구조를 실수 토러스 위에서 다시 썼다. 행렬 곱을 다항식과 벡터의 "외부곱"으로 바꾸고, 누산기를 GSW에서 RLWE로 바꾸자 부트스트래핑은 수십 밀리초로 줄었다. 이것이 TFHE다. 몇 년 뒤 이 연구자 중 일부가 합류한 프랑스 스타트업 자마(Zama)는 부트스트래핑이 잡음을 지우는 것만이 아니라 *임의의 함수를 공짜로 계산*한다는 사실을 전면에 내세웠다. "프로그래머블 부트스트래핑"이라는 이름은 그렇게 붙었다. 오늘날 TFHE는 암호화된 정수 연산, 암호화된 신경망 추론, 블록체인의 기밀 토큰에까지 쓰인다.
]

56장에서 우리는 동형 암호의 큰 지도를 그리며 TFHE를 "연산마다 빠른 부트스트래핑을 하는 체계"로 한 쪽 남짓 소개했다. 이 장은 그 한 쪽을 현미경으로 들여다본다. 목표는 단순하다. 장이 끝날 때 독자는 400줄 남짓의 Rust 코드로 *진짜로 동작하는* 프로그래머블 부트스트래핑을 손에 쥐게 된다. 그 코드는 3비트 입력의 임의 함수를 암호문 상태로 계산하고, NAND 게이트를 스무 번 연달아 계산해도 잡음이 쌓이지 않으며, 8비트 정수 둘을 암호화된 채로 더한다.

56장에서 이미 다룬 내용, 즉 LWE와 RLWE의 기본 정의, 동형 암호의 분류, 젠트리의 부트스트래핑 아이디어, BFV/CKKS와의 비교표는 되풀이하지 않는다. 필요할 때마다 "56장 참조"라고만 적는다.

== 토러스: 실수를 1로 나눈 나머지

=== 왜 토러스인가

TFHE의 T는 토러스(torus)다. 수학적으로 $TT = RR slash ZZ$, 즉 실수를 1로 나눈 나머지의 집합이다. $0.3$ 과 $1.3$ 과 $-0.7$ 은 모두 같은 원소다. 원 둘레를 한 바퀴 도는 각도라고 생각하면 편하다. $TT$ 에서는 덧셈이 잘 정의되고(각도를 더한다), 정수배도 잘 정의된다($3 dot 0.4 = 1.2 = 0.2$). 그러나 *토러스 원소끼리의 곱셈은 정의되지 않는다*. $0.5 dot 0.3$ 을 생각해 보자. 토러스에서 $0.5 = 1.5$ 인데, $0.5 dot 0.3 = 0.15$ 와 $1.5 dot 0.3 = 0.45$ 는 서로 다른 원소다. 대표원을 어떻게 고르느냐에 따라 답이 달라지므로 곱셈은 잘 정의되지 않는다. 그래서 $TT$ 는 환이 아니라 $ZZ$-가군(module)이다.

이 "곱셈 없음"은 단점처럼 보이지만 TFHE 설계 전체의 열쇠다. 암호문끼리 곱할 수 없으니, TFHE는 처음부터 "토러스 원소 × 작은 정수"만으로 모든 것을 해결하도록 설계되었다. 56장의 BFV에서 암호문 곱셈이 잡음을 곱해 키운 것을 떠올리면, 이 제약이 오히려 잡음 관리를 쉽게 한다는 것을 짐작할 수 있다.

=== 컴퓨터 위의 토러스: u32 하나

실제 구현에서 실수를 쓸 수는 없다. TFHE는 토러스를 $q = 2^32$ (또는 $2^64$) 칸으로 나눈 이산 토러스 $TT_q = q^(-1) ZZ slash ZZ$ 를 쓴다. 원소 $x slash 2^32$ 을 부호 없는 32비트 정수 $x$ 로 저장하면, 놀랍게도 CPU의 *넘침(wrapping) 덧셈이 곧 mod 1 덧셈*이다. 정수배도 넘침 곱셈 그대로다. 따로 모듈러 연산을 할 필요가 없고, 이것이 TFHE 구현이 빠른 이유 중 하나다.

#figure(
  table(
    columns: 3,
    align: (left, left, left),
    [*토러스 개념*], [*u32 표현*], [*Rust*],
    [$x in TT$], [$floor(x dot 2^32)$], [`x: u32`],
    [$x + y mod 1$], [넘침 덧셈], [`x.wrapping_add(y)`],
    [$k dot x$, $k in ZZ$], [넘침 곱셈], [`x.wrapping_mul(k as u32)`],
    [$-x$], [2의 보수], [`x.wrapping_neg()`],
    [$x approx 0$ 인가?], [부호 있는 정수로 보아 절댓값이 작은가], [`x as i32`],
  ),
  caption: [토러스 연산과 u32 연산의 대응.],
)

=== 메시지 부호화와 패딩 비트

메시지 공간이 $ZZ_p$ (예: $p = 4$, 즉 2비트)라 하자. TFHE는 메시지 $m$ 을 토러스의 $m slash (2p)$ 지점에 놓는다. 32비트로는 $Delta = 2^32 slash (2p)$ 라 두고 $mu = Delta dot m$ 이다. 분모에 $p$ 가 아니라 $2p$ 를 쓰는 것에 주목하라. 메시지가 토러스의 *위쪽 반원* $[0, 1 slash 2)$ 만 쓰고, 아래쪽 반원은 비워 둔다. 이 빈 비트를 *패딩 비트*(padding bit)라 한다. 왜 반을 버리는지는 56B.6절에서 테스트 다항식의 음순환성을 볼 때 분명해진다.

#figure(
  image("/figures/ch56b/torus.svg", width: 95%),
  caption: [$p = 4$ 일 때 토러스 위의 부호화. 메시지는 위 반원의 네 점에 놓이고, 각 점 주위의 부채꼴 안에 잡음이 머물면 올바르게 복호된다. u32로 보면 최상위 비트가 패딩, 그다음 비트들이 메시지, 나머지가 잡음이다.],
)

복호는 위상(phase)을 가장 가까운 $Delta$ 의 배수로 반올림하는 것이다. 잡음 $e$ 가 $|e| < Delta slash 2$ 이면 정확하다. 이 "칸의 반"이 TFHE에서 모든 잡음 분석의 기준선이 된다. 메시지 비트를 하나 늘릴 때마다 칸이 반으로 줄어 잡음 여유가 1비트 줄어든다. 그래서 TFHE의 메시지는 보통 1–8비트로 작다.

#code-file("/code/crates/ch56b-tfhe/src/torus.rs")

#warning[
  토러스 표현은 *정확한* 정수 연산처럼 보이지만, 위상 안에는 언제나 잡음이 있다. 복호 결과가 맞더라도 잡음이 칸 경계 가까이 있으면 다음 연산에서 틀릴 수 있다. TFHE 라이브러리가 "오류 확률 $2^(-64)$" 또는 "$2^(-128)$" 같은 목표를 두고 매개변수를 고르는 이유다. 장난감 구현의 테스트가 통과했다고 해서 오류 확률이 작다는 뜻은 아니다.
]

== 세 가지 암호문: LWE, GLWE, GGSW

=== LWE 암호문 복습

비밀키 $s = (s_1, dots, s_n) in {0, 1}^n$ (TFHE는 보통 이진 키를 쓴다)에 대해, 토러스 원소 $mu$ 의 LWE 암호문은

$ "LWE"_s (mu) = (a_1, dots, a_n, b), quad b = sum_(i=1)^n a_i s_i + mu + e $

다. $a_i in TT$ 는 균등 난수, $e$ 는 작은 가우스 잡음이다. *위상* $phi = b - chevron.l a, s chevron.r = mu + e$ 은 키를 아는 사람만 계산할 수 있다. 덧셈은 성분별 덧셈이고, 작은 정수 $k$ 를 곱하는 것도 성분별 정수배다. 잡음은 덧셈에서 더해지고, $k$ 배에서 $|k|$ 배로 커진다. 키가 없어도 $(0, dots, 0, mu)$ 를 만들 수 있는데, 이것을 *자명한 암호문*(trivial ciphertext)이라 한다. 잡음이 0이고 안전성도 없지만, 상수를 더하거나 누산기의 초깃값으로 쓸 때 요긴하다.

LWE 구현(`src/lwe.rs`)은 위 정의를 그대로 옮긴 것으로, `encrypt`, `phase`, `add`, `sub`, `scale`, `trivial` 만 있다.

=== GLWE: 다항식으로 일반화

LWE의 $a_i$ 와 $s_i$ 를 토러스 원소 대신 *다항식*으로 바꾼 것이 GLWE(General LWE)다. 다항식 환 $TT_N [X] = TT[X] slash (X^N + 1)$ 의 원소 $M(X)$ 를 메시지로 삼고, 비밀키 $S = (S_1, dots, S_k)$ 는 이진 계수 다항식 $k$ 개다.

$ "GLWE"_S (M) = (A_1, dots, A_k, B), quad B = sum_(i=1)^k A_i S_i + M + E. $

$k = 1$ 이면 56장의 RLWE와 같고, $N = 1$ 이면 LWE와 같다. GLWE는 둘을 하나로 묶은 틀이다. tfhe-rs의 기본 매개변수는 대개 $k = 1$ 또는 $k = 2$ 와 $N = 2^10$–$2^14$ 를 쓴다. 이 장의 장난감 구현은 $k = 1$, $N = 256$ 이다.

GLWE 암호문은 $N$ 개의 메시지를 한꺼번에 담는다. 그러나 TFHE에서 GLWE의 진짜 용도는 메시지 저장이 아니라 *누산기*(accumulator)다. 부트스트래핑 동안 테스트 다항식이라는 표 전체를 GLWE에 넣고 회전시키게 된다.

다항식 곱 $X^N = -1$ 때문에 생기는 성질 하나를 기억하자. $X^k$ 를 곱하면 계수가 $k$ 칸 오른쪽으로 밀리고, 끝을 넘어간 계수는 *부호가 바뀌어* 앞으로 돌아온다. 이것을 *음순환*(negacyclic) 회전이라 한다. $X^(2N) = 1$ 이므로 회전량은 $ZZ_(2N)$ 의 원소다.

$ X dot (c_0 + c_1 X + dots + c_(N-1) X^(N-1)) = -c_(N-1) + c_0 X + dots + c_(N-2) X^(N-1). $

=== GGSW: 작은 정수를 행렬로 암호화

세 번째 암호문 GGSW(General GSW)는 *작은 정수* $mu$ (TFHE에서는 거의 언제나 비밀키의 비트 0 또는 1)를 암호화한다. GGSW는 GLWE 암호문을 $(k+1) ell$ 개 쌓은 행렬이다. 밑 $beta = 2^"base_log"$ 와 단계 수 $ell$ 에 대해 *가젯 벡터*(gadget vector)

$ g = (1 / beta, 1 / beta^2, dots, 1 / beta^ell) $

를 정의하고, $j$ 번째 성분 블록에 0의 GLWE 암호문에 $mu dot g$ 를 얹는다. $k = 1$ 일 때 구체적으로 행은 다음 $2 ell$ 개다.

$ C_(0,j) = "GLWE"_S (0) + (mu slash beta^j, 0), quad C_(1,j) = "GLWE"_S (0) + (0, mu slash beta^j). $

$C_(0,j)$ 의 위상은 $-mu S slash beta^j$ 이고, $C_(1,j)$ 의 위상은 $mu slash beta^j$ 이다(잡음 생략). 이 구조가 왜 유용한지는 다음 절의 외부곱에서 드러난다.

#figure(
  image("/figures/ch56b/ciphertexts.svg", width: 95%),
  caption: [TFHE의 세 암호문. LWE는 $N = 1$ 인 GLWE이고, GGSW는 GLWE를 가젯 벡터 방향으로 쌓은 행렬이다. 외부곱은 GLWE를 작은 자릿수로 분해한 뒤 GGSW 행들과 내적한다.],
)

#figure(
  table(
    columns: 4,
    align: (left, left, left, left),
    [], [*LWE*], [*GLWE*], [*GGSW*],
    [메시지], [토러스 원소 $mu$], [토러스 다항식 $M(X)$], [작은 정수 $mu$],
    [크기], [$n + 1$ 원소], [$(k+1) N$ 원소], [$(k+1)^2 ell N$ 원소],
    [주된 역할], [사용자 데이터], [누산기, 테스트 다항식], [부트스트래핑 키],
    [연산], [덧셈, 정수배], [덧셈, $X^a$ 회전], [외부곱의 왼쪽 피연산자],
  ),
  caption: [세 암호문 비교.],
)

== 가젯 분해와 외부곱

=== 문제: 암호문끼리 곱하고 싶다

부트스트래핑의 핵심 연산은 "비밀키 비트 $s_i$ 가 1이면 누산기를 회전하고, 0이면 그대로 둔다"이다. 즉 $"ACC" <- "ACC" + s_i dot (X^(a_i) "ACC" - "ACC")$. 여기서 $s_i$ 는 암호화되어 있다. 암호문(작은 정수 $s_i$)과 암호문(GLWE 누산기)의 곱이 필요하다.

토러스 원소끼리는 곱할 수 없다고 했다. 해결책은 *한쪽을 작은 정수들로 쪼개는 것*이다. GLWE 누산기의 각 계수(큰 토러스 원소)를 밑 $beta$ 의 자릿수로 분해하면, 각 자릿수는 $[-beta slash 2, beta slash 2)$ 의 작은 정수다. 작은 정수 × 토러스 원소는 잘 정의된다. 그 상대는 $s_i$ 를 가젯 방향으로 미리 늘어놓아 둔 GGSW다.

=== 가젯 분해

토러스 원소 $x$ 를 상위 $"base_log" dot ell$ 비트만 남기고 반올림한 뒤, 밑 $beta$ 의 *부호 있는* 자릿수로 쓴다.

$ x approx sum_(j=1)^ell d_j / beta^j, quad d_j in [-beta slash 2, beta slash 2). $

부호 있는 자릿수를 쓰는 이유는 잡음 때문이다. 자릿수의 절댓값이 작을수록 외부곱의 잡음이 작다. $[0, beta)$ 대신 $[-beta slash 2, beta slash 2)$ 를 쓰면 자릿수 크기가 반으로 준다. 구현은 아래 자리부터 읽어 올라가며, 자릿수가 $beta slash 2$ 이상이면 $beta$ 를 빼고 윗자리에 1을 올린다. 맨 위에서 넘친 올림은 $1 equiv 0$ (mod 1) 이므로 버린다. 버린 하위 비트 때문에 생기는 오차 $|x - sum d_j slash beta^j| <= 1 slash (2 beta^ell)$ 를 *분해 오차*라 한다.

=== 외부곱

GLWE 암호문 $c = (A, B)$ 와 GGSW 암호문 $C = "GGSW"(mu)$ 의 *외부곱*(external product)은

$ C ⊡ c = sum_(j=1)^ell "Dec"_j (A) dot C_(0,j) + sum_(j=1)^ell "Dec"_j (B) dot C_(1,j) $

이다. $"Dec"_j (A)$ 는 $A$ 의 각 계수를 분해해 $j$ 번째 자릿수만 모은 *작은 정수 계수 다항식*이다. 위상을 계산해 보자. $C_(0,j)$ 의 위상이 $-mu S slash beta^j + E_(0,j)$, $C_(1,j)$ 의 위상이 $mu slash beta^j + E_(1,j)$ 이므로

$ phi(C ⊡ c) = -mu S sum_j "Dec"_j (A) / beta^j + mu sum_j "Dec"_j (B) / beta^j + "잡음" approx mu (B - A S) = mu dot phi(c). $

GLWE 위상에 $mu$ 가 곱해졌다. 잡음은 어떻게 될까? 새 잡음은 대략

$ underbrace(sum_(j) "Dec"_j dot E_j, "자릿수 × GGSW 잡음") + underbrace(mu dot ("분해 오차") dot S, "분해 오차") + underbrace(mu dot E_c, "입력 잡음") $

이다. 핵심은 세 항이 *더해진다*는 것이다. 입력 잡음 $E_c$ 에는 작은 정수 $mu in {0, 1}$ 만 곱해질 뿐이고, 분해 덕에 GGSW 잡음에는 작은 자릿수만 곱해진다. 56장의 BFV 곱셈에서 두 잡음이 서로 곱해지던 것과 대조적이다. 이 "가산적 잡음 증가"가 $n$ 번의 외부곱을 연달아 해도 잡음이 감당할 만한 이유다.

#theorem("외부곱의 잡음 (분산 근사)")[
  GGSW 잡음 분산 $sigma_"bk"^2$, 입력 GLWE 잡음 분산 $sigma_"in"^2$, $mu in {0,1}$ 일 때, 외부곱 결과의 잡음 분산은 대략
  $ sigma_"out"^2 approx (k+1) ell N frac(beta^2, 12) sigma_"bk"^2 + frac(1 + k N slash 2, 12 beta^(2 ell)) + mu sigma_"in"^2 $
  이다. 첫 항은 자릿수와 키 잡음, 둘째 항은 분해 오차와 이진 키, 셋째 항은 입력 잡음이다.
]

이 식에서 $beta$ 와 $ell$ 사이의 줄다리기가 보인다. $beta$ 가 크면 첫 항이 커지고, $beta^ell$ 이 작으면 둘째 항이 커진다. $ell$ 을 늘리면 둘째 항은 줄지만 외부곱 비용이 $ell$ 에 비례해 커진다. 실전 매개변수는 이 세 가지를 오류 확률 목표에 맞춰 최적화한 결과다. 장난감 구현은 $beta = 2^8$, $ell = 3$ 을 쓴다(상위 24비트만 쓴다).

=== CMux: 암호화된 선택

외부곱으로 *제어된 다중화기*(controlled multiplexer, CMux)를 만든다. 비트 $b$ 의 GGSW와 두 GLWE $c_0, c_1$ 에 대해

$ "CMux"(C_b; c_0, c_1) = c_0 + C_b ⊡ (c_1 - c_0). $

$b = 0$ 이면 $c_0$, $b = 1$ 이면 $c_1$ 의 암호문이 나온다. 서버는 어느 쪽이 선택되었는지 모른다. CMux 하나는 외부곱 하나이고, 비용은 다항식 곱 $(k+1)^2 ell$ 번이다. 실전 구현은 이 다항식 곱을 FFT(부동소수점) 또는 NTT로 하고, 부트스트래핑 키를 미리 푸리에 영역으로 변환해 둔다. 장난감 구현은 $O(N^2)$ 교과서 곱셈을 쓴다.

#code-file("/code/crates/ch56b-tfhe/src/glwe.rs")

#lab("외부곱과 CMux 검증")[
  `external_product_and_cmux` 테스트는 256개 계수에 $0, 1, 2, 3$ 을 반복해 담은 GLWE와 GGSW(0), GGSW(1)의 외부곱을 계산해 모든 계수가 $0$ 또는 원래 값으로 복호되는지 확인한다. 같은 테스트에서 CMux가 비트에 따라 두 암호문 중 하나를 고르는지도 확인한다. `decompose_recomposes` 는 무작위 u32 1000개를 분해·재조합해 오차가 $2^7$ (버린 8비트의 반) 이하인지 검사한다.
]

== 게이트 부트스트래핑의 탄생: FHEW에서 TFHE로

=== 부트스트래핑을 다시 생각하기

56장에서 본 젠트리의 부트스트래핑은 "복호 회로를 동형으로 계산한다"였다. LWE 복호는 $b - chevron.l a, s chevron.r$ 을 계산한 뒤 반올림하는 것이다. 앞부분은 선형이라 쉽지만, *반올림*은 비선형이라 어렵다. FHEW의 통찰은 이 두 단계를 하나의 대수 구조에 담는 것이다.

위상을 $ZZ_(2N)$ 으로 반올림해 $tilde(phi) in ZZ_(2N)$ 이라 하자. 그러면 $X^(tilde(phi))$ 는 $X^(2N) = 1$ 인 다항식 환에서 잘 정의되고,

$ X^(tilde(phi)) = X^(tilde(b)) dot product_(i=1)^n X^(-tilde(a)_i s_i) $

로 쪼개진다. 각 인자 $X^(-tilde(a)_i s_i)$ 는 $s_i = 0$ 이면 1, $s_i = 1$ 이면 $X^(-tilde(a)_i)$ 이므로 CMux로 고를 수 있다! *선형 부분(내적)은 지수의 덧셈, 즉 다항식의 곱으로 바뀌고, 비선형 부분(반올림)은 다항식 계수 하나를 읽는 것으로 바뀐다.* 이것이 FHEW 계열 부트스트래핑의 전부다.

=== FHEW와 TFHE의 차이

#figure(
  table(
    columns: 3,
    align: (left, left, left),
    [], [*FHEW (2015)*], [*TFHE (2016–2020)*],
    [누산기], [GSW/RGSW 행렬], [GLWE(RLWE) 벡터],
    [누산기 갱신], [행렬 × 행렬], [GGSW × GLWE (외부곱)],
    [블라인드 회전 방식], [AP(Alperin-Sheriff–Peikert), 키 비트 묶음 표], [GINX 방식, 이진 키 비트마다 CMux],
    [키 분포], [임의 작은 키], [이진(또는 삼진) 키],
    [게이트당 시간(발표 당시 CPU)], [1초 미만], [수십 밀리초 → 약 13 ms(2017년 판)],
    [부트스트래핑 키 크기], [GB급], [수십 MB],
  ),
  caption: [FHEW와 TFHE의 비교(논문 발표 당시 기준).],
)

TFHE의 결정적 개선은 누산기를 행렬(GSW)이 아니라 벡터(GLWE)로 둔 것이다. 행렬 × 행렬 대신 행렬 × 벡터를 하면 비용이 $(k+1) ell$ 배 준다. 외부곱이라는 이름도 "GGSW라는 행렬이 GLWE라는 벡터에 작용한다"는 뜻이다. 이후 연구에서 두 계열의 차이는 점점 흐려졌고, 오늘날 OpenFHE는 두 방식(AP, GINX)과 LMKCDEY 방식을 모두 제공한다.

=== 게이트 부트스트래핑

FHEW/TFHE의 원래 쓰임새는 부울 회로다. 비트 $x, y in {0, 1}$ 을 암호화한 뒤, 예를 들어 NAND는 다음처럼 계산한다.

+ 두 LWE 암호문을 더한다: 위상은 $x + y in {0, 1, 2}$ 를 부호화한 값이다(선형, 공짜).
+ 부트스트래핑으로 "$x + y < 2$ 이면 1, 아니면 0"을 계산한다.

원 논문은 $p = 8$ 칸과 상수 오프셋 같은 조금 다른 부호화를 쓰지만 원리는 같다. 이항 게이트 하나가 부트스트래핑 하나다. NOT은 $1 - x$ 라 선형이므로 부트스트래핑이 필요 없다. MUX처럼 입력이 셋인 게이트는 부트스트래핑 두세 번으로 만든다. NAND만 있으면 모든 회로를 만들 수 있으므로(함수적 완전성), 이것으로 *완전* 동형 암호가 된다. 부트스트래핑 출력은 잡음이 초기화된 새 암호문이므로 회로 깊이에 제한이 없다.

== 프로그래머블 부트스트래핑의 4단계

이제 이 장의 본론이다. 장난감 구현의 `ServerKey::pbs` 함수는 다음 네 줄이다.

```rust
let acc = blind_rotate(self, c, v);     // 1·2단계
key_switch(self, &sample_extract(&acc)) // 3·4단계
```

#figure(
  image("/figures/ch56/tfhe-pbs.svg", width: 92%),
  caption: [56장의 PBS 개념도(다시 실음). 이 절에서는 각 상자를 코드 수준으로 연다.],
)

=== 1단계: 법 전환

입력 LWE 암호문 $(a, b)$ 의 각 성분은 $2^32$ 칸의 토러스 원소다. 블라인드 회전은 다항식의 지수로 쓸 값이 필요하므로 $ZZ_(2N)$ 으로 반올림한다.

$ tilde(a)_i = round(2N dot a_i), quad tilde(b) = round(2N dot b) quad (mod 2N). $

u32로는 `(x + 2^(sh-1)) >> sh`, $"sh" = 32 - log_2 (2N)$ 이다. 이 반올림은 위상에 새 오차를 더한다. $tilde(phi) = 2N dot phi + epsilon$ 이고, $epsilon$ 은 반올림 오차 $n + 1$ 개의 합이다. 이진 키라면 대략 $n slash 2$ 개 항만 기여하고 각 항은 $[-1 slash 2, 1 slash 2]$ 의 균등 분포이므로, 표준편차는 $sqrt((n slash 2 + 1) slash 12)$ 칸 정도다. 장난감 매개변수($n = 64$, $2N = 512$)에서 이것은 토러스로 약 $2^(-8.3)$ 이다. 실은 이 *법 전환 잡음이 TFHE 오류 확률을 좌우하는 가장 큰 항*이다. 메시지 공간을 키우려면 $N$ 을 키워야 하는 이유이기도 하다($N$ 을 두 배로 하면 칸 하나에 쓸 수 있는 해상도가 두 배가 된다).

=== 2단계: 블라인드 회전

누산기를 자명한 GLWE 암호문 $(0, X^(-tilde(b)) v(X))$ 로 시작한다. $v(X)$ 는 계산할 함수의 *테스트 다항식*이다(다음 절). 그다음 $i = 1, dots, n$ 에 대해

$ "ACC" <- "CMux"("BSK"_i; "ACC", X^(tilde(a)_i) "ACC") $

를 한다. $"BSK"_i = "GGSW"_S (s_i)$ 는 *부트스트래핑 키*로, 입력 LWE 키의 각 비트를 출력 GLWE 키로 암호화한 것이다. 끝나면

$ "ACC" = "GLWE"_S (X^(-tilde(b) + sum_i tilde(a)_i s_i) dot v(X)) = "GLWE"_S (X^(-tilde(phi)) dot v(X)) $

이다. 서버는 $tilde(phi)$ 를 모른 채 테스트 다항식을 $tilde(phi)$ 만큼 회전시켰다. 이것을 *블라인드 회전*(blind rotation)이라 한다. $X^(-tilde(phi)) v(X)$ 의 상수항은 $v_(tilde(phi))$ 이다($0 <= tilde(phi) < N$ 일 때). 즉 *표의 $tilde(phi)$ 번째 칸을 암호문 상태로 읽었다.*

#figure(
  image("/figures/ch56b/blind-rotate.svg", width: 98%),
  caption: [$N = 16$, $p = 4$ 의 테스트 다항식과 블라인드 회전. 각 메시지는 계수 4개짜리 칸을 차지하고, 반 칸 앞당겨 배치해 잡음 $plus.minus 2$ 칸까지 반올림한다. 0 아래로 내려간 위상은 음순환으로 끝의 $-f(0)$ 칸을 읽어 다시 $f(0)$ 이 된다.],
)

비용은 CMux $n$ 번, 즉 외부곱 $n$ 번이다. 실전 매개변수($n approx 800$, $N = 2048$)에서 다항식 곱 수천 번이 필요하고, 이것이 PBS 시간의 대부분을 차지한다. 장난감 구현의 루프에는 $tilde(a)_i = 0$ 이면 건너뛰는 작은 최적화가 있다($X^0$ 회전은 아무것도 바꾸지 않으므로).

=== 3단계: 표본 추출

블라인드 회전의 결과는 GLWE 암호문이지만, 우리는 그 *상수항*만 원한다. GLWE에서 계수 하나를 LWE 암호문으로 꺼내는 연산을 *표본 추출*(sample extraction)이라 한다. 잡음을 늘리지 않는, 순전히 계수를 재배열하는 연산이다.

$(A S)$ 의 상수항은 음순환 곱에서 $A_0 S_0 - sum_(j=1)^(N-1) A_(N-j) S_j$ 이다. 따라서

$ a' = (A_0, -A_(N-1), -A_(N-2), dots, -A_1), quad b' = B_0 $

로 두면 $(a', b')$ 는 키 $s' = (S_0, S_1, dots, S_(N-1))$ (GLWE 키의 계수를 그대로 늘어놓은 것) 아래에서 상수항의 LWE 암호문이다. 차원이 $k N$ 으로 커졌다는 점에 주의하라. 장난감에서는 $n = 64$ 에서 $N = 256$ 이 되었다.

=== 4단계: 키 전환

표본 추출로 나온 LWE 암호문은 키 $s'$ (차원 $k N$) 아래에 있다. 다음 연산의 입력이 되려면 원래 키 $s$ (차원 $n$) 로 돌아가야 한다. 이것이 *키 전환*(key switching)이다. 키 전환 키는 $s'$ 의 각 비트에 가젯을 곱해 $s$ 로 암호화한 것이다.

$ "KSK"_(i,j) = "LWE"_s (s'_i slash beta_"ks"^j). $

입력 $(a', b')$ 의 각 $a'_i$ 를 분해해 $a'_i approx sum_j d_(i,j) slash beta_"ks"^j$ 라 하면

$ (0, b') - sum_(i,j) d_(i,j) dot "KSK"_(i,j) $

의 위상은 $b' - sum_i a'_i s'_i + "잡음" = phi'$ 이다. 외부곱과 같은 분해 기법을 LWE 차원에서 쓴 것이다. 키 전환 잡음은 $k N ell_"ks"$ 개 항의 합이라 꽤 크고, 장난감 매개변수에서는 키 전환 키의 잡음을 $2^(-20)$ 으로 작게 두어 감당한다.

#warning[
  tfhe-rs의 기본 순서는 이 장의 구현과 반대로 *키 전환 → PBS* (KS-PBS)다. 큰 키 아래의 암호문을 "기본 형태"로 두고, 연산 직전에 작은 키로 내린 뒤 PBS가 다시 큰 키로 올린다. 이렇게 하면 PBS 출력과 다음 PBS 입력 사이에서 선형 연산(덧셈, 정수배)을 잡음이 작은 상태에서 할 수 있다. 어느 쪽이든 수학은 같지만, 잡음 분석과 매개변수는 순서에 따라 달라진다. 서로 다른 라이브러리의 매개변수를 섞어 쓰면 안 된다.
]

`src/pbs.rs` 의 핵심인 블라인드 회전과 표본 추출은 다음과 같다(전체 파일은 저장소 참조).

```rust
pub fn blind_rotate(sk: &ServerKey, c: &LweCt, v: &Poly) -> GlweCt {
    let nn = sk.p.big_n;
    let b = mod_switch(c.b, nn);
    let mut acc = GlweCt::trivial(v.clone()).rotate(2 * nn - b);
    for (ai, bk) in c.a.iter().zip(&sk.bsk) {
        let a = mod_switch(*ai, nn);
        if a == 0 {
            continue;
        }
        // s_i = 1 이면 X^{a_i} 를 곱한다.
        let rot = acc.rotate(a);
        acc = cmux(bk, &acc, &rot);
    }
    acc
}

pub fn sample_extract(c: &GlweCt) -> LweCt {
    let n = c.a.len();
    let mut a = vec![0u32; n];
    a[0] = c.a[0];
    for j in 1..n {
        a[j] = c.a[n - j].wrapping_neg();
    }
    LweCt { a, b: c.b[0] }
}
```

키 전환은 분해한 자릿수만큼 키 전환 키를 빼는 이중 루프다.

```rust
pub fn key_switch(sk: &ServerKey, c: &LweCt) -> LweCt {
    let mut out = LweCt::trivial(sk.p.n, c.b);
    for (ai, row) in c.a.iter().zip(&sk.ksk) {
        for (d, k) in sk.p.ks.decompose(*ai).into_iter().zip(row) {
            if d != 0 {
                out = out.sub(&k.scale(d as u32));
            }
        }
    }
    out
}
```

== 테스트 다항식: 룩업 테이블을 다항식에 굽기

=== 칸 나누기

함수 $f: ZZ_p -> ZZ_p$ 를 계산하고 싶다. 입력 위상 $phi approx m slash (2p)$ 이므로 법 전환 후 $tilde(phi) approx m dot (2N) slash (2p) = m dot N slash p$ 다. 그러니 계수 $N$ 개를 $p$ 개의 칸(box)으로 나누고, $m$ 번째 칸의 모든 계수를 $Delta_"out" dot f(m)$ 로 채우면 된다. 칸 크기는 $N slash p$ 다.

잡음 때문에 $tilde(phi)$ 는 $m N slash p$ 근처에서 흔들린다. 반올림을 흉내 내려면 칸 경계를 *반 칸 앞당겨* $m N slash p - N slash (2p)$ 에서 $m N slash p + N slash (2p)$ 까지를 $m$ 의 칸으로 삼는다. 계수 $j$ 의 메시지는

$ m(j) = floor((j + N slash (2p)) / (N slash p)). $

=== 음순환이 패딩 비트를 요구하는 이유

$m = 0$ 인데 잡음이 음수라면 $tilde(phi)$ 는 $2N - 1, 2N - 2, dots$ 가 된다. $X^(-tilde(phi)) = X^(2N - tilde(phi)) = X^(|epsilon|)$ 이므로 상수항은 $v$ 의 $N - |epsilon|$ 번째 계수의 *음수*다($X^N = -1$). 그래서 맨 끝 반 칸에는 $-f(0)$ 을 넣어 둔다. 음수의 음수는 다시 $f(0)$ 이다.

더 일반적으로, 위상이 $[N, 2N)$ 즉 토러스의 아래 반원에 있으면 블라인드 회전은 $-v_(tilde(phi) - N)$ 을 돌려준다. 이 범위를 쓰는 메시지가 있었다면 $f$ 의 값이 부호 반전된 채 나와 버린다. 이것이 메시지를 위쪽 반원에만 두는 *패딩 비트*의 존재 이유다. 테스트 다항식 하나는 $N$ 개 계수밖에 없는데, 위상은 $2N$ 개 값을 가질 수 있다. 나머지 반은 음순환이 "공짜로" 채우는데, 그 값은 우리가 고를 수 없다.

#definition("반순환 함수")[
  $g: ZZ_(2N) -> TT$ 가 $g(x + N) = -g(x)$ 를 만족하면 반순환(negacyclic) 함수라 한다. 테스트 다항식 하나로 블라인드 회전이 계산할 수 있는 함수는 정확히 반순환 함수다. 패딩 비트는 임의의 $f$ 를 위쪽 반원에 제한해 반순환 확장 문제를 피하는 방법이다.
]

패딩 비트는 덧셈 결과가 넘칠 때도 보호막이 된다. $p = 4$ 공간에서 $3 + 2 = 5$ 를 계산하면 위상은 $5 slash 8$ 로 아래 반원에 들어가고, PBS는 $-f(1)$ 을 돌려준다. 그래서 TFHE 위의 정수 연산은 "넘칠 수 있는 덧셈 직후에 반드시 PBS로 정리한다"는 규율을 지킨다. 반대로 패딩 비트를 쓰지 않고 반순환 함수만 계산하는 방식(예: 부호 함수 계산)이나, PBS 두 번으로 패딩 없이 임의 함수를 계산하는 기법(WoP-PBS, Without-Padding PBS)도 연구되어 있다.

=== 출력 부호화의 자유

테스트 다항식의 계수에 무엇을 넣을지는 자유다. 입력 공간 $p_"in"$ 과 출력 공간 $p_"out"$ 이 달라도 된다. 예를 들어 $p_"in" = 16$ 에서 4비트 값을 읽어 $p_"out" = 4$ 의 2비트 값으로 내보낼 수 있다. 또한 계수에 $Delta_"out" dot f(m)$ 대신 임의의 토러스 값을 넣을 수 있으므로, 출력에 상수를 더하거나 배율을 바꾸는 것도 PBS 한 번에 흡수된다. 장난감 구현의 `test_poly` 는 입출력 공간이 같은 가장 단순한 경우만 다룬다.

#lab("3비트 임의 LUT")[
  `pbs_evaluates_any_3bit_lut` 테스트는 표 $[5, 0, 7, 7, 2, 1, 6, 3]$ 을 테스트 다항식으로 만들어 $m = 0, dots, 7$ 의 암호문에 적용한다. 순열도 아니고 다항식으로 표현하기도 어려운 함수지만, PBS 한 번이면 된다. 같은 일을 BFV에서 하려면 $ZZ_8$ 위의 보간 다항식을 평가해야 한다(그마저 $ZZ_8$ 은 체가 아니라서 까다롭다).
]

=== 잡음 초기화를 눈으로 보기

PBS 출력의 잡음은 입력 잡음과 무관하다. 출력 잡음은 블라인드 회전(부트스트래핑 키 잡음 $n$ 번 누적)과 키 전환 잡음으로만 정해진다. 입력 잡음은 오직 "올바른 칸을 읽었는가"에만 영향을 준다. 예제 `examples/demo.rs` 는 0의 암호문을 255번 더해 잡음을 키운 뒤 PBS를 한 번 하고 잡음을 측정한다.

```text
평가 키 생성: 8.284666ms
0을 255번 더한 뒤 잡음: 2^-13.4
PBS 1회: 19.5135ms
결과 1 , PBS 후 잡음: 2^-11.5
```

(Apple 실리콘 노트북, 릴리스 빌드, 단일 스레드. 측정값은 실행마다 다르다.) 놀랍게도 PBS 후 잡음이 *더 크다*. 신선한 장난감 암호문의 잡음은 $2^(-20)$ 이고 255번 더해도 $2^(-13)$ 대인데, PBS 출력은 $2^(-11.5)$ 정도로 고정된다. 이것이 부트스트래핑의 진짜 의미다. 잡음을 0으로 만드는 것이 아니라 *입력 잡음이 얼마이든 정해진 수준으로 되돌린다*. 칸의 반($2^(-5)$, $p = 8$)보다 충분히 작은 고정 수준이면 연산을 무한히 이어 갈 수 있다. `nand_truth_table_and_chain` 테스트는 NAND를 20번 연쇄해도 매번 올바르게 복호되는지 확인한다.

== 장난감 매개변수와 그 한계

#figure(
  table(
    columns: 3,
    align: (left, right, left),
    [*매개변수*], [*장난감 값*], [*의미*],
    [$n$], [64], [LWE 차원 (실전 약 600–1000)],
    [$N$, $k$], [256, 1], [GLWE 다항식 크기와 개수 (실전 $N = 2^10$–$2^14$)],
    [$sigma_"lwe"$], [$2^(-20)$], [LWE·키 전환 키 잡음],
    [$sigma_"glwe"$], [$2^(-25)$], [부트스트래핑 키 잡음],
    [PBS 분해], [$beta = 2^8$, $ell = 3$], [상위 24비트],
    [KS 분해], [$beta = 2^4$, $ell = 5$], [상위 20비트],
    [부트스트래핑 키], [64 GGSW × 6 GLWE], [약 0.8 MB (u32 기준)],
    [PBS 시간], [약 20 ms], [$O(N^2)$ 곱, 단일 스레드],
  ),
  caption: [장난감 매개변수. 보안 수준은 사실상 0이다.],
)

이 매개변수는 *전혀 안전하지 않다*. $n = 64$ 의 LWE는 격자 축소로 즉시 풀리고, 잡음을 작게 잡아 오류 확률을 낮춘 대가로 문제는 더 쉬워졌다. 실전 매개변수가 큰 이유는 세 가지 제약이 맞물리기 때문이다. (1) 128비트 보안을 위해 $n$ 과 $N$ 은 크고 잡음은 커야 한다(56C장의 lattice-estimator 참조). (2) 그런데 잡음이 크면 칸의 반을 넘을 확률이 커진다. (3) 법 전환 잡음을 줄이려면 $N$ 이 커야 하는데, 그러면 블라인드 회전이 느려진다. tfhe-rs의 매개변수는 이 세 제약을 오류 확률 $2^(-64)$ 수준(최근 기본값은 $2^(-128)$)에 맞춰 최적화한 결과다.

== PBS 위에 쌓기: 이변수 LUT와 정수 연산

=== 이변수 함수

PBS는 일변수 함수만 계산한다. 이변수 함수 $g(x, y)$ 는 두 입력을 하나로 *포장*(packing)해 계산한다. $x, y < r$ 이면 $r x + y < r^2$ 이므로, 공간 $r^2$ 에서 $t = r x + y$ 를 만든 뒤 $t |-> g(floor(t slash r), t mod r)$ 를 PBS로 계산한다. $r x$ 는 정수배라 잡음이 $r$ 배 커지지만 선형 연산이라 공짜다.

`bivariate_lut` 테스트는 $r = 4$, 공간 16에서 $max(x, y)$ 를 계산한다. 공간 16이면 칸의 반이 $2^(-6)$ 이고 장난감의 법 전환 잡음 $2^(-8.3)$ 과 비교하면 약 5 표준편차다. 장난감 매개변수가 감당할 수 있는 거의 한계다. 실제로 메시지 공간을 키우려 할 때 가장 먼저 부딪히는 벽이 이것이다.

=== 기수(radix) 정수

8비트, 64비트 같은 큰 정수는 작은 *블록*으로 나눈다. tfhe-rs의 기본 정수 형식은 블록마다 메시지 2비트와 올림(carry) 2비트를 두는 기수 $4$ 표현이다. 블록의 메시지 공간은 $2^4 = 16$ 이고 패딩 비트까지 5비트다. 64비트 정수는 블록 32개다.

장난감 구현은 블록당 메시지 2비트, 올림 1비트(공간 8)를 쓴다. 덧셈은 다음과 같다.

+ 블록별로 $s_i = x_i + y_i + c_(i-1)$ 를 계산한다(선형). 최대 $3 + 3 + 1 = 7 < 8$ 이라 넘치지 않는다.
+ PBS로 $x_i' = s_i mod 4$ 와 $c_i = floor(s_i slash 4)$ 를 계산한다.

블록당 PBS 2번, 8비트 덧셈에 8번이다. 이 *순차 올림 전파*는 블록 수에 비례하는 깊이를 가진다. tfhe-rs는 여러 최적화를 쓴다. 올림 공간에 여유가 있으면 덧셈을 여러 번 한 뒤 한꺼번에 정리하고(지연 올림), 병렬 접두합(parallel prefix) 방식의 올림 전파로 깊이를 $log$ 수준으로 줄이며, 블록별 PBS를 여러 코어에 나눈다.

#code-file("/code/crates/ch56b-tfhe/src/integer.rs")

#lab("암호화된 8비트 덧셈")[
  `radix_8bit_addition` 테스트는 $(200, 99)$, $(255, 1)$, $(37, 141)$ 쌍을 기수 4 블록 4개로 암호화해 더하고, 결과가 $(a + b) mod 256$ 인지 확인한다. $255 + 1$ 은 올림이 네 블록을 모두 지나가는 최악의 경우다.
]

=== CRT 표현

블록을 2의 거듭제곱 대신 서로소인 법 $p_1, dots, p_r$ 로 나눌 수도 있다. 정수 $x$ 를 $(x mod p_1, dots, x mod p_r)$ 로 표현하면(중국인의 나머지 정리, 2장), 덧셈과 곱셈이 *블록별로 독립*이 되어 올림 전파가 아예 없다. 블록별 PBS 하나로 $mod p_i$ 정리를 하면 된다. 대신 비교·나눗셈·비트 연산처럼 자릿수 구조가 필요한 연산이 어려워진다. tfhe-rs는 radix와 CRT 표현을 모두 제공하며, 곱셈과 덧셈이 주인 작업(예: 다항식 평가)에는 CRT가 유리할 수 있다.

#figure(
  table(
    columns: 3,
    align: (left, left, left),
    [], [*radix (기수 $2^b$)*], [*CRT ($p_1, dots, p_r$)*],
    [덧셈], [올림 전파 필요], [블록별 독립],
    [곱셈], [블록 쌍마다 이변수 PBS, 올림], [블록별 이변수 PBS],
    [비교, 시프트, 비트 연산], [자연스러움], [어려움 (표현 변환 필요)],
    [법], [$2^(b r)$], [$product p_i$],
    [tfhe-rs 형식], [`FheUint8`..`FheUint256` 등 기본], [`integer::crt` 모듈],
  ),
  caption: [radix와 CRT 표현 비교.],
)

== PBS 가속: 다중 비트, 트리, 다중 값

=== 다중 비트 블라인드 회전

블라인드 회전은 키 비트마다 CMux 하나다. *다중 비트*(multi-bit) PBS는 키 비트를 $d$ 개(보통 2–3개)씩 묶는다. 비트 두 개 $s_i, s_(i+1)$ 의 기여 $X^(tilde(a)_i s_i + tilde(a)_(i+1) s_(i+1))$ 는 네 가지 경우 중 하나다. 부트스트래핑 키에 $s_i s_(i+1)$, $s_i (1 - s_(i+1))$ 등 경우별 지시자의 GGSW를 넣어 두면

$ "ACC" <- "ACC" + sum_("경우" c) "GGSW"(chi_c) ⊡ ((X^(e_c) - 1) "ACC") $

로 한 번에 갱신할 수 있다. 순차 단계 수는 $n slash d$ 로 줄고, 각 단계의 외부곱 $2^d - 1$ 개는 *서로 독립이라 병렬로* 할 수 있다. 부트스트래핑 키는 $2^d - 1$ 배 커지고 잡음도 약간 늘어난다. 지연이 중요한 GPU 구현에서 특히 이득이 커서, tfhe-rs GPU 백엔드는 다중 비트 PBS를 기본으로 쓴다.

=== 트리 기반 PBS

8비트 입력의 LUT를 한 번에 계산하려면 메시지 공간이 $2^8$ 이어야 하고, $N$ 이 매우 커진다. *트리 기반*(tree-based) PBS는 큰 LUT를 작은 LUT들의 트리로 쪼갠다. 입력을 블록 $x = (x_1, x_2, dots)$ 로 나누고, 첫 블록 $x_1$ 로 PBS를 하되 가능한 모든 테스트 다항식을 *한꺼번에* 만든다. 즉 상위 블록으로 하위 표를 고르는 다중화기를 암호문 상태로 계산하는 것이다. 구성에 따라 첫 단계의 결과가 다음 단계의 테스트 다항식이 되기도 한다(Guimarães–Borin–Aranha 등의 연구). 이렇게 하면 작은 매개변수로 큰 표를 계산할 수 있으며, PBS 횟수는 표 크기에 대해 대략 블록 수에 비례하게 된다.

=== 다중 값 PBS

블라인드 회전은 테스트 다항식 $v(X)$ 에 대해 $X^(-tilde(phi)) v(X)$ 를 만든다. $v = v_0 (X) dot Q(X)$ 처럼 분해해, 블라인드 회전은 공통 부분 $v_0$ 으로 한 번만 하고 마지막에 평문 다항식 $Q_j (X)$ 를 곱하면 *같은 입력에 대한 여러 함수*를 한 번의 블라인드 회전으로 얻는다(Carpov–Izabachène–Mollimard, 2019). 기수 덧셈에서 나머지와 몫을 따로 PBS하던 두 번을 한 번으로 합칠 수 있다. 잡음은 $Q_j$ 의 노름만큼 커진다. 비슷한 생각으로, 한 GLWE의 여러 계수를 표본 추출해 여러 출력을 얻는 *다중 출력* 기법도 있다.

=== 그 밖의 기법

- *FFT 대신 NTT*: 부동소수점 FFT는 빠르지만 정확한 결과를 보장하지 않는다. 64비트 토러스에서는 FFT 오차가 잡음 예산을 잡아먹어, 정수 NTT를 쓰는 구현도 있다.
- *무패딩 PBS(WoP-PBS)*: 패딩 비트 없이 PBS 두 번으로 임의 함수를 계산해 메시지 공간을 두 배로 쓴다.
- *회로 부트스트래핑*: PBS 출력을 GGSW로 만들어 CMux 트리로 큰 표를 평가한다(수직·수평 패킹).
- *LMKCDEY 블라인드 회전*: 이진 키 대신 자기동형사상($X -> X^g$)을 이용해 키 분포 제약을 풀었다(Lee–Micciancio–Kim–Choi–Deryabin–Eom–Yoo, 2023). OpenFHE에 구현되어 있다.

#figure(
  table(
    columns: 3,
    align: (left, left, left),
    [*기법*], [*줄이는 것*], [*대가*],
    [다중 비트 PBS], [순차 단계 수 ($n -> n slash d$)], [BSK $2^d - 1$ 배, 잡음 증가],
    [트리 기반 PBS], [큰 LUT에 필요한 $N$], [PBS 횟수 증가],
    [다중 값 PBS], [같은 입력의 PBS 횟수], [출력 잡음 증가],
    [KS-PBS 순서], [선형 연산의 잡음], [키 전환 키 크기],
    [GPU 배치], [처리량], [지연 시간, 메모리],
  ),
  caption: [PBS 가속 기법 요약.],
)

== Rust 실습: 장난감 TFHE 전체

구현 전체는 `code/crates/ch56b-tfhe` 에 있다. 외부 의존성은 `rand` 하나이고, 블라인드 회전이 디버그 빌드에서 느리므로 `[profile.test]` 에 `opt-level = 3` 을 두었다. 모듈 구성은 다음과 같다.

#figure(
  table(
    columns: 2,
    align: (left, left),
    [*모듈*], [*내용*],
    [`torus`], [u32 토러스, 가우스 잡음, 패딩 비트 부호화·복호],
    [`lwe`], [이진 키 LWE, 덧셈, 정수배, 자명한 암호문],
    [`glwe`], [음순환 다항식 곱·회전, GLWE, 가젯 분해, GGSW, 외부곱, CMux],
    [`pbs`], [매개변수, 키 생성, 법 전환, 테스트 다항식, 블라인드 회전, 표본 추출, 키 전환, 이변수 LUT],
    [`integer`], [NAND/XOR/NOT 게이트, 기수 4 정수 덧셈],
  ),
  caption: [`ch56b-tfhe` 의 모듈.],
)

테스트는 9개다. 인코딩 왕복, 가젯 분해 재조합, 음순환 회전, 외부곱·CMux, 3비트 임의 LUT, NAND 진리표와 깊이 20 사슬, 잡음 초기화, 이변수 LUT, 8비트 radix 덧셈이다. 테스트 코드는 `src/lib.rs` 에 있다. 평가 키 생성과 PBS가 결정적이도록 모든 테스트는 `StdRng::seed_from_u64` 로 시드를 고정한다(실제 시스템에서는 절대 그러면 안 된다).

`./scripts/ctest.sh ch56b-tfhe` 의 실행 결과는 다음과 같다(PBS 약 50번 포함).

```text
running 9 tests
.........
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured
```

#lab("더 해 볼 것")[
  + `TOY.big_n` 을 512로 올리고 `bivariate_lut` 의 공간을 64($r = 8$)로 넓혀 보라. 256에서는 왜 실패하는가?
  + `Gadget` 의 `level` 을 1로 줄이면 어떤 테스트가 먼저 실패하는가? 외부곱 잡음 정리의 둘째 항으로 설명하라.
  + `blind_rotate` 에 다중 비트($d = 2$) 버전을 추가하고 시간을 비교하라.
  + `radix_add` 에서 나머지와 몫을 다중 값 PBS 한 번으로 계산하도록 바꿔 보라.
]

== 실전 라이브러리: tfhe-rs와 Concrete

=== tfhe-rs

tfhe-rs는 자마가 Rust로 만든 TFHE 라이브러리로, 크레이트 이름은 `tfhe` 다. 2025년 v1.0에서 CPU 백엔드 API를 안정화했고, 2026년 말 현재 docs.rs에는 1.8 계열이 올라와 있다. 부울(`boolean`), 짧은 정수(`shortint`, 블록 하나), 정수(`integer`, radix/CRT), 그리고 이들을 감싼 고수준 API(`FheUint8`, `FheInt32`, `FheBool` 등)를 제공한다. CPU(AVX-512 등), NVIDIA GPU(CUDA), 일부 HPU(하드웨어 가속기) 백엔드가 있다.

빌드가 무겁기 때문에(의존성과 GPU 기능 포함 시 빌드 시간이 길다) 이 책의 crate에는 넣지 않았다. 아래 코드는 *컴파일하지 않은* 사용 예이며, 세부 API는 버전에 따라 달라질 수 있으니 공식 문서를 확인해야 한다.

```rust
// Cargo.toml: tfhe = { version = "1", features = ["integer"] }
// (이 코드는 이 책의 빌드에서 컴파일하지 않는다)
use tfhe::prelude::*;
use tfhe::{generate_keys, set_server_key, ConfigBuilder, FheUint8};

fn main() {
    let config = ConfigBuilder::default().build();
    let (client_key, server_key) = generate_keys(config);

    let a = FheUint8::encrypt(200u8, &client_key);
    let b = FheUint8::encrypt(99u8, &client_key);

    // 서버 쪽: 평가 키를 스레드에 설치하고 연산자를 그대로 쓴다.
    set_server_key(server_key);
    let sum = &a + &b; // 기수 덧셈 + PBS
    let gt = a.gt(&b); // 암호화된 비교 -> FheBool
    let m = gt.if_then_else(&a, &b); // 암호화된 선택

    let s: u8 = sum.decrypt(&client_key);
    let mx: u8 = m.decrypt(&client_key);
    assert_eq!(s, 200u8.wrapping_add(99));
    assert_eq!(mx, 200);
}
```

`shortint` 수준에서는 이 장에서 구현한 LUT를 직접 만들 수 있다.

```rust
// 컴파일하지 않음: shortint 블록 하나에 임의 LUT 적용
use tfhe::shortint::gen_keys;
use tfhe::shortint::parameters::PARAM_MESSAGE_2_CARRY_2_KS_PBS;

let (ck, sk) = gen_keys(PARAM_MESSAGE_2_CARRY_2_KS_PBS);
let ct = ck.encrypt(3);
let lut = sk.generate_lookup_table(|x| (x * x) % 4);
let r = sk.apply_lookup_table(&ct, &lut);
assert_eq!(ck.decrypt(&r), 1);
```

매개변수 이름 `PARAM_MESSAGE_2_CARRY_2_KS_PBS` 에 이 장의 개념이 모두 들어 있다. 메시지 2비트, 올림 2비트, 키 전환 후 PBS 순서. 실제 매개변수 상수의 정확한 이름과 모듈 경로는 버전마다 바뀌어 왔으므로(예: 오류 확률 목표를 이름에 넣은 판), 쓰는 버전의 문서를 따라야 한다.

성능에 관해 56장에서 소개한 수치를 다시 적으면, 자마는 2025년에 H100 GPU 한 장에서 PBS가 1밀리초 아래로 내려왔다고 발표했다. CPU에서는 매개변수와 코어 수에 따라 PBS 한 번에 수 밀리초에서 수십 밀리초가 든다. 64비트 정수 연산은 블록 32개와 여러 PBS 단계가 필요해 같은 하드웨어에서 PBS 한 번보다 수십–수백 배 느리다. 업체 벤치마크는 매개변수와 하드웨어가 제각각이므로, 실제 판단은 자기 작업량으로 직접 측정해야 한다.

=== Concrete와 Concrete ML

Concrete는 자마의 TFHE *컴파일러*다. 파이썬 함수에 데코레이터를 붙이면, 입력값 예시(inputset)로 각 중간값의 범위를 추적해 비트 폭을 정하고, 덧셈·정수배는 선형 연산으로, 나머지 연산(비교, 비선형 함수, 표 조회)은 PBS로 바꾼 뒤, 오류 확률 목표에 맞는 매개변수를 자동으로 고른다. MLIR 기반이다.

```python
# 컴파일하지 않음: Concrete 사용 예 (Python)
from concrete import fhe

@fhe.compiler({"x": "encrypted", "y": "encrypted"})
def f(x, y):
    # 덧셈은 선형, 제곱·나머지는 PBS(표 조회)로 바뀐다
    return ((x + y) ** 2) % 16

inputset = [(i, j) for i in range(8) for j in range(8)]
circuit = f.compile(inputset)
print(circuit.encrypt_run_decrypt(3, 4))  # (3+4)^2 % 16 = 1
```

Concrete ML은 그 위에서 scikit-learn·PyTorch 모델을 양자화해 TFHE로 추론한다. 신경망의 활성화 함수(ReLU, 시그모이드)가 PBS 한 번이라는 점이 TFHE가 프라이빗 머신러닝에서 강한 이유다. 응용 사례와 다른 라이브러리 비교는 56D장에서 다룬다.

== 공격과 함정

#warning[
  *복호 실패는 비밀을 샌다.* PBS의 오류 확률은 0이 아니다. 공격자가 복호 결과(정상 여부)를 관찰할 수 있으면, 잡음이 경계에 걸리도록 조작한 암호문으로 비밀키 정보를 모을 수 있다. 56C장의 IND-CPA^D 논의가 TFHE에도 적용된다. 2024년 이후 TFHE 계열에 대한 복호 실패 기반 공격 연구가 이어졌고, tfhe-rs는 기본 매개변수의 오류 확률 목표를 $2^(-64)$ 에서 $2^(-128)$ 로 낮췄다. 복호 결과를 다른 사람에게 돌려주는 프로토콜이라면 이 점을 반드시 고려해야 한다.
]

#warning[
  *패딩 비트를 잊지 말라.* 덧셈 결과가 메시지 공간을 넘으면 위상이 아래 반원으로 넘어가고, 다음 PBS가 *틀린 값을 조용히* 돌려준다. 오류 메시지는 없다. tfhe-rs는 블록마다 "최대 가능 값"과 "잡음 수준"을 추적해 넘치기 전에 자동으로 PBS를 끼워 넣는다. 직접 `shortint` 수준으로 내려갈 때는 이 회계를 스스로 해야 한다. 장난감 구현은 이 추적을 전혀 하지 않는다.
]

#warning[
  *평가 키는 공개되지만 크다.* 부트스트래핑 키와 키 전환 키는 수십–수백 MB에 이른다(다중 비트 PBS에서는 더 크다). 클라이언트가 서버로 보낼 때의 대역폭, 서버가 사용자마다 키를 보관할 때의 메모리가 실제 배포의 병목이 된다. 압축 키(시드에서 균등 성분을 재생성)로 크기를 줄이는 기법이 쓰인다.
]

#warning[
  *서버의 악의는 막지 못한다.* FHE는 기밀성만 준다. 서버가 엉뚱한 함수를 계산하거나 결과를 바꿔도 클라이언트는 알 수 없다. 무결성이 필요하면 검증 가능 FHE(56C장)나 다른 수단을 쓴다. 또한 클라이언트가 보낸 암호문이 올바른 형식인지 서버가 확인하려면 암호문의 영지식 증명(tfhe-rs의 ZK 기능 등)이 필요하다.
]

#warning[
  *원형 보안(circular security)의 가정.* 부트스트래핑 키는 LWE 비밀키 $s$ 의 비트를 GLWE 키 $S$ 로 암호화하고, 키 전환 키는 $S$ 를 $s$ 로 암호화한다. 키가 서로를 암호화하는 순환이 생긴다. 이런 상황의 안전성은 표준 LWE 가정에서 증명되지 않으며, 별도의 원형 보안 가정에 기댄다. 현재 알려진 실질적 공격은 없지만 이론적으로 열린 문제다.
]

== 요약

- TFHE는 토러스 $TT = RR slash ZZ$ 를 u32/u64 넘침 연산으로 표현한다. 메시지 $m in ZZ_p$ 는 $m slash (2p)$ 에 놓이고, 최상위 패딩 비트를 비워 둔다.
- 세 암호문: LWE(스칼라), GLWE(다항식, 누산기), GGSW(작은 정수의 가젯 행렬, 부트스트래핑 키).
- 가젯 분해와 외부곱은 큰 토러스 계수를 작은 자릿수로 쪼개 곱하므로 잡음이 *더해질* 뿐이다. 외부곱으로 CMux를 만든다.
- PBS = 법 전환 → 블라인드 회전(CMux $n$ 번) → 표본 추출 → 키 전환. 테스트 다항식이 룩업 테이블이며, 잡음 초기화와 함수 계산이 동시에 일어난다.
- 음순환 회전 때문에 한 테스트 다항식은 반순환 함수만 표현한다. 패딩 비트가 이를 피한다. 넘치는 덧셈은 조용히 틀린 결과를 낸다.
- 법 전환 잡음이 오류 확률을 좌우하며, 메시지 공간을 키우려면 $N$ 이 커져야 한다.
- 이변수 함수는 포장 $r x + y$ 로, 큰 정수는 radix(올림 전파) 또는 CRT(블록 독립) 표현으로 PBS 위에 쌓는다.
- 다중 비트·트리 기반·다중 값 PBS가 지연, 매개변수 크기, PBS 횟수를 줄인다.
- tfhe-rs(Rust)와 Concrete(컴파일러)가 대표 구현이며, 오류 확률 목표를 $2^(-128)$ 수준으로 둔다.

#exercises(
  [토러스 $TT$ 에서 $0.5 dot 0.3$ 이 잘 정의되지 않음을 대표원 선택을 바꿔 보여라. 정수 $k$ 와 토러스 원소의 곱은 왜 잘 정의되는가?],
  [$p = 8$ 일 때 $Delta$ 를 32비트로 계산하고, 복호가 성공하는 잡음 한계를 토러스 단위와 정수 단위로 구하라.],
  [가젯 분해 $beta = 2^8$, $ell = 3$ 으로 $x = "0xDEADBEEF"$ 를 분해하라. 부호 있는 자릿수 세 개와 분해 오차를 구하라.],
  [외부곱에서 GGSW의 A행에 $+mu slash beta^j$ 를 더하면 위상이 $-mu S slash beta^j$ 가 됨을 보이고, 외부곱의 위상이 $mu (B - A S)$ 임을 유도하라.],
  [표본 추출 공식 $a' = (A_0, -A_(N-1), dots, -A_1)$ 을 $N = 4$ 에서 직접 전개해 확인하라. 상수항이 아니라 $X^1$ 의 계수를 추출하려면 어떻게 바꿔야 하는가?],
  [$N = 16$, $p = 4$ 에서 $f(m) = 3 - m$ 의 테스트 다항식 계수 16개를 모두 적어라. 위상이 $tilde(phi) = 30$ 이면 블라인드 회전 결과의 상수항은 무엇인가?],
  [$p = 4$ 공간에서 $2 + 3$ 을 계산한 암호문에 항등 PBS를 적용하면 무엇이 복호되는가? 패딩 비트의 역할과 함께 설명하라.],
  [법 전환 잡음의 표준편차를 $n = 64$, $N = 256$ 과 $n = 800$, $N = 2048$ 에서 각각 추정하고, 메시지 4비트(패딩 포함 5비트)를 쓸 때의 대략적 오류 확률을 비교하라.],
  [기수 4 표현의 8비트 정수 곱셈을 PBS로 구성하라. 블록 쌍의 곱에 이변수 PBS가 몇 번 필요한가? CRT($5, 7, 8$ 등)에서는 어떤가?],
  [다중 비트 PBS($d = 2$)의 갱신 식을 $s_i, s_(i+1)$ 의 네 경우로 전개하고, 부트스트래핑 키에 어떤 GGSW 3개가 필요한지 적어라.],
)

=== 더 읽을거리

- L. Ducas, D. Micciancio, "FHEW: Bootstrapping Homomorphic Encryption in Less Than a Second", _EUROCRYPT_ 2015.
- I. Chillotti, N. Gama, M. Georgieva, M. Izabachène, "TFHE: Fast Fully Homomorphic Encryption over the Torus", _Journal of Cryptology_ 33, 2020.
- I. Chillotti, M. Joye, P. Paillier, "Programmable Bootstrapping Enables Efficient Homomorphic Inference of Deep Neural Networks", _CSCML_ 2021.
- M. Joye, "Guide to Fully Homomorphic Encryption over the [Discretized] Torus", _IACR ePrint_ 2021/1402. TFHE를 처음부터 배우기 좋은 해설.
- S. Carpov, M. Izabachène, V. Mollimard, "New Techniques for Multi-value Input Homomorphic Evaluation and Applications", _CT-RSA_ 2019.
- Y. Lee, D. Micciancio, A. Kim, R. Choi, M. Deryabin, J. Eom, D. Yoo, "Efficient FHEW Bootstrapping with Small Evaluation Keys, and Applications to Threshold Homomorphic Encryption", _EUROCRYPT_ 2023.
- Zama, TFHE-rs 문서와 Concrete 문서 (docs.zama.org).
]
