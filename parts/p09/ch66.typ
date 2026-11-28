#import "/theme/template.typ": *

= Rust 암호 생태계

#objectives(
  [Rust로 암호를 구현·사용할 때 언어가 주는 보장과 주지 않는 보장을 구별한다.],
  [RustCrypto, ring, aws-lc-rs, rustls, dalek, arkworks 프로젝트의 설계 철학·구조·강점과 한계를 비교한다.],
  [같은 AEAD(ChaCha20-Poly1305, AES-256-GCM) 작업을 세 크레이트로 구현하고 RFC 테스트 벡터로 상호 검증한다.],
  [요구 사항(FIPS, no_std, 성능, 양자 내성, 감사 이력)에 따라 크레이트를 고르는 의사결정 절차를 익힌다.],
  [RustSec 권고 데이터베이스, cargo-audit, cargo-deny, cargo-vet으로 암호 의존성의 공급망을 관리한다.],
  [상수 시간 코드, 비밀 소거(zeroize), 타입으로 오용을 막는 API 설계 등 Rust 암호 코드의 관용구를 익힌다.],
)

#history[
  2014년 4월 하트블리드(Heartbleed)가 공개되었다. OpenSSL의 TLS 하트비트 확장이 요청에 적힌 길이를 확인하지 않고 메모리를 복사해 돌려준 탓에, 공격자는 서버 메모리에서 개인 키와 세션 쿠키를 64킬로바이트씩 퍼 올릴 수 있었다. 수학은 아무 잘못이 없었다. 잘못은 C 언어의 경계 검사 없는 `memcpy` 한 줄에 있었다. 이 사건 이후 두 흐름이 생겼다. 하나는 OpenSSL을 갈라 정리한 LibreSSL, BoringSSL 같은 포크였고, 다른 하나는 *메모리 안전 언어로 암호와 프로토콜을 다시 쓰자*는 움직임이었다. 2016년 조지프 비어-픽스턴(Joseph Birr-Pixton)가 Rust로 쓴 TLS 라이브러리 rustls가 이 흐름의 상징이 되었다. 10년 뒤 rustls는 리눅스 배포판, 클라우드 서비스, 미국 ISRG의 Prossimo 프로젝트가 지원하는 인프라 구성 요소가 되었고, Rust 암호 생태계는 순수 Rust 구현부터 FIPS 인증 C 라이브러리 바인딩까지 폭넓은 선택지를 갖추게 되었다. 선택지가 많다는 것은 *고르는 법*을 알아야 한다는 뜻이기도 하다.
]

이 책은 1장부터 줄곧 Rust로 암호를 구현해 왔다. 대부분의 장에서 우리는 *학습용 직접 구현*과 *실전용 크레이트 사용*을 나누어 보여 주었다. 이 장은 후자의 지도를 그린다. 어떤 크레이트들이 있고, 각자 무엇을 약속하며, 실제 프로젝트에서 어떻게 고르고 관리하는가. 이 장의 Rust 실습은 하나의 작업, 즉 *RFC 8439의 ChaCha20-Poly1305 AEAD 벡터를 봉인하고 여는 일*을 세 생태계로 구현해 나란히 놓는다. 같은 바이트가 나와야 하고, 실제로 나온다. 그러나 API의 모양, 오용 가능성, 빌드 요구 사항, 인증 상태는 크게 다르다.

== Rust가 암호 코드에 주는 것과 주지 않는 것

=== 주는 것

Rust의 소유권과 빌림 검사는 *메모리 안전성*을 컴파일 시간에 보장한다. 하트블리드 같은 범위 밖 읽기, 해제 후 사용(use-after-free), 이중 해제, 데이터 경쟁이 안전한(safe) Rust 코드에서는 일어나지 않는다. 마이크로소프트와 구글이 각각 자사 제품 보안 취약점의 약 70%가 메모리 안전성 문제라고 보고한 것을 생각하면, 이것만으로도 큰 차이다. 암호 라이브러리는 신뢰할 수 없는 입력(인증서, 핸드셰이크 메시지, 암호문)을 파싱하는 코드가 많아서 특히 혜택이 크다.

둘째로, Rust의 *타입 시스템*은 암호 API의 오용을 막는 데 쓸 수 있다. 몇 가지 관용구를 보자.

- *새 타입*(newtype): `Nonce`, `Key`, `Tag`를 바이트 배열이 아닌 별도 타입으로 만들면 인자 순서를 바꾸는 실수가 컴파일 오류가 된다.
- *선형적 소비*: ring의 `Nonce::assume_unique_for_key`는 값을 *이동*(move)으로 받아 한 번만 쓰게 하고, 이름 자체로 "이 논스가 유일함을 내가 보장한다"는 계약을 호출자에게 상기시킨다. ML-KEM 같은 KEM API에서 임시 비밀을 이동으로 소비하면 재사용이 어렵다.
- *상태 기계 타입*: rustls는 핸드셰이크 상태를 타입으로 나누어, 핸드셰이크가 끝나기 전에 애플리케이션 데이터를 보내는 코드가 컴파일되지 않게 한다. HPKE 크레이트들은 송신 문맥과 수신 문맥을 다른 타입으로 둔다.
- *검증 후 사용*: 서명을 검증하지 않은 인증서 바이트와 검증된 인증서를 다른 타입으로 두면, 검증을 건너뛴 경로가 타입 검사에서 걸린다.

셋째로, *카고*(Cargo)와 crates.io 덕분에 의존성 관리와 테스트가 표준화되어 있다. `Cargo.lock`으로 재현 가능한 빌드를 얻고, RustSec 도구로 알려진 취약점을 자동 검사할 수 있다.

=== 주지 않는 것

#warning[
  *Rust는 상수 시간을 보장하지 않는다.* 컴파일러(LLVM)는 "결과가 같으면 어떻게 계산해도 된다"는 원칙으로 최적화한다. 개발자가 비트 마스크로 공들여 쓴 분기 없는 코드를 LLVM이 분기로 되돌릴 수 있다. 2024년 RUSTSEC-2024-0344는 curve25519-dalek의 스칼라 뺄셈(`Scalar29::sub`/`Scalar52::sub`)에서 LLVM이 마스크 연산을 분기로 바꾼 *시간 가변성*을 보고했고, 4.1.3에서 고쳐졌다. 언어 수준의 메모리 안전성과 부채널 안전성은 전혀 다른 문제다.
]

그래서 Rust 암호 크레이트들은 `subtle` 크레이트의 `Choice`, `ConditionallySelectable`, `ConstantTimeEq` 같은 도구를 쓴다. `subtle`은 값을 최적화 장벽 뒤에 숨겨(`black_box`류의 기법과 `read_volatile`) 컴파일러가 비밀 의존 분기를 만들지 못하도록 *노력*한다. 다만 이것도 보장이 아니라 최선의 노력이다. 최종 기계어를 검사하는 도구(예: 바이너리 수준 상수 시간 검사기, `dudect`류 통계 측정)로 확인하는 것이 안전하다.

둘째로, Rust는 *비밀을 메모리에서 지워 주지 않는다.* 값이 드롭되어도 메모리 내용은 그대로 남고, 이동(move)은 옛 위치에 사본을 남길 수 있다. `zeroize` 크레이트는 `Zeroize` 트레이트와 `ZeroizeOnDrop` 파생을 제공해, 드롭 시 휘발성 쓰기로 0을 덮어쓴다. 이것도 레지스터, 스왑, 코어 덤프, 이동으로 생긴 사본까지는 막지 못한다. 비밀 키 타입을 설계할 때는 `Clone`과 `Copy`를 구현하지 않고, `Debug` 출력에서 내용을 숨기며, 힙에 한 번만 두는(`Box`) 방식을 함께 쓴다.

셋째로, `unsafe`와 FFI 경계 너머는 Rust의 보장 밖이다. ring과 aws-lc-rs는 성능을 위해 어셈블리와 C를 쓰므로, 그 부분의 메모리 안전성은 C 코드 자체의 품질과 검증(퍼징, 형식 검증)에 달려 있다. "Rust로 쓴 라이브러리"라는 말이 "전부 Rust"를 뜻하지는 않는다.

#table(
  columns: (1fr, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*위험*], [*Rust가 막는가*], [*보완 수단*],
  [버퍼 오버플로·해제 후 사용], [막음(safe Rust)], [`unsafe` 최소화, `#![forbid(unsafe_code)]`],
  [정수 오버플로], [디버그 빌드에서 패닉, 릴리스는 래핑], [`checked_*`, `wrapping_*` 명시],
  [시간 부채널], [막지 않음], [`subtle`, 어셈블리, 기계어 검사],
  [비밀 잔존], [막지 않음], [`zeroize`, `secrecy`],
  [API 오용(논스 재사용 등)], [설계에 따라 일부], [새 타입, 이동 의미론, 오용 저항 알고리즘],
  [논리 오류(잘못된 검증)], [막지 않음], [테스트 벡터, Wycheproof, 퍼징, 형식 검증],
)

== 생태계 지도

#figure(
  image("/figures/ch66/landscape.svg", width: 100%),
  caption: [Rust 암호 생태계의 층위. 프로토콜 라이브러리는 공급자 경계를 통해 여러 프리미티브 구현 중 하나를 고른다.],
)

생태계를 층위로 나누면 이해가 쉽다. 맨 아래에는 *프리미티브*(블록 암호, 해시, 곡선 연산)를 구현하는 라이브러리가 있다. 그 위에 *공급자 경계*가 있어, 프로토콜 라이브러리가 특정 구현에 묶이지 않게 한다. 맨 위에는 TLS, QUIC, Noise, MLS, HPKE 같은 *프로토콜* 구현이 있다. 옆에는 영지식·페어링 같은 *고급 암호* 라이브러리와, 이 모두를 감시하는 *공급망 도구*가 있다.

=== RustCrypto

RustCrypto는 단일 크레이트가 아니라 GitHub 조직 아래의 수십 개 저장소와 수백 개 크레이트의 모음이다. 순수 Rust로 쓰였고, 알고리즘마다 작은 크레이트를 둔다(`aes`, `chacha20`, `sha2`, `sha3`, `hmac`, `hkdf`, `argon2`, `p256`, `k256`, `rsa`, `ml-kem`, `ml-dsa`, `slh-dsa` 등). 그 위를 *트레이트 크레이트*가 묶는다.

#table(
  columns: (auto, 1fr, auto),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*트레이트 크레이트*], [*역할*], [*구현 예*],
  [`cipher`], [블록·스트림 암호 공통 인터페이스], [`aes`, `chacha20`, `des`],
  [`digest`], [해시·XOF 인터페이스(`Digest`, `ExtendableOutput`)], [`sha2`, `sha3`, `blake2`],
  [`aead`], [AEAD 인터페이스(`Aead`, `AeadInPlace`)], [`aes-gcm`, `chacha20poly1305`],
  [`signature`], [서명·검증(`Signer`, `Verifier`)], [`ed25519-dalek`, `p256`, `ml-dsa`],
  [`kem`], [키 캡슐화(`Encapsulate`, `Decapsulate`)], [`ml-kem`],
  [`elliptic-curve`], [곡선 연산·키 타입 공통 기반], [`p256`, `p384`, `k256`],
  [`password-hash`], [PHC 문자열 형식 비밀번호 해시], [`argon2`, `scrypt`, `pbkdf2`],
)

이 구조의 장점은 *제네릭 코드*다. HMAC은 `Digest`를 구현하는 어떤 해시에도 쓸 수 있고(`Hmac<Sha256>`, `Hmac<Sha3_256>`), HKDF도 마찬가지다. 65장의 X-Wing 구현이 `ml-kem`, `x25519-dalek`, `sha3`를 아무 접착제 없이 조립할 수 있었던 것도 이 덕분이다. `no_std` 환경(임베디드, 부트로더)과 WebAssembly에서도 대부분 동작한다.

단점도 분명하다. 크레이트마다 성숙도가 다르다. `aes-gcm`, `chacha20poly1305`처럼 외부 감사를 받은 크레이트가 있는가 하면, 실험 단계의 크레이트도 같은 조직 아래 있다. 각 크레이트의 README는 감사 여부를 밝히며, *감사 받지 않음*이라는 경고를 달고 있는 경우가 적지 않다. 또 트레이트 크레이트의 메이저 버전이 바뀌면 생태계 전체가 함께 움직여야 해서, 의존성 트리에 같은 크레이트의 두 버전이 공존하는 일이 흔하다(이 책의 crate들도 `sha2 0.10`과 `0.11`이 섞여 있는 것을 볼 수 있다). 성능은 AES-NI, ARMv8 암호 확장 같은 하드웨어 명령을 런타임에 감지해 쓰므로 대체로 좋지만, 손으로 최적화한 어셈블리(ring, AWS-LC)보다 느린 경우가 있다. RSA 크레이트에서는 2023년 시간 부채널 공격 Marvin에 대한 권고(RUSTSEC-2023-0071)가 나왔고, 상수 시간 큰 정수 연산으로 다시 쓰는 작업이 진행되었다.

=== ring

ring은 브라이언 스미스(Brian Smith)가 BoringSSL의 암호 코어를 가져와 Rust 인터페이스를 입힌 라이브러리다. 설계 철학은 *작고, 고정되고, 오용하기 어렵게*다.

- 알고리즘이 적다. 안전한 것으로 검증된 것만 넣고, 레거시 알고리즘(DES, MD5, RSA PKCS\#1 v1.5 암호화 등)은 빼 버렸다.
- 키 생성과 파싱 API가 엄격하다. 예를 들어 비밀 키를 원시 바이트로 꺼내는 API가 거의 없다. PKCS\#8 문서로만 주고받는다.
- 성능의 핵심은 BoringSSL에서 온 어셈블리(펄 생성기 기반)이고, 상위 로직은 Rust로 옮겼다.

ring은 오랫동안 rustls의 기본 공급자였고, `webpki`(인증서 경로 검증)와 함께 Rust TLS 스택의 표준 기반이었다. 그런데 2025년 초 저자가 무기한 휴지기를 선언하면서 RustSec에 "ring은 유지 보수되지 않는다"는 권고(RUSTSEC-2025-0007)가 올라왔다. 이후 저자가 rustls 팀에 접근 권한을 넘겼고, rustls 팀이 당분간 *보안 유지 보수만* 맡기로 하면서 이 권고는 철회(withdrawn)되었다. 0.17 이전 버전(0.16.x)은 별도 권고(RUSTSEC-2025-0010)로 유지 보수 종료가 명시되었다. 새 기능, 특히 ML-KEM 같은 PQ 알고리즘이 ring에 들어올 가능성은 낮다. 이 사건은 "핵심 인프라가 한 사람에게 의존한다"는 오픈소스 공급망의 위험을 생생히 보여 주었다.

=== aws-lc-rs

aws-lc-rs는 AWS가 관리하는 C 암호 라이브러리 AWS-LC(역시 BoringSSL에서 갈라졌다)의 Rust 바인딩이다. 가장 큰 특징은 *ring과 호환되는 API*다. `ring::aead`를 `aws_lc_rs::aead`로 바꾸면 대부분의 코드가 그대로 컴파일된다. 이 장의 실습이 그것을 보여 준다.

ring 대비 장점은 다음과 같다.

- *FIPS 140-3*: `fips` 기능을 켜면 FIPS 140-3 검증을 받은 AWS-LC 모듈 위에서 동작한다. 미국 연방 조달이나 FedRAMP 같은 규제 환경에서 Rust를 쓸 수 있는 거의 유일한 길이다(정확한 인증서 번호와 범위는 조달 전에 NIST CMVP 목록에서 확인한다).
- *양자 내성*: ML-KEM을 지원하고, rustls의 `X25519MLKEM768` 하이브리드 그룹은 aws-lc-rs 공급자에서 기본으로 우선 협상된다. ML-DSA 지원도 추가되고 있다.
- *성능*: AWS-LC는 AVX-512 같은 최신 명령을 적극 쓰며, 일부 알고리즘은 형식 검증된 코드(s2n-bignum 등)를 포함한다.

단점은 *빌드*다. C 컴파일러와 CMake(경우에 따라 Go, NASM)가 필요하고, 첫 빌드가 오래 걸린다. 크로스 컴파일, 특히 비주류 타깃(일부 임베디드, WASM)은 까다롭다. FIPS 모드는 지원 플랫폼이 더 제한된다. 순수 Rust만 허용하는 환경에는 맞지 않는다.

=== rustls

rustls는 TLS 1.2와 1.3을 구현하는 라이브러리다. 레거시를 과감히 버렸다. SSL 3.0, TLS 1.0/1.1, RC4, CBC 암호군, RSA 키 교환, 재협상 같은 하트블리드 시대의 짐이 아예 없다. 0.23 계열부터는 *CryptoProvider* 추상화로 암호 구현을 갈아 끼울 수 있다. 기본 공급자는 aws-lc-rs이고, ring 공급자를 고를 수도 있으며, RustCrypto 기반 공급자(rustls-rustcrypto)나 OpenSSL·SymCrypt 기반 서드파티 공급자도 있다.

rustls에서 PQ 키 교환은 `prefer-post-quantum` 기능(기본 활성)으로 제어된다. 이 기능이 켜져 있으면 aws-lc-rs 공급자의 기본 키 교환 그룹 목록에서 `X25519MLKEM768`이 맨 앞에 온다. 꺼져 있어도 이 그룹은 목록에 남지만 우선순위가 낮아진다. 순수 `MLKEM768` 그룹은 기본 목록에 없고 명시적으로 설정해야 한다. 65장에서 말한 "하이브리드 먼저"가 라이브러리 기본값으로 구현된 셈이다.

rustls는 형식 검증은 아니지만 강도 높은 퍼징, 상호 운용 테스트(BoGo, BoringSSL의 테스트 모음), 외부 보안 감사를 거쳤고, 성능 면에서 OpenSSL과 비슷하거나 앞선다는 벤치마크를 공개해 왔다. C ABI를 제공하는 `rustls-ffi`로 curl, Apache httpd 모듈 등 C 프로그램에서도 쓸 수 있다.

=== dalek 계열

`curve25519-dalek`, `ed25519-dalek`, `x25519-dalek`는 헨리 드 발랑스(Henry de Valence)와 이시스 러브크러프트(isis lovecruft)가 시작한 순수 Rust 커브25519 구현이다. 지금은 dalek-cryptography 조직이 관리한다. 특징은 다음과 같다.

- *리스트레토*(ristretto255) 군을 일급으로 지원한다. 커브25519의 위수 8 보조 인수를 제거한 소수 위수 군으로, 영지식 증명과 PAKE, FROST 같은 프로토콜을 짜기 좋다(36장).
- 백엔드를 고를 수 있다. 32비트·64비트 일반 백엔드, AVX2, AVX-512 IFMA 벡터 백엔드, 그리고 형식 검증 도구 fiat-crypto가 생성한 필드 연산 백엔드.
- `ed25519-dalek` 2.x는 *엄격 검증*(`verify_strict`)을 제공해, 작은 위수 점이나 비정규 인코딩을 포함한 서명을 거부한다. 37장에서 본 Ed25519 검증 규칙의 미묘한 차이(합의 시스템에서 노드마다 다른 결과가 나오는 문제)에 대응한 것이다.

과거 `ed25519-dalek` 1.x의 `Keypair` API는 공개 키를 비밀 키와 따로 받을 수 있어, 잘못된 공개 키로 서명하면 비밀 키가 새는 *이중 공개 키 오라클* 문제(RUSTSEC-2022-0093)가 있었다. 2.x는 서명 키가 항상 자신의 공개 키를 계산해 들고 다니도록 API를 바꾸었다. 타입 설계로 오용을 막은 좋은 사례다.

=== arkworks와 고급 암호

arkworks는 영지식 SNARK를 위한 Rust 라이브러리 모음이다. 유한체(`ark-ff`), 타원곡선(`ark-ec`, `ark-bls12-381`, `ark-bn254`), 다항식(`ark-poly`), 직렬화(`ark-serialize`), 제약 시스템(`ark-relations`, `ark-r1cs-std`), 증명 시스템(`ark-groth16`, `ark-marlin`) 등이 트레이트로 엮여 있다. 50–52장에서 다룬 SNARK, KZG를 실험할 때 사실상 표준 도구다.

arkworks는 *연구용*이라는 점을 분명히 알고 써야 한다. 상수 시간을 목표로 하지 않는 연산이 많고, API와 버전이 빠르게 바뀐다. 실전 배치에서는 감사를 받은 특화 구현(예: BLS 서명은 `blst`, 이더리움 KZG는 `c-kzg`, 영지식 증명은 각 프로젝트가 감사받은 포크)을 쓰는 경우가 많다. 이 책도 무거운 의존성을 피하려고 고급 암호 장들에서 핵심 개념을 직접 작게 구현했다.

이 밖에 주목할 만한 크레이트로는 `bls12_381`(zkcrypto), `blst`(Supranational, 어셈블리), `halo2`(Zcash), `tfhe-rs`(Zama의 완전 동형 암호), `openmls`(MLS), `snow`(Noise), `hpke-rs`·`hpke`(HPKE), `age`의 Rust 구현 `rage`, 비밀번호 저장소용 `secrecy`, 키 파일 형식용 `pkcs8`·`sec1`·`der` 등이 있다.

=== 한눈에 비교

#figure(
  table(
    columns: (auto, 1fr, 1fr, 1fr, 1fr, 1fr),
    inset: 5pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
    text(size: 9pt)[*항목*], text(size: 9pt)[*RustCrypto*], text(size: 9pt)[*ring*], text(size: 9pt)[*aws-lc-rs*], text(size: 9pt)[*dalek*], text(size: 9pt)[*arkworks*],
    [언어], [순수 Rust], [Rust + C/어셈블리], [C 바인딩], [순수 Rust(+선택적 SIMD)], [순수 Rust],
    [범위], [매우 넓음], [좁고 엄선], [넓음(ring 이상)], [커브25519만], [체·곡선·SNARK],
    [API 모양], [트레이트·제네릭], [고정 함수·불투명 키], [ring 호환], [트레이트(signature)], [트레이트·제네릭],
    [`no_std`/WASM], [대부분 가능], [제한적], [어려움], [가능], [가능],
    [FIPS 140-3], [없음], [없음], [`fips` 기능], [없음], [없음],
    [ML-KEM/ML-DSA], [있음(감사 상태 확인)], [없음], [있음], [해당 없음], [해당 없음],
    [유지 보수], [활발, 다수 기여자], [보안 수정 위주(rustls 팀)], [AWS], [활발], [활발, 연구 중심],
    [주 사용처], [임베디드, 범용, 학습], [기존 rustls·webpki 사용자], [rustls 기본, 규제 환경], [서명·키 교환·ZK 프로토콜], [ZK 연구·프로토타입],
  ),
  caption: [주요 Rust 암호 프로젝트 비교 (2026년 11월 기준).],
)

== 같은 AEAD, 세 개의 구현

이제 실습이다. RFC 8439 2.8.2절의 ChaCha20-Poly1305 AEAD 테스트 벡터를 세 구현으로 처리한다. 키는 `80 81 ... 9f`, 논스는 `07 00 00 00 40 41 ... 47`, 연관 데이터는 `50 51 52 53 c0 c1 ... c7`, 평문은 1999년 졸업 축사로 유명한 문장 "Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it."이다. 기대 태그는 `1ae10b594f09e26a7e902ecbd0600691`이다.

세 구현을 공정하게 비교하려고 공통 트레이트를 먼저 정한다.

#code-file("/code/crates/ch66-ecosystem/src/lib.rs")

`seal`과 `open`이 정적 함수인 것은 키 객체의 수명 관리 차이를 감추기 위한 단순화다. 실전에서는 키 객체를 한 번 만들어 재사용한다(키 스케줄 비용, 그리고 ring의 경우 `UnboundKey` 생성 시 CPU 기능 감지 비용을 아낀다).

#lab("세 크레이트로 ChaCha20-Poly1305")[
  `impls.rs`에서 `RustCryptoChaCha`, `RingChaCha`, `AwsLcChaCha`가 같은 트레이트를 구현한다. 테스트는 세 구현의 출력이 RFC 태그와 같고 서로 바이트 단위로 같은지, 한 구현이 봉인한 것을 다른 구현이 여는지, 암호문 1비트 변조가 거부되는지를 확인한다. AES-256-GCM은 RustCrypto와 ring을 비교한다.
]

#code-file("/code/crates/ch66-ecosystem/src/impls.rs")

```text
$ ./scripts/ctest.sh ch66-ecosystem
running 3 tests
...
test result: ok. 3 passed; 0 failed; 0 ignored
```

=== API 비교

코드를 나란히 보면 철학의 차이가 드러난다.

*RustCrypto*는 `KeyInit::new(&key)`로 암호 객체를 만들고 `Aead::encrypt(nonce, payload)`로 *새 벡터*를 돌려받는다. 논스는 `&Nonce` *참조*로 넘긴다. 즉 같은 논스 값을 여러 번 넘기는 것을 타입이 막지 않는다. 대신 `AeadInPlace`로 할당 없이 처리할 수 있고, `heapless` 버퍼로 `no_std`에서도 쓴다. 키 타입은 `GenericArray`(곧 `hybrid-array`)라서 `k.into()`로 길이를 컴파일 시간에 확인한다. 잘못된 길이의 슬라이스는 `from_slice`에서 패닉하므로 주의해야 한다.

*ring*과 *aws-lc-rs*는 `UnboundKey`(알고리즘 + 키 바이트)를 만들고, 그것을 `LessSafeKey`로 감싼다. 이름이 "덜 안전한 키"인 이유는 *논스를 호출자가 직접 공급*하기 때문이다. ring이 진짜로 권하는 것은 `SealingKey<N: NonceSequence>`로, 논스 생성기를 키에 묶어 두어 호출자가 논스를 직접 다루지 못하게 하는 방식이다. 논스는 `Nonce::assume_unique_for_key(bytes)`로 만들어 *이동*으로 넘긴다. 결과는 입력 버퍼를 제자리에서 바꾸고 태그를 덧붙이는(`seal_in_place_append_tag`) 방식이다. 키 바이트를 꺼내는 API는 없다.

#table(
  columns: (auto, 1fr, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*관점*], [*RustCrypto*], [*ring / aws-lc-rs*],
  [키 생성], [`ChaCha20Poly1305::new(key)`], [`UnboundKey::new(&ALG, key)?`],
  [알고리즘 선택], [타입(컴파일 시간)], [값 `&'static Algorithm`(런타임)],
  [논스 전달], [참조, 재사용을 막지 않음], [이동, `NonceSequence`로 생성 위임 가능],
  [출력], [새 `Vec` 또는 제자리(`AeadInPlace`)], [제자리 + 태그 덧붙임],
  [오류 정보], [불투명 `aead::Error`], [불투명 `Unspecified`],
  [키 꺼내기], [가능(바이트 보유)], [불가],
)

알고리즘 선택이 *타입*이냐 *값*이냐는 차이는 65장의 민첩성과 연결된다. ring 스타일에서는 `&AES_256_GCM`과 `&CHACHA20_POLY1305`를 설정 파일에서 읽은 값으로 고를 수 있다. RustCrypto 스타일에서는 알고리즘이 타입이라 런타임 선택을 하려면 열거형이나 트레이트 객체로 직접 감싸야 한다. 대신 컴파일러가 더 많은 것을 검사하고 최적화한다.

두 오류 타입이 모두 *불투명*하다는 점에 주목하자. 태그 검증 실패, 길이 오류, 내부 오류를 구별해 알려 주지 않는다. 이는 의도된 설계다. 19장의 패딩 오라클이 보여 주었듯이, 실패 원인을 자세히 알려 주는 것 자체가 오라클이 될 수 있다.

=== AES-256-GCM과 서명 교차 검증

`gcm_cross_check` 테스트는 NIST GCM 문서의 테스트 케이스 13(256비트 영 키, 영 논스, 빈 평문)의 태그 `530f8afbc74536b9a963b4f1c4cb738b`를 RustCrypto로 확인하고, 임의 메시지에 대해 RustCrypto와 ring이 같은 암호문을 내는지 비교한다.

서명도 같은 방식으로 교차 검증할 수 있다. Ed25519는 결정적 서명이므로 같은 시드와 메시지에 대해 모든 올바른 구현이 *같은 서명*을 낸다. `sig.rs`는 RFC 8032의 첫 번째 테스트 벡터로 ed25519-dalek과 ring을 비교한다.

#code-file("/code/crates/ch66-ecosystem/src/sig.rs")

ring의 `Ed25519KeyPair::from_seed_unchecked`라는 이름에도 ring의 태도가 보인다. ring은 원래 키를 PKCS\#8 문서로만 받기를 원하고, 원시 시드에서 키를 만드는 함수에는 "검사하지 않음"이라는 꼬리표를 붙였다. ECDSA처럼 *무작위* 서명을 쓰는 알고리즘은 이렇게 바이트 비교를 할 수 없으므로, 한쪽이 서명하고 다른 쪽이 검증하는 방식으로 교차 검증한다.

=== 성능은 어떻게 비교하는가

이 책은 특정 수치를 제시하지 않는다. 성능은 CPU(AES-NI, AVX2, AVX-512, ARMv8 암호 확장, SHA 확장 유무), 메시지 크기, 컴파일 옵션(`-C target-cpu=native`), 크레이트 버전에 따라 크게 달라지기 때문이다. 직접 측정하려면 `criterion` 크레이트로 메시지 크기별(16 B, 1 KiB, 16 KiB, 1 MiB) 처리량을 측정하고, 키 설정 비용과 봉인 비용을 분리해서 본다. 일반적인 경향은 다음과 같다.

- 큰 메시지의 AES-GCM은 하드웨어 명령을 쓰는 한 세 구현 모두 빠르며, 손으로 최적화한 어셈블리(ring, AWS-LC)가 앞서는 경우가 많다.
- 하드웨어 AES가 없는 CPU에서는 ChaCha20-Poly1305가 AES-GCM보다 빠르고 상수 시간 구현도 쉽다.
- 작은 메시지에서는 키 설정·할당 비용이 지배적이므로 API 사용 방식(키 객체 재사용, 제자리 처리)이 구현 차이보다 크다.

== 크레이트 선택 의사결정

#figure(
  image("/figures/ch66/decision.svg", width: 96%),
  caption: [크레이트 선택 의사결정 흐름. 대부분의 응용은 프리미티브가 아니라 rustls 같은 고수준 라이브러리에서 시작해야 한다.],
)

의사결정의 첫 원칙은 *가능한 한 높은 층위에서 시작하라*다. 두 서비스 사이에 보안 채널이 필요하다면 AEAD와 ECDH를 조립하지 말고 rustls(TLS)나 quinn(QUIC)을 쓴다. 파일 암호화가 필요하면 `age` 형식을, 메시지 암호화가 필요하면 HPKE(RFC 9180)를 쓴다. 프리미티브를 직접 조립하는 순간 이 책의 거의 모든 장에서 본 실수(논스 관리, 키 분리, 도메인 분리, 다운그레이드 방지)의 책임이 여러분에게 넘어온다.

프리미티브가 꼭 필요하다면 다음 질문을 차례로 던진다.

+ *규제 요건*: FIPS 140-3 검증 모듈이 필요한가? 그렇다면 aws-lc-rs의 `fips` 기능이 사실상 유일한 선택이다. 한국 공공 영역의 KCMVP처럼 국가별 검증 제도가 있다면 해당 검증을 받은 모듈(대개 C 라이브러리)을 FFI로 쓴다.
+ *실행 환경*: `no_std`, WASM, 비주류 아키텍처, C 툴체인을 쓸 수 없는 환경인가? 그렇다면 RustCrypto(또는 dalek)다.
+ *알고리즘*: 필요한 알고리즘이 있는가? ML-KEM이 필요하면 ring은 제외된다. 레거시(3DES, RSA PKCS\#1 v1.5 암호화)가 필요하면 ring과 aws-lc-rs의 고수준 API에는 없을 수 있다.
+ *감사·검증 이력*: 해당 크레이트·버전이 외부 감사를 받았는가? 형식 검증된 구성 요소가 있는가? RustSec에 미해결 권고가 있는가?
+ *유지 보수*: 최근 릴리스, 활동 중인 관리자 수, 보안 연락처(`SECURITY.md`), 권고 대응 이력.
+ *의존성 무게*: 빌드 시간, 바이너리 크기, 전이 의존성 수.

#table(
  columns: (1fr, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*상황*], [*추천 출발점*],
  [웹 서비스의 HTTPS 클라이언트·서버], [rustls(기본 aws-lc-rs 공급자) + hyper/reqwest],
  [미국 연방·FedRAMP 환경], [rustls + aws-lc-rs `fips`],
  [마이크로컨트롤러 펌웨어 서명 검증], [RustCrypto(`ed25519-dalek` 또는 `p256`, `no_std`)],
  [브라우저 WASM에서 E2E 암호화], [RustCrypto + HPKE 크레이트, 또는 WebCrypto 호출],
  [비밀번호 저장], [`argon2`(RustCrypto, PHC 문자열)],
  [키 교환·서명 프로토콜 연구(PAKE, FROST)], [dalek(ristretto255), `frost-*` 크레이트],
  [SNARK·KZG 프로토타입], [arkworks (실전 배치 전 감사된 구현으로 교체)],
  [하이브리드 PQ KEM], [aws-lc-rs(ML-KEM) 또는 RustCrypto `ml-kem` + X-Wing 조립(65장)],
)

== 공급망 보안: RustSec과 cargo 도구

암호 라이브러리의 취약점은 소스 코드를 한 줄도 바꾸지 않은 응용에도 그대로 전파된다. 2022년 이후 소프트웨어 공급망 공격이 늘면서, *어떤 버전의 어떤 크레이트를 쓰는지 알고 감시하는 것*은 보안의 기본 업무가 되었다.

=== RustSec 권고 데이터베이스

RustSec은 Rust 보안 대응 워킹그룹이 관리하는 crates.io 패키지용 보안 권고 데이터베이스다. 권고 하나는 `RUSTSEC-연도-번호` 식별자를 갖고, 영향받는 크레이트·버전 범위, 수정된 버전, 범주(메모리 손상, 암호 실패, 서비스 거부 등), 그리고 *유지 보수 중단*(unmaintained)이나 *철회된 버전*(yanked) 같은 정보성 권고를 담는다. 권고는 OSV 형식으로도 내보내져 GitHub 보안 권고, 각종 SCA 도구와 공유된다.

이 장에서 이미 여러 권고를 만났다.

#table(
  columns: (auto, auto, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*권고*], [*크레이트*], [*내용*],
  [RUSTSEC-2022-0093], [ed25519-dalek < 2], [이중 공개 키 서명 함수 오라클],
  [RUSTSEC-2023-0071], [rsa], [Marvin 공격: 비상수 시간 복호화로 인한 키 복구 가능성],
  [RUSTSEC-2024-0344], [curve25519-dalek < 4.1.3], [LLVM 최적화로 인한 스칼라 뺄셈 시간 가변성],
  [RUSTSEC-2025-0007], [ring], [유지 보수 중단 권고(rustls 팀이 보안 유지 보수를 맡으며 철회)],
  [RUSTSEC-2025-0009], [ring < 0.17.12], [오버플로 검사 활성 시 일부 AES 함수 패닉(CVE-2025-4432)],
  [RUSTSEC-2025-0010], [ring < 0.17], [0.16 계열 유지 보수 종료],
)

=== cargo-audit

`cargo audit`는 `Cargo.lock`을 읽어 RustSec 데이터베이스와 대조한다.

```text
$ cargo install cargo-audit --locked
$ cargo audit
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
    Scanning Cargo.lock for vulnerabilities
Crate:     curve25519-dalek
Version:   4.1.2
Title:     Timing variability in `curve25519-dalek`'s `Scalar29::sub`/`Scalar52::sub`
ID:        RUSTSEC-2024-0344
Solution:  Upgrade to >=4.1.3
```

(위 출력은 형식을 보여 주기 위한 예시다.) `cargo audit fix`는 가능한 경우 `Cargo.lock`을 수정된 버전으로 올린다. `cargo audit bin`은 `cargo auditable`로 빌드한 바이너리에 내장된 의존성 목록을 검사해, 이미 배포된 바이너리도 감시할 수 있게 한다. CI에서는 매일 정해진 시간에 돌려 *코드 변경이 없어도* 새 권고를 잡는다.

=== cargo-deny와 cargo-vet

`cargo-deny`는 audit보다 넓은 정책 도구다. `deny.toml` 하나로 다음을 강제한다.

- `advisories`: RustSec 권고가 있는 의존성 거부(예외는 이유와 함께 명시).
- `bans`: 특정 크레이트 금지(예: 의도치 않게 `openssl-sys`가 끌려오는 것), 같은 크레이트의 중복 버전 경고.
- `licenses`: 허용 라이선스 목록.
- `sources`: crates.io 외의 레지스트리·git 저장소 금지.

```toml
[advisories]
yanked = "deny"
ignore = [
  # 사유와 만료일을 반드시 적는다
  # { id = "RUSTSEC-2025-0007", reason = "rustls 팀 유지보수" },
]

[bans]
multiple-versions = "warn"
deny = [{ name = "openssl-sys" }]
```

`cargo-vet`(모질라가 시작)은 한 걸음 더 나아가, 의존성의 *각 버전을 누군가 실제로 검토했는지*를 기록한다. 조직은 자기 팀의 감사 기록과 신뢰하는 다른 조직(구글, 모질라, ISRG 등)이 공개한 감사 기록을 가져와, 검토되지 않은 새 버전이 들어오면 CI를 멈춘다. 암호 크레이트처럼 위험이 큰 의존성에 특히 쓸모가 있다.

#table(
  columns: (auto, 1fr, 1fr),
  inset: 6pt, stroke: 0.5pt + gray, fill: (_, y) => if y == 0 { soft },
  [*도구*], [*질문*], [*한계*],
  [cargo-audit], [알려진 취약점이 있는가?], [아직 보고되지 않은 문제는 모름],
  [cargo-deny], [우리 정책(라이선스·출처·금지 목록)을 어기는가?], [정책의 질에 달림],
  [cargo-vet], [이 버전을 신뢰할 만한 누군가가 읽어 보았는가?], [검토 비용, 신뢰 그물 관리],
  [cargo-auditable], [배포된 바이너리에 무엇이 들어 있는가?], [빌드 시 활성화 필요],
)

#figure(
  image("/figures/ch66/supply-chain.svg", width: 98%),
  caption: [공급망 도구의 배치. 코드 변경 시점의 검사(vet·deny·audit)와, 코드가 그대로여도 새 권고를 잡는 정기 재검사가 함께 있어야 한다.],
)

=== 공급망 함정

#warning[
  *타이포스쿼팅과 악성 크레이트.* crates.io에도 유명 크레이트 이름을 흉내 낸 악성 패키지가 올라왔다가 삭제된 사례가 반복해서 보고되었다. 빌드 스크립트(`build.rs`)와 절차적 매크로는 *빌드하는 컴퓨터에서* 임의 코드를 실행할 수 있다. 새 의존성을 추가할 때는 이름 철자, 다운로드 수, 저장소 링크, 관리자를 확인한다.
]

#warning[
  *`Cargo.lock`을 커밋하지 않는 바이너리 프로젝트.* 잠금 파일이 없으면 빌드 시점마다 다른 버전이 들어와, 감사한 버전과 배포한 버전이 달라진다. 응용 프로그램은 반드시 잠금 파일을 커밋하고, 라이브러리는 CI에서 최소·최신 버전 모두로 테스트한다.
]

#warning[
  *기능 플래그 착시.* rustls에 `ring` 기능과 `aws_lc_rs` 기능을 함께 켜면 공급자를 명시적으로 설치하지 않을 때 런타임 오류가 나거나, 의도와 다른 공급자가 쓰일 수 있다. FIPS가 필요하다면 FIPS 공급자가 *실제로* 쓰이는지 런타임에 확인하는 검사(예: rustls의 `ClientConfig::fips()`)를 넣는다.
]

== Rust 암호 코드 작성 관용구

크레이트를 고르는 것만큼 쓰는 방식도 중요하다. 이 책 전체의 실습에서 반복한 관용구를 정리한다.

=== 비밀 타입 설계

```rust
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; 32]); // Clone, Copy, Debug 없음

impl SecretKey {
    pub fn expose(&self) -> &[u8; 32] {
        &self.0 // 노출 지점을 검색 가능하게 한 곳에 모은다
    }
}
```

`secrecy` 크레이트의 `SecretBox<T>`는 같은 생각을 일반화해 `expose_secret()`을 호출해야만 내용에 접근하게 한다. 코드 리뷰에서 `expose`를 검색하면 비밀이 흘러나가는 모든 지점을 찾을 수 있다.

=== 상수 시간 비교

태그·MAC·비밀번호 해시 비교에는 `==`를 쓰지 않는다. 슬라이스의 `==`는 첫 불일치에서 멈출 수 있다.

```rust
use subtle::ConstantTimeEq;

fn tags_equal(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a.ct_eq(b).into()
}
```

AEAD 크레이트의 `open`/`decrypt`는 내부에서 이미 상수 시간 비교를 하므로, 직접 비교할 일은 HMAC 검증 같은 경우로 한정된다. RustCrypto `hmac`의 `verify_slice`도 상수 시간 비교를 한다.

=== 테스트 전략

+ *공식 테스트 벡터*: RFC, NIST CAVP/ACVP 벡터. 이 책의 모든 crate가 따른 원칙이다.
+ *Wycheproof*: 구글이 시작한 엣지 케이스 테스트 모음. 잘못된 곡선 점, 비정규 서명, 경계 길이 등 "통과하면 안 되는" 입력이 많다. 대부분의 성숙한 크레이트가 CI에서 돌린다.
+ *교차 구현 테스트*: 이 장의 실습처럼 독립 구현끼리 결과를 비교한다. 차분 퍼징(differential fuzzing)은 이를 무작위 입력으로 확장한다.
+ *퍼징*: `cargo fuzz`(libFuzzer)로 파서와 디코더를 두드린다. rustls, webpki, RustCrypto `der`가 상시 퍼징 대상이다.
+ *형식 검증*: fiat-crypto(필드 연산 생성), hax·Aeneas 같은 Rust 검증 도구, AWS-LC의 s2n-bignum. 아직 일부지만 핵심 연산에는 점점 흔해진다.

== 공격과 함정

#warning[
  *"Rust니까 안전하다"는 착각.* 메모리 안전성은 암호 안전성의 필요조건일 뿐이다. 논스 재사용, ECB 모드, 키 재사용, 검증 생략, 시간 부채널은 safe Rust로 얼마든지 쓸 수 있다. RustSec의 암호 관련 권고 대부분은 메모리 오류가 아니라 *암호 논리·부채널* 문제였다.
]

#warning[
  *`unwrap`으로 끝나는 검증.* 예제 코드의 `.unwrap()`을 그대로 옮기면, 공격자가 보낸 잘못된 입력 하나로 서버가 패닉해 서비스 거부가 된다. 이 장의 실습 코드는 테스트 벡터 검증을 위해 `unwrap`을 썼지만, 실전에서는 오류를 반환하고 상위에서 일관되게 처리한다.
]

#warning[
  *감사 받지 않은 크레이트의 조용한 도입.* RustCrypto 조직 아래 있다고 해서 모두 감사를 받은 것은 아니다. README의 감사 배지·경고를 확인하고, 감사를 받았다면 *어떤 버전*이 감사 범위였는지 확인한다. 감사 이후 크게 바뀐 버전은 사실상 감사 받지 않은 것과 같다.
]

#warning[
  *버전 고정의 역설.* 감사를 이유로 오래된 버전에 묶어 두면, 그 사이에 공개된 취약점 수정을 놓친다. 고정은 cargo-vet 같은 도구로 "검토된 버전 집합"을 관리하는 방식이어야 하고, 업데이트를 *막는* 방식이어서는 안 된다.
]

== 요약

- Rust는 메모리 안전성과 표현력 있는 타입 시스템을 주지만, 상수 시간 실행과 비밀 소거는 보장하지 않는다. `subtle`, `zeroize`, 기계어 검사가 필요하다.
- RustCrypto는 순수 Rust·트레이트 기반의 넓은 생태계로 `no_std`·WASM에 강하고, 크레이트별 감사 상태를 확인해야 한다.
- ring은 BoringSSL 유래의 작고 엄격한 라이브러리지만 2025년 이후 rustls 팀의 보안 유지 보수 체제에 있다. aws-lc-rs는 ring 호환 API에 FIPS 140-3과 ML-KEM을 더했으며 rustls의 기본 공급자다.
- rustls는 레거시를 버린 TLS 구현으로, `CryptoProvider`로 구현을 갈아 끼우며 aws-lc-rs 공급자에서 `X25519MLKEM768`을 기본 우선한다.
- dalek은 커브25519·리스트레토 계열, arkworks는 ZK 연구용 체·곡선·SNARK 모음이다.
- 같은 AEAD를 세 크레이트로 구현해 RFC 8439 벡터로 바이트 단위 일치와 교차 복호를 확인했다. 결과는 같아도 API의 논스 처리·알고리즘 선택·오류 모델이 다르다.
- 크레이트 선택은 고수준 라이브러리에서 시작해 규제, 환경, 알고리즘, 감사 이력, 유지 보수, 의존성 무게 순으로 판단한다.
- 공급망은 RustSec + cargo-audit(알려진 취약점), cargo-deny(정책), cargo-vet(검토 기록), cargo-auditable(배포 바이너리)로 관리한다.

#exercises(
  [`ch66-ecosystem`에 RustCrypto `aes-gcm`, ring, aws-lc-rs 세 구현의 AES-256-GCM을 `Aead256` 트레이트로 추가하고, NIST GCM 테스트 케이스 하나 이상으로 검증하라.],
  [ring의 `SealingKey`와 `NonceSequence`를 써서 64비트 카운터 논스를 생성하는 봉인 키를 만들고, 카운터가 넘칠 때 오류를 내도록 하라. `LessSafeKey`와 비교해 어떤 오용이 막히는가?],
  [`criterion`으로 세 ChaCha20-Poly1305 구현의 처리량을 16 B, 1 KiB, 64 KiB 메시지에 대해 측정하라. 결과를 해석하고, 측정 환경(CPU, 컴파일 옵션)을 함께 기록하라.],
  [다음 두 비교 함수 중 어느 것이 안전한지, 그리고 LLVM이 안전한 쪽을 불안전하게 만들 수 있는 이유를 설명하라: `a == b` 와 `a.iter().zip(b).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0`.],
  [자신의 Rust 프로젝트(또는 이 책의 crate 하나)에 `cargo audit`와 `cargo deny check`를 실행하고, 결과에서 경고 하나를 골라 대응 방안을 적어라.],
  [rustls 클라이언트를 만들어 `X25519MLKEM768`을 지원하는 공개 서버에 접속하고, 협상된 키 교환 그룹을 출력하라. `prefer-post-quantum` 기능을 끄면 무엇이 바뀌는가?],
  [ed25519-dalek 1.x의 이중 공개 키 오라클(RUSTSEC-2022-0093)이 비밀 키를 어떻게 노출하는지 Ed25519 서명 식(37장)으로 유도하고, 2.x API가 이를 어떻게 막는지 설명하라.],
  [여러분 조직이 (가) FIPS 140-3 필요, (나) ARM Cortex-M4 펌웨어, (다) ZK 증명 프로토타입이라는 세 프로젝트를 진행한다. 이 장의 의사결정 흐름에 따라 각각의 크레이트 조합을 고르고 근거를 적어라.],
)

=== 더 읽을거리

- RustCrypto 프로젝트, https://github.com/RustCrypto — 각 저장소 README의 감사 정보.
- B. Smith 외, ring, https://github.com/briansmith/ring 및 RUSTSEC-2025-0007 권고 본문.
- AWS, aws-lc-rs 문서와 AWS-LC 저장소.
- rustls 매뉴얼(`rustls::manual`) — 설계 근거, 기본값, 공급자 모델.
- dalek-cryptography, curve25519-dalek 문서 및 RUSTSEC-2024-0344.
- arkworks, https://arkworks.rs.
- RustSec Advisory Database, https://rustsec.org.
- Embark Studios, cargo-deny; Mozilla, cargo-vet 문서.
- Project Wycheproof, C2SP 저장소.
