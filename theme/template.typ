// 암호학 바이블 — 조판 테마
#let accent = rgb("#1f4e79")
#let accent2 = rgb("#c0392b")
#let soft = rgb("#eef3f8")

// 보충 장(56A 등)을 위한 장 표시 이름. none 이면 일반 번호.
#let chap-label = state("chap-label", none)
#let chap-num() = { let l = chap-label.get(); if l != none { l } else { str(counter(heading).get().first()) } }

#let body-font = ("Pretendard", "Apple SD Gothic Neo")
#let code-font = ("Menlo", "Apple SD Gothic Neo")

#let book(title: "", subtitle: "", author: "", body) = {
  set document(title: title, author: author)
  set page(
    width: 182mm, height: 257mm,          // B5 (국내 기술서 표준 판형)
    margin: (inside: 24mm, outside: 18mm, top: 22mm, bottom: 22mm),
    header: context {
      let p = here().page()
      let hs = query(selector(heading.where(level: 1, outlined: true)).before(here())).filter(h => h.numbering != none)
      if hs.len() > 0 and p > 2 {
        set text(8pt, fill: gray.darken(30%))
        if calc.even(p) [#title #h(1fr)] else [#h(1fr) #hs.last().body]
        v(-6pt); line(length: 100%, stroke: 0.4pt + gray)
      }
    },
    footer: context {
      set text(8.5pt, fill: gray.darken(30%))
      let p = counter(page).display()
      if calc.even(here().page()) [#p #h(1fr)] else [#h(1fr) #p]
    },
  )
  set text(font: body-font, size: 10.5pt, lang: "ko", region: "KR")
  set par(justify: true, leading: 0.95em, first-line-indent: (amount: 1em, all: false), spacing: 1.25em)
  show raw: set text(font: code-font, size: 8.6pt)
  show math.equation: set text(font: "New Computer Modern Math")
  set heading(numbering: "1.1")
  show heading.where(level: 1): it => {
    pagebreak(weak: true, to: "odd")
    block(above: 30mm, below: 14mm, width: 100%)[
      #set par(first-line-indent: 0pt)
      #if it.numbering != none [#text(11pt, fill: accent, weight: "bold")[CHAPTER #context chap-num()] \ ]
      #text(24pt, weight: "bold", it.body)
      #v(-4pt)
      #line(length: 100%, stroke: 1.2pt + accent)
    ]
  }
  show heading.where(level: 2): it => block(above: 1.8em, below: 1em, text(14pt, weight: "bold", fill: accent, it))
  show heading.where(level: 3): it => block(above: 1.4em, below: 0.8em, text(11.5pt, weight: "bold", it))
  show table: set block(breakable: false)
  show raw.where(block: true): it => block(
    fill: rgb("#f6f8fa"), stroke: (left: 2.5pt + accent), inset: (x: 9pt, y: 8pt),
    radius: 2pt, width: 100%, breakable: true, it)
  set figure(gap: 8pt, numbering: (..n) => context { chap-num() + "." + n.pos().map(str).join(".") })
  show heading.where(level: 1): it => { counter(figure.where(kind: image)).update(0); counter(figure.where(kind: table)).update(0); counter(figure.where(kind: raw)).update(0); it }
  show figure.caption: set text(9pt, fill: gray.darken(40%))
  body
}

#let part(n, name, blurb) = {
  pagebreak(to: "odd")
  set page(header: none, footer: none, fill: accent)
  set par(first-line-indent: 0pt)
  v(70mm)
  text(14pt, fill: white.darken(15%))[PART #n]
  linebreak()
  text(30pt, fill: white, weight: "bold", name)
  v(10mm)
  text(11pt, fill: white.darken(10%), blurb)
}

#let callout(kind, color, icon, body) = block(above: 1.2em, below: 1.2em,
  width: 100%, fill: color.lighten(88%), stroke: (left: 3pt + color),
  inset: 10pt, radius: 2pt, breakable: true,
  { set par(first-line-indent: 0pt); [#text(weight: "bold", fill: color)[#icon #kind] \ #body] })

#let definition(t, body) = callout("정의 — " + t, accent, "▣", body)
#let theorem(t, body) = callout("정리 — " + t, rgb("#6c3483"), "◆", body)
#let warning(body) = callout("주의", accent2, "⚠", body)
#let history(body) = callout("역사 노트", rgb("#9a7d0a"), "✎", body)
#let lab(t, body) = callout("Rust 실습 — " + t, rgb("#1e8449"), "⚙", body)

#let objectives(..items) = block(fill: soft, inset: 12pt, radius: 3pt, width: 100%)[
  #text(weight: "bold", fill: accent)[이 장에서 배우는 것]
  #list(..items.pos())
]

#let repo = "https://github.com/neuralfoundry-coder/cryptography-bible"
#let code-file(path, lang: "rust") = {
  raw(read(path), lang: lang, block: true)
  v(-6pt)
  align(right, text(7.5pt, fill: gray.darken(20%))[↗ #link(repo + "/blob/main" + path)[`github: ` + path.trim("/", at: start)]])
}

#let exercises(..items) = [
  == 연습문제
  #enum(numbering: "1.", ..items.pos())
]

// 보충 장: #supplement-chapter("56A")[= 제목 ...본문...]
// 앞 장 번호를 유지한 채 "56A", "56A.1" 형식으로 번호를 매기고, 끝나면 카운터를 되돌린다.
#let supplement-chapter(label, base, body) = {
  chap-label.update(label)
  counter(heading).update(base - 1)
  {
    set heading(numbering: (..n) => {
      let v = n.pos()
      if v.len() == 1 { label } else { label + "." + v.slice(1).map(str).join(".") }
    })
    body
  }
  chap-label.update(none)
  counter(heading).update(base)
}
