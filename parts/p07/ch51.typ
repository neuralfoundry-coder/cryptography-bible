#import "/theme/template.typ": *

= zk-SNARK II: PLONK, KZG 다항식 커밋먼트, 룩업, 재귀

#objectives(
  [다항식 커밋먼트(polynomial commitment)가 무엇을 약속하고 어떤 안전성을 가져야 하는지 정의한다.],
  [KZG 커밋먼트의 설정·커밋·열기·검증 알고리즘과 페어링 검증식이 왜 성립하는지 이해한다.],
  [다항식 IOP + 다항식 커밋 + 피아트–샤미르라는 현대 SNARK의 "세 겹 구조"를 설명한다.],
  [PLONK의 산술화(게이트 식, 복사 제약, 순열 대곱 인수)를 단계별로 따라간다.],
  [룩업 인수(Plookup, LogUp)와 커스텀 게이트가 회로 비용을 어떻게 줄이는지 안다.],
  [재귀 증명, 누적(accumulation), 폴딩(Nova)의 개념과 쓰임새를 구분한다.],
  [작은 소수체 위에서 KZG의 대수와 PLONK 검사를 직접 구현해 테스트한다.],
  [신뢰 설정의 독성 폐기물, 피아트–샤미르 구현 실수 같은 실전 함정을 안다.],
)

#history[
  2023년 1월부터 여러 달에 걸쳐 이더리움 커뮤니티는 역사상 가장 큰 암호학 의식(ceremony)을 치렀다. EIP-4844("프로토-댕크샤딩")에 쓸 KZG 공통 참조 문자열을 만드는 일이었다. 원리는 단순하다. 참여자가 차례로 앞사람의 결과에 자기만의 비밀 난수를 곱해 넣고, 그 난수를 잊는다. 마지막 결과의 비밀 $s$ 는 모든 참여자의 난수의 곱이므로, *단 한 명이라도* 정직하게 자기 몫을 지웠다면 아무도 $s$ 를 모른다. 이 의식에는 14만 건이 넘는 기여가 모였다. 브라우저에서 마우스를 흔들어 엔트로피를 넣은 일반 사용자도 있었다. "최소 한 명은 정직하다"는 가정을, 참여자의 수로 사실상 확신으로 바꾼 것이다. 그렇게 만들어진 $s$ 의 거듭제곱들은 지금 이더리움의 모든 블롭(blob) 커밋먼트 밑에 깔려 있다. 이 장의 주인공이 바로 그 KZG다.
]

50장에서 우리는 R1CS와 QAP, 그리고 Groth16을 보았다. Groth16은 증명이 군 원소 세 개뿐인 경이로운 크기를 자랑하지만, 치명적인 불편이 있었다. *회로마다* 신뢰 설정을 새로 해야 한다는 점이다. 회로를 한 줄 고치면 의식을 다시 열어야 한다. 2019년 이후의 SNARK 연구는 이 문제를 풀며 하나의 깔끔한 설계 원리에 도달했다. "증명 시스템 = *정보 이론적* 다항식 IOP + *암호학적* 다항식 커밋먼트." 이 장은 그 원리를 KZG와 PLONK로 구체화하고, 룩업과 재귀라는 두 가지 실전 무기를 더한다.

== 다항식 커밋먼트란 무엇인가

=== 직관: 봉인된 다항식

커밋먼트 체계(49장의 봉인된 상자, 53장의 페데르센 커밋)는 봉투에 값을 넣고 봉인하는 일이었다. 나중에 봉투를 열면 상대는 내가 처음부터 그 값을 넣었음을 확신한다(구속성, binding). 열기 전에는 값을 모른다(은닉성, hiding).

*다항식 커밋먼트*는 봉투에 다항식 $p(X)$ 를 통째로 넣는다. 그러나 열 때 다항식 전체를 보여 주지 않는다. 검증자가 점 $z$ 를 고르면 증명자는 $y = p(z)$ 와 짧은 증명 $pi$ 만 준다. 검증자는 봉투를 뜯지 않고도 "봉투 속 다항식이 $z$ 에서 정말 $y$ 값을 가진다"는 것을 확인한다. 차수가 백만인 다항식이라도 커밋먼트와 증명은 상수 크기일 수 있다. 이것이 간결성(succinctness)의 원천이다.

#definition("다항식 커밋먼트 체계 (PCS)")[
  차수 상한 $d$ 에 대해 다음 알고리즘의 묶음이다.
  - $sans("Setup")(1^lambda, d) -> "pp"$: 공개 매개변수.
  - $sans("Commit")("pp", p) -> C$: 차수 $<= d$ 인 $p(X) in FF[X]$ 의 커밋먼트.
  - $sans("Open")("pp", p, z) -> (y, pi)$: $y = p(z)$ 와 평가 증명.
  - $sans("Verify")("pp", C, z, y, pi) -> {0, 1}$.

  *정확성*: 정직하게 만든 $(C, y, pi)$ 는 항상 통과한다. *평가 구속성*: 어떤 효율적 공격자도 같은 $C$ 와 $z$ 에 대해 서로 다른 $y != y'$ 를 모두 통과시키는 증명을 만들 수 없다. *지식 건전성*(extractability): 통과하는 증명을 만드는 공격자로부터 실제 다항식 $p$ 를 추출할 수 있다.
]

왜 평가 하나로 충분한가? 핵심은 *슈바르츠–지펠 보조정리*(Schwartz–Zippel lemma)다.

#theorem("슈바르츠–지펠")[
  $FF$ 위의 0이 아닌 다항식 $f$ 의 차수가 $d$ 이면, 무작위로 고른 $r in FF$ 에 대해 $Pr[f(r) = 0] <= d / abs(FF)$ 이다.
]

두 다항식 $p != q$ 의 차가 0이 아닌 차수 $d$ 이하 다항식이므로, 무작위 점에서 값이 같을 확률은 $d slash abs(FF)$ 이하다. $abs(FF) approx 2^(255)$, $d = 2^(20)$ 이면 이 확률은 $2^(-235)$ 이다. "다항식 두 개가 같은가"라는 거대한 질문이 "한 점에서 값이 같은가"라는 작은 질문으로 줄어든다. 이 장 전체가 이 한 줄 위에 서 있다.

=== 다항식 커밋먼트의 계보

#table(
  columns: (auto, auto, auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*체계*], [*가정*], [*설정*], [*증명 크기*], [*비고*],
  [KZG (2010)], [페어링, $q$-SDH], [신뢰 SRS], [군 원소 1개], [검증 페어링 2회. PLONK, EIP-4844],
  [IPA / Bulletproofs (2016–18)], [이산로그], [투명], [$O(log d)$], [검증 $O(d)$. Halo 2(Zcash)],
  [FRI (2018)], [해시(ROM)], [투명], [$O(log^2 d)$], [양자 내성 후보. STARK (52장)],
  [Dory, Hyrax 등], [페어링/DL], [투명], [$O(log d)$ 등], [다중선형 다항식용],
  [Brakedown, Ligero 등], [해시 + 부호], [투명], [$O(sqrt(d))$ 등], [선형 시간 증명자],
)

== KZG 커밋먼트

*KZG*는 케이트(Kate), 자베루차(Zaverucha), 골드버그(Goldberg)가 2010년 ASIACRYPT에서 발표한 체계다. 저자 이름을 따 "케이트 커밋먼트"라고도 부른다. 재료는 38장에서 본 *쌍선형 페어링*이다.

=== 준비물: 페어링

위수 $r$ 인 군 $GG_1, GG_2, GG_T$ 와 생성원 $g_1, g_2$, 그리고 쌍선형 사상 $e: GG_1 times GG_2 -> GG_T$ 가 있어 $e(a g_1, b g_2) = e(g_1, g_2)^(a b)$ 이다. 표기를 줄이기 위해 $[a]_1 = a dot g_1$, $[a]_2 = a dot g_2$ 로 쓴다(군을 덧셈으로 쓴다). 그러면 페어링은 "지수의 곱셈 한 번"을 할 수 있게 해 준다. 군 원소만 보고는 $a$ 도 $b$ 도 모르지만, $a b = c d$ 인지 여부는 $e([a]_1, [b]_2) = e([c]_1, [d]_2)$ 로 확인된다. 실전 곡선은 BLS12-381이다(38장).

=== 네 단계

#definition("KZG")[
  - *Setup*: 비밀 $s in ZZ_r$ 을 무작위로 고르고
    $ "SRS" = ([1]_1, [s]_1, [s^2]_1, dots, [s^d]_1; [1]_2, [s]_2) $
    를 공개한 뒤 $s$ 를 *폐기*한다.
  - *Commit*: $p(X) = sum_(i=0)^d c_i X^i$ 에 대해 $C = sum_i c_i [s^i]_1 = [p(s)]_1$. $s$ 를 몰라도 SRS의 선형결합으로 계산된다.
  - *Open*: 점 $z$ 에서 $y = p(z)$ 와 몫 다항식 $q(X) = frac(p(X) - y, X - z)$ 를 계산하고 $pi = [q(s)]_1$ 을 보낸다.
  - *Verify*: $e(C - [y]_1, [1]_2) = e(pi, [s]_2 - [z]_2)$ 를 확인한다.
]

#figure(
  image("/figures/ch51/kzg-flow.svg", width: 92%),
  caption: [KZG 커밋먼트의 흐름. 커밋먼트와 증명은 각각 $GG_1$ 원소 하나(BLS12-381 압축 48바이트)이고, 검증은 페어링 두 번이다.],
)

=== 왜 성립하는가

핵심은 *인수정리*(factor theorem)다. $p(z) = y$ 일 *필요충분조건*은 $(X - z)$ 가 $p(X) - y$ 를 나누는 것이다. 즉
$ p(X) - y = q(X) (X - z) $
가 다항식으로서 성립한다. 이 항등식을 $X = s$ 에서 평가하면 $p(s) - y = q(s)(s - z)$ 이고, 이것을 지수에 올리면 검증식이 된다.
$ e([p(s) - y]_1, [1]_2) = e(g_1, g_2)^(p(s) - y) = e(g_1, g_2)^(q(s)(s - z)) = e([q(s)]_1, [s - z]_2). $

반대로 $p(z) != y$ 인데 증명을 만들려면 $frac(p(X) - y, X - z)$ 가 다항식이 아니므로(나머지가 생긴다), 증명자는 $[frac(p(s) - y, s - z)]_1$ 이라는 *유리식의 값*을 $s$ 를 모른 채 계산해야 한다. 이것이 $q$-강한 디피–헬만($q$-SDH) 가정이 막는 일이다. 정확히는 $[1], [s], dots, [s^q]$ 가 주어졌을 때 $(c, [1 slash (s + c)]_1)$ 를 만드는 것이 어렵다는 가정이다.

#theorem("KZG 평가 구속성 (Kate–Zaverucha–Goldberg 2010)")[
  $d$-SDH 가정 아래, 효율적 공격자가 같은 $C$, $z$ 에 대해 $y != y'$ 인 두 유효한 증명 $pi, pi'$ 을 만들 확률은 무시할 만하다.
]

증명 스케치: 두 검증식을 빼면 $e(pi - pi', [s - z]_2) = e([y' - y]_1, [1]_2)$ 이므로 $frac(1, s - z) dot g_1 = frac(pi - pi', y' - y)$ 가 계산된다. 이는 $c = -z$ 로 SDH 문제를 푼 것이다.

=== 손으로 따라가는 KZG

$FF_(97)$ 에서 $p(X) = X^3 + 2X + 5$ 를 점 $z = 3$ 에서 연다고 하자. 합성 나눗셈으로 계수 $(1, 0, 2, 5)$ 를 3으로 나누면 누적값이 $1, 3, 11, 38$ 이므로 몫은 $q(X) = X^2 + 3X + 11$, 나머지(평가값)는 $y = p(3) = 38$ 이다. 비밀이 $s = 10$ 이라면 커밋먼트의 지수는 $p(10) = 1025 equiv 55$, 증명의 지수는 $q(10) = 141 equiv 44$ 다. 검증식의 지수를 비교하면
$ p(s) - y = 55 - 38 = 17, quad q(s)(s - z) = 44 dot 7 = 308 equiv 17 quad (mod 97) $
로 같다. 거짓 값 $y' = 39$ 를 주장하려면 $q'(s) = (55 - 39) slash 7 = 16 dot 7^(-1)$ 이 필요한데, 이것은 다항식 몫의 값이 아니라 $s$ 를 알아야만 계산되는 수다. $s$ 를 아는 사람에게는 $7^(-1) = 14$ 이므로 $16 dot 14 = 224 equiv 30$ 이 바로 위조 증명이다. 독성 폐기물이 왜 독성인지 숫자로 보인다.

=== 크기와 비용

#table(
  columns: (auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*항목*], [*비용*],
  [SRS], [$GG_1$ 원소 $d + 1$ 개 + $GG_2$ 원소 2개],
  [커밋], [$GG_1$ 다중 스칼라 곱(MSM) 크기 $d$ — 증명자의 주요 비용],
  [열기], [몫 계산 $O(d)$ + MSM 크기 $d$],
  [증명], [$GG_1$ 원소 1개(48바이트)],
  [검증], [페어링 2회 + 스칼라 곱 2회. 차수와 무관],
)

MSM은 $sum c_i P_i$ 를 계산하는 연산으로, 피펜저(Pippenger)의 버킷 알고리즘으로 대략 $O(d slash log d)$ 번의 군 덧셈에 계산된다. 실제 증명자 시간의 대부분이 MSM과 다항식 곱셈(NTT)에 쓰이므로, GPU·FPGA 가속 연구도 이 두 연산에 집중된다.

=== 은닉성과 배치 열기

기본 KZG는 *은닉하지 않는다*. $C = [p(s)]_1$ 은 결정적이라, 공격자가 후보 다항식을 추측해 커밋먼트를 비교할 수 있다. 영지식이 필요하면 독립 생성원 $h$ 를 더한 SRS $([s^i] g, [s^i] h)$ 로 $C = [p(s)] g + [r(s)] h$ 를 쓰거나(페더슨식 은닉), PLONK처럼 다항식에 무작위 배수 $(b_1 X + b_2) Z_H (X)$ 를 더해 평가값을 가린다.

실전 프로토콜은 다항식 수십 개를 여러 점에서 연다. 매번 증명 하나씩이면 비싸다. 다행히 KZG는 *동형*이다. $[p(s)] + gamma [q(s)] = [(p + gamma q)(s)]$. 그래서 같은 점 $z$ 에서 열 다항식 $p_1, dots, p_k$ 를 검증자의 무작위 $gamma$ 로 묶어 $sum gamma^(i-1) p_i$ 하나만 열면 된다. 서로 다른 점에서 여는 경우에도 부니–드레이크–피스크–가보(Boneh–Drake–Fisch–Gabizon, 2020)의 방법으로 증명 두 개로 압축된다. 아래 실습의 `batch_open` 이 같은 점 배치를 구현한다.

=== EIP-4844와 블롭

이더리움의 덴쿤(Dencun) 업그레이드(2024년 3월)는 EIP-4844로 "블롭(blob)"을 도입했다. 블롭은 4096개의 BLS12-381 스칼라체 원소(약 128 KiB)로, 이것을 *평가값*으로 하는 차수 4095 다항식의 KZG 커밋먼트가 블록에 들어간다. 롤업은 블롭에 거래 데이터를 싣고, 노드는 데이터를 일정 기간 보관한 뒤 지운다. 커밋먼트는 남으므로 나중에 "이 값이 그 블롭의 $i$ 번째 원소였다"를 KZG 증명으로 보일 수 있다. 앞의 의식은 바로 이 $d = 4096$ 짜리 SRS를 만들기 위한 것이었다.

== 다항식 IOP: 현대 SNARK의 설계도

=== 세 겹 구조

PLONK, Marlin, Sonic 이후의 SNARK들은 거의 같은 방식으로 만들어진다.

+ *다항식 IOP*(Interactive Oracle Proof): 증명자는 다항식을 "오라클"로 보내고, 검증자는 무작위 점에서 값을 질의한다. 이 단계는 *정보 이론적으로* 건전하다. 암호 가정이 필요 없다.
+ *다항식 커밋먼트*: 오라클을 커밋먼트로, 질의를 평가 증명으로 바꾼다. 여기서 암호 가정이 들어온다.
+ *피아트–샤미르 변환*: 검증자의 무작위 도전값을 지금까지의 전사본(transcript)의 해시로 대체해 비대화형으로 만든다.

이 분리 덕분에 같은 IOP에 KZG를 꽂으면 PLONK가, FRI를 꽂으면 Plonky2 같은 STARK식 시스템이, IPA를 꽂으면 Halo 2가 된다. 증명 시스템 설계가 레고처럼 조립 가능해졌다.

=== 영역과 소멸 다항식

다항식 IOP의 기본 도구는 "어떤 다항식이 집합 $H$ 위에서 모두 0인가"를 검사하는 것이다. $H = {1, omega, omega^2, dots, omega^(n-1)}$ 을 $n$ 차 단위근의 부분군으로 잡으면 *소멸 다항식*(vanishing polynomial)이 아주 간단해진다.
$ Z_H (X) = product_(h in H) (X - h) = X^n - 1. $

#theorem("영 검사 (zero test)")[
  $f(X)$ 가 $H$ 의 모든 점에서 0일 필요충분조건은 $Z_H (X)$ 가 $f(X)$ 를 나누는 것, 즉 $f(X) = t(X) Z_H (X)$ 인 다항식 $t$ 가 존재하는 것이다.
]

증명자는 몫 $t(X)$ 를 커밋하고, 검증자는 무작위 점 $zeta$ 에서 $f(zeta) = t(zeta) (zeta^n - 1)$ 를 확인한다. 슈바르츠–지펠에 의해 이것이 통과하면 압도적 확률로 항등식이 성립한다. $n$ 개의 제약이 *한 점의 검사*로 줄어드는 순간이다. 2의 거듭제곱 크기 부분군을 쓰는 또 다른 이유는 NTT(수론적 변환)로 평가 표현과 계수 표현을 $O(n log n)$ 에 오갈 수 있기 때문이다.

== PLONK

*PLONK*(Permutations over Lagrange-bases for Oecumenical Noninteractive arguments of Knowledge)는 가비존(Gabizon), 윌리엄슨(Williamson), 치오보타루(Ciobotaru)가 2019년 발표했다. 이름 그대로 *라그랑주 기저 위의 순열*이 핵심이다. 가장 중요한 특징은 *범용·갱신 가능 SRS*다. KZG SRS 하나만 있으면, 그 크기 이하인 어떤 회로든 회로별 의식 없이 증명할 수 있다. 회로별 정보는 "전처리(preprocessing)"로 선택자 다항식의 커밋먼트를 만드는 것으로 끝난다.

#figure(
  image("/figures/ch51/plonk-pipeline.svg", width: 98%),
  caption: [PLONK의 파이프라인. 회로를 표로 펼치고, 표의 열을 다항식으로 보간한 뒤, 모든 제약을 영역 $H$ 위의 다항식 항등식으로 바꾼다.],
)

=== 산술화 1: 게이트 식

PLONK의 회로는 $n$ 개의 *게이트*로 이뤄지고, 각 게이트 $i$ 는 왼쪽 입력 $a_i$, 오른쪽 입력 $b_i$, 출력 $c_i$ 를 가진다. 모든 게이트는 *하나의 범용 식*으로 표현된다.
$ q_(L,i) a_i + q_(R,i) b_i + q_(O,i) c_i + q_(M,i) a_i b_i + q_(C,i) = 0. $
선택자(selector) $q$ 를 바꾸면 게이트 종류가 바뀐다.

#table(
  columns: (auto, auto, auto, auto, auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*게이트*], [$q_L$], [$q_R$], [$q_O$], [$q_M$], [$q_C$], [*의미*],
  [덧셈], [1], [1], [$-1$], [0], [0], [$a + b = c$],
  [곱셈], [0], [0], [$-1$], [1], [0], [$a b = c$],
  [상수], [1], [0], [0], [0], [$-k$], [$a = k$],
  [불리언], [$-1$], [0], [0], [1], [0], [$a^2 - a = 0$ ($b = a$ 배선)],
)

이제 각 열을 다항식으로 만든다. $a(omega^i) = a_i$ 가 되도록 라그랑주 보간한 다항식 $a(X)$, 마찬가지로 $b(X), c(X), q_L (X), dots$. 그러면 $n$ 개의 게이트 제약은 하나의 다항식 항등식이 된다.
$ G(X) = q_L a + q_R b + q_O c + q_M a b + q_C + "PI"(X) = 0 quad "모든" X in H. $
$"PI"(X)$ 는 공개 입력을 넣는 다항식이다. 영 검사로 $G(X) = t(X) Z_H (X)$ 를 보이면 된다.

=== 산술화 2: 복사 제약과 순열 인수

게이트 식만으로는 부족하다. 게이트들이 서로 *연결*되어 있어야 한다. 예를 들어 $y = x^2 + x$ 를 계산하는 회로를 보자.

#table(
  columns: (auto, auto, auto, auto, auto),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*행*], [*종류*], [$a$], [$b$], [$c$],
  [0], [곱셈], [$x = 3$], [$x = 3$], [$t = 9$],
  [1], [덧셈], [$t = 9$], [$x = 3$], [$y = 12$],
)

$a_0 = b_0 = b_1$ (모두 $x$), $c_0 = a_1$ (모두 $t$) 이어야 한다. 이런 *복사 제약*(copy constraint)을 PLONK는 "모든 값을 한 줄로 늘어놓은 벡터 $w$ 가 순열 $sigma$ 에 대해 $w_i = w_(sigma(i))$ 를 만족한다"로 표현한다. $sigma$ 는 같아야 하는 칸들을 순환(cycle)으로 묶은 순열이다. 위 예에서 칸을 $(a_0, a_1, b_0, b_1, c_0, c_1)$ 순으로 번호 0–5를 붙이면 $sigma = (0 -> 2 -> 3 -> 0)(1 -> 4 -> 1)(5)$ 이다.

어떻게 이것을 다항식으로 검사할까? 핵심 관찰은 다음과 같다. 두 다중집합
$ {(w_i, i)} quad "와" quad {(w_i, sigma(i))} $
는 $w$ 가 $sigma$ 를 따라 상수일 때, 그리고 그때만 같다. 다중집합의 상등은 무작위 $beta, gamma$ 로 *대곱*(grand product)을 비교해 검사한다.
$ product_i (w_i + beta dot i + gamma) = product_i (w_i + beta dot sigma(i) + gamma). $
좌우는 $gamma$ 에 대한 다항식으로 보면 근의 다중집합이 같을 때만 같다. 슈바르츠–지펠이 다시 등장한다.

#definition("PLONK 순열 인수")[
  누적 다항식 $Z(X)$ 를 $Z(omega^0) = 1$ 과
  $ Z(omega^(i+1)) = Z(omega^i) dot frac(product_j (w_(j,i) + beta k_j omega^i + gamma), product_j (w_(j,i) + beta S_(sigma_j)(omega^i) + gamma)) $
  로 정의한다($j in {a, b, c}$, $k_j$ 는 세 열을 구분하는 코셋 상수). 증명자는 $Z(X)$ 를 커밋하고, 다음 두 항등식을 $H$ 위에서 보인다.
  - $L_1 (X) (Z(X) - 1) = 0$ (시작값이 1)
  - $Z(omega X) product_j (w_j (X) + beta S_(sigma_j)(X) + gamma) - Z(X) product_j (w_j (X) + beta k_j X + gamma) = 0$
]

$Z(omega X)$ 는 "다음 행의 값"이다. 순환군에서 $omega$ 를 곱하면 한 칸 이동하므로, 마지막 행에서 다시 $Z(1) = 1$ 로 돌아와야 한다. 즉 전체 곱이 1이어야 한다. 아래 실습의 `grand_product` 가 이 곱을 직접 계산한다.

=== 프로토콜 한눈에

PLONK 증명자는 다섯 라운드를 돈다(피아트–샤미르로 비대화형화).

+ 배선 다항식 $a(X), b(X), c(X)$ 를 은닉용 무작위 항과 함께 커밋한다.
+ 도전 $beta, gamma$ 를 받아 순열 누적 다항식 $Z(X)$ 를 커밋한다.
+ 도전 $alpha$ 를 받아 게이트 식, 순열 식 두 개를 $alpha$ 의 거듭제곱으로 묶은 뒤 $Z_H$ 로 나눈 몫 $t(X)$ 를 커밋한다(차수가 커서 셋으로 쪼갠다).
+ 도전 $zeta$ 를 받아 $a, b, c, S_(sigma_1), S_(sigma_2)$ 를 $zeta$ 에서, $Z$ 를 $omega zeta$ 에서 평가한 값을 보낸다.
+ 도전 $v$ 를 받아 "선형화 다항식"과 함께 배치 KZG 열기 증명 두 개를 보낸다.

결과 증명은 BLS12-381 기준 $GG_1$ 원소 9개와 스칼라 6개 정도, 1 KB 미만이다. Groth16(약 200바이트)보다 크지만 범용 SRS라는 장점이 이를 상쇄한다. 검증은 페어링 2회와 몇십 번의 스칼라 곱이다.

#table(
  columns: (auto, auto, auto, auto),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*항목*], [*Groth16*], [*PLONK (KZG)*], [*비고*],
  [설정], [회로별 신뢰], [범용·갱신 가능], [PLONK은 SRS 하나로 모든 회로],
  [증명 크기], [군 원소 3개], [군 원소 9 + 스칼라 6], [BLS12-381에서 192바이트 대 약 0.6 KB],
  [검증], [페어링 3회], [페어링 2회 + MSM], [둘 다 수 밀리초],
  [제약 표현], [R1CS], [게이트 + 순열(+ 커스텀)], [PLONK은 확장 용이],
)

=== 커스텀 게이트와 PLONKish

범용 게이트는 덧셈·곱셈만 한다. 그러나 선택자를 더하면 *커스텀 게이트*를 만들 수 있다. 예를 들어 타원곡선 점 덧셈, 포세이돈(Poseidon) 해시의 S-박스 $x^5$, 범위 검사 등을 한 행에 넣는 고차 게이트다. 열 수와 회전(rotation, $omega^k X$ 로 다른 행 참조)도 자유롭게 늘린다. 이런 일반화된 표 형식을 업계에서는 *PLONKish 산술화*라고 부르며, Zcash의 Halo 2, Scroll, 초기 zkEVM 다수가 이를 썼다. 비용은 "제약 수"가 아니라 "행 수 × 열 수 × 게이트 차수"로 따진다.

== 룩업 인수

=== 문제: 비산술 연산은 비싸다

SNARK 회로에서 덧셈과 곱셈은 싸다. 그런데 SHA-256의 XOR, 8비트 범위 검사, AES의 S-박스처럼 *비트 연산*은 끔찍하게 비싸다. 32비트 XOR 하나를 산술 회로로 하려면 각 비트를 분해해 불리언 제약 32개, 재조합 제약 등 백 개 가까운 제약이 든다.

*룩업 인수*(lookup argument)는 다른 길을 택한다. "$(x, y, x xor y)$ 의 모든 조합" 표 $T$ 를 미리 만들어 두고, 회로 값 $f_1, dots, f_m$ 이 *모두 $T$ 의 원소*임을 증명한다. 8비트 XOR 표는 $2^(16)$ 행이지만, 회로 쪽에서는 질의 하나당 행 하나만 쓴다.

#definition("룩업 관계")[
  공개 표 $T = (t_1, dots, t_N)$ 와 비밀 벡터 $f = (f_1, dots, f_m)$ 에 대해 $f subset.eq T$ (모든 $f_i$ 가 어떤 $t_j$ 와 같다)를 증명하는 것.
]

=== Plookup

가비존과 윌리엄슨의 *Plookup*(2020)은 $f$ 와 $T$ 를 합쳐 $T$ 순서대로 정렬한 벡터 $s$ 를 만든다. $f subset.eq T$ 이면 $s$ 에서 이웃한 원소 쌍 $(s_i, s_(i+1))$ 의 다중집합이 "$T$ 의 이웃 쌍 + $f$ 원소의 반복 쌍"과 정확히 일치한다. 이 다중집합 상등을 PLONK의 순열 인수와 같은 대곱 기법으로 검사한다.

=== LogUp

하버뵉(Haböck)의 *LogUp*(2022)은 곱 대신 *로그 미분*을 쓴다. 무작위 $X = alpha$ 에서
$ sum_(i=1)^m frac(1, alpha - f_i) = sum_(j=1)^N frac(m_j, alpha - t_j) $
를 확인한다. 여기서 $m_j$ 는 $t_j$ 가 $f$ 에 나타난 횟수다. 양변은 $product (X - f_i)$ 와 $product (X - t_j)^(m_j)$ 의 로그 미분이므로, 두 다중집합이 같을 때만 같다. 합은 곱보다 쪼개고 병렬화하기 쉬워, 현재 대부분의 STARK와 zkVM(52장)이 LogUp 계열을 쓴다.

#table(
  columns: (auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*인수*], [*발표*], [*특징*],
  [Plookup], [2020], [정렬 + 대곱. 표 크기에 비례하는 비용],
  [Caulk / cq], [2022], [KZG 위에서 표 크기와 무관한(전처리 후) 증명자 비용],
  [LogUp], [2022], [로그 미분 합. 다중 표·다중 열에 유리, 섬체크와 궁합],
  [Lasso], [2023], [거대한 구조적 표(예: $2^(128)$)를 분해해 조회. Jolt zkVM의 기반],
)

== 재귀, 누적, 폴딩

=== 증명을 증명하기

SNARK의 검증기 자체도 하나의 계산이다. 그렇다면 "검증기가 증명 $pi_1$ 을 받아들였다"는 사실을 다시 SNARK로 증명할 수 있다. 이것이 *재귀 증명*(recursive proof)이다. 재귀는 세 가지를 가능하게 한다.

- *증명 압축*: 크고 빨리 만든 증명(예: STARK)을 작고 검증하기 쉬운 증명(Groth16·PLONK)으로 감싼다. zkVM의 표준 파이프라인이다.
- *점진적 검증 가능 계산*(IVC, incremental verifiable computation): 블록체인처럼 계속 자라는 계산에서, 각 단계 증명이 "이전 단계 증명이 유효하고 이번 단계도 맞다"를 담는다. 미나(Mina) 프로토콜은 체인 전체 상태를 약 22 KB의 고정 크기 상태와 증명으로 유지한다고 밝힌다.
- *병렬 집계*: 증명 수천 개를 트리 모양으로 합쳐 하나로 만든다.

#warning[
  *재귀의 체 불일치 문제.* 곡선 $E$ 위의 SNARK는 스칼라체 $FF_r$ 위의 회로를 증명하지만, 그 검증기는 $E$ 의 기저체 $FF_p$ 위의 연산(점 덧셈, 페어링)을 한다. $p != r$ 이므로 검증기를 같은 SNARK 회로로 표현하면 "다른 체를 흉내 내는" 비싼 비원생(non-native) 산술이 필요하다. 해법은 *곡선 사이클*이다. 파스타(Pasta) 곡선 쌍 Pallas/Vesta는 서로의 기저체와 스칼라체가 맞물려, 두 곡선을 번갈아 쓰면 재귀가 원생 산술로 된다(Halo 2, Nova). 페어링 친화 사이클은 효율이 나빠 BLS12-377/BW6-761 같은 "2-체인"을 쓰기도 한다.
]

=== 누적과 폴딩

보웨(Bowe), 그리그(Grigg), 홉우드(Hopwood)의 *Halo*(2019)는 비싼 검증 부분(IPA의 $O(d)$ 검사)을 매 단계 하지 않고 *누적기*(accumulator)에 쌓아 두었다가 맨 끝에 한 번만 하는 기법을 보였다. 신뢰 설정 없는 재귀가 처음으로 실용화되었다.

코타파티(Kothapalli), 세티(Setty), 차치아스(Tzialla)의 *Nova*(2022)는 여기서 더 나아가 SNARK 검증 자체를 없앴다. 두 개의 "완화된 R1CS"(relaxed R1CS) 인스턴스를 무작위 선형결합으로 *접어서*(fold) 하나로 만드는데, 접는 비용은 커밋먼트 몇 개의 덧셈과 스칼라 곱뿐이다. IVC 단계당 재귀 오버헤드가 약 1만 제약 수준으로 떨어졌다. 이후 SuperNova, HyperNova, ProtoStar 등 *폴딩 체계*의 큰 흐름이 생겼다.

완화된 R1CS는 $(A z) circle.small (B z) = u dot (C z) + E$ 꼴이다. 스칼라 $u$ 와 *오차 벡터* $E$ 가 더해진 덕분에 두 인스턴스의 선형결합이 다시 같은 꼴이 된다. 증명자는 *교차항*
$ T = (A z_1) circle.small (B z_2) + (A z_2) circle.small (B z_1) - u_1 (C z_2) - u_2 (C z_1) $
을 커밋하고, 도전 $r$ 을 받아 $z = z_1 + r z_2$, $u = u_1 + r u_2$, $E = E_1 + r T + r^2 E_2$ 로 접는다. 제약 하나 $x dot x = y$ 로 확인해 보자. 인스턴스 1은 $(x, y, u, E) = (2, 4, 1, 0)$, 인스턴스 2는 $(3, 9, 1, 0)$ 이다. $T = 2 dot 3 + 3 dot 2 - 9 - 4 = -1$ 이고, $r = 5$ 로 접으면 $(17, 49, 6, -5)$ 가 된다. 실제로 $17^2 = 289 = 6 dot 49 - 5$ 다. 두 증명의 검증 대신 *벡터 덧셈 몇 번*이 일어났을 뿐이다. 접힌 인스턴스가 올바르면 원래 두 인스턴스도 (압도적 확률로) 올바르다는 것이 폴딩의 건전성이다.

#figure(
  image("/figures/ch51/recursion.svg", width: 96%),
  caption: [재귀의 세 방식. 완전 재귀는 매 단계 검증기 전체를, 누적은 싼 부분만을 회로에 넣고, 폴딩은 인스턴스를 접기만 하다가 마지막에 SNARK 하나로 마무리한다.],
)

#table(
  columns: (auto, 1fr, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*방식*], [*단계마다 하는 일*], [*대표*],
  [완전 재귀], [이전 증명의 전체 검증기를 회로로 실행], [Plonky2, zkVM 재귀 계층],
  [누적], [검증의 싼 부분만 실행, 비싼 부분은 누적기로 미룸], [Halo, Halo 2],
  [폴딩], [두 인스턴스를 하나로 접음. SNARK는 맨 끝에 한 번], [Nova, HyperNova],
)

== Rust 실습: 장난감 KZG와 PLONK 검사

진짜 KZG는 BLS12-381과 페어링이 필요하다. arkworks(`ark-bls12-381`, `ark-poly`, `ark-poly-commit`)가 실전 구현을 제공하지만 빌드가 무겁다. 여기서는 *대수 구조만* 보여 주는 작은 구현을 만든다. 체는 Goldilocks 소수 $q = 2^(64) - 2^(32) + 1$ 이다. $q - 1 = 2^(32) dot 3 dot 5 dot 17 dot 257 dot 65537$ 이므로 크기 $2^(32)$ 까지의 2의 거듭제곱 단위근 부분군이 있어, NTT와 PLONK 영역에 쓰기 좋다.

#warning[
  아래 `kzg.rs` 는 "군 원소 $[a]$" 를 체 원소 $a$ 자체로, 페어링을 체 곱셈으로 흉내 낸다. 검증식의 모양은 진짜 KZG와 똑같지만, 커밋먼트에서 $p(s)$ 가 그대로 보이고 SRS에서 $s$ 가 그대로 보이므로 *전혀 안전하지 않다*. 오직 "몫 다항식과 인수정리가 검증식을 성립시킨다"는 대수를 손으로 확인하기 위한 것이다.
]

=== 체와 다항식

#code-file("/code/crates/ch51-kzg/src/field.rs")

곱셈은 `u128` 로 넓혀 나머지를 구한다. 실전 구현은 Goldilocks의 특수 형태를 이용해 나눗셈 없이 줄이지만, 학습용으로는 이 편이 읽기 쉽다. 7이 Goldilocks 곱셈군의 생성원이므로 $7^((q-1) slash n)$ 은 정확히 위수 $n$ 인 단위근이다.

#code-file("/code/crates/ch51-kzg/src/poly.rs")

`div_linear` 는 *합성 나눗셈*(synthetic division)이다. 최고차 계수부터 호너 방법으로 누적하면 중간값들이 몫의 계수가 되고 마지막 누적값이 나머지 $p(z)$ 가 된다. KZG 열기의 몫 $q(X)$ 를 $O(d)$ 에 구하는 바로 그 연산이다.

=== KZG

#code-file("/code/crates/ch51-kzg/src/kzg.rs")

`commit` 이 $s$ 를 직접 쓰지 않고 SRS 원소의 선형결합만 쓴다는 점에 주목하라. 실제 구현에서도 이 부분이 MSM이 된다. `verify` 의 두 `pairing` 호출은 앞의 검증식을 글자 그대로 옮긴 것이다.

=== PLONK 게이트와 순열

#code-file("/code/crates/ch51-kzg/src/plonk.rs")

#lab("테스트로 확인하기")[
  `lib.rs` 의 테스트는 다음을 확인한다.
  - 단위근의 위수가 정확히 8인지.
  - 몫과 나머지로 원래 다항식이 복원되는지($q(X)(X - z) + r = p(X)$).
  - 정직한 열기가 통과하고, $y$ 를 1만 바꿔도 거부되는지.
  - 두 다항식의 배치 열기.
  - 단위근 위 라그랑주 보간의 왕복.
  - $y = x^2 + x$ 회로의 게이트 식과, 배선 벡터의 대곱이 1인지. 한 칸을 바꾸면 대곱이 1이 아니게 된다.

  `./scripts/ctest.sh ch51-kzg` 로 실행한다.
]

```text
running 6 tests
......
test result: ok. 6 passed; 0 failed; 0 ignored
```

#code-file("/code/crates/ch51-kzg/src/lib.rs")

=== 실전 라이브러리

실제 제품에서 KZG와 PLONK를 쓸 때의 선택지는 다음과 같다(정확한 버전은 각 저장소를 확인하라).

- *arkworks*: `ark-poly`(다항식·NTT), `ark-poly-commit`(KZG10, Marlin PC, IPA), `ark-bls12-381`. 학계 프로토타입의 표준.
- *halo2* (Zcash, PSE 포크): PLONKish + IPA 또는 KZG. 커스텀 게이트·룩업 지원.
- *Plonky2 / Plonky3* (Polygon): Plonky2(2022)는 PLONK 산술화에 FRI를 꽂고 Goldilocks 체로 빠른 재귀를 얻었다. Plonky3(2024년 7월 "프로덕션 준비" 발표)는 하나의 증명 시스템이라기보다 체(BabyBear, KoalaBear, Mersenne31, Goldilocks)·해시·FRI·AIR 부품을 골라 조립하는 *툴킷*이며, SP1 등이 이를 바탕으로 한다(52장).
- *c-kzg-4844*: EIP-4844 블롭 KZG의 C 구현과 Rust 바인딩. 이더리움 클라이언트가 실제로 쓰는 코드.
- *gnark*(Go), *snarkjs*(JS)·*circom*: PLONK·Groth16 회로 도구.

== 공격과 함정

#warning[
  *독성 폐기물(toxic waste).* KZG SRS의 $s$ 를 아는 사람은 *아무 값이나* 열 수 있다. $p(z) != y$ 여도 $pi = [frac(p(s) - y, s - z)]_1$ 을 직접 계산하면 되기 때문이다. 그러면 PLONK의 건전성 전체가 무너져 거짓 명제의 증명을 마음대로 만든다. 그래서 다자간 의식이 필수이며, 의식 소프트웨어의 무작위성·폐기 절차가 감사 대상이 된다. Zcash의 초기 Sprout 매개변수(2016)는 6인 의식이었고, 이후 Sapling은 수십 명 규모의 "Powers of Tau" 의식으로 바꿨다.
]

#warning[
  *약한 피아트–샤미르(Frozen Heart).* 2022년 트레일 오브 비츠(Trail of Bits)는 여러 PLONK·Bulletproofs 구현이 도전값을 해시할 때 *공개 입력이나 일부 커밋먼트를 전사본에 넣지 않았다*고 공개했다. 그러면 증명자가 도전값을 본 뒤 공개 입력을 조정해 위조 증명을 만들 수 있다. 원칙: 검증자가 볼 수 있는 *모든 것*(공개 입력, 회로 식별자, 모든 커밋먼트)을 순서대로 전사본에 흡수한 뒤 도전값을 뽑는다.
]

#warning[
  *제약 누락(under-constrained circuit).* 증명 시스템이 완벽해도 회로가 원하는 성질을 *모두* 제약하지 않으면 무의미하다. 실제 zk 버그의 대다수가 여기서 나왔다. 예를 들어 비트 분해에서 불리언 제약 $b(b-1) = 0$ 을 빼먹거나, 나눗셈 회로에서 0 나누기를 막지 않거나, 범위 검사를 빠뜨리는 실수다. 회로 감사와 형식 검증 도구(Picus, Ecne 등)가 이 문제를 겨냥한다.
]

#warning[
  *체 크기와 슈바르츠–지펠.* 도전값을 뽑는 체가 작으면($2^(64)$ 체 등) 건전성 오류 $d slash abs(FF)$ 가 무시할 수 없을 만큼 커진다. 작은 체를 쓰는 시스템은 도전값을 *확장체*에서 뽑거나 검사를 반복해야 한다. 아래 실습처럼 Goldilocks 하나로 끝내는 것은 학습용일 뿐이다.
]

== 요약

- 다항식 커밋먼트는 다항식을 봉인한 뒤 원하는 점의 값만 짧은 증명으로 여는 도구이며, 슈바르츠–지펠 보조정리 덕분에 "한 점 검사"가 "다항식 상등"을 대신한다.
- KZG는 SRS $[s^i]$ 로 $C = [p(s)]$ 를 만들고, 인수정리에 기반한 몫 $q(X) = (p(X) - y) slash (X - z)$ 의 커밋먼트를 증명으로 쓴다. 검증은 페어링 두 번이며 $q$-SDH 가정 아래 안전하다.
- 현대 SNARK는 다항식 IOP + 다항식 커밋 + 피아트–샤미르로 조립된다.
- PLONK는 게이트 식과 순열 인수(대곱 $Z(X)$)로 회로를 영역 $H$ 위의 다항식 항등식으로 바꾸고, 범용 SRS 하나로 모든 회로를 증명한다.
- 룩업 인수(Plookup, LogUp, Lasso)는 비트 연산 같은 비산술 연산을 표 조회로 싸게 만든다.
- 재귀·누적·폴딩은 증명 압축, IVC, 집계를 가능하게 하며, 체 불일치는 곡선 사이클로 해결한다.
- 독성 폐기물, 피아트–샤미르 전사본 누락, 제약 누락이 실전의 세 가지 주된 위험이다.

#exercises(
  [본문의 손 계산을 $p(X) = 2X^3 + X + 7$, $FF_(97)$, $z = 5$, $s = 20$ 으로 다시 하라. 몫 $q(X)$ 를 합성 나눗셈으로 구하고 장난감 검증식이 성립함을 확인하라.],
  [KZG의 $s$ 를 아는 공격자가 $p(z) != y$ 인 거짓 열기를 만드는 방법을 식으로 써라. 왜 다자간 의식에서는 "한 명만 정직하면" 충분한가?],
  [슈바르츠–지펠을 이용해, 차수 $2^(20)$ 다항식 두 개의 상등을 Goldilocks 체의 무작위 점 하나로 검사할 때의 오류 확률을 계산하라. 2차 확장체에서 뽑으면 어떻게 되는가?],
  [`plonk.rs` 에 불리언 게이트($a^2 - a = 0$)를 추가하고, 0과 1은 통과하고 2는 거부되는 테스트를 작성하라.],
  [본문의 $y = x^2 + x$ 회로에서 순열 $sigma$ 의 순환 구조를 직접 그리고, `sigma = [2, 4, 3, 0, 1, 5]` 가 그 순열임을 확인하라. $sigma$ 를 항등 순열로 바꾸면 어떤 거짓 증명이 가능해지는가?],
  [LogUp 항등식 $sum 1 slash (alpha - f_i) = sum m_j slash (alpha - t_j)$ 를 $T = {0, 1, 2, 3}$, $f = (1, 1, 3)$ 에 대해 $FF_(101)$ 의 $alpha = 7$ 로 직접 계산해 확인하라.],
  [`kzg.rs` 에 서로 다른 두 점 $z_1, z_2$ 에서 한 다항식을 여는 함수를 추가하라. 힌트: $p(X) - r(X)$ 가 $(X - z_1)(X - z_2)$ 로 나누어떨어지는 1차 보간 다항식 $r$ 을 쓴다. 검증식은 어떻게 바뀌는가?],
  [곡선 사이클이 왜 재귀에 필요한지, BLS12-381 하나만으로 재귀를 할 때의 비용 문제와 함께 설명하라.],
  [Frozen Heart 공격: 피아트–샤미르 전사본에 공개 입력을 넣지 않은 PLONK 검증기에서, 증명자가 도전값 $zeta$ 를 먼저 보고 공개 입력을 고칠 수 있다면 어떤 식이 깨지는지 서술하라.],
)

=== 더 읽을거리

- A. Kate, G. M. Zaverucha, I. Goldberg, "Constant-Size Commitments to Polynomials and Their Applications", ASIACRYPT 2010.
- A. Gabizon, Z. J. Williamson, O. Ciobotaru, "PLONK: Permutations over Lagrange-bases for Oecumenical Noninteractive arguments of Knowledge", IACR ePrint 2019/953.
- A. Gabizon, Z. J. Williamson, "plookup: A simplified polynomial protocol for lookup tables", IACR ePrint 2020/315.
- U. Haböck, "Multivariate lookups based on logarithmic derivatives", IACR ePrint 2022/1530.
- S. Setty, J. Thaler, R. Wahby, "Unlocking the lookup singularity with Lasso", IACR ePrint 2023/1216.
- S. Bowe, J. Grigg, D. Hopwood, "Recursive Proof Composition without a Trusted Setup" (Halo), IACR ePrint 2019/1021.
- A. Kothapalli, S. Setty, I. Tzialla, "Nova: Recursive Zero-Knowledge Arguments from Folding Schemes", CRYPTO 2022.
- D. Boneh, J. Drake, B. Fisch, A. Gabizon, "Efficient polynomial commitment schemes for multiple points and polynomials", IACR ePrint 2020/081.
- J. Thaler, _Proofs, Arguments, and Zero-Knowledge_, 2022 (온라인 무료 교재).
- EIP-4844: Shard Blob Transactions, ethereum.org.
- Trail of Bits, "Coordinated disclosure of vulnerabilities affecting Girault, Bulletproofs, and PlonK" (Frozen Heart), 2022.
