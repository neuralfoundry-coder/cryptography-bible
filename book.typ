#import "/theme/template.typ": *

#show: book.with(title: "암호학 바이블", subtitle: "고전에서 양자 이후까지, Rust로 구현하는 암호학의 모든 것", author: "neuralfoundry-coder")

// 표지 — 배경은 figures/cover.svg (직접 생성한 오리지널 벡터 아트)
#page(header: none, footer: none, margin: 0pt, background: image("/figures/cover.svg", width: 100%, height: 100%))[
  #set par(first-line-indent: 0pt, justify: false)
  #place(top + left, dx: 16mm, dy: 22mm)[
    #text(9pt, fill: rgb("#f7d774"), tracking: 3pt, weight: "bold")[THE CRYPTOGRAPHY BIBLE]
    #v(2mm)
    #line(length: 30mm, stroke: 0.8pt + rgb("#f7d774"))
  ]
  #place(bottom + left, dx: 16mm, dy: -40mm)[
    #text(46pt, fill: white, weight: "bold", tracking: -1pt)[암호학] \
    #v(-8mm)
    #text(46pt, fill: white, weight: "bold", tracking: -1pt)[바이블]
    #v(4mm)
    #text(12pt, fill: rgb("#cfe8ff"))[고전에서 양자 이후까지, \ Rust로 구현하는 암호학의 모든 것]
    #v(5mm)
    #text(8.5pt, fill: rgb("#9ad7ff"), tracking: 1pt)[CLASSICAL · SYMMETRIC · PUBLIC-KEY · ZERO-KNOWLEDGE · POST-QUANTUM]
  ]
  #place(bottom + left, dx: 16mm, dy: -24mm)[#text(13pt, fill: white, weight: "semibold")[neuralfoundry-coder 지음]]
  #place(bottom + left, dx: 16mm, dy: -4.5mm)[#text(8pt, fill: rgb("#f7d774"), tracking: 2pt)[FIRST EDITION · 2026]]
  #place(bottom + right, dx: -16mm, dy: -4.5mm)[#text(7.5pt, fill: rgb("#9ad7ff"))[github.com/neuralfoundry-coder/cryptography-bible]]
]

// 판권면
#page(header: none, footer: none)[
  #set par(first-line-indent: 0pt)
  #v(1fr)
  #text(14pt, weight: "bold")[암호학 바이블] \
  #text(9.5pt)[고전에서 양자 이후까지, Rust로 구현하는 암호학의 모든 것]
  #v(4mm)
  #line(length: 100%, stroke: 0.5pt + gray)
  #set text(9pt)
  #grid(columns: (28mm, 1fr), row-gutter: 6pt,
    [지은이], [neuralfoundry-coder #text(fill: gray.darken(20%))[· #link("https://www.yatavai.com/")[YATAV] CPO]],
    [초판 발행], [2026년],
    [소스·예제 코드], [#link("https://github.com/neuralfoundry-coder/cryptography-bible")[https://github.com/neuralfoundry-coder/cryptography-bible]],
    [오류 제보], [#link("https://github.com/neuralfoundry-coder/cryptography-bible/issues")[https://github.com/neuralfoundry-coder/cryptography-bible/issues]],
  )
  #v(3mm)
  #text(8.5pt, fill: gray.darken(30%))[*지은이 소개* — 낮에는 #link("https://www.yatavai.com/")[YATAV (yatavai.com)]에서 CPO로 제품을 만들고, 밤에는 암호를 풀고 다시 짠다. 좋은 제품이 사용자의 신뢰 위에 서듯, 좋은 시스템은 올바른 암호 위에 선다고 믿는다.]
  #v(2mm)
  #text(8.5pt, fill: gray.darken(30%))[이 책의 모든 Rust 예제는 위 저장소의 `code/crates/` 에 있으며 `cargo test` 로 검증되었다. 표지와 본문의 모든 도식은 저자가 직접 제작한 벡터 그래픽이다. 본문 서체: Pretendard (SIL Open Font License).]
  #line(length: 100%, stroke: 0.5pt + gray)
]

#include "parts/preface.typ"

#page(header: none, footer: none)[
  #outline(title: [차례], depth: 2, indent: auto)
]

#counter(page).update(1)
#context [#metadata(here().page()) <body-start>]

#part(1, [기초], [암호학을 읽는 데 필요한 언어: 정수론, 대수, 확률, 복잡도])
#include "parts/p01/ch01.typ"
#include "parts/p01/ch02.typ"
#include "parts/p01/ch03.typ"
#include "parts/p01/ch04.typ"
#include "parts/p01/ch05.typ"
#include "parts/p01/ch06.typ"

#part(2, [고전 암호], [손과 기계의 암호, 그리고 그것을 깬 사람들])
#include "parts/p02/ch07.typ"
#include "parts/p02/ch08.typ"
#include "parts/p02/ch09.typ"
#include "parts/p02/ch10.typ"
#include "parts/p02/ch11.typ"
#include "parts/p02/ch12.typ"

#part(3, [대칭 암호], [스트림에서 블록, AEAD까지 현대 대칭 암호의 모든 것])
#include "parts/p03/ch13.typ"
#include "parts/p03/ch14.typ"
#include "parts/p03/ch15.typ"
#include "parts/p03/ch16.typ"
#include "parts/p03/ch17.typ"
#include "parts/p03/ch18.typ"
#include "parts/p03/ch19.typ"
#include "parts/p03/ch20.typ"
#include "parts/p03/ch21.typ"
#include "parts/p03/ch22.typ"

#part(4, [해시·MAC·KDF], [데이터의 지문과 키의 증류])
#include "parts/p04/ch23.typ"
#include "parts/p04/ch24.typ"
#include "parts/p04/ch25.typ"
#include "parts/p04/ch26.typ"
#include "parts/p04/ch27.typ"
#include "parts/p04/ch28.typ"
#include "parts/p04/ch29.typ"

#part(5, [공개키 암호], [나눠 갖지 않고도 비밀을 지키는 수학])
#include "parts/p05/ch30.typ"
#include "parts/p05/ch31.typ"
#include "parts/p05/ch32.typ"
#include "parts/p05/ch33.typ"
#include "parts/p05/ch34.typ"
#include "parts/p05/ch35.typ"
#include "parts/p05/ch36.typ"
#include "parts/p05/ch37.typ"
#include "parts/p05/ch38.typ"
#include "parts/p05/ch39.typ"

#part(6, [프로토콜], [알고리즘이 모여 시스템이 되는 곳])
#include "parts/p06/ch40.typ"
#include "parts/p06/ch41.typ"
#include "parts/p06/ch42.typ"
#include "parts/p06/ch43.typ"
#include "parts/p06/ch44.typ"
#include "parts/p06/ch45.typ"
#include "parts/p06/ch46.typ"
#include "parts/p06/ch47.typ"
#include "parts/p06/ch48.typ"

#part(7, [고급 암호], [증명하되 드러내지 않고, 계산하되 보지 않는다])
#include "parts/p07/ch49.typ"
#include "parts/p07/ch50.typ"
#include "parts/p07/ch51.typ"
#include "parts/p07/ch52.typ"
#include "parts/p07/ch53.typ"
#include "parts/p07/ch54.typ"
#include "parts/p07/ch55.typ"
#include "parts/p07/ch56.typ"
#include "parts/p07/ch56a.typ"
#include "parts/p07/ch56b.typ"
#include "parts/p07/ch56c.typ"
#include "parts/p07/ch56d.typ"
#include "parts/p07/ch57.typ"

#part(8, [양자 이후 암호], [양자 컴퓨터가 온 뒤에도 살아남을 암호])
#include "parts/p08/ch58.typ"
#include "parts/p08/ch59.typ"
#include "parts/p08/ch60.typ"
#include "parts/p08/ch61.typ"
#include "parts/p08/ch62.typ"
#include "parts/p08/ch63.typ"
#include "parts/p08/ch64.typ"
#include "parts/p08/ch65.typ"

#part(9, [실전 암호 엔지니어링], [올바른 알고리즘을 올바르게 쓰는 법])
#include "parts/p09/ch66.typ"
#include "parts/p09/ch67.typ"
#include "parts/p09/ch68.typ"
#include "parts/p09/ch69.typ"
#include "parts/p09/ch70.typ"
#include "parts/p09/ch71.typ"
#include "parts/p09/ch72.typ"
#include "parts/p09/ch73.typ"

#part(10, [미래와 응용], [암호가 만드는 다음 세계])
#include "parts/p10/ch74.typ"
#include "parts/p10/ch75.typ"
#include "parts/p10/ch76.typ"
#include "parts/p10/ch77.typ"
#include "parts/p10/ch78.typ"
#include "parts/p10/ch79.typ"
#include "parts/p10/ch80.typ"

#include "parts/appendix.typ"
#include "parts/index.typ"
