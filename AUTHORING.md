# 집필 지침 (모든 집필 에이전트 필독)

책: 『암호학 바이블』. 한국어, 상용 출판 수준, 총 2000쪽(80장, **장당 22–28쪽**). Typst 조판.
견본 장: `parts/p01/ch01.typ` (분량은 견본보다 3배 이상 길게 쓴다). 목차: `toc.tsv`. 테마: `theme/template.typ`.

## 장 파일 규칙
- 파일: `parts/pNN/chMM.typ`. 첫 줄 `#import "/theme/template.typ": *`, 그다음 `= 제목` (장 제목은 하나뿐인 레벨 1 제목).
- 구성 순서: `#objectives(...)` → `#history[...]` 도입 일화 → 본문 섹션 6–10개(`==`, `===`) → Rust 실습 → 공격·함정(`#warning`) → `== 요약` → `#exercises(...)` (6–10문제) → `=== 더 읽을거리`.
- 사용 가능한 박스: `#definition("이름")[...]`, `#theorem("이름")[...]`, `#warning[...]`, `#history[...]`, `#lab("제목")[...]`, `#code-file("/code/crates/chMM-xxx/src/....rs")`.
- 수식은 Typst 수식 문법(`$ ... $`). LaTeX 문법(`\frac`, `\mathbb`)은 쓰지 않는다. 예: `$a^(p-1) equiv 1 mod p$`, `$ZZ_p^*$`, `$frac(a, b)$`, `$xor$`, `$cal(K)$`.
- Typst 특수문자 주의: 본문의 `#`, `$`, `@`, `<`, `*`, `_`는 `\#` 처럼 이스케이프. `@`로 시작하는 참조는 실제 label이 있을 때만.
- 표는 `#table(...)` 또는 `#figure(table(...), caption: [...])`.

## 시각 자료 (지루하지 않게) — 장마다 최소 3개
- **SVG 도식 최소 2개**: `figures/chMM/이름.svg`에 손으로 작성. viewBox 사용, font-family="Pretendard, sans-serif", 이모지 금지(렌더 안 됨), 색상 팔레트: 주색 #1f4e79, 강조 #c0392b, 녹색 #1e8449, 황색 #9a7d0a, 보라 #6c3483, 연한 배경 #eef3f8. 삽입: `#figure(image("/figures/chMM/x.svg", width: 90%), caption: [...])`.
- 알고리즘 흐름, 라운드 구조, 프로토콜 메시지 순서도(시퀀스 다이어그램), 공격 개념도, 비교표 등을 다양하게.
- 각 섹션이 텍스트만 2쪽 넘게 이어지지 않게 표·도식·코드·박스를 섞는다.

## Rust 예제 — 장마다 1개 이상
- Crate: `code/crates/chMM-짧은영문/` — **독립 패키지**: Cargo.toml 에 `edition = "2021"` 과 빈 `[workspace]` 테이블을 반드시 넣고, `code/rustfmt.toml`을 crate 폴더에 복사한다(`ch01-overview` 참고). 라이브러리 + `#[cfg(test)]` 테스트. 가능하면 **공식 테스트 벡터**(RFC/NIST)로 검증.
- 학습용 직접 구현과, 실전용 크레이트(RustCrypto: aes, chacha20poly1305, sha2, sha3, hkdf, argon2, ed25519-dalek, x25519-dalek, p256, rsa, ml-kem, ml-dsa, slh-dsa, blake3 등) 사용 예를 구분해서 보여 준다. 최신 안정 버전 사용, 컴파일 실패 시 버전 조정.
- 한 줄 76자 이내(한글은 2자로 셈 — 주석을 짧게 끊는다). `cargo fmt` 적용(`code/rustfmt.toml`).
- 책에 넣을 때 `#code-file(...)`로 파일을 그대로 포함(길면 파일을 여러 개로 나눠 부분별로 설명). 실행 결과는 ```text 블록.
- 무거운 크레이트(tfhe, arkworks 등)는 빌드가 오래 걸리면 핵심 개념을 직접 작게 구현한다.

## 반드시 지킬 것 (환경)
- 빌드는 `/Volumes/BuildSpace`. `code/target`은 symlink — **절대 `rm -rf`로 target을 지우지 않는다**. cargo는 직접 부르지 말고 스크립트를 쓴다(공용 target을 BuildSpace에 둔다).
- 테스트: `./scripts/ctest.sh chMM-xxx` (fmt + test). 미리보기: `./scripts/preview.sh parts/pNN/chMM.typ` (쪽수 출력). 둘 다 통과해야 완료.
- 다른 에이전트가 동시에 작업한다. **자기 장 파일, 자기 figures/chMM, 자기 crate만** 만지고 `book.typ`, `theme/`, 다른 장, 다른 crate는 수정하지 않는다.
- 2025–2026 최신 내용(표준 번호, 공격, 사건)은 WebSearch로 확인. 불확실한 사실은 쓰지 않는다. 날조된 인용·수치 금지.

## 문체
- 해라체 평서문("~다"). 전문용어는 첫 등장 시 한글(영문) 병기. 명확하고 친절하게, 직관 → 정의 → 예 → 구현 → 함정 순서.
- 역사 일화·실제 사고 사례를 적극 활용해 읽는 재미를 준다.

## 앞선 에이전트들이 겪은 함정
- SVG 안의 ⊕ 등 특수 기호는 Pretendard에 없어 깨질 수 있다 → 원+십자선을 직접 그린다. `<`는 `&lt;`로 이스케이프.
- Typst 수식 안 한글은 `"한글"` 따옴표 문자열로 쓴다. 없는 기호 이름(boxplus 등)은 컴파일 오류 → `plus.square` 등 확인.
- 예제 실행(`examples/`)이 필요하면 `CARGO_TARGET_DIR=/Volumes/BuildSpace/out/crypto-book-target cargo run --example x` (crate 폴더에서).
- 확인 안 된 수치·사건은 넣지 않는다. 고친 뒤 PNG로 렌더해 도식을 눈으로 확인하면 좋다.

## 보충 장 (56A–56D 등)
- 파일 전체를 `#supplement-chapter("56A", 56)[ ... ]` 로 감싼다(첫 줄 import 다음). 안의 `= 제목`이 "CHAPTER 56A"가 되고 절·그림은 56A.1 식으로 번호가 붙는다.
- 도식 폴더 `figures/ch56a/`, crate `code/crates/ch56a-xxx/` 처럼 소문자 접미사.
- 미리보기도 동일: `./scripts/preview.sh parts/p07/ch56a.typ`.

## 디자인·찾아보기 (3차)
- 표는 `stroke: tbl-stroke, fill: tbl-fill` (가로줄만, 머리행 강조)을 쓴다. 장 머리는 템플릿의 `opener`가 그린다.
- 전체 빌드는 `./scripts/build-index.sh` — PDF 빌드 → 부록 C 표제어를 본문에서 찾아 `data/index.json` 생성 → 재빌드. 용어를 찾아보기에 넣으려면 부록 C의 `gloss`에 추가한다.
