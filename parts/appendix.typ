#import "/theme/template.typ": *
#counter(heading).update(0)
#set heading(numbering: "A.1")

// 부록 전용 보조 함수 -------------------------------------------------
// 부록의 긴 표는 쪽을 넘겨 이어지도록 허용한다.
#show table: set block(breakable: true)
#show figure: set block(breakable: true)
// 부록 제목: CHAPTER 대신 APPENDIX A 형식, 그림·표 번호도 A.1 형식
#set figure(numbering: (..n) => numbering("A.1", counter(heading).get().first(), ..n))
#show heading.where(level: 1): it => {
  pagebreak(weak: true, to: "odd")
  counter(figure.where(kind: image)).update(0)
  counter(figure.where(kind: table)).update(0)
  counter(figure.where(kind: raw)).update(0)
  block(above: 30mm, below: 14mm, width: 100%)[
    #set par(first-line-indent: 0pt)
    #text(11pt, fill: accent, weight: "bold")[APPENDIX #counter(heading).display("A")] \
    #text(24pt, weight: "bold", it.body)
    #v(-4pt)
    #line(length: 100%, stroke: 1.2pt + accent)
  ]
}
#let th(..xs) = xs.pos().map(x => text(weight: "bold", x))
#let tbl(cols, ..cells) = table(
  columns: cols, inset: 5.5pt, stroke: 0.5pt + gray, align: left + horizon,
  fill: (_, y) => if y == 0 { soft }, ..cells)
// 16진 문자열을 32자(16바이트) 단위로 끊어 고정폭으로 찍는다.
#let hx(s) = {
  let cs = s.replace(" ", "").clusters()
  let lines = range(0, cs.len(), step: 32).map(i => cs.slice(i, calc.min(i + 32, cs.len())).join())
  text(8pt, lines.map(l => raw(l)).join(linebreak()))
}
// 테스트 벡터 한 묶음: 제목, 출처, crate 경로, (이름, 값) 쌍들
#let tv(title, src, crate, ..rows) = block(breakable: false, above: 1.1em, below: 1.1em, width: 100%)[
  #set par(first-line-indent: 0pt, justify: false)
  #text(weight: "bold", fill: accent)[#title]
  #linebreak() #text(8pt, fill: gray.darken(30%))[출처: #src · 검증: #raw(crate)]
  #v(-6pt)
  #table(columns: (30mm, 1fr), inset: 5pt, stroke: 0.4pt + gray,
    fill: (x, _) => if x == 0 { soft },
    ..rows.pos().map(((k, v)) => (text(8.5pt, k), v)).flatten())
]

= 부록 A: 수학 공식집

이 부록은 본문 여러 장에 흩어진 정의와 공식을 한곳에 모은 참고표다. 증명과 동기는 괄호 안의 장에서 찾을 수 있다. 기호는 서문의 표기법을 따른다.

== 정수론 (2장)

#figure(tbl((auto, 1fr),
  ..th[개념][공식·성질],
  [나눗셈 정리], [$a = q b + r$, $0 <= r < |b|$. $q = floor(a / b)$, $r = a mod b$],
  [최대공약수], [$gcd(a, b) = gcd(b, a mod b)$, $gcd(a, 0) = a$],
  [베주 항등식], [$exists x, y in ZZ : a x + b y = gcd(a, b)$ (확장 유클리드 호제법으로 계산)],
  [최소공배수], [$"lcm"(a, b) = frac(|a b|, gcd(a, b))$],
  [합동], [$a equiv b mod n <==> n | (a - b)$. 덧셈·뺄셈·곱셈과 호환된다],
  [모듈러 역원], [$a^(-1) mod n$ 존재 $<==> gcd(a, n) = 1$. $a x + n y = 1$ 의 $x$],
  [오일러 피 함수], [$phi(n) = n product_(p | n) (1 - 1 / p)$. $phi(p^k) = p^k - p^(k-1)$, $phi(p q) = (p - 1)(q - 1)$],
  [카마이클 함수], [$lambda(p q) = "lcm"(p - 1, q - 1)$. $a^(lambda(n)) equiv 1$ (모든 $a in ZZ_n^*$)],
  [페르마 소정리], [$p$ 소수, $p divides.not a$ 이면 $a^(p-1) equiv 1 mod p$],
  [오일러 정리], [$gcd(a, n) = 1$ 이면 $a^(phi(n)) equiv 1 mod n$],
  [윌슨 정리], [$(p - 1)! equiv -1 mod p$ ($p$ 소수)],
  [중국인의 나머지 정리], [$gcd(n_i, n_j) = 1$ 이면 $x equiv a_i mod n_i$ 의 해가 $N = product n_i$ 를 법으로 유일. $x = sum a_i N_i (N_i^(-1) mod n_i)$, $N_i = N / n_i$],
  [가너 공식 (CRT 2개)], [$x = a_q + q dot ((a_p - a_q) q^(-1) mod p)$ — RSA-CRT 복호(31장)],
  [소수 정리], [$pi(x) tilde x / ln x$. $k$비트 무작위 홀수가 소수일 확률 $approx 2 / (k ln 2)$],
  [이차잉여], [$a$ 가 $mod p$ 이차잉여 $<==> a^((p-1)/2) equiv 1$ (오일러 판정법)],
  [르장드르 기호], [$(a / p) equiv a^((p-1)/2) mod p in {-1, 0, 1}$. 곱셈적이다],
  [이차 상호 법칙], [$(p / q)(q / p) = (-1)^(frac(p-1, 2) dot frac(q-1, 2))$ ($p, q$ 홀수 소수)],
  [제곱근 ($p equiv 3 mod 4$)], [$sqrt(a) = plus.minus a^((p+1)/4) mod p$],
  [밀러–라빈], [$n - 1 = 2^s d$. 증인 $a$: $a^d equiv.not 1$ 이고 모든 $r < s$ 에 대해 $a^(2^r d) equiv.not -1$ 이면 합성수. 오판 확률 $<= 4^(-t)$ ($t$ 회)],
  [반복 제곱], [$a^e$: $e$ 의 비트를 훑으며 제곱 후 (비트 1이면) 곱. 곱셈 $<= 2 log_2 e$ 회],
  [몽고메리 곱], [$R = 2^k > n$, $"REDC"(T) = T R^(-1) mod n$. 나눗셈 없이 모듈러 곱],
), caption: [정수론 공식])

#figure(tbl((auto, auto, 1fr),
  ..th[문제][최선의 고전 알고리즘][복잡도],
  [정수 인수분해], [일반 수체 체(GNFS)], [$L_n[1/3, (64/9)^(1/3)] approx exp(1.923 (ln n)^(1/3) (ln ln n)^(2/3))$],
  [$FF_p^*$ 이산로그], [수체 체 / 지수 계산], [$L_p[1/3, 1.923]$],
  [일반 군 이산로그], [아기걸음-거인걸음, 폴라드 로], [$O(sqrt(n))$ (군 위수 $n$). 로는 기대 $approx sqrt(pi n / 2)$ 번],
  [합성 위수 이산로그], [폴리그–헬먼], [$O(sum e_i (log n + sqrt(p_i)))$, $n = product p_i^(e_i)$],
  [양자: 인수분해·이산로그], [쇼어], [다항 시간 $O((log n)^3)$ 수준 게이트(58장)],
  [양자: 전수 조사], [그로버], [$O(sqrt(N))$ 질의],
), caption: [어려운 문제와 알려진 알고리즘. $L_n[alpha, c] = exp((c + o(1))(ln n)^alpha (ln ln n)^(1 - alpha))$])

== 군·환·체 (3장)

#figure(tbl((auto, 1fr),
  ..th[개념][정의·공식],
  [군 $(G, dot)$], [결합법칙, 항등원, 역원. 교환법칙까지 성립하면 아벨 군],
  [원소의 위수], [$"ord"(g) = min{k > 0 : g^k = e}$. $g^m = e <==> "ord"(g) | m$],
  [라그랑주 정리], [$H <= G$ 이면 $|H|$ 는 $|G|$ 를 나눈다. 따라서 $"ord"(g) | |G|$],
  [순환군], [$G = chevron.l g chevron.r$. 위수 $n$ 인 순환군의 생성원 개수는 $phi(n)$],
  [부분군 (순환군)], [위수 $n$ 순환군에는 $d | n$ 마다 위수 $d$ 인 부분군이 정확히 하나: $chevron.l g^(n/d) chevron.r$],
  [$g^k$ 의 위수], [$"ord"(g^k) = frac(n, gcd(n, k))$],
  [$ZZ_p^*$], [위수 $p - 1$ 인 순환군. $g$ 가 생성원 $<==>$ $p - 1$ 의 모든 소인수 $q$ 에 대해 $g^((p-1)/q) != 1$],
  [안전 소수], [$p = 2 q + 1$ ($q$ 소수). 이차잉여 부분군의 위수가 소수 $q$ (33장)],
  [준동형사상], [$f(a b) = f(a) f(b)$. $ker f$ 는 정규부분군, $G / ker f tilde.equiv "im" f$ (제1 동형 정리)],
  [환], [덧셈 아벨 군 + 결합적 곱셈 + 분배법칙. 예: $ZZ_n$, $FF[x]$],
  [이데알], [$I subset R$, $I + I subset I$, $R I subset I$. $R / I$ 는 몫환],
  [체], [0이 아닌 모든 원소가 곱셈 역원을 가진 가환환. $ZZ_n$ 이 체 $<==>$ $n$ 소수],
  [다항식 나눗셈], [$f = q g + r$, $deg r < deg g$ (체 위에서)],
  [기약다항식과 체], [$f$ 기약 $<==>$ $FF_p[x] / (f)$ 가 체 $FF_(p^(deg f))$],
  [원분 다항식 환], [$R_q = ZZ_q[x] / (x^n + 1)$, $n = 2^k$: 격자 암호의 기본 환(59장)],
), caption: [대수 구조 요약])

== 유한체 (4장)

#figure(tbl((auto, 1fr),
  ..th[항목][공식·사실],
  [존재와 유일성], [위수 $q$ 인 유한체는 $q = p^m$ 일 때만 존재하며 동형 사상을 제외하고 유일하다],
  [곱셈군], [$FF_q^*$ 는 위수 $q - 1$ 인 순환군. 원시원(primitive element)이 생성원],
  [프로베니우스], [$x |-> x^p$ 는 체 자기동형. $(a + b)^p = a^p + b^p$],
  [역원], [$a^(-1) = a^(q - 2)$ 또는 확장 유클리드],
  [$"GF"(2^8)$ (AES)], [$m(x) = x^8 + x^4 + x^3 + x + 1$ (`0x11b`). $"xtime"(a) = (a << 1) xor (a_7 dot "0x1b")$],
  [AES 곱 예], [`{57}·{83} = {c1}`, `{57}·{13} = {fe}` (FIPS 197 4.2절)],
  [$"GF"(2^128)$ (GCM)], [$x^128 + x^7 + x^2 + x + 1$, 비트 반사 표현],
  [기약다항식 개수], [$N_q(n) = frac(1, n) sum_(d | n) mu(d) q^(n/d)$],
  [NTT 조건], [$ZZ_q$ 에 $n$ 차 원시 단위근 $omega$ 가 있으려면 $n | q - 1$. 음순환 NTT는 $2n | q - 1$],
  [ML-KEM 매개변수], [$q = 3329$, $n = 256$, $zeta = 17$ (원시 256차 단위근). $q - 1 = 2^8 dot 13$],
  [ML-DSA 매개변수], [$q = 8380417 = 2^23 - 2^13 + 1$, $n = 256$, $zeta = 1753$],
), caption: [유한체와 NTT])

== 확률과 정보이론 (5장)

#figure(tbl((auto, 1fr),
  ..th[개념][공식],
  [섀넌 엔트로피], [$H(X) = -sum_x Pr[x] log_2 Pr[x]$. 균등 분포 $n$ 개면 $log_2 n$],
  [최소 엔트로피], [$H_infinity (X) = -log_2 max_x Pr[x]$ — 키·난수 품질의 기준],
  [조건부 엔트로피], [$H(X | Y) = H(X, Y) - H(Y)$],
  [상호 정보], [$I(X; Y) = H(X) - H(X | Y)$. 완전 비밀성 $<==> I(M; C) = 0$ (12장)],
  [통계적 거리], [$Delta(X, Y) = frac(1, 2) sum_z |Pr[X = z] - Pr[Y = z]|$],
  [생일 문제], [$n$ 개를 $N$ 칸에 던질 때 충돌 확률 $approx 1 - e^(-n^2 / (2N))$. 50%는 $n approx 1.1774 sqrt(N)$],
  [생일 한계 요약], [$b$ 비트 해시 충돌 $approx 2^(b/2)$, 64비트 블록 CBC/CTR 은 $2^32$ 블록 부근에서 위험(Sweet32)],
  [합집합 한계], [$Pr[union.big A_i] <= sum Pr[A_i]$ — 증명에서 가장 자주 쓰는 부등식],
  [체르노프 한계], [$Pr[|overline(X) - mu| >= epsilon] <= 2 e^(-2 n epsilon^2)$ (호에프딩 형태)],
  [기하 분포], [성공 확률 $p$ 시행의 기대 횟수 $1 / p$ — 거부 샘플링 반복 횟수],
  [일치지수], [$"IC" = frac(sum f_i (f_i - 1), N(N - 1))$. 영어 $approx 0.066$, 균등 $1/26 approx 0.038$ (8장)],
  [유일 해독 거리], [$U approx H(K) / D$, $D$ = 언어의 문자당 잉여도 (12장)],
  [가이 기준 (확률적 유일성)], [$q$ 번 질의 후 PRP/PRF 전환 손실 $<= q^2 / 2^(n+1)$],
), caption: [확률·정보이론 공식])

== 안전성 정의와 보안 수준 (6장)

#figure(tbl((auto, 1fr),
  ..th[개념][정의],
  [무시 가능 함수], [모든 다항식 $p$ 에 대해 충분히 큰 $lambda$ 에서 $epsilon(lambda) < 1 / p(lambda)$],
  [이점], [$"Adv"(cal(A)) = |Pr[cal(A) "승리"] - 1/2|$ 또는 두 실험의 출력 확률 차],
  [IND-CPA], [선택 평문 질의 후 $m_0, m_1$ 중 어느 쪽의 암호문인지 구별 못 함],
  [IND-CCA2], [도전 암호문 외의 복호 질의까지 허용해도 구별 못 함],
  [EUF-CMA], [서명 질의 후 새 메시지의 유효 서명을 위조 못 함. SUF-CMA 는 새 (메시지, 서명) 쌍],
  [PRF / PRP], [무작위 함수/순열과 구별 불가. PRP–PRF 전환: $|"Adv"^"prp" - "Adv"^"prf"| <= q^2 / 2^(n+1)$],
  [AEAD 기밀성+무결성], [IND-CPA + INT-CTXT $==>$ IND-CCA (벨라레–남프렘파르)],
  [비트 보안], [최선의 공격 비용 $t$ 와 성공 확률 $epsilon$ 에 대해 $log_2 (t / epsilon)$],
  [그로버 영향], [대칭 키 $k$ 비트의 양자 전수 조사 $approx 2^(k/2)$ 회 연산(병렬화 비효율 고려 시 실제 영향은 더 작다)],
), caption: [게임 기반 안전성 정의])

#figure(tbl((auto, auto, auto, auto, auto),
  ..th[보안 수준][대칭][RSA/DH 모듈러스][ECC 위수][해시(충돌)],
  [80비트 (폐기)], [2TDEA], [1024], [160], [SHA-1 (깨짐)],
  [112비트], [3TDEA], [2048], [224], [SHA-224],
  [128비트], [AES-128], [3072], [256], [SHA-256],
  [192비트], [AES-192], [7680], [384], [SHA-384],
  [256비트], [AES-256], [15360], [512], [SHA-512],
), caption: [동등 보안 수준 (NIST SP 800-57 Part 1 기준)])

== 타원곡선 (35–38장)

#figure(tbl((auto, 1fr),
  ..th[항목][공식],
  [바이어슈트라스 형], [$y^2 = x^3 + a x + b$, 판별식 $4a^3 + 27b^2 != 0$],
  [덧셈 ($P != plus.minus Q$)], [$lambda = frac(y_2 - y_1, x_2 - x_1)$, $x_3 = lambda^2 - x_1 - x_2$, $y_3 = lambda(x_1 - x_3) - y_1$],
  [두 배], [$lambda = frac(3 x_1^2 + a, 2 y_1)$, 나머지는 같음],
  [역원], [$-(x, y) = (x, -y)$. 무한원점 $cal(O)$ 이 항등원],
  [하세 정리], [$|\#E(FF_p) - (p + 1)| <= 2 sqrt(p)$],
  [위수와 쌍인수], [$\#E = h dot n$ ($n$ 큰 소수, $h$ 쌍인수). P-256: $h = 1$, Curve25519: $h = 8$, Ed448: $h = 4$],
  [자코비안 좌표], [$(X : Y : Z) <-> (X / Z^2, Y / Z^3)$ — 역원 없이 덧셈],
  [사영 좌표], [$(X : Y : Z) <-> (X / Z, Y / Z)$],
  [몽고메리 형], [$B y^2 = x^3 + A x^2 + x$. Curve25519: $A = 486662$, $p = 2^255 - 19$],
  [몽고메리 래더], [$(R_0, R_1) = (k P, (k+1) P)$ 불변식, 비트마다 1 덧셈 + 1 두 배 (상수 시간)],
  [X25519 상수], [$a_24 = (A - 2) / 4 = 121665$ (RFC 7748 표기)],
  [X25519 스칼라 클램핑], [$k_0 <- k_0 and 248$, $k_31 <- (k_31 and 127) or 64$],
  [꼬인 에드워즈 형], [$a x^2 + y^2 = 1 + d x^2 y^2$. Ed25519: $a = -1$, $d = -121665 / 121666$],
  [에드워즈 덧셈], [$x_3 = frac(x_1 y_2 + y_1 x_2, 1 + d x_1 x_2 y_1 y_2)$, $y_3 = frac(y_1 y_2 - a x_1 x_2, 1 - d x_1 x_2 y_1 y_2)$ — 완전(complete) 공식],
  [P-256], [$p = 2^256 - 2^224 + 2^192 + 2^96 - 1$, $a = -3$],
  [secp256k1], [$y^2 = x^3 + 7$ over $FF_p$, $p = 2^256 - 2^32 - 977$],
  [ECDSA 서명], [$r = (k G)_x mod n$, $s = k^(-1)(H(m) + r d) mod n$],
  [ECDSA 검증], [$u_1 = H(m) s^(-1)$, $u_2 = r s^(-1)$, $(u_1 G + u_2 Q)_x equiv r$],
  [논스 재사용 복구], [$k = frac(H_1 - H_2, s_1 - s_2)$, $d = frac(s_1 k - H_1, r)$ (37장)],
  [슈노르 서명], [$R = k G$, $e = H(R || P || m)$, $s = k + e x$. 검증 $s G = R + e P$],
  [EdDSA], [$r = H(h_b || m)$, $R = r B$, $S = r + H(R || A || m) a mod ell$. 검증 $8 S B = 8 R + 8 H(R || A || m) A$],
  [페어링], [$e : G_1 times G_2 -> G_T$, $e(a P, b Q) = e(P, Q)^(a b)$, 비퇴화],
  [BLS 서명], [$sigma = s H(m)$, 검증 $e(sigma, g_2) = e(H(m), "pk")$. 집계 $sigma = sum sigma_i$],
  [임베딩 차수], [$k = min{k : n | p^k - 1}$. BLS12-381: $k = 12$, 약 117–120비트 보안 추정(38장)],
), caption: [타원곡선과 서명 공식])

== 격자와 양자 이후 암호 (59–62장)

#figure(tbl((auto, 1fr),
  ..th[항목][공식·정의],
  [격자], [$cal(L)(B) = {B z : z in ZZ^n}$. 행렬식 $det cal(L) = |det B|$],
  [최단 벡터 문제 (SVP)], [$lambda_1(cal(L)) = min_(v != 0) ||v||$ 찾기. 근사 SVP$""_gamma$ 는 $gamma lambda_1$ 이내],
  [민코프스키 정리], [$lambda_1 <= sqrt(n) (det cal(L))^(1/n)$],
  [가우스 휴리스틱], [$lambda_1 approx sqrt(frac(n, 2 pi e)) (det cal(L))^(1/n)$],
  [LLL], [다항 시간, 근사 인자 $(2 / sqrt(3))^n$. 실제 근지수 $delta approx 1.0219$],
  [BKZ-$beta$], [근지수 $delta_beta approx (frac(beta, 2 pi e)(pi beta)^(1/beta))^(1/(2(beta - 1)))$, 비용 $approx 2^(0.292 beta)$ (고전 체 추정)],
  [LWE], [$(A, b = A s + e mod q)$ 를 균등 분포와 구별하기 어려움. $e$ 는 작은 오차],
  [SIS], [$A z = 0 mod q$, $||z|| <= beta$ 인 짧은 $z != 0$ 찾기],
  [Module-LWE], [$R_q^(k times ell)$ 행렬 위의 LWE. ML-KEM 은 $k in {2, 3, 4}$],
  [중심 이항 분포 $"CBD"_eta$], [$sum_(i=1)^eta (a_i - b_i)$, $a_i, b_i in {0, 1}$. 분산 $eta / 2$],
  [압축], [$"Compress"_d(x) = round(frac(2^d, q) x) mod 2^d$],
  [FO 변환], [CPA-PKE $->$ CCA-KEM: 재암호화 검사 + 암시적 거부(60장)],
  [ML-DSA 거부 샘플링], [$||z||_infinity < gamma_1 - beta$ 등을 만족할 때만 출력(61장)],
  [해시 서명 (WOTS)], [체인 $c^i(x) = H^i(x)$, 체크섬으로 위조 방지. $w$ 가 크면 서명 짧고 느림(62장)],
  [머클 트리], [높이 $h$ 트리는 $2^h$ 개의 일회용 키 인증, 인증 경로 $h$ 개 해시],
), caption: [격자와 PQC 공식])

#figure(tbl((auto, auto, auto, auto, auto),
  ..th[ML-KEM][$k$][$eta_1$ / $eta_2$][$(d_u, d_v)$][ek / ct (바이트)],
  [ML-KEM-512], [2], [3 / 2], [(10, 4)], [800 / 768],
  [ML-KEM-768], [3], [2 / 2], [(10, 4)], [1184 / 1088],
  [ML-KEM-1024], [4], [2 / 2], [(11, 5)], [1568 / 1568],
), caption: [ML-KEM 매개변수 (FIPS 203). 공유 비밀은 모두 32바이트])

#figure(tbl((auto, auto, auto, auto),
  ..th[알고리즘][NIST 범주][공개키 (B)][서명 (B)],
  [ML-DSA-44], [2], [1312], [2420],
  [ML-DSA-65], [3], [1952], [3309],
  [ML-DSA-87], [5], [2592], [4627],
  [SLH-DSA-SHA2-128s], [1], [32], [7856],
  [SLH-DSA-SHA2-128f], [1], [32], [17088],
  [Ed25519 (참고)], [—], [32], [64],
), caption: [양자 이후 서명 크기 (FIPS 204, FIPS 205)])

== 대칭 암호·해시 구조 상수

#figure(tbl((auto, 1fr),
  ..th[항목][값],
  [AES 라운드 수], [AES-128/192/256: 10/12/14 라운드, 블록 128비트],
  [AES S-박스], [$S(x) = A dot x^(-1) + "0x63"$ ($"GF"(2^8)$ 역원 후 아핀 변환)],
  [ChaCha20 상수], [`"expand 32-byte k"` = `61707865 3320646e 79622d32 6b206574`],
  [쿼터라운드], [`a+=b; d^=a; d<<<=16; c+=d; b^=c; b<<<=12; a+=b; d^=a; d<<<=8; c+=d; b^=c; b<<<=7`],
  [Poly1305], [$p = 2^130 - 5$. $"acc" = (("acc" + m_i) dot r) mod p$, 태그 $= ("acc" + s) mod 2^128$],
  [SHA-256], [64라운드, 32비트 워드, 블록 512비트. 상수는 처음 64개 소수 세제곱근의 소수부],
  [SHA-512], [80라운드, 64비트 워드, 블록 1024비트],
  [Keccak-f\[1600\]], [24라운드, 5×5×64 상태. SHA3-256 레이트 1088, 용량 512],
  [HMAC], [$"HMAC"(K, m) = H((K' xor "opad") || H((K' xor "ipad") || m))$, ipad `0x36`, opad `0x5c`],
  [HKDF], [$"PRK" = "HMAC"("salt", "IKM")$, $T_i = "HMAC"("PRK", T_(i-1) || "info" || i)$],
  [GHASH], [$X_i = (X_(i-1) xor A_i) dot H$, $H = E_K(0^128)$],
  [DES], [16라운드 페이스텔, 키 56비트, 블록 64비트],
), caption: [자주 찾는 대칭 암호 상수])


== 고전 암호 공식 (7–12장)

#figure(tbl((auto, 1fr),
  ..th[암호·기법][공식],
  [시저], [$E(x) = x + k mod 26$, 키 공간 26],
  [아핀], [$E(x) = a x + b mod 26$, $gcd(a, 26) = 1$. 키 공간 $12 times 26 = 312$. $D(y) = a^(-1)(y - b)$],
  [단일 치환], [키 공간 $26! approx 2^88$ — 그러나 빈도 분석으로 쉽게 깨진다],
  [비즈네르], [$c_i = m_i + k_(i mod ell) mod 26$],
  [프리드먼 키 길이 추정], [$ell approx frac(0.027 N, (N - 1) "IC" - 0.038 N + 0.065)$ (영어 기준)],
  [힐 암호], [$bold(c) = K bold(m) mod 26$, $gcd(det K, 26) = 1$. 알려진 평문 $n$ 쌍으로 $K = C M^(-1)$],
  [열 전치], [키 길이 $ell$ 의 순열 $pi$ 로 열 순서를 바꿈. 키 공간 $ell!$],
  [에니그마 키 공간], [회전자 순서 × 시작 위치 $26^3$ × 링 설정 × 플러그보드 10쌍 $frac(26!, 6! dot 10! dot 2^10) approx 1.5 times 10^14$],
  [에니그마 성질], [반사판 때문에 어떤 글자도 자기 자신으로 암호화되지 않는다 — 크립(crib) 위치 추정에 쓰임],
  [완전 비밀성 조건], [$|cal(K)| >= |cal(M)|$ (섀넌). 일회용 패드는 등호에서 달성],
  [두 번 쓴 패드], [$c_1 xor c_2 = m_1 xor m_2$ — 키가 사라지고 평문끼리의 XOR이 남는다 (베노나)],
), caption: [고전 암호 공식])

== 운용 모드와 AEAD 한계 (19–20장)

#figure(tbl((auto, 1fr, auto),
  ..th[모드][암호화][안전 한계 (블록 $n$ 비트)],
  [ECB], [$C_i = E_K(P_i)$], [없음 (결정적, 패턴 노출)],
  [CBC], [$C_i = E_K(P_i xor C_(i-1))$, $C_0 = "IV"$ (예측 불가)], [$approx 2^(n/2)$ 블록],
  [CTR], [$C_i = P_i xor E_K("nonce" || i)$], [카운터 비충돌, $approx 2^(n/2)$ 블록],
  [CFB / OFB], [$C_i = P_i xor E_K(C_(i-1))$ / 출력 되먹임], [$approx 2^(n/2)$ 블록],
  [XTS], [$C = E_(K_1)(P xor T) xor T$, $T = E_(K_2)(i) dot alpha^j$], [섹터 단위, 무결성 없음],
  [GCM], [CTR + GHASH, 태그 $= "GHASH"_H(A, C) xor E_K(J_0)$], [논스 반복 시 인증 키 $H$ 노출],
  [GCM-SIV], [태그를 먼저 계산해 IV로 사용], [논스 반복 시 같은 평문 여부만 노출],
  [CCM], [CBC-MAC 후 CTR 암호화], [길이를 미리 알아야 함],
), caption: [블록 암호 운용 모드 요약])

#figure(tbl((auto, 1fr),
  ..th[제약][값 (일반적 권고)],
  [AES-GCM 무작위 96비트 논스], [한 키로 $2^32$ 개 메시지 이하 (충돌 확률 $<= 2^(-32)$, SP 800-38D)],
  [AES-GCM 한 메시지 최대 길이], [$2^39 - 256$ 비트 (약 64 GiB)],
  [ChaCha20-Poly1305 한 메시지], [약 $2^38$ 바이트 (256 GiB, 32비트 블록 카운터)],
  [XChaCha20 무작위 논스], [192비트 — 사실상 무제한 개수의 메시지],
  [64비트 블록 암호 (3DES 등)], [$2^32$ 블록(32 GiB) 부근에서 충돌 — Sweet32],
  [CBC 패딩 (PKCS\#7)], [마지막 블록에 $k$ 바이트 값 $k$ 를 $k$ 개 덧붙임 ($1 <= k <= 16$)],
), caption: [AEAD 사용 한계])

== 계산 복잡도 (6장)

#figure(tbl((auto, 1fr),
  ..th[개념][정의·관계],
  [P], [결정적 다항 시간에 풀리는 결정 문제],
  [NP], [증인을 다항 시간에 검증할 수 있는 결정 문제],
  [BPP], [확률적 다항 시간, 오류 확률 $<= 1/3$],
  [BQP], [양자 다항 시간. 인수분해·이산로그 $in$ BQP],
  [NP-완전], [NP의 모든 문제가 다항 시간에 환원되는 NP 문제 (SAT, 회로 만족)],
  [일방향 함수 $==>$], [$P != N P$ (역은 알려지지 않음)],
  [리덕션], [공격자 $cal(A)$ 로 어려운 문제 풀이자 $cal(B)$ 를 만들기: $"Adv"_cal(A) <= k dot "Adv"_cal(B) + epsilon$],
  [하이브리드 논증], [$H_0 approx H_1 approx dots approx H_q$ 이면 $|Pr[H_0] - Pr[H_q]| <= sum |Pr[H_i] - Pr[H_(i+1)]|$],
  [갈림 보조정리], [슈노르 계열 증명에서 같은 커밋으로 두 도전을 얻을 확률 $>= epsilon^2 / q - epsilon / 2^lambda$ 꼴],
), caption: [복잡도 클래스와 증명 기법])

== 영지식 증명과 SNARK (49–52장)

#figure(tbl((auto, 1fr),
  ..th[개념][공식·성질],
  [시그마 프로토콜 (슈노르)], [커밋 $t = g^r$, 도전 $c$, 응답 $z = r + c x$. 검증 $g^z = t dot y^c$],
  [특수 건전성], [같은 $t$ 에 대한 두 응답 $(c, z), (c', z')$ 에서 $x = frac(z - z', c - c')$],
  [피아트–샤미르], [$c = H("공개 입력" || t)$. 모든 공개 값을 해시에 넣어야 한다(약한 FS 주의)],
  [R1CS], [$(A bold(z)) circle.small (B bold(z)) = C bold(z)$ ($circle.small$: 성분별 곱)],
  [QAP], [$A(x) B(x) - C(x) = H(x) Z(x)$, $Z(x) = product (x - omega_i)$],
  [슈바르츠–지펠 보조정리], [차수 $d$ 인 0 아닌 다항식이 무작위 점에서 0일 확률 $<= d / |FF|$],
  [KZG 커밋], [$C = [f(tau)]_1$. 증명 $pi = [frac(f(tau) - y, tau - z)]_1$. 검증 $e(C - [y]_1, [1]_2) = e(pi, [tau - z]_2)$],
  [Groth16 크기], [증명 = $G_1$ 원소 2개 + $G_2$ 원소 1개 (BLS12-381에서 192바이트 압축)],
  [FRI 접기], [$f(x) = f_e(x^2) + x f_o(x^2)$, $f'(y) = f_e(y) + alpha f_o(y)$ — 매 라운드 차수 절반],
  [샤미르 비밀 분산], [$f(0) = s$, 차수 $t - 1$. 복원 $s = sum_(i in S) y_i product_(j in S, j != i) frac(x_j, x_j - x_i)$],
  [펠트만 VSS], [계수 커밋 $C_k = g^(a_k)$. 조각 검증 $g^(y_i) = product_k C_k^(i^k)$],
  [Paillier], [$c = g^m r^n mod n^2$. $E(m_1) E(m_2) = E(m_1 + m_2)$],
), caption: [고급 암호 공식])


== 크기 참고표

#figure(tbl((auto, auto, auto, 1fr),
  ..th[알고리즘][공개키][비밀키 / 키][출력 (서명·암호문·태그)],
  [AES-128 / AES-256], [—], [16 / 32 B], [블록 16 B],
  [AES-GCM], [—], [16 또는 32 B], [논스 12 B, 태그 16 B],
  [ChaCha20-Poly1305], [—], [32 B], [논스 12 B (X 변형 24 B), 태그 16 B],
  [HMAC-SHA-256], [—], [권장 32 B 이상], [32 B],
  [X25519], [32 B], [32 B], [공유 비밀 32 B],
  [X448], [56 B], [56 B], [공유 비밀 56 B],
  [P-256 (ECDH/ECDSA)], [33 B 압축 / 65 B 비압축], [32 B], [ECDSA 서명 64 B (DER 약 70–72 B)],
  [Ed25519], [32 B], [32 B 시드], [서명 64 B],
  [Ed448], [57 B], [57 B], [서명 114 B],
  [RSA-2048 / 3072], [256 / 384 B 모듈러스], [—], [서명·암호문 256 / 384 B],
  [BLS12-381 BLS (min-pk)], [48 B ($G_1$)], [32 B], [서명 96 B ($G_2$)],
  [ML-KEM-768], [1184 B], [2400 B (확장형)], [암호문 1088 B, 공유 비밀 32 B],
  [ML-DSA-65], [1952 B], [4032 B (확장형)], [서명 3309 B],
  [SLH-DSA-SHA2-128s], [32 B], [64 B], [서명 7856 B],
), caption: [자주 쓰는 알고리즘의 키·출력 크기])


= 부록 B: 표준 테스트 벡터 모음

구현이 맞는지 가장 빨리 확인하는 방법은 표준 문서가 공개한 테스트 벡터와 출력을 비교하는 것이다. 이 부록의 값은 모두 이 책 저장소의 `code/crates/` 아래 테스트 코드에 *실제로 들어 있고 `cargo test` 로 통과한* 값만 옮겨 적었다. 각 표의 오른쪽 위에 출처 문서와 검증한 crate 경로를 밝혔다. 16진수는 바이트 순서 그대로이며 가독성을 위해 16바이트(32자)마다 줄을 바꾸었다.

#warning[테스트 벡터 몇 개를 통과했다고 구현이 안전하다는 뜻은 아니다. 벡터는 _정확성_ 만 확인한다. 상수 시간성, 경계 조건(빈 입력, 블록 경계, 최대 길이), 잘못된 입력 거부는 Wycheproof 같은 대규모 모음과 퍼징으로 따로 검증해야 한다(72장).]

== 블록 암호

#tv([AES-128 (FIPS 197 부록 B)], [FIPS 197], "ch18-aes/src/cipher.rs",
  ([키], hx("2b7e151628aed2a6abf7158809cf4f3c")),
  ([평문], hx("3243f6a8885a308d313198a2e0370734")),
  ([암호문], hx("3925841d02dc09fbdc118597196a0b32")),
)

#tv([AES 키 확장 (FIPS 197 부록 A.1)], [FIPS 197], "ch18-aes/src/key.rs",
  ([키], hx("2b7e151628aed2a6abf7158809cf4f3c")),
  ([$w_4$], hx("a0fafe17")),
  ([$w_43$ (마지막 워드)], hx("b6630ca6")),
)

#tv([AES-128/192/256 (FIPS 197 부록 C.1–C.3)], [FIPS 197], "ch18-aes/src/cipher.rs",
  ([평문 (공통)], hx("00112233445566778899aabbccddeeff")),
  ([AES-128 키], hx("000102030405060708090a0b0c0d0e0f")),
  ([AES-128 암호문], hx("69c4e0d86a7b0430d8cdb78070b4c55a")),
  ([AES-192 키], hx("000102030405060708090a0b0c0d0e0f1011121314151617")),
  ([AES-192 암호문], hx("dda97ca4864cdfe06eaf70a0ec0d7191")),
  ([AES-256 키], hx("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f")),
  ([AES-256 암호문], hx("8ea2b7ca516745bfeafc49904b496089")),
)

#tv([AES 내부 연산 점검값], [FIPS 197 4.2절 외], "ch18-aes/src/{field,cipher}.rs",
  ([GF(2#super[8]) 곱], [`{57}·{83} = {c1}`, `{57}·{13} = {fe}`, `xtime({57}) = {ae}`]),
  ([MixColumns 한 열], [`db 13 53 45` → `8e 4d a1 bc` (역연산으로 복원)]),
)

#tv([ARIA-128/192/256 (RFC 5794 부록 A)], [RFC 5794], "ch79-aria/src/lib.rs",
  ([평문 (공통)], hx("00112233445566778899aabbccddeeff")),
  ([키], [`00 01 02 …` 부터 16/24/32바이트]),
  ([ARIA-128], hx("d718fbd6ab644c739da95f3be6451778")),
  ([ARIA-192], hx("26449c1805dbe7aa25a468ce263a9e79")),
  ([ARIA-256], hx("f92bd7c79fb72e2f2b8f80c1972d24fc")),
)

#tv([DES (단계별 교육용 예제)], [J. O. Grabbe의 DES 해설 예제], "ch17-des/src/des.rs",
  ([키], hx("133457799bbcdff1")),
  ([평문], hx("0123456789abcdef")),
  ([암호문], hx("85e813540f0ab405")),
  ([첫 라운드 키 $K_1$], hx("1b02effc7072")),
  ([IP 적용 후], hx("cc00ccfff0aaf0aa")),
  ([$f(R_0, K_1)$], hx("234aa9bb")),
)

== 스트림 암호

#tv([ChaCha20 쿼터라운드 (RFC 8439 2.1.1)], [RFC 8439], "ch15-chacha/src/tests.rs",
  ([입력 (a, b, c, d)], [`11111111 01020304 9b8d6f43 01234567`]),
  ([출력 (a, b, c, d)], [`ea2a92f4 cb1cf8ce 4581472e 5881c4bb`]),
)

#tv([ChaCha20 블록 함수 (RFC 8439 2.3.2)], [RFC 8439], "ch15-chacha/src/tests.rs",
  ([키], hx("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f")),
  ([논스], hx("000000090000004a00000000")),
  ([블록 카운터], [1]),
  ([키스트림 64B], hx("10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e")),
)

#tv([ChaCha20 암호화 (RFC 8439 2.4.2)], [RFC 8439], "ch15-chacha/src/tests.rs",
  ([키], [`00 01 02 … 1f` (위와 같음)]),
  ([논스 / 카운터], [#hx("000000000000004a00000000") / 1]),
  ([평문 (114B)], [`Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.`]),
  ([암호문], hx("6e2e359a2568f98041ba0728dd0d6981e97e7aec1d4360c20a27afccfd9fae0bf91b65c5524733ab8f593dabcd62b3571639d624e65152ab8f530c359f0861d807ca0dbf500d6a6156a38e088a22b65e52bc514d16ccf806818ce91ab77937365af90bbf74a35be6b40b8eedf2785e42874d")),
)

#tv([HChaCha20 (XChaCha20 초안 2.2.1)], [draft-irtf-cfrg-xchacha], "ch15-chacha/src/tests.rs",
  ([키], [`00 01 02 … 1f`]),
  ([16바이트 논스], hx("000000090000004a0000000031415927")),
  ([서브키], hx("82413b4227b27bfed30e42508a877d73a0f9e4d58a74a853c12ec41326d3ecdc")),
)

#tv([RC4 (역사적 참고용 — 사용 금지)], [고전 벡터, RFC 6229], "ch14-rc4/src/rc4.rs",
  ([키 `Key`, 평문 `Plaintext`], hx("bbf316e8d940af0ad3")),
  ([키 `Secret`, 평문 `Attack at dawn`], [앞 4바이트 #hx("45a01f64")]),
  ([40비트 키 `0102030405`], [키스트림 0–15: #hx("b2396305f03dc027ccc3524a0a1118a8")]),
)

== 인증 암호와 MAC

#tv([AES-128-GCM (GCM 명세 테스트 케이스 1·2)], [McGrew–Viega GCM 명세, NIST SP 800-38D], "ch20-aead/src/gcm.rs",
  ([키 / IV], [키 16바이트 0, IV 12바이트 0, AAD 없음]),
  ([TC1: 평문 없음], [태그 #hx("58e2fccefa7e3061367f1d57a4e7455a")]),
  ([TC2: 평문 0×16], [암호문 #hx("0388dace60b6a392f328c2b971b2fe78")]),
  ([TC2 태그], hx("ab6e47d42cec13bdf53a67b21257bddf")),
  ([GMAC (빈 입력)], [TC1 태그와 같음 (`ch27-mac/src/real.rs`)]),
)

#tv([Poly1305 (RFC 8439 2.5.2)], [RFC 8439], "ch20-aead/src/poly1305.rs",
  ([일회용 키], hx("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b")),
  ([메시지], [`Cryptographic Forum Research Group`]),
  ([태그], hx("a8061dc1305136c6c22b8baf0c0127a9")),
)

#tv([ChaCha20-Poly1305 AEAD (RFC 8439 2.8.2)], [RFC 8439], "ch68-secrets/src/nonce.rs",
  ([키], hx("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")),
  ([논스], hx("070000004041424344454647")),
  ([AAD], hx("50515253c0c1c2c3c4c5c6c7")),
  ([평문], [2.4.2절과 같은 `Ladies and Gentlemen …` 114바이트]),
  ([태그], hx("1ae10b594f09e26a7e902ecbd0600691")),
)

#tv([HMAC-SHA-256 (RFC 4231)], [RFC 4231], "ch27-mac/src/hmac.rs",
  ([TC1 키 / 메시지], [`0b`×20 / `Hi There`]),
  ([TC1 태그], hx("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")),
  ([TC2 키 / 메시지], [`Jefe` / `what do ya want for nothing?`]),
  ([TC2 태그], hx("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")),
  ([TC5 키 / 메시지], [`0c`×20 / `Test With Truncation`]),
  ([TC5 태그 (128비트 절단)], hx("a3b6167473100ee06e0c796c2955552b")),
  ([TC6 키 / 메시지], [`aa`×131 / `Test Using Larger Than Block-Size Key - Hash Key First`]),
  ([TC6 태그], hx("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54")),
)

#tv([AES-CMAC (RFC 4493 4절)], [RFC 4493], "ch27-mac/src/cmac.rs",
  ([키], hx("2b7e151628aed2a6abf7158809cf4f3c")),
  ([부분키 $K_1$], hx("fbeed618357133667c85e08f7236a8de")),
  ([부분키 $K_2$], hx("f7ddac306ae266ccf90bc11ee46d513b")),
  ([메시지 (64B)], hx("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710")),
  ([길이 0 태그], hx("bb1d6929e95937287fa37d129b756746")),
  ([길이 16 태그], hx("070a16b46b4d4144f79bdd9dd04a287c")),
  ([길이 40 태그], hx("dfa66747de9ae63030ca32611497c827")),
  ([길이 64 태그], hx("51f0bebf7e3b9d92fc49741779363cfe")),
)

#tv([JWS HS256 (RFC 7515 부록 A.1)], [RFC 7515], "ch48-tokens/src/jws.rs",
  ([키 (base64url)], [`AyM1SysPpbyDfgZld3umj1qzKObwVMkoqQ-EstJQLr_T-1qS0gZH75aKtMN3Yj0iPS4hcgUuTwjAzZr1Z9CAow`]),
  ([서명 (base64url)], [`dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk`]),
)

== 해시 함수

#tv([SHA-256 (FIPS 180-4 예제)], [FIPS 180-4 / NIST 예제], "ch24-sha2/src/sha256.rs",
  ([`""` (빈 입력)], hx("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")),
  ([`abc`], hx("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")),
  ([`abcdbcde…nopq` (448비트)], hx("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1")),
  ([`a` × 1,000,000], hx("cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0")),
)

#tv([SHA-1과 MD5 (역사적 참고용 — 충돌 저항 깨짐)], [FIPS 180-4, RFC 1321], "ch24-sha2/src/{sha1,md5}.rs",
  ([SHA-1 `abc`], hx("a9993e364706816aba3e25717850c26c9cd0d89d")),
  ([SHA-1 448비트 메시지], hx("84983e441c3bd26ebaae4aa1f95129e5e54670f1")),
  ([MD5 `""`], hx("d41d8cd98f00b204e9800998ecf8427e")),
  ([MD5 `abc`], hx("900150983cd24fb0d6963f7d28e17f72")),
  ([MD5 `message digest`], hx("f96b697d7cb7938d525a2f31aaf161d0")),
)

#tv([SHA-512 (FIPS 180-4)], [FIPS 180-4], "ch23-hashdef/src/real.rs",
  ([`abc` 앞 8바이트], [#hx("ddaf35a193617aba") … (테스트는 접두사만 확인)]),
)

#tv([SHA-3 / SHAKE (FIPS 202)], [FIPS 202 / NIST 예제], "ch25-keccak/src/tests.rs",
  ([SHA3-256 `""`], hx("a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a")),
  ([SHA3-256 `abc`], hx("3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532")),
  ([SHA3-224 `abc`], hx("e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf")),
  ([SHA3-512 `abc`], hx("b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0")),
  ([SHAKE128 `""` 32B], hx("7f9c2ba4e88f827d616045507605853ed73b8093f6efbc88eb1a6eacfa66ef26")),
)

#tv([Keccak 순열과 변형], [Keccak 팀 IntermediateValues, SP 800-185], "ch25-keccak/src/tests.rs",
  ([keccak-f\[1600\](0) 레인 0, 1], [`F1258F7940E1DDE7`, `84D5CCF933C0478A`]),
  ([Keccak-256 `""` (이더리움)], hx("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")),
  ([cSHAKE128 입력], [데이터 `00010203`, N = `""`, S = `Email Signature`]),
  ([cSHAKE128 출력 32B], hx("c1c36925b6409a04f1b504fcbca9d82b4017277cb5ed2b2065fc1d3814d5aaf5")),
)

#tv([BLAKE2b / BLAKE3], [RFC 7693 부록 A, BLAKE3 공식 벡터], "ch26-blake/src/tests.rs",
  ([BLAKE2b-512 `abc`], hx("ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923")),
  ([BLAKE3 `""`], hx("af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262")),
)

#tv([머클 트리 해시 (RFC 6962 2.1절)], [RFC 6962], "ch74-blockchain/src/lib.rs",
  ([빈 트리 MTH({})], hx("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")),
  ([빈 잎 하나 MTH({""})], hx("6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d")),
)

== 키 유도와 패스워드 해싱

#tv([HKDF-SHA-256 (RFC 5869 A.1)], [RFC 5869], "ch28-kdf/src/hkdf.rs",
  ([IKM], [`0b` × 22]),
  ([salt], hx("000102030405060708090a0b0c")),
  ([info], hx("f0f1f2f3f4f5f6f7f8f9")),
  ([PRK], hx("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")),
  ([OKM (L = 42)], hx("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865")),
)

#tv([HKDF-SHA-256 (RFC 5869 A.2, 긴 입력)], [RFC 5869], "ch28-kdf/src/hkdf.rs",
  ([IKM / salt / info], [`00…4f` / `60…af` / `b0…ff` (각 80바이트 연속값)]),
  ([PRK], hx("06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244")),
  ([OKM (L = 82)], hx("b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87")),
)

#tv([HKDF-SHA-256 (RFC 5869 A.3, salt·info 없음)], [RFC 5869], "ch28-kdf/src/hkdf.rs",
  ([IKM], [`0b` × 22]),
  ([PRK], hx("19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04")),
  ([OKM (L = 42)], hx("8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8")),
)

#tv([PBKDF2-HMAC-SHA-256 (RFC 7914 11절)], [RFC 7914], "ch29-pwhash/src/pbkdf2_min.rs",
  ([P / S / c], [`passwd` / `salt` / 1]),
  ([DK (64B)], hx("55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783")),
)

#tv([scrypt (RFC 7914 12절 첫 벡터)], [RFC 7914], "ch29-pwhash/src/real.rs",
  ([P / S], [빈 문자열 / 빈 문자열]),
  ([N / r / p / dkLen], [16 / 1 / 1 / 64]),
  ([DK], hx("77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906")),
)

#tv([Argon2id (RFC 9106 5.3절)], [RFC 9106], "ch29-pwhash/src/real.rs",
  ([패스워드 / salt], [`01`×32 / `02`×16]),
  ([secret / AD], [`03`×8 / `04`×12]),
  ([m / t / p / 출력], [32 KiB / 3 / 4 / 32바이트, 버전 0x13]),
  ([태그], hx("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659")),
)

== 공개키: X25519와 Ed25519

#tv([X25519 단일 연산 (RFC 7748 5.2절)], [RFC 7748], "ch36-curves/src/x25519.rs",
  ([벡터 1 스칼라], hx("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4")),
  ([벡터 1 u], hx("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c")),
  ([벡터 1 출력], hx("c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552")),
  ([벡터 2 스칼라], hx("4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d")),
  ([벡터 2 u], hx("e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493")),
  ([벡터 2 출력], hx("95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957")),
)

#tv([X25519 반복 (RFC 7748 5.2절)], [RFC 7748], "ch36-curves/src/x25519.rs",
  ([시작], [$k = u = 9$, 매회 $k <- "X25519"(k, u)$, $u <- $ 이전 $k$]),
  ([1회 후 $k$], hx("422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079")),
  ([1000회 후 $k$], hx("684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51")),
)

#tv([X25519 디피–헬먼 (RFC 7748 6.1절)], [RFC 7748], "ch33-dh/src/tests.rs, ch36-curves/src/real.rs",
  ([앨리스 비밀키], hx("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a")),
  ([앨리스 공개키], hx("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")),
  ([밥 비밀키], hx("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb")),
  ([밥 공개키], hx("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f")),
  ([공유 비밀 K], hx("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742")),
)

#tv([Ed25519 (RFC 8032 7.1절 TEST 1)], [RFC 8032], "ch37-signatures/src/eddsa.rs, ch66-ecosystem/src/sig.rs",
  ([비밀키], hx("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")),
  ([공개키], hx("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")),
  ([메시지], [빈 메시지 (0바이트)]),
  ([서명], hx("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b")),
)

#tv([Ed25519 (RFC 8032 7.1절 TEST 2)], [RFC 8032], "ch37-signatures/src/eddsa.rs",
  ([비밀키], hx("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb")),
  ([공개키], hx("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c")),
  ([메시지], hx("72")),
  ([서명], hx("92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00")),
)

#tv([P-256 기준점 (SEC 2 / FIPS 186)], [SEC 2, NIST SP 800-186], "ch36-curves/src/real.rs",
  ([$G_x$], hx("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296")),
  ([점검], [$n G = cal(O)$; $G_x$ 에 $y = 1$ 을 붙인 점은 곡선 밖이므로 거부되어야 한다]),
)

== 프로토콜 키 스케줄

#tv([TLS 1.3 키 스케줄 (RFC 8448 3절, 1-RTT 핸드셰이크)], [RFC 8448], "ch41-tls13/src/tests.rs",
  ([early secret], hx("33ad0a1c607ec03b09e6cd9893680ce210adf300aa1f2660e1b22e10f170f92a")),
  ([handshake secret], hx("1dc826e93606aa6fdc0aadc12f741b01046aa6b99f691ed221a9f0ca043fbeac")),
  ([c hs traffic], hx("b3eddb126e067f35a780b3abf45e2d8f3b1a950738f52e9600746a0e27a55a21")),
  ([s hs traffic], hx("b67b7d690cc16c4e75e54213cb2d37b4e9c912bcded9105d42befd59d391ad38")),
  ([master secret], hx("18df06843d13a08bf2a449844c5f8a478001bc4d4c627984d5a41da8d0402919")),
  ([c ap traffic], hx("9e40646ce79a7f9dc05af8889bce6552875afa0b06df0087f792ebb7c17504a5")),
  ([s ap traffic], hx("a11af9f05531f856ad47116b45a950328204b4f44bfb6b3a4b4f1f3fcb631643")),
  ([exporter], hx("fe22f881176eda18eb8f44529e6792c50c9a3f89452f68d8ae311b4309d3cf50")),
)

#tv([TLS 1.3 트래픽 키 (RFC 8448 3절)], [RFC 8448], "ch41-tls13/src/tests.rs",
  ([서버 핸드셰이크 key], hx("3fce516009c21727d0f2e4e86ee403bc")),
  ([서버 핸드셰이크 iv], hx("5d313eb2671276ee13000b30")),
  ([클라이언트 앱 key], hx("17422dda596ed5d9acd890e3c63f5051")),
  ([클라이언트 앱 iv], hx("5b78923dee08579033e523d9")),
)

#tv([QUIC 초기 키 (RFC 9001 부록 A.1)], [RFC 9001], "ch44-secchan/src/quic.rs",
  ([목적지 연결 ID], hx("8394c8f03e515708")),
  ([client_initial_secret], hx("c00cf151ca5be075ed0ebfb5c80323c42d6b7db67881289af4008f1f6c357aea")),
  ([client key / iv], [#hx("1f369613dd76d5467730efcbe3b1a22d") / #hx("fa044b2f42a3fd3b46fb255c")]),
  ([client hp], hx("9f50449e04a0e810283a1e9933adedd2")),
  ([server_initial_secret], hx("3c199828fd139efd216c155ad844cc81fb82fa8d7446fa7d78be803acdda951b")),
  ([server key / iv], [#hx("cf3a5331653c364c88f0f379b6067e37") / #hx("0ac1493ca1905853b0bba03e")]),
  ([server hp], hx("c206b8d9b9f0f37644430b490eeaa314")),
)

== 테스트 벡터를 쓰는 요령

- *중간값부터 맞춘다.* AES는 키 확장의 $w_4$, ChaCha20은 쿼터라운드, DES는 첫 라운드 값처럼 작은 단위가 먼저 맞아야 전체 출력이 맞는다.
- *바이트 순서를 의심한다.* ChaCha20·X25519·Ed25519는 리틀 엔디언, SHA-2·AES·DES는 빅 엔디언 관례를 쓴다. 출력이 "거의 맞는데 뒤집혀 있다"면 대개 이 문제다.
- *두 가지 방법으로 대조한다.* 이 책의 crate들은 공식 벡터와 함께 RustCrypto 같은 검증된 구현의 출력과 수백 개 길이에서 비교한다. 블록 경계(예: SHA3-256의 135·136·137바이트) 근처 버그는 이렇게만 잡힌다.
- *거부 테스트를 넣는다.* 변조된 태그, 곡선 밖의 점, 저위수 점, 잘못된 패딩을 _거부하는지_ 확인하는 음성 테스트가 양성 테스트만큼 중요하다.

=== 벡터가 맞지 않을 때 점검표

#figure(tbl((auto, 1fr),
  ..th[증상][흔한 원인],
  [첫 블록만 맞고 이후가 틀림], [카운터 증가 위치·엔디언, CBC의 이전 블록 갱신 누락],
  [ChaCha20 출력이 통째로 다름], [블록 카운터 시작값(0과 1), 논스 배치(32비트 카운터 + 96비트 논스)],
  [AES 마지막 라운드만 틀림], [마지막 라운드에서 MixColumns를 생략하지 않음],
  [해시가 빈 입력에서만 맞음], [패딩 길이 필드의 비트/바이트 단위 혼동, 블록 경계 처리],
  [GCM 태그만 틀림], [GHASH 비트 반사 표현, 길이 블록(AAD·암호문 비트 길이) 누락],
  [HMAC이 긴 키에서만 틀림], [블록 크기보다 긴 키를 먼저 해시하지 않음 (RFC 4231 TC6)],
  [HKDF 출력 길이 오류], [$L > 255 dot "HashLen"$ 검사 누락, 카운터 바이트 1부터 시작하지 않음],
  [X25519 결과가 다름], [스칼라 클램핑 누락, $u$ 의 최상위 비트 미제거 (RFC 7748 벡터 2)],
  [Ed25519 공개키가 다름], [시드를 SHA-512로 해시한 뒤 앞 32바이트를 클램핑해야 함],
), caption: [테스트 벡터 불일치 진단표])

= 부록 C: 용어집 (한·영)

본문에 나오는 주요 용어를 가나다순으로 모았다(로마자로 시작하는 약어는 끝의 A–Z 묶음에 있다). 마지막 열은 그 용어가 처음 정의되거나 본격적으로 다뤄지는 장 번호다. 같은 개념에 여러 번역어가 쓰이는 경우 이 책이 택한 말을 표제어로 삼고, 다른 말은 뜻풀이에 적었다.

#let gloss = (
  ("가블드 회로", "garbled circuit", 54, "논리 회로를 암호화해 입력을 숨긴 채 평가하게 하는 2자 계산 기법"),
  ("가우스 휴리스틱", "Gaussian heuristic", 59, "무작위 격자의 최단 벡터 길이 추정식"),
  ("값 커밋먼트", "value commitment", 49, "값을 숨긴 채 고정해 두는 약속"),
  ("거부 샘플링", "rejection sampling", 61, "조건을 만족할 때까지 다시 뽑아 분포를 맞추는 기법"),
  ("격자", "lattice", 59, "기저 벡터의 정수 결합 전체가 이루는 이산 부분군"),
  ("격자 축소", "lattice reduction", 59, "짧고 거의 직교하는 기저를 찾는 알고리즘(LLL, BKZ)"),
  ("결정적 서명", "deterministic signature", 37, "논스를 키와 메시지에서 유도하는 서명(RFC 6979, EdDSA)"),
  ("결정적 무작위 비트 생성기", "DRBG", 69, "시드에서 의사난수를 뽑는 표준화된 생성기"),
  ("계산적 안전성", "computational security", 1, "다항 시간 공격자에 대해서만 보장되는 안전성"),
  ("고급 암호화 표준", "Advanced Encryption Standard (AES)", 18, "라인달을 표준화한 128비트 블록 암호"),
  ("곡선 밖 점 공격", "invalid-curve attack", 36, "곡선 위에 있지 않은 점을 보내 비밀 스칼라를 알아내는 공격"),
  ("공개키", "public key", 30, "누구에게나 공개하는 키 쌍의 한쪽"),
  ("공개키 기반 구조", "public key infrastructure (PKI)", 40, "인증서로 공개키와 신원을 묶는 체계"),
  ("공개키 암호", "public-key cryptography", 30, "암호화 키와 복호 키가 다른 비대칭 암호"),
  ("공통 모듈 공격", "common modulus attack", 32, "같은 RSA 모듈러스를 공유한 두 공개키로 평문을 복원하는 공격"),
  ("공통 기준", "Common Criteria", 79, "정보보호 제품 평가 국제 기준(ISO/IEC 15408)"),
  ("교대 다표식", "polyalphabetic", 8, "여러 치환표를 번갈아 쓰는 고전 암호"),
  ("구별 불가능성", "indistinguishability", 6, "두 분포를 효율적 공격자가 가려내지 못하는 성질"),
  ("구별자", "distinguisher", 6, "두 분포 중 어느 쪽에서 왔는지 맞히려는 알고리즘"),
  ("군", "group", 3, "결합법칙·항등원·역원을 갖춘 대수 구조"),
  ("그로버 알고리즘", "Grover's algorithm", 58, "정렬되지 않은 탐색을 제곱근 속도로 하는 양자 알고리즘"),
  ("기밀성", "confidentiality", 1, "허가받지 않은 사람이 내용을 알 수 없게 하는 성질"),
  ("기약다항식", "irreducible polynomial", 3, "더 낮은 차수의 곱으로 인수분해되지 않는 다항식"),
  ("기저", "basis", 59, "격자나 벡터 공간을 생성하는 일차 독립 벡터 집합"),
  ("기준점", "base point / generator", 35, "타원곡선 암호에서 미리 정한 생성원 G"),
  ("길이 확장 공격", "length-extension attack", 24, "H(k‖m)에서 H(k‖m‖패딩‖m′)을 계산하는 공격"),
  ("난수", "random number", 69, "예측할 수 없는 값"),
  ("난수 생성기", "random number generator (RNG)", 69, "난수를 만들어 내는 장치나 알고리즘"),
  ("내부 상태", "internal state", 13, "스트림 암호나 해시가 유지하는 비밀 상태"),
  ("논스", "nonce", 19, "한 키 아래에서 한 번만 쓰는 값"),
  ("논스 오용 저항", "nonce-misuse resistance", 20, "논스가 반복돼도 피해를 최소화하는 성질(SIV)"),
  ("논스 재사용", "nonce reuse", 20, "같은 키·논스 조합을 두 번 쓰는 치명적 실수"),
  ("누출 내성 암호", "leakage-resilient cryptography", 39, "부분 정보가 새어도 안전한 설계"),
  ("다변수 암호", "multivariate cryptography", 64, "유한체 위 다변수 이차식 풀이의 어려움에 기댄 암호"),
  ("다자간 계산", "multi-party computation (MPC)", 54, "입력을 숨긴 채 여럿이 함께 함수를 계산하는 기술"),
  ("다중 서명", "multi-signature", 55, "여러 서명자가 함께 만드는 하나의 서명"),
  ("다항식 커밋먼트", "polynomial commitment", 51, "다항식을 고정한 뒤 특정 점의 값만 증명하는 기법(KZG, FRI)"),
  ("단일 치환 암호", "monoalphabetic substitution", 7, "한 글자를 늘 같은 글자로 바꾸는 암호"),
  ("대칭 암호", "symmetric cipher", 1, "암호화·복호에 같은 키를 쓰는 암호"),
  ("대수 공격", "algebraic attack", 22, "암호를 연립 방정식으로 세워 푸는 공격"),
  ("더블 래칫", "Double Ratchet", 42, "시그널의 메시지별 키 갱신 알고리즘"),
  ("데이터 암호화 키", "data encryption key (DEK)", 47, "봉투 암호화에서 데이터를 직접 암호화하는 키"),
  ("도메인 분리", "domain separation", 28, "용도마다 다른 표식을 넣어 출력이 섞이지 않게 하는 기법"),
  ("동형 암호", "homomorphic encryption", 56, "암호문 상태에서 연산할 수 있는 암호"),
  ("동종사상", "isogeny", 64, "타원곡선 사이의 군 준동형 유리 사상"),
  ("동종사상 암호", "isogeny-based cryptography", 64, "동종사상 계산의 어려움에 기댄 암호(CSIDH, SQIsign)"),
  ("디지털 서명", "digital signature", 37, "비밀키로 만들고 공개키로 검증하는 인증 값"),
  ("디피–헬먼 키 교환", "Diffie–Hellman key exchange", 30, "공개 채널에서 공유 비밀을 합의하는 프로토콜"),
  ("라운드", "round", 16, "블록 암호·해시에서 반복되는 기본 변환 단위"),
  ("라운드 키", "round key", 16, "키 스케줄이 라운드마다 만들어 내는 부분 키"),
  ("라그랑주 보간", "Lagrange interpolation", 53, "점들로부터 다항식을 복원하는 공식"),
  ("라그랑주 정리", "Lagrange's theorem", 3, "부분군의 위수는 군 위수의 약수라는 정리"),
  ("랜덤 오라클", "random oracle", 6, "해시를 진짜 무작위 함수로 가정하는 이상화 모델"),
  ("랜덤 비컨", "randomness beacon", 78, "누구나 검증할 수 있는 공개 난수를 주기적으로 내는 서비스"),
  ("레이트", "rate", 25, "스펀지 구조에서 입출력에 쓰는 상태 부분"),
  ("레인보우 테이블", "rainbow table", 29, "해시 역상 탐색용 시간-메모리 절충 표"),
  ("로그잼", "Logjam", 33, "512비트 수출용 DH로 강등시키는 TLS 공격(2015)"),
  ("리플레이 공격", "replay attack", 41, "가로챈 메시지를 그대로 다시 보내는 공격"),
  ("링 LWE", "Ring-LWE", 59, "다항식 환 위의 LWE 문제"),
  ("마스터 키", "master key", 70, "다른 키들을 유도·보호하는 최상위 키"),
  ("머클 트리", "Merkle tree", 23, "잎의 해시를 쌍으로 묶어 올린 해시 트리"),
  ("머클–담고르 구조", "Merkle–Damgård construction", 23, "압축 함수를 반복해 해시를 만드는 구조"),
  ("메시지 인증 코드", "message authentication code (MAC)", 27, "대칭 키로 무결성과 출처를 보장하는 태그"),
  ("모듈 LWE", "Module-LWE", 59, "작은 차원 모듈 위의 LWE. ML-KEM·ML-DSA의 기반"),
  ("모듈러 산술", "modular arithmetic", 2, "나머지로 계산하는 산술"),
  ("모듈러 역원", "modular inverse", 2, "곱해서 1이 되는 법 n의 원소"),
  ("모듈러스", "modulus", 2, "나머지 연산의 법"),
  ("몽고메리 곱셈", "Montgomery multiplication", 2, "나눗셈 없이 모듈러 곱을 하는 기법"),
  ("몽고메리 래더", "Montgomery ladder", 36, "비트마다 같은 연산을 하는 상수 시간 스칼라 곱"),
  ("무결성", "integrity", 1, "데이터가 변조되지 않았음을 보장하는 성질"),
  ("무시 가능 함수", "negligible function", 6, "모든 다항식의 역수보다 빨리 0으로 가는 함수"),
  ("무작위성 추출기", "randomness extractor", 28, "치우친 원천에서 균등한 비트를 뽑는 함수"),
  ("밀러–라빈 검사", "Miller–Rabin test", 2, "확률적 소수 판정법"),
  ("바이어슈트라스 형", "Weierstrass form", 35, "y² = x³ + ax + b 꼴의 타원곡선 방정식"),
  ("바일 페어링", "Weil pairing", 38, "타원곡선 위의 쌍선형 사상의 하나"),
  ("반복 제곱", "square-and-multiply", 2, "지수 비트를 훑으며 거듭제곱하는 알고리즘"),
  ("배타적 논리합", "exclusive OR (XOR)", 1, "비트가 다를 때 1이 되는 연산"),
  ("백도어", "backdoor", 69, "설계자만 아는 비밀 우회로(Dual_EC_DRBG)"),
  ("벡터 커밋먼트", "vector commitment", 74, "벡터를 고정하고 특정 위치만 열어 보이는 커밋먼트"),
  ("변조 감지", "tamper evidence", 70, "물리적 개봉 흔적을 남기는 성질"),
  ("보안 매개변수", "security parameter", 6, "안전성의 정도를 정하는 값 λ"),
  ("보안 수준", "security level", 1, "공격에 필요한 연산량의 log₂(비트 단위)"),
  ("복호", "decryption", 1, "암호문을 평문으로 되돌리는 일"),
  ("봉투 암호화", "envelope encryption", 47, "데이터 키를 키 암호화 키로 다시 감싸는 방식"),
  ("부분군", "subgroup", 3, "군의 부분집합이면서 그 자체로 군인 것"),
  ("부분군 위수", "subgroup order", 33, "부분군 원소의 개수"),
  ("부인 방지", "non-repudiation", 1, "서명자가 나중에 서명을 부인할 수 없게 하는 성질"),
  ("부채널", "side channel", 39, "시간·전력·전자파 같은 의도치 않은 정보 누출 경로"),
  ("CKKS", "Cheon–Kim–Kim–Song scheme", 56, "복소수·실수 벡터를 근사 산술로 계산하는 RLWE 동형 암호(자세히는 56A장)"),
  ("TFHE", "Torus FHE", 56, "토러스 위 LWE로 비트·작은 정수를 암호화하고 빠른 부트스트래핑을 하는 동형 암호(자세히는 56B장)"),
  ("BFV·BGV", "Brakerski/Fan–Vercauteren, Brakerski–Gentry–Vaikuntanathan", 56, "정수 평문을 정확히 계산하는 RLWE 동형 암호"),
  ("재스케일링", "rescaling", 56, "CKKS에서 곱셈 뒤 척도를 소수 하나로 나눠 되돌리고 레벨 하나를 쓰는 연산(56A장)"),
  ("모듈러스 사슬", "modulus chain", "56A", "CKKS·BGV에서 레벨마다 하나씩 떼어 내는 소수들의 곱 Q_L > … > Q_0"),
  ("레벨", "level", 56, "레벨 동형 암호에서 남은 곱셈 깊이. 재스케일·법 전환마다 하나씩 줄어든다"),
  ("정준 임베딩", "canonical embedding", "56A", "다항식을 원분 다항식 근에서의 값 벡터로 보는 사상. CKKS 인코딩의 기초"),
  ("슬롯 회전", "slot rotation", 56, "갈루아 자기동형 X → X^5^k 로 암호화된 슬롯을 순환 이동하는 연산(56A장)"),
  ("갈루아 자기동형", "Galois automorphism", 56, "X → X^k (k 홀수) 꼴의 환 자기동형. 회전과 켤레를 만든다"),
  ("키 스위칭", "key switching", "56A", "한 비밀키의 암호문을 다른 비밀키의 암호문으로 바꾸는 연산. 재선형화·회전의 핵심"),
  ("재선형화", "relinearization", 56, "곱셈으로 늘어난 암호문 성분을 원래 크기로 줄이는 키 스위칭"),
  ("RNS 표현", "residue number system", 2, "큰 법을 작은 소수들의 나머지로 쪼개 표현(중국인의 나머지 정리). RNS-CKKS는 56A장"),
  ("GLWE·GGSW", "general LWE / general GSW", 56, "다항식 LWE 암호문(누산기)과 작은 정수를 가젯 행렬로 암호화한 암호문(부트스트래핑 키). 56B장"),
  ("가젯 분해", "gadget decomposition", "56A", "큰 계수를 작은 자릿수로 쪼개 곱셈 잡음 증가를 억제하는 기법"),
  ("외부곱", "external product", 56, "GGSW × GLWE 곱. 잡음이 더해지기만 하는 TFHE의 기본 연산(56B장)"),
  ("CMux", "controlled multiplexer", 56, "암호화된 비트로 두 암호문 중 하나를 고르는 외부곱 기반 게이트"),
  ("프로그래머블 부트스트래핑", "programmable bootstrapping (PBS)", 56, "TFHE에서 잡음 초기화와 동시에 룩업 테이블 함수를 계산하는 부트스트래핑(56B장)"),
  ("블라인드 회전", "blind rotation", 56, "암호화된 위상만큼 테스트 다항식을 회전하는 PBS의 핵심 단계(CMux n번, 56B장)"),
  ("테스트 다항식", "test polynomial", 56, "PBS에서 룩업 테이블 값을 계수에 구워 넣은 다항식"),
  ("표본 추출", "sample extraction", "56B", "GLWE 암호문의 한 계수를 LWE 암호문으로 꺼내는 연산"),
  ("IND-CPA^D", "IND-CPA with decryption oracle", 56, "공격자가 정직한 연산 결과의 복호 값도 보는 동형 암호 안전성 정의. CKKS 키 복구 공격의 기준(56C장)"),
  ("잡음 홍수", "noise flooding / smudging", "56C", "복호 결과 공개 전 큰 잡음을 더해 위상 속 비밀 정보를 가리는 대책"),
  ("희소 비밀", "sparse secret", "56A", "0이 아닌 계수가 적은 비밀키. 부트스트래핑을 빠르게 하지만 하이브리드 공격에 약하다(56C장)"),
  ("순환 보안", "circular security", 56, "자기 비밀키를 자기 공개키로 암호화해도 안전하다는 가정. 부트스트래핑 키의 근거(56C장)"),
  ("회로 프라이버시", "circuit privacy", 56, "결과 암호문이 계산한 회로에 대해 아무것도 드러내지 않는 성질"),
  ("lattice-estimator", "lattice estimator", "56C", "LWE 매개변수에 대한 격자 공격 비용을 추정하는 공개 도구"),
  ("부트스트래핑", "bootstrapping", 56, "암호문 상태로 복호 회로를 평가해 잡음을 줄이고(CKKS는 레벨을 되살리고) 연산 횟수를 늘리는 절차. CKKS는 56A장, TFHE는 56B장"),
  ("부호 기반 암호", "code-based cryptography", 63, "오류 정정 부호 복호의 어려움에 기댄 암호"),
  ("분산 키 생성", "distributed key generation (DKG)", 55, "누구도 전체 키를 모르게 키를 함께 만드는 프로토콜"),
  ("블라이헨바허 공격", "Bleichenbacher's attack", 32, "PKCS#1 v1.5 패딩 오라클로 RSA 평문을 복원하는 공격"),
  ("블록 암호", "block cipher", 16, "고정 길이 블록을 키에 따라 치환하는 암호"),
  ("비밀 분산", "secret sharing", 53, "비밀을 조각으로 나눠 일정 수 이상 모여야 복원되게 하는 기법"),
  ("비밀키", "secret key / private key", 1, "소유자만 아는 키"),
  ("비트 보안", "bits of security", 1, "최선의 공격 비용을 2의 지수로 나타낸 값"),
  ("빈도 분석", "frequency analysis", 7, "글자 출현 빈도로 치환 암호를 푸는 기법"),
  ("사영 좌표", "projective coordinates", 35, "역원 계산을 피하려고 점을 (X:Y:Z)로 나타내는 방식"),
  ("사이드채널 공격", "side-channel attack", 39, "부채널 정보를 이용하는 구현 공격"),
  ("상관 공격", "correlation attack", 13, "출력과 내부 LFSR의 상관관계를 이용하는 공격"),
  ("상수 시간", "constant time", 67, "비밀 값에 따라 실행 시간·메모리 접근이 바뀌지 않는 성질"),
  ("상호작용 증명", "interactive proof", 49, "증명자와 검증자가 메시지를 주고받는 증명"),
  ("생성원", "generator", 3, "거듭제곱으로 군 전체를 만들어 내는 원소"),
  ("생일 공격", "birthday attack", 5, "약 2^(n/2)번 시도로 충돌을 찾는 공격"),
  ("생일 한계", "birthday bound", 5, "충돌이 의미 있게 나타나기 시작하는 지점"),
  ("서명", "signature", 37, "디지털 서명의 줄임말"),
  ("선택 암호문 공격", "chosen-ciphertext attack (CCA)", 6, "공격자가 복호 질의를 할 수 있는 공격 모델"),
  ("선택 평문 공격", "chosen-plaintext attack (CPA)", 6, "공격자가 암호화 질의를 할 수 있는 공격 모델"),
  ("선형 분석", "linear cryptanalysis", 22, "평문·암호문·키 비트의 선형 근사를 이용하는 분석"),
  ("선형 되먹임 시프트 레지스터", "linear feedback shift register (LFSR)", 13, "선형 되먹임으로 비트열을 만드는 레지스터"),
  ("세션 키", "session key", 41, "한 연결에서만 쓰는 대칭 키"),
  ("소부분군 공격", "small-subgroup attack", 33, "작은 위수의 원소를 보내 비밀 지수를 조금씩 알아내는 공격"),
  ("소인수분해", "integer factorization", 31, "합성수를 소수의 곱으로 나누는 문제"),
  ("소수", "prime number", 2, "1과 자신 외 약수가 없는 1보다 큰 자연수"),
  ("소수 판정", "primality test", 2, "수가 소수인지 판별하는 알고리즘"),
  ("솔트", "salt", 29, "같은 패스워드가 같은 해시가 되지 않게 섞는 무작위 값"),
  ("쇼어 알고리즘", "Shor's algorithm", 58, "인수분해·이산로그를 다항 시간에 푸는 양자 알고리즘"),
  ("수 체 체", "number field sieve (NFS)", 32, "큰 수 인수분해의 가장 빠른 고전 알고리즘"),
  ("순방향 안전성", "forward secrecy", 30, "장기 키가 유출돼도 과거 세션이 안전한 성질"),
  ("순환군", "cyclic group", 3, "원소 하나로 생성되는 군"),
  ("행 이동", "ShiftRows", 18, "AES 상태의 행을 순환 이동하는 단계"),
  ("슈노르 서명", "Schnorr signature", 37, "이산로그 기반의 간결한 서명"),
  ("스칼라 곱", "scalar multiplication", 35, "타원곡선 점을 정수 배 하는 연산"),
  ("스테가노그래피", "steganography", 1, "메시지의 존재 자체를 숨기는 기술"),
  ("스트림 암호", "stream cipher", 13, "키스트림을 평문과 XOR하는 암호"),
  ("스펀지 구조", "sponge construction", 25, "흡수·압착 두 단계로 동작하는 해시 구조"),
  ("시그마 프로토콜", "Sigma protocol", 49, "커밋–도전–응답 3단계 영지식 증명"),
  ("시드", "seed", 69, "의사난수 생성기의 초기 입력"),
  ("신뢰 실행 환경", "trusted execution environment (TEE)", 71, "주 운영체제와 격리된 보호 실행 영역"),
  ("신뢰 설정", "trusted setup", 50, "SNARK 공개 매개변수를 만드는 일회성 의식"),
  ("신원 기반 암호", "identity-based encryption (IBE)", 57, "이메일 같은 신원을 공개키로 쓰는 암호"),
  ("실행 추적", "execution trace", 52, "STARK에서 계산 과정을 표로 적은 것"),
  ("쌍선형 사상", "bilinear map", 38, "e(aP, bQ) = e(P, Q)^{ab} 를 만족하는 사상"),
  ("쌍인수", "cofactor", 36, "곡선 위수를 큰 소수 위수로 나눈 몫"),
  ("아기걸음-거인걸음", "baby-step giant-step", 34, "O(√n) 시간·공간의 이산로그 알고리즘"),
  ("아핀 암호", "affine cipher", 7, "ax + b mod 26 꼴의 치환 암호"),
  ("안전 소수", "safe prime", 33, "p = 2q + 1 꼴(q도 소수)의 소수"),
  ("암시적 거부", "implicit rejection", 60, "복호 실패 시 오류 대신 의사난수 키를 내는 기법"),
  ("암호", "cipher", 1, "암호화·복호 알고리즘의 쌍"),
  ("암호 민첩성", "crypto agility", 65, "알고리즘을 쉽게 교체할 수 있게 설계하는 성질"),
  ("암호 분석", "cryptanalysis", 1, "암호를 깨거나 강도를 평가하는 학문"),
  ("암호 스위트", "cipher suite", 41, "프로토콜에서 함께 쓰는 알고리즘 묶음"),
  ("암호 인벤토리", "cryptographic inventory", 65, "조직이 쓰는 암호 자산의 목록"),
  ("암호문", "ciphertext", 1, "암호화된 메시지"),
  ("암호학", "cryptography", 1, "정보를 보호하는 수학적 기법의 학문"),
  ("암호화", "encryption", 1, "평문을 키로 암호문으로 바꾸는 일"),
  ("압축 함수", "compression function", 23, "고정 길이 입력을 더 짧게 줄이는 해시의 핵심"),
  ("앨리스와 밥", "Alice and Bob", 1, "암호 프로토콜의 관례적 등장인물"),
  ("양자 내성 암호", "post-quantum cryptography (PQC)", 58, "양자 컴퓨터로도 깨기 어려운 고전 암호"),
  ("양자 키 분배", "quantum key distribution (QKD)", 75, "양자 상태로 키를 나누는 물리적 기법"),
  ("에드워즈 곡선", "Edwards curve", 36, "완전 덧셈 공식을 가진 타원곡선 형태"),
  ("에니그마", "Enigma", 10, "제2차 세계대전 독일의 회전자 암호기"),
  ("엔트로피", "entropy", 5, "불확실성의 정보량 척도"),
  ("역상 저항", "preimage resistance", 23, "출력에서 입력을 찾기 어려운 성질"),
  ("연관 키 공격", "related-key attack", 22, "관계가 알려진 여러 키로 암호화를 관찰하는 공격"),
  ("영지식 증명", "zero-knowledge proof", 49, "명제가 참이라는 것 외에 아무것도 드러내지 않는 증명"),
  ("오류 주입 공격", "fault injection attack", 39, "전압·레이저로 계산 오류를 일으켜 비밀을 얻는 공격"),
  ("오일러 정리", "Euler's theorem", 2, "a^φ(n) ≡ 1 (mod n)"),
  ("오일러 피 함수", "Euler's totient function", 2, "n 이하에서 n과 서로소인 수의 개수"),
  ("완전 비밀성", "perfect secrecy", 12, "암호문이 평문에 대한 정보를 전혀 주지 않는 성질"),
  ("완전 순방향 안전성", "perfect forward secrecy (PFS)", 41, "순방향 안전성의 다른 이름"),
  ("운용 모드", "mode of operation", 19, "블록 암호로 긴 메시지를 처리하는 방법"),
  ("원격 증명", "remote attestation", 71, "기기의 상태를 원격 검증자에게 증명하는 절차"),
  ("원시원", "primitive element", 4, "유한체 곱셈군의 생성원"),
  ("위수", "order", 3, "군 원소 개수 또는 원소가 항등원으로 돌아오는 최소 지수"),
  ("위협 모델", "threat model", 1, "공격자의 능력과 목표에 대한 가정"),
  ("유니버설 해시", "universal hash", 27, "충돌 확률이 작게 보장되는 키 있는 해시 족"),
  ("유일 해독 거리", "unicity distance", 12, "키를 유일하게 정하는 데 필요한 최소 암호문 길이"),
  ("유한체", "finite field", 4, "원소가 유한 개인 체"),
  ("의사난수 생성기", "pseudorandom generator (PRG)", 6, "짧은 시드를 긴 의사난수로 늘리는 함수"),
  ("의사난수 순열", "pseudorandom permutation (PRP)", 16, "무작위 순열과 구별되지 않는 키 있는 순열"),
  ("의사난수 함수", "pseudorandom function (PRF)", 6, "무작위 함수와 구별되지 않는 키 있는 함수"),
  ("이데알", "ideal", 3, "곱셈에 대해 닫힌 환의 부분군"),
  ("이산로그 문제", "discrete logarithm problem (DLP)", 33, "g^x = h에서 x를 찾는 문제"),
  ("이산 푸리에 변환", "discrete Fourier transform", 4, "다항식 곱셈을 빠르게 하는 평가 변환"),
  ("이차잉여", "quadratic residue", 2, "법 p에서 제곱수인 원소"),
  ("익명 자격증명", "anonymous credential", 76, "신원 노출 없이 속성만 증명하는 자격증명"),
  ("인증", "authentication", 1, "상대나 메시지 출처가 진짜임을 확인하는 일"),
  ("인증 암호", "authenticated encryption (AE)", 20, "기밀성과 무결성을 함께 주는 암호"),
  ("인증 경로", "authentication path", 62, "머클 트리에서 잎과 루트를 잇는 형제 해시들"),
  ("인증 기관", "certificate authority (CA)", 40, "인증서를 발급하는 신뢰 기관"),
  ("인증서", "certificate", 40, "공개키와 신원을 묶어 서명한 문서(X.509)"),
  ("인증서 투명성", "Certificate Transparency (CT)", 40, "발급된 인증서를 공개 로그에 기록하는 체계"),
  ("인증서 폐지", "certificate revocation", 40, "만료 전 인증서를 무효로 하는 절차(CRL, OCSP)"),
  ("일방향 함수", "one-way function", 6, "계산은 쉽고 역산은 어려운 함수"),
  ("일치지수", "index of coincidence", 8, "무작위로 뽑은 두 글자가 같을 확률"),
  ("일회용 서명", "one-time signature", 62, "한 번만 안전하게 쓸 수 있는 서명(램포트, WOTS)"),
  ("일회용 패드", "one-time pad", 1, "평문 길이의 무작위 키를 한 번만 쓰는 암호"),
  ("임계 서명", "threshold signature", 55, "n명 중 t명 이상이 협력해야 만들 수 있는 서명"),
  ("임계 암호", "threshold cryptography", 55, "비밀키를 나눠 갖고 협력해 연산하는 암호"),
  ("임베딩 차수", "embedding degree", 38, "페어링 값이 놓이는 확대체의 차수"),
  ("자코비안 좌표", "Jacobian coordinates", 35, "(X/Z², Y/Z³) 로 나타내는 사영 좌표"),
  ("잡음", "noise / error", 56, "LWE·동형 암호에서 섞는 작은 오차"),
  ("재암호화 검사", "re-encryption check", 60, "FO 변환에서 복호 결과를 다시 암호화해 비교하는 단계"),
  ("저장 데이터 암호화", "encryption at rest", 47, "디스크·DB에 저장된 데이터를 암호화하는 것"),
  ("적분 공격", "integral attack", 22, "여러 평문 합의 성질을 추적하는 분석(스퀘어 공격)"),
  ("전송 계층 보안", "Transport Layer Security (TLS)", 41, "인터넷 통신 보안 프로토콜"),
  ("전수 조사", "brute force / exhaustive search", 1, "모든 키를 차례로 시도하는 공격"),
  ("전치 암호", "transposition cipher", 9, "글자의 순서를 바꾸는 암호"),
  ("정규 부분군", "normal subgroup", 3, "켤레에 대해 닫힌 부분군"),
  ("정보이론적 안전성", "information-theoretic security", 12, "계산 능력과 무관하게 성립하는 안전성"),
  ("제로화", "zeroization", 68, "사용 끝난 비밀을 메모리에서 지우는 일"),
  ("중간 일치 공격", "meet-in-the-middle attack", 17, "양쪽에서 계산해 가운데서 맞추는 공격"),
  ("중국인의 나머지 정리", "Chinese remainder theorem (CRT)", 2, "서로소인 법들의 연립 합동식 해의 존재·유일성"),
  ("증명 가능 안전성", "provable security", 6, "어려운 문제로의 리덕션으로 안전성을 보이는 방법론"),
  ("증명자", "prover", 49, "명제를 증명하는 쪽"),
  ("지수 계산법", "index calculus", 34, "인수 기저를 이용한 이산로그 알고리즘"),
  ("지식 증명", "proof of knowledge", 49, "증인을 실제로 안다는 것까지 보이는 증명"),
  ("집계 서명", "aggregate signature", 38, "여러 서명을 하나로 합친 서명(BLS)"),
  ("차분 분석", "differential cryptanalysis", 22, "입력 차이가 출력 차이로 전파되는 확률을 이용하는 분석"),
  ("차분 프라이버시", "differential privacy", 76, "한 사람의 데이터 유무가 결과를 거의 바꾸지 않게 하는 보장"),
  ("체", "field", 3, "0이 아닌 원소가 모두 역원을 갖는 가환환"),
  ("체인 검증", "chain validation", 40, "말단 인증서부터 루트까지 서명을 따라 검증하는 일"),
  ("초특이 곡선", "supersingular curve", 64, "특별한 자기준동형환을 가진 타원곡선"),
  ("최단 벡터 문제", "shortest vector problem (SVP)", 59, "격자에서 가장 짧은 0이 아닌 벡터를 찾는 문제"),
  ("최근접 벡터 문제", "closest vector problem (CVP)", 59, "주어진 점에 가장 가까운 격자점을 찾는 문제"),
  ("추출-확장", "extract-then-expand", 28, "HKDF의 두 단계 설계"),
  ("충돌", "collision", 23, "서로 다른 입력의 같은 출력"),
  ("충돌 저항", "collision resistance", 23, "충돌을 찾기 어려운 성질"),
  ("치환 암호", "substitution cipher", 7, "글자를 다른 글자로 바꾸는 암호"),
  ("치환–순열 네트워크", "substitution–permutation network (SPN)", 16, "S-박스와 선형 층을 번갈아 쓰는 블록 암호 구조"),
  ("카시스키 검사", "Kasiski examination", 8, "반복 문자열 간격으로 비즈네르 키 길이를 찾는 법"),
  ("캐시 타이밍 공격", "cache-timing attack", 39, "캐시 적중 여부로 비밀을 추정하는 공격"),
  ("커밋먼트", "commitment", 49, "값을 숨기고(은닉) 바꿀 수 없게(구속) 고정하는 기법"),
  ("커크호프스 원리", "Kerckhoffs's principle", 1, "알고리즘이 공개돼도 키만 비밀이면 안전해야 한다는 원리"),
  ("케착-f 순열", "Keccak-f", 25, "SHA-3의 1600비트 순열"),
  ("콜로서스", "Colossus", 11, "로렌츠 암호 해독용 전자식 계산기"),
  ("키", "key", 1, "암호 연산을 매개변수화하는 비밀 값"),
  ("키 교환", "key exchange", 30, "두 당사자가 공유 키를 합의하는 절차"),
  ("키 관리", "key management", 70, "키의 생성·저장·배포·순환·폐기 전 과정"),
  ("키 관리 서비스", "key management service (KMS)", 70, "클라우드에서 키를 보관·사용하게 하는 서비스"),
  ("키 순환", "key rotation", 70, "키를 주기적으로 새 키로 바꾸는 일"),
  ("키 스케줄", "key schedule", 16, "마스터 키에서 라운드 키를 만드는 절차"),
  ("키 암호화 키", "key encryption key (KEK)", 47, "다른 키를 감싸는 키"),
  ("키 유도 함수", "key derivation function (KDF)", 28, "비밀에서 여러 키를 뽑아내는 함수"),
  ("키 캡슐화 메커니즘", "key encapsulation mechanism (KEM)", 60, "공개키로 무작위 공유 키를 감싸 보내는 기법"),
  ("키 분리", "key separation", 28, "용도마다 다른 키를 쓰는 원칙"),
  ("키스트림", "keystream", 13, "스트림 암호가 평문과 XOR하는 의사난수열"),
  ("타원곡선", "elliptic curve", 35, "y² = x³ + ax + b 로 정의되는 곡선과 그 점들의 군"),
  ("타원곡선 이산로그 문제", "ECDLP", 35, "Q = kP 에서 k를 찾는 문제"),
  ("타이밍 공격", "timing attack", 39, "실행 시간 차이로 비밀을 추정하는 공격"),
  ("타임락 퍼즐", "time-lock puzzle", 78, "정해진 순차 계산 시간이 지나야 풀리는 퍼즐"),
  ("태그", "tag", 27, "MAC 또는 AEAD가 출력하는 인증 값"),
  ("테스트 벡터", "test vector", 72, "구현 검증용 표준 입력·출력 쌍"),
  ("통계적 거리", "statistical distance", 5, "두 분포의 차이를 재는 척도"),
  ("투명성 로그", "transparency log", 78, "추가만 가능한 공개 검증 로그"),
  ("트랩도어 함수", "trapdoor function", 30, "비밀 정보가 있으면 역산이 쉬운 일방향 함수"),
  ("트리 해싱", "tree hashing", 26, "입력을 나눠 트리 모양으로 병렬 해싱하는 방식"),
  ("특이 곡선", "singular curve", 35, "판별식이 0인, 암호에 쓸 수 없는 곡선"),
  ("파생 키", "derived key", 28, "KDF로 유도된 키"),
  ("판별식", "discriminant", 35, "곡선의 비특이성을 판정하는 값"),
  ("패딩", "padding", 19, "블록 길이에 맞추려고 덧붙이는 바이트"),
  ("패딩 오라클 공격", "padding oracle attack", 19, "패딩 오류 여부로 평문을 복원하는 공격"),
  ("패스워드 해싱", "password hashing", 29, "느리고 메모리를 많이 쓰게 만든 패스워드 저장용 해시"),
  ("패스키", "passkey", 48, "공개키 기반의 비밀번호 대체 자격증명(WebAuthn)"),
  ("페르마 소정리", "Fermat's little theorem", 2, "a^(p−1) ≡ 1 (mod p)"),
  ("페어링", "pairing", 38, "두 군의 원소를 제3의 군으로 보내는 쌍선형 사상"),
  ("페이스텔 구조", "Feistel network", 16, "블록을 반으로 나눠 라운드 함수를 번갈아 적용하는 구조"),
  ("평문", "plaintext", 1, "암호화 전의 원래 메시지"),
  ("폐기", "deprecation", 79, "표준에서 사용을 단계적으로 중단하는 것"),
  ("폴라드 로", "Pollard's rho", 34, "무작위 걸음의 순환을 이용한 이산로그·인수분해 알고리즘"),
  ("폴리그–헬먼 알고리즘", "Pohlig–Hellman algorithm", 34, "군 위수의 소인수별로 이산로그를 푸는 방법"),
  ("표수", "characteristic", 4, "1을 몇 번 더해야 0이 되는지 나타내는 체의 성질"),
  ("프로베니우스 사상", "Frobenius map", 4, "x ↦ x^p 체 자기동형"),
  ("프라이버시 보존 머신러닝", "privacy-preserving machine learning", 77, "데이터를 노출하지 않고 학습·추론하는 기술"),
  ("플러그보드", "plugboard (Steckerbrett)", 10, "에니그마의 글자 쌍 교환 장치"),
  ("피아트–샤미르 변환", "Fiat–Shamir transform", 49, "도전을 해시로 바꿔 비상호작용 증명을 만드는 기법"),
  ("하드웨어 보안 모듈", "hardware security module (HSM)", 70, "키를 안전하게 보관·연산하는 전용 장치"),
  ("하이브리드 암호", "hybrid encryption", 30, "공개키로 대칭 키를 보내고 대칭 키로 데이터를 암호화하는 방식"),
  ("하이브리드 키 교환", "hybrid key exchange", 65, "고전 키 교환과 PQ KEM을 함께 쓰는 방식"),
  ("핸드셰이크", "handshake", 41, "연결 초기에 키와 매개변수를 합의하는 단계"),
  ("해시 기반 서명", "hash-based signature", 62, "해시 함수의 안전성에만 기댄 서명(XMSS, LMS, SLH-DSA)"),
  ("해시 함수", "hash function", 23, "임의 길이 입력을 고정 길이 지문으로 줄이는 함수"),
  ("혼돈", "confusion", 12, "키와 암호문의 관계를 복잡하게 만드는 성질"),
  ("확산", "diffusion", 12, "평문 한 비트의 영향이 암호문 전체로 퍼지는 성질"),
  ("확장 유클리드 호제법", "extended Euclidean algorithm", 2, "gcd와 베주 계수를 함께 구하는 알고리즘"),
  ("확장 출력 함수", "extendable-output function (XOF)", 25, "원하는 길이만큼 출력하는 해시(SHAKE)"),
  ("환", "ring", 3, "덧셈과 곱셈이 정의된 대수 구조"),
  ("회전자", "rotor", 10, "전기 배선으로 글자를 치환하며 회전하는 원판"),
  ("휘트닝", "whitening", 16, "첫·마지막 라운드 전후에 키를 XOR하는 기법"),
  ("힐 암호", "Hill cipher", 9, "행렬 곱으로 글자 묶음을 치환하는 암호"),
  // 추가 표제어
  ("검증 가능 비밀 분산", "verifiable secret sharing (VSS)", 53, "조각이 올바른지 검증할 수 있는 비밀 분산"),
  ("검증 가능 지연 함수", "verifiable delay function (VDF)", 78, "계산에 정해진 순차 시간이 들고 결과는 빨리 검증되는 함수"),
  ("검증자", "verifier", 49, "증명이나 서명을 확인하는 쪽"),
  ("검색 가능 암호", "searchable encryption", 47, "암호문을 복호하지 않고 검색하는 기술"),
  ("경량 암호", "lightweight cryptography", 21, "제약된 기기를 위한 작은 암호(Ascon)"),
  ("고전 암호", "classical cipher", 7, "컴퓨터 이전의 손·기계 암호"),
  ("공유 비밀", "shared secret", 30, "키 교환으로 양쪽이 얻은 같은 비밀 값"),
  ("구속성", "binding", 49, "커밋먼트를 다른 값으로 열 수 없는 성질"),
  ("은닉성", "hiding", 49, "커밋먼트에서 값을 알아낼 수 없는 성질"),
  ("균등 분포", "uniform distribution", 5, "모든 값이 같은 확률을 갖는 분포"),
  ("난독화", "obfuscation", 57, "프로그램 기능은 유지하고 내부를 숨기는 변환(iO)"),
  ("논스 기반 암호", "nonce-based encryption", 20, "명시적 논스를 입력으로 받는 결정적 암호화 인터페이스"),
  ("다항식 환", "polynomial ring", 3, "계수가 환의 원소인 다항식 전체"),
  ("메모리 하드 함수", "memory-hard function", 29, "계산에 많은 메모리가 필요한 함수(scrypt, Argon2)"),
  ("멱등원", "idempotent", 3, "제곱해도 자신인 원소"),
  ("무작위 자기 환원", "random self-reducibility", 6, "임의 사례를 무작위 사례로 바꿔 푸는 성질"),
  ("반복 해시", "iterated hash", 23, "압축 함수를 반복 적용하는 해시"),
  ("변형 가능성", "malleability", 31, "암호문을 조작해 평문을 예측 가능하게 바꿀 수 있는 성질"),
  ("보안 증명", "security proof", 6, "공격 성공이 어려운 문제 풀이로 이어짐을 보이는 논증"),
  ("부분 동형 암호", "partially homomorphic encryption", 56, "한 종류 연산만 지원하는 동형 암호(Paillier)"),
  ("분할 정복", "divide and conquer", 34, "문제를 작은 부분으로 나눠 푸는 전략"),
  ("비대화형 영지식 증명", "non-interactive zero knowledge (NIZK)", 49, "메시지 하나로 끝나는 영지식 증명"),
  ("비밀 분산 조각", "share", 53, "비밀 분산에서 각 참여자가 받는 값"),
  ("비즈네르 암호", "Vigenère cipher", 8, "키워드로 시저 이동량을 바꾸는 다표식 암호"),
  ("산술 회로", "arithmetic circuit", 50, "덧셈·곱셈 게이트로 이루어진 계산 표현"),
  ("상태 있는 서명", "stateful signature", 62, "서명마다 상태를 갱신해야 하는 서명(XMSS, LMS)"),
  ("서명 위조", "forgery", 37, "비밀키 없이 유효한 서명을 만드는 일"),
  ("라운드 상수", "round constant", 18, "라운드마다 대칭성을 깨려고 넣는 상수"),
  ("속성 기반 암호", "attribute-based encryption (ABE)", 57, "속성 정책을 만족하는 키만 복호하는 암호"),
  ("순열", "permutation", 16, "집합을 자기 자신으로 보내는 전단사 함수"),
  ("시저 암호", "Caesar cipher", 1, "글자를 일정 칸 미는 치환 암호"),
  ("실행 증명", "proof of execution", 52, "프로그램이 올바르게 실행됐다는 증명(zkVM)"),
  ("안전한 채널", "secure channel", 44, "기밀성과 무결성이 보장되는 통신로"),
  ("암호 오라클", "encryption oracle", 6, "공격자의 질의에 암호화로 답하는 가상 장치"),
  ("압착", "squeeze", 25, "스펀지 구조에서 출력을 뽑는 단계"),
  ("흡수", "absorb", 25, "스펀지 구조에서 입력을 상태에 넣는 단계"),
  ("양자 컴퓨터", "quantum computer", 58, "큐비트 중첩·얽힘으로 계산하는 기계"),
  ("큐비트", "qubit", 58, "양자 정보의 기본 단위"),
  ("오류 정정 부호", "error-correcting code", 63, "오류를 검출·정정하도록 중복을 넣은 부호"),
  ("오용 저항 API", "misuse-resistant API", 73, "잘못 쓰기 어렵게 설계한 인터페이스"),
  ("완전 동형 암호", "fully homomorphic encryption (FHE)", 56, "임의 연산을 암호문 상태에서 할 수 있는 암호"),
  ("메시지 다이제스트", "digest", 23, "해시 출력값(메시지 다이제스트)"),
  ("이중 지불", "double spending", 74, "같은 디지털 화폐를 두 번 쓰는 공격"),
  ("일방향 해시 체인", "hash chain", 62, "해시를 반복 적용한 값의 사슬"),
  ("자기준동형", "endomorphism", 35, "군에서 자기 자신으로 가는 준동형"),
  ("작업 증명", "proof of work", 74, "계산 노력을 들였음을 보이는 증명"),
  ("반사 공격", "reflection attack", 45, "상대의 응답을 그에게 되돌려 쓰는 공격"),
  ("전자서명 알고리즘", "Digital Signature Algorithm (DSA)", 37, "미국 정부 표준 이산로그 서명"),
  ("준동형사상", "homomorphism", 3, "연산 구조를 보존하는 사상"),
  ("중간자 공격", "man-in-the-middle attack", 30, "양쪽 사이에 끼어 각각과 따로 통신하는 공격"),
  ("지문", "fingerprint", 23, "공개키나 데이터의 짧은 해시 요약"),
  ("차원", "dimension", 59, "격자 기저 벡터의 개수"),
  ("채널 바인딩", "channel binding", 45, "상위 인증을 하위 보안 채널에 묶는 기법"),
  ("천공 가능 PRF", "puncturable PRF", 57, "한 점에서만 값을 숨긴 키를 만들 수 있는 PRF"),
  ("최소 엔트로피", "min-entropy", 5, "가장 가능성 높은 값의 확률로 잰 엔트로피"),
  ("추측 공격", "guessing attack", 45, "패스워드를 차례로 추측하는 공격"),
  ("오프라인 사전 공격", "offline dictionary attack", 45, "가로챈 값으로 패스워드를 오프라인에서 대입하는 공격"),
  ("카마이클 함수", "Carmichael function", 2, "모든 가역원의 위수를 나누는 최소 지수 λ(n)"),
  ("코드 서명", "code signing", 40, "소프트웨어 배포물에 서명해 출처를 보장하는 것"),
  ("법 전환", "modulus switching", 56, "동형 암호에서 법을 줄여 잡음을 관리하는 기법"),
  ("키 노출", "key compromise", 70, "비밀키가 공격자에게 알려진 상태"),
  ("키 래핑", "key wrapping", 47, "키를 다른 키로 암호화해 보호하는 것"),
  ("키 확장", "key expansion", 18, "AES의 키 스케줄"),
  ("키 재설정", "rekeying", 41, "세션 중 새 키로 바꾸는 일"),
  ("타원곡선 디피–헬먼", "ECDH", 36, "타원곡선 위의 디피–헬먼"),
  ("토큰", "token", 48, "인증 상태를 담은 서명된 데이터(JWT)"),
  ("트리 기반 그룹 키", "TreeKEM", 46, "MLS의 트리 구조 그룹 키 합의"),
  ("평가 키", "evaluation key", 56, "동형 연산에 필요한 공개 보조 키"),
  ("평문 인식", "plaintext awareness", 31, "유효 암호문을 만들려면 평문을 알아야 한다는 성질"),
  ("프라이버시 증폭", "privacy amplification", 75, "부분 노출된 키에서 짧고 안전한 키를 뽑는 단계"),
  ("함수 암호", "functional encryption", 57, "키에 따라 평문의 함수값만 알 수 있는 암호"),
  ("해시 투 커브", "hash-to-curve", 38, "임의 문자열을 곡선 위 점으로 보내는 방법(RFC 9380)"),
  ("허위 양성", "false positive", 72, "문제가 없는데 문제로 판정하는 경우"),
  ("형식 검증", "formal verification", 72, "수학적으로 구현의 정확성을 증명하는 방법"),
  ("확률적 암호화", "probabilistic encryption", 6, "같은 평문도 매번 다른 암호문이 나오는 암호화"),
  ("키 복구 공격", "key-recovery attack", 22, "비밀키 자체를 알아내는 공격"),
  ("회로 만족 문제", "circuit satisfiability", 50, "회로를 참으로 만드는 입력이 있는지 묻는 문제"),
  ("후방 안전성", "post-compromise security", 42, "키 노출 후에도 이후 메시지 보안을 회복하는 성질"),
  ("가환군", "abelian group", 3, "교환법칙이 성립하는 군"),
  ("결합 법칙", "associativity", 3, "(ab)c = a(bc)"),
  ("공격 표면", "attack surface", 73, "공격자가 접근할 수 있는 입력·인터페이스 전체"),
  ("교차 프로토콜 공격", "cross-protocol attack", 28, "한 프로토콜의 메시지를 다른 프로토콜에 쓰는 공격"),
  ("구현 공격", "implementation attack", 39, "알고리즘이 아니라 구현의 약점을 노리는 공격"),
  ("권한 분리", "privilege separation", 70, "비밀을 다루는 부분을 최소 권한으로 떼어 내는 설계"),
  ("기밀 컴퓨팅", "confidential computing", 71, "사용 중인 데이터를 하드웨어로 보호하는 기술"),
  ("다운그레이드 공격", "downgrade attack", 41, "약한 알고리즘이나 버전으로 협상을 강제하는 공격"),
  ("독립 동일 분포", "i.i.d.", 5, "서로 독립이고 같은 분포를 따르는 확률 변수들"),
  ("디바이스 바인딩", "device binding", 48, "자격증명을 특정 기기에 묶는 것"),
  ("라운드 함수", "round function", 16, "한 라운드에서 적용하는 변환"),
  ("루트 인증서", "root certificate", 40, "신뢰 저장소에 들어 있는 자체 서명 최상위 인증서"),
  ("마스킹", "masking", 39, "비밀을 무작위 조각으로 나눠 부채널 누출을 막는 기법"),
  ("메시지 확장", "message schedule", 24, "SHA-2에서 블록을 라운드별 워드로 늘리는 단계"),
  ("무작위 순열", "random permutation", 16, "가능한 순열 중 균등하게 고른 것"),
  ("무작위 함수", "random function", 6, "가능한 함수 중 균등하게 고른 것"),
  ("믹스칼럼", "MixColumns", 18, "AES 상태의 열을 GF(2⁸) 행렬로 섞는 단계"),
  ("바이트 치환", "SubBytes", 18, "AES의 S-박스 적용 단계"),
  ("보안 칩", "secure element", 71, "변조 저항 키 보관 칩"),
  ("봄브", "Bombe", 10, "에니그마 설정 탐색용 전기기계 장치"),
  ("비버 삼중항", "Beaver triple", 54, "MPC에서 곱셈을 위한 사전 계산 삼중항"),
  ("격자 체", "sieving", 59, "격자 SVP 풀이용 체 알고리즘"),
  ("상호 정보량", "mutual information", 5, "한 변수가 다른 변수에 대해 주는 정보량"),
  ("서비스 거부", "denial of service", 44, "자원 고갈로 서비스를 마비시키는 공격"),
  ("세션 재개", "session resumption", 41, "이전 세션 비밀로 빠르게 다시 연결하는 기능(PSK)"),
  ("소거 부호", "erasure code", 52, "일부가 사라져도 복원 가능한 부호(리드–솔로몬)"),
  ("수출 통제", "export control", 79, "암호 제품의 국외 반출 규제"),
  ("슬라이드 공격", "slide attack", 22, "라운드 키 반복 구조를 이용하는 공격"),
  ("암호 모듈 검증", "cryptographic module validation", 79, "FIPS 140-3·KCMVP 같은 모듈 인증 제도"),
  ("신뢰 앵커", "trust anchor", 40, "체인 검증의 신뢰 출발점"),
  ("에니그마 회전자 위치", "ring setting / Ringstellung", 10, "회전자 배선과 글자판의 상대 위치"),
  ("오라클", "oracle", 6, "질의에 답하는 가상의 블랙박스"),
  ("완전 공식", "complete formula", 36, "예외 없이 모든 점 쌍에 성립하는 덧셈 공식"),
  ("유사 무작위성", "pseudorandomness", 6, "효율적으로 무작위와 구별되지 않는 성질"),
  ("익명성", "anonymity", 76, "행위자의 신원이 드러나지 않는 성질"),
  ("인증 키 교환", "authenticated key exchange (AKE)", 41, "상대 인증을 겸한 키 교환"),
  ("자체 서명 인증서", "self-signed certificate", 40, "자신의 키로 서명한 인증서"),
  ("단조 카운터", "monotonic counter", 71, "되돌릴 수 없는 하드웨어 카운터"),
  ("존재적 위조", "existential forgery", 37, "어떤 메시지든 하나의 유효 서명을 만드는 위조"),
  ("정적 분석", "static analysis", 72, "실행하지 않고 코드를 분석하는 기법"),
  ("주기", "period", 13, "수열이 반복되기까지의 길이"),
  ("증인", "witness", 49, "NP 명제가 참임을 보이는 비밀 정보"),
  ("지연 시간", "latency", 41, "왕복에 걸리는 시간(RTT)"),
  ("최소 다항식", "minimal polynomial", 13, "수열을 생성하는 가장 짧은 되먹임 다항식"),
  ("측정", "measurement", 71, "부팅 구성 요소의 해시를 기록하는 일(TPM PCR)"),
  ("부호화", "encoding", 1, "데이터 표현을 바꾸는 부호화(Base64 등)"),
  ("타원곡선 디지털 서명 알고리즘", "ECDSA", 37, "타원곡선 위의 DSA"),
  ("퍼징", "fuzzing", 72, "무작위 입력으로 버그를 찾는 테스트 기법"),
  ("평균 사례 난이도", "average-case hardness", 59, "무작위 사례에서도 어려운 성질"),
  ("최악 사례 난이도", "worst-case hardness", 59, "가장 어려운 사례에서의 난이도"),
  ("프라이빗 정보 검색", "private information retrieval (PIR)", 76, "무엇을 조회하는지 숨기고 데이터를 받는 기법"),
  ("프라이빗 집합 교집합", "private set intersection (PSI)", 76, "교집합 외에는 드러내지 않고 공통 원소를 찾는 기법"),
  ("키 확인", "key confirmation", 45, "상대가 같은 키를 얻었음을 확인하는 단계"),
  ("회전", "rotation", 15, "비트를 순환 이동하는 연산"),
  ("휘발성 메모리 공격", "cold boot attack", 68, "꺼진 직후 메모리에서 키를 읽는 공격"),
  ("흉내 공격", "impersonation attack", 45, "다른 사람인 척하는 공격"),
)

#let cho = ("ㄱ","ㄲ","ㄴ","ㄷ","ㄸ","ㄹ","ㅁ","ㅂ","ㅃ","ㅅ","ㅆ","ㅇ","ㅈ","ㅉ","ㅊ","ㅋ","ㅌ","ㅍ","ㅎ")
#let base-cho = ("ㄱ","ㄱ","ㄴ","ㄷ","ㄷ","ㄹ","ㅁ","ㅂ","ㅂ","ㅅ","ㅅ","ㅇ","ㅈ","ㅈ","ㅊ","ㅋ","ㅌ","ㅍ","ㅎ")
#let initial(s) = {
  let c = str.to-unicode(s.clusters().first())
  if c >= 0xAC00 and c <= 0xD7A3 { base-cho.at(int((c - 0xAC00) / 588)) } else { "기타" }
}
#let sorted-gloss = gloss.sorted(key: e => e.at(0))

#text(9pt, fill: gray.darken(30%))[표제어 #sorted-gloss.len()개]

#{
  set text(9pt)
  set par(justify: false, first-line-indent: 0pt)
  for g in ("ㄱ","ㄴ","ㄷ","ㄹ","ㅁ","ㅂ","ㅅ","ㅇ","ㅈ","ㅊ","ㅋ","ㅌ","ㅍ","ㅎ","기타") {
    let es = sorted-gloss.filter(e => initial(e.at(0)) == g)
    if es.len() > 0 {
      block(above: 1.2em, below: 0.5em, text(12pt, weight: "bold", fill: accent, if g == "기타" [A–Z] else { g }))
      table(
        columns: (30mm, 38mm, 1fr, 8mm), inset: (x: 4pt, y: 4.5pt),
        stroke: (x, y) => (bottom: 0.3pt + gray.lighten(30%)),
        align: (left, left, left, right),
        table.header(text(weight: "bold")[한글], text(weight: "bold")[영문], text(weight: "bold")[뜻], text(weight: "bold")[장]),
        ..es.map(e => (text(weight: "semibold", e.at(0)), emph(e.at(1)), e.at(3), str(e.at(2)))).flatten()
      )
    }
  }
}

= 부록 D: 알고리즘·표준 연표와 권장 매개변수

이 부록은 두 부분으로 이루어진다. 앞부분은 본문에 등장한 알고리즘·표준·사건을 연대순으로 늘어놓은 연표이고, 뒷부분은 *2026년 기준*으로 새 시스템에 무엇을 쓰고 무엇을 쓰지 말아야 하는지를 요약한 표다. 권장 사항은 NIST(SP 800-57, SP 800-131A, FIPS 203–205, IR 8547), IETF RFC, 미국 NSA의 CNSA 2.0, 그리고 주요 라이브러리의 기본값을 종합한 것이다. 규제 환경(국내 KCMVP, 금융권 규정 등)에 따라 의무 사항이 다를 수 있으므로 실제 도입 전에는 해당 기관의 최신 문서를 확인해야 한다.

== 연표

#let era(t) = table.cell(colspan: 2, fill: soft, text(weight: "bold", fill: accent, t))
#figure(tbl((18mm, 1fr),
  ..th[연도][사건],
  era[고전과 기계의 시대 (2부)],
  [기원전 5세기경], [스파르타의 스키테일(전치 암호) 사용 기록],
  [기원전 1세기], [시저 암호 (수에토니우스의 기록)],
  [9세기], [알킨디, 빈도 분석을 기록한 최초의 문헌],
  [1467], [알베르티, 암호 원판과 다표식 암호],
  [1553–1586], [벨라소와 비즈네르의 다표식 암호 (이른바 비즈네르 암호)],
  [1863], [카시스키, 비즈네르 암호의 일반 해법 출판],
  [1883], [커크호프스, 『군사 암호』에서 설계 원리 제시],
  [1917], [버냄, XOR 기반 텔레타이프 암호. 이후 모보르뉴가 일회용 패드로 발전],
  [1918], [셰르비우스, 에니그마 특허 출원],
  [1932], [리예프스키, 군용 에니그마 배선 복원],
  [1940], [튜링·웰치먼의 봄브 가동 (블레츨리 파크)],
  [1944], [콜로서스, 로렌츠 암호 해독에 투입],
  [1949], [섀넌, 「비밀 시스템의 통신 이론」 발표],
  era[현대 암호의 탄생 (3–5부)],
  [1973–1974], [IBM 루시퍼, NBS 공모를 거쳐 DES로 발전],
  [1976], [디피–헬먼, 「암호학의 새로운 방향」 — 공개키 암호의 개념],
  [1977], [DES 표준(FIPS 46). RSA 발표],
  [1979], [샤미르 비밀 분산. 라빈 암호],
  [1985], [ElGamal 암호. 코블리츠·밀러가 독립적으로 타원곡선 암호 제안. GMR 영지식 증명],
  [1990–1991], [비햄–샤미르 차분 분석 공개. PGP 공개(1991)],
  [1992–1993], [MD5(RFC 1321). 마쓰이 선형 분석],
  [1994], [쇼어 알고리즘. DSA 표준(FIPS 186)],
  [1995–1996], [SHA-1(FIPS 180-1). HMAC 발표. 그로버 알고리즘],
  [1998], [EFF Deep Crack, DES 키를 56시간 만에 찾음. 블라이헨바허 공격],
  [1999], [TLS 1.0 (RFC 2246)],
  [2001], [AES 표준(FIPS 197). 플루러–만틴–샤미르의 RC4 공격과 WEP 붕괴],
  [2002], [SHA-2 계열(FIPS 180-2)],
  era[인터넷 규모 암호와 대형 사고],
  [2004–2005], [왕샤오윈 등의 MD5 충돌, SHA-1 이론적 공격],
  [2005–2006], [Poly1305, Curve25519 발표],
  [2008], [ChaCha 발표, eSTREAM 포트폴리오에 Salsa20 선정. 데비안 OpenSSL 난수 사고 공개],
  [2009], [젠트리, 최초의 완전 동형 암호],
  [2010], [HKDF (RFC 5869). 소니 PS3 ECDSA 논스 재사용 사고 공개],
  [2011], [Ed25519 발표],
  [2012], [Keccak, SHA-3 공모 우승. BLAKE2 발표],
  [2013], [스노든 문서 공개, Dual_EC_DRBG 백도어 의혹. 시그널(TextSecure) 래칫 프로토콜],
  [2014], [하트블리드(OpenSSL). POODLE],
  [2015], [SHA-3 표준(FIPS 202). 로그잼. RC4 금지(RFC 7465). Argon2, 패스워드 해싱 공모 우승. ChaCha20-Poly1305(RFC 7539)],
  [2016], [X25519·X448(RFC 7748). NIST PQC 공모 시작. Groth16. Sweet32. TFHE 발표],
  [2017], [SHAttered — 최초의 실제 SHA-1 충돌. Ed25519/Ed448(RFC 8032). ROCA. KRACK. CKKS 근사 동형 암호 발표],
  [2018], [TLS 1.3 (RFC 8446). 스펙터·멜트다운. 동형 암호 표준(HomomorphicEncryption.org) 권장 매개변수 표],
  [2019], [PLONK 발표],
  [2020], [BLAKE3 발표. SHA-1 선택 접두사 충돌(Shambles)],
  [2021], [QUIC(RFC 9000/9001). TLS 1.0/1.1 공식 폐기(RFC 8996). Argon2(RFC 9106). 리–미치안초의 CKKS 키 복구 공격과 IND-CPA#super[D] 정의],
  era[양자 이후로의 이행 (8부)],
  [2022], [NIST, CRYSTALS-Kyber·Dilithium·Falcon·SPHINCS+ 선정. SIKE(SIDH) 고전 공격으로 붕괴. NSA CNSA 2.0 발표],
  [2023], [MLS(RFC 9420). NIST, 경량 암호로 Ascon 선정. 시그널 PQXDH 도입],
  [2024], [FIPS 203(ML-KEM)·204(ML-DSA)·205(SLH-DSA) 발표(8월). 주요 브라우저 X25519MLKEM768 하이브리드 키 교환 기본 활성화. NIST IR 8547 초안: 양자 취약 알고리즘 단계적 폐기 일정. 애플, iOS 18 Live Caller ID Lookup에 BFV 기반 PIR 배포],
  [2025], [NIST, 부호 기반 KEM HQC를 추가 표준 후보로 선정(3월). Ascon 표준(SP 800-232, 8월). KpqC 최종 선정(1월). CA/B 포럼, TLS 인증서 수명 단계적 단축 의결(SC-081, 4월). EU PQC 조정 이행 로드맵(6월)],
  [2026], [NIST IR 8547 최종판(10월). TLS 인증서 최대 200일(3월). EU AI법 제50조 적용(8월). FN-DSA(FIPS 206) 등 추가 PQ 표준화와 하이브리드 배치 확대가 진행 중],
), caption: [암호 알고리즘·표준·사건 연표])

== 보안 수준과 수명

키 길이를 고를 때는 "지금 깨지지 않는가"가 아니라 "데이터가 비밀이어야 하는 기간 동안 깨지지 않는가"를 물어야 한다. 특히 키 교환은 *지금 수집, 나중 해독*(harvest now, decrypt later) 위협 때문에 서명보다 먼저 양자 이후 방식으로 옮겨야 한다(58·65장).

#figure(tbl((auto, auto, 1fr),
  ..th[보안 강도][상태 (2026)][비고],
  [80비트 이하], [사용 금지], [RSA-1024, 160비트 ECC, 2TDEA, SHA-1 서명],
  [112비트], [기존 시스템 한정 허용], [RSA-2048, 3TDEA(이미 폐기). NIST IR 8547은 2030년 이후 폐기 예정으로 둔다],
  [128비트], [기본 권장], [AES-128, X25519, P-256, RSA-3072, ML-KEM-512(범주 1)],
  [192비트], [장기 보호], [AES-192, P-384, ML-KEM-768(범주 3)],
  [256비트], [최고 등급·정부], [AES-256, ML-KEM-1024·ML-DSA-87(범주 5), CNSA 2.0 요구],
), caption: [보안 강도별 상태])

== 권장·비권장 요약표 (2026년 기준)

범례: *권장* = 새 시스템의 기본 선택, *허용* = 조건부로 써도 됨, *레거시* = 기존 호환만, *금지* = 쓰지 않는다.

#let ok = text(fill: rgb("#1e8449"), weight: "bold")[권장]
#let fine = text(fill: rgb("#1f4e79"), weight: "bold")[허용]
#let legacy = text(fill: rgb("#9a7d0a"), weight: "bold")[레거시]
#let no = text(fill: accent2, weight: "bold")[금지]

=== 대칭 암호와 AEAD

#figure(tbl((auto, auto, 1fr),
  ..th[알고리즘][판정][권장 매개변수·조건],
  [AES-GCM], ok, [AES-128/256, 96비트 논스, 태그 128비트. 한 키당 무작위 논스 메시지 $2^32$ 개 이하],
  [ChaCha20-Poly1305], ok, [AES 하드웨어 가속이 없는 환경의 기본. 96비트 논스],
  [XChaCha20-Poly1305], ok, [192비트 무작위 논스로 논스 충돌 걱정을 덜 때],
  [AES-GCM-SIV], ok, [논스 반복 가능성이 있는 환경 (RFC 8452)],
  [Ascon-AEAD128], ok, [제약된 IoT 기기 (SP 800-232)],
  [AES-CCM], fine, [IoT·블루투스 등 기존 표준이 요구할 때],
  [AES-CBC + HMAC], fine, [암호화 후 MAC(EtM) 순서를 지킬 때만. 새 설계에는 AEAD],
  [AES-CTR (단독)], legacy, [무결성이 없으므로 반드시 MAC과 결합],
  [AES-ECB], no, [패턴이 그대로 드러난다 (19장)],
  [AES-XTS], fine, [디스크 섹터 암호화 전용 (47장)],
  [3DES], no, [64비트 블록 (Sweet32). NIST는 2023년 말로 암호화 사용 불허],
  [DES, RC4, Blowfish], no, [키 길이 부족, 편향, 64비트 블록],
  [ARIA, SEED, LEA], fine, [국내 KCMVP 요구 시. ARIA는 GCM 모드로 (79장)],
), caption: [대칭 암호 권장 표])

=== 해시·MAC·KDF

#figure(tbl((auto, auto, 1fr),
  ..th[알고리즘][판정][권장 매개변수·조건],
  [SHA-256 / SHA-384 / SHA-512], ok, [범용. 길이 확장에 주의 — 키 있는 용도는 HMAC],
  [SHA-512/256], ok, [64비트 CPU에서 빠르고 길이 확장에 강함],
  [SHA3-256/512, SHAKE128/256], ok, [다양성 확보, PQC 내부, XOF가 필요할 때],
  [BLAKE2b/s, BLAKE3], ok, [고성능 해시·MAC (표준 인증이 필요하면 SHA-2/3)],
  [SHA-1], no, [충돌 공격 실용화. NIST는 2030년까지 완전 퇴출 예정],
  [MD5], no, [충돌을 초 단위로 생성],
  [HMAC-SHA-256], ok, [키 32바이트 이상, 태그 128비트 이상, 비교는 상수 시간],
  [KMAC128/256], ok, [SHA-3 계열 MAC (SP 800-185)],
  [Poly1305], ok, [일회용 키로만. 보통 ChaCha20-Poly1305 안에서],
  [AES-CMAC], fine, [블록 암호만 있는 환경],
  [HKDF-SHA-256], ok, [추출-확장. info로 용도 분리 (28장)],
  [SP 800-108 KDF], fine, [카운터 모드 HMAC/KMAC, 규제 환경],
), caption: [해시·MAC·KDF 권장 표])

=== 패스워드 해싱

#figure(tbl((auto, auto, 1fr),
  ..th[알고리즘][판정][권장 매개변수 (OWASP 2025 지침 수준)],
  [Argon2id], ok, [m = 19 MiB·t = 2·p = 1 이상, 여유가 있으면 m = 64 MiB 이상. 솔트 16바이트],
  [scrypt], fine, [N = 2#super[17], r = 8, p = 1 수준],
  [bcrypt], legacy, [cost 10 이상. 입력 72바이트 제한에 주의],
  [PBKDF2-HMAC-SHA-256], fine, [FIPS 요구 시. 반복 600,000회 이상],
  [단순 해시 (SHA-256(pw) 등)], no, [GPU 대입 공격에 무방비],
), caption: [패스워드 해싱 권장 표])

=== 공개키: 키 교환과 암호화

#figure(tbl((auto, auto, 1fr),
  ..th[알고리즘][판정][권장 매개변수·조건],
  [X25519MLKEM768 (하이브리드)], ok, [TLS 1.3 기본 키 교환. 양자 이후 이행의 표준 경로],
  [ML-KEM-768], ok, [범용 PQ KEM (FIPS 203). 고보안·CNSA 2.0은 ML-KEM-1024],
  [X25519 / X448], fine, [고전 ECDH. 장기 기밀이 필요하면 하이브리드로],
  [ECDH P-256 / P-384], fine, [점 검증 필수. FIPS 환경],
  [RSA-OAEP], legacy, [3072비트 이상. 새 설계에는 KEM],
  [RSA PKCS\#1 v1.5 암호화], no, [블라이헨바허 계열 공격 (32장)],
  [유한체 DH], legacy, [RFC 7919 그룹 3072비트 이상, 안전 소수],
  [512·1024비트 DH, RSA-1024], no, [로그잼, 국가 수준 사전 계산],
  [HQC], fine, [격자와 다른 가정의 대안 KEM — 표준 확정 후],
  [Classic McEliece], fine, [공개키가 매우 큼(수백 KB 이상). 특수 용도],
), caption: [키 교환·공개키 암호 권장 표])

=== 디지털 서명

#figure(tbl((auto, auto, 1fr),
  ..th[알고리즘][판정][권장 매개변수·조건],
  [Ed25519], ok, [고전 서명의 기본. 검증 규칙(ZIP-215/RFC 8032 엄격성) 통일에 주의],
  [ECDSA P-256 / P-384], fine, [결정적 논스(RFC 6979) 또는 검증된 CSPRNG 필수],
  [RSA-PSS], fine, [3072비트 이상],
  [RSA PKCS\#1 v1.5 서명], legacy, [기존 인증서 체인 호환],
  [ML-DSA-65 / 87], ok, [범용 PQ 서명 (FIPS 204). 하이브리드 서명이나 복합 인증서와 함께],
  [SLH-DSA], ok, [해시만 믿는 보수적 선택. 서명이 크고 느림 — 펌웨어·루트 키],
  [LMS / XMSS], ok, [상태 관리가 가능한 펌웨어 서명 (SP 800-208, CNSA 2.0)],
  [FN-DSA (Falcon)], fine, [작은 서명이 필요할 때. 부동소수점 구현 주의, 표준 확정 후],
  [BLS12-381 BLS], fine, [집계가 필요한 블록체인 합의 등],
  [DSA, ECDSA secp256k1 (일반 용도)], legacy, [DSA는 FIPS 186-5에서 서명 생성 불허. secp256k1은 블록체인 호환용],
), caption: [디지털 서명 권장 표])

=== 프로토콜

#figure(tbl((auto, auto, 1fr),
  ..th[프로토콜][판정][권장 설정],
  [TLS 1.3], ok, [하이브리드 PQ 키 교환, AES-GCM/ChaCha20-Poly1305. 0-RTT는 멱등 요청만],
  [TLS 1.2], legacy, [ECDHE + AEAD 스위트만. RSA 키 전송·CBC 스위트 비활성화],
  [TLS 1.0/1.1, SSL 3.0], no, [RFC 8996로 폐기],
  [SSH], ok, [`mlkem768x25519-sha256` 또는 `sntrup761x25519-sha512`, Ed25519 호스트 키],
  [WireGuard], ok, [고정 Noise IK 스위트. PSK 슬롯으로 양자 대비 보강 가능],
  [IPsec/IKEv2], fine, [RFC 9370 추가 키 교환으로 PQ 하이브리드],
  [시그널 / MLS], ok, [PQXDH·하이브리드 KEM 사용 버전],
  [WebAuthn / 패스키], ok, [비밀번호 대체 인증의 기본 (48장)],
  [JWT], fine, [`alg` 고정(허용 목록), `none` 거부, EdDSA/ES256 선호],
), caption: [프로토콜 권장 표])

=== 동형 암호

동형 암호는 아직 "알고리즘 하나를 고르면 끝"인 분야가 아니다. 아래 표는 매개변수와 운용 정책의 기본선이며, 구체적 수치는 56C장의 HE 표준 표와 lattice-estimator로 다시 확인한다.

#figure(tbl((auto, auto, 1fr),
  ..th[항목][판정][권장 매개변수·조건],
  [BFV / BGV], ok, [정수 평문의 정확한 계산(PIR, 집계, 비교 전 단계). HE 표준 표의 128비트 행 이상 (56·56D장)],
  [CKKS], ok, [실수 벡터·ML 추론. 척도와 레벨 예산을 설계하고, 복호 결과를 다른 주체에 공개할 때는 잡음 홍수 필수 (56A·56C장)],
  [TFHE (PBS)], ok, [비교·분기·룩업이 많은 연산. 라이브러리 기본 매개변수(오류 확률 약 $2^(-128)$ 목표) 유지 (56B장)],
  [HE 표준(2018) 매개변수], ok, [삼진 비밀, $sigma approx 3.2$. 예: 128비트에서 $N = 2^(15)$ 이면 $log_2 q <= 881$],
  [희소 비밀키], legacy, [부트스트래핑 직전 전환 등 제한된 용도만. 하이브리드 공격 비용을 따로 추정 (56C장)],
  [CKKS 복호 결과의 원본 공개], no, [IND-CPA#super[D] 키 복구 공격 (56C장)],
  [평균 경우 잡음 추정에 맞춘 홍수 크기], no, [최악 경우 잡음 상한에 맞춰야 한다 (56C장)],
  [임계·다중 키 FHE의 부분 복호], fine, [부분 복호마다 스머징(잡음 홍수) 필수],
  [라이브러리], fine, [OpenFHE, SEAL, Lattigo, HElib, tfhe-rs, Concrete 중 스킴·언어·라이선스로 선택. 학습용 구현은 실전 금지 (56D장)],
), caption: [동형 암호 권장 표])

=== 이행 일정 요약

#figure(tbl((auto, 1fr),
  ..th[기관·문서][주요 일정 (발표 당시 기준)],
  [NSA CNSA 2.0 (2022, 2024 갱신)], [소프트웨어·펌웨어 서명과 웹·클라우드 서비스부터 PQ 우선 전환, 국가 안보 시스템 전반은 2030년대 초반까지 전환, 2035년 완료 목표],
  [NIST IR 8547 (2024 초안, 2026 최종)], [RSA·ECC 등 양자 취약 공개키 알고리즘은 2030년 이후 폐기 예정(deprecated), 2035년 이후 불허(disallowed)],
  [NIST SHA-1 퇴출 (2022 발표)], [2030년 12월 31일까지 SHA-1 사용 중단],
  [EU 조정 이행 로드맵 (2025)], [2026년 말까지 회원국 전환 착수·국가 계획, 2030년까지 고위험 시스템, 2035년까지 나머지 시스템 전환],
  [한국 (과기정통부·국정원)], [KpqC 선정(2025), 분야별 시범 전환, KCMVP PQC 도입 준비, 2035년 국가 암호 체계 전환 목표],
  [CA/B 포럼 SC-081 (2025)], [공개 TLS 인증서 최대 유효 기간 200일(2026.3) → 100일(2027.3) → 47일(2029.3)],
  [IETF], [TLS·SSH·IKEv2·HPKE·X.509에 하이브리드 및 순수 PQ 방식 표준화 진행],
), caption: [양자 이후 이행 일정])

#warning[이 부록의 표는 2026년 말 기준의 요약이다. 암호 권장 사항은 새 공격과 표준이 나올 때마다 바뀐다. 표를 그대로 복사해 정책으로 삼기보다, 출처 문서의 최신판과 사용하는 라이브러리의 보안 공지를 정기적으로 확인하는 절차를 함께 마련하라(65·70장).]

== 표준 문서 색인

본문과 이 부록에서 인용한 주요 표준 문서를 번호순으로 모았다. 문서마다 개정판이 이어지므로 실제로 참조할 때는 최신판인지 확인한다.

#figure(tbl((32mm, 1fr, 10mm),
  ..th[문서][제목·내용][장],
  table.cell(colspan: 3, fill: soft, text(weight: "bold", fill: accent)[NIST FIPS]),
  [FIPS 140-3], [암호 모듈 보안 요구 사항], [79],
  [FIPS 180-4], [보안 해시 표준 (SHA-1, SHA-2 계열)], [24],
  [FIPS 186-5], [디지털 서명 표준 (RSA, ECDSA, EdDSA)], [37],
  [FIPS 197], [AES], [18],
  [FIPS 198-1], [HMAC], [27],
  [FIPS 202], [SHA-3 표준 (SHA3, SHAKE)], [25],
  [FIPS 203], [ML-KEM (모듈 격자 기반 KEM)], [60],
  [FIPS 204], [ML-DSA (모듈 격자 기반 서명)], [61],
  [FIPS 205], [SLH-DSA (상태 없는 해시 기반 서명)], [62],
  table.cell(colspan: 3, fill: soft, text(weight: "bold", fill: accent)[NIST SP·IR]),
  [SP 800-22], [난수 생성기 통계 검정 모음], [5],
  [SP 800-38A], [블록 암호 운용 모드 (ECB, CBC, CFB, OFB, CTR)], [19],
  [SP 800-38B], [CMAC], [27],
  [SP 800-38C], [CCM], [20],
  [SP 800-38D], [GCM과 GMAC], [20],
  [SP 800-38E], [저장 장치용 XTS-AES], [47],
  [SP 800-38F], [키 래핑 (KW, KWP)], [47],
  [SP 800-56A/B/C], [이산로그·RSA 기반 키 합의와 키 유도], [33],
  [SP 800-57], [키 관리 권고 (보안 강도 표)], [70],
  [SP 800-63B], [디지털 신원 — 인증자와 패스워드], [29],
  [SP 800-90A/B/C], [DRBG, 엔트로피 원천, 난수 생성기 구성], [69],
  [SP 800-108], [의사난수 함수 기반 KDF], [28],
  [SP 800-131A], [알고리즘·키 길이 전환 일정], [79],
  [SP 800-132], [패스워드 기반 키 유도 (PBKDF2)], [29],
  [SP 800-185], [SHA-3 파생 함수 (cSHAKE, KMAC, TupleHash)], [25],
  [SP 800-186], [이산로그 기반 암호용 타원곡선 권고], [36],
  [SP 800-208], [상태 있는 해시 기반 서명 (LMS, XMSS)], [62],
  [SP 800-232], [Ascon 기반 경량 암호], [21],
  [IR 8547], [양자 이후 암호로의 전환 일정], [65],
  table.cell(colspan: 3, fill: soft, text(weight: "bold", fill: accent)[IETF RFC]),
  [RFC 1321], [MD5], [24],
  [RFC 2104], [HMAC], [27],
  [RFC 4231], [HMAC-SHA-2 테스트 벡터], [27],
  [RFC 4493], [AES-CMAC], [27],
  [RFC 5280], [X.509 인증서와 CRL 프로파일], [40],
  [RFC 5794], [ARIA 암호 알고리즘], [79],
  [RFC 5869], [HKDF], [28],
  [RFC 6238], [TOTP], [48],
  [RFC 6962 / 9162], [인증서 투명성], [40],
  [RFC 6979], [결정적 DSA·ECDSA], [37],
  [RFC 7465], [TLS에서 RC4 금지], [14],
  [RFC 7515–7519], [JOSE (JWS, JWE, JWK, JWA)와 JWT], [48],
  [RFC 7693], [BLAKE2], [26],
  [RFC 7748], [X25519, X448], [36],
  [RFC 7914], [scrypt], [29],
  [RFC 7919], [TLS용 유한체 DH 그룹], [33],
  [RFC 8017], [PKCS\#1 v2.2 (RSA-OAEP, RSA-PSS)], [31],
  [RFC 8032], [EdDSA (Ed25519, Ed448)], [37],
  [RFC 8439], [ChaCha20과 Poly1305], [15],
  [RFC 8446], [TLS 1.3], [41],
  [RFC 8448], [TLS 1.3 핸드셰이크 예제 기록], [41],
  [RFC 8452], [AES-GCM-SIV], [20],
  [RFC 8555], [ACME], [40],
  [RFC 8996], [TLS 1.0·1.1 폐기], [41],
  [RFC 9000 / 9001], [QUIC과 QUIC-TLS], [44],
  [RFC 9106], [Argon2], [29],
  [RFC 9180], [HPKE (하이브리드 공개키 암호화)], [47],
  [RFC 9370], [IKEv2 다중 키 교환], [44],
  [RFC 9380], [타원곡선 해시 투 커브], [38],
  [RFC 9420], [MLS], [46],
  [RFC 9497], [OPRF], [45],
  [RFC 9591], [FROST 임계 슈노르 서명], [55],
), caption: [주요 표준 문서 색인])
