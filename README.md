# 암호학 바이블 (The Cryptography Bible)

고전에서 양자 이후까지, Rust로 구현하는 암호학의 모든 것 — neuralfoundry-coder 지음

- 10부 80장, 약 2000쪽 (집필 진행 중 — `PROGRESS.md`)
- 조판: [Typst](https://typst.app), 모든 도식은 직접 제작한 SVG
- 예제: `code/crates/chNN-*` (장별 독립 Rust 패키지, `cargo test` 검증)

## 빌드
```sh
brew install typst          # Pretendard 폰트 필요
typst compile --root . book.typ build/cryptography-bible.pdf
./scripts/ctest.sh ch01-overview   # 예제 테스트
```
