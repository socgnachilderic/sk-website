
// An article or a workshop as a PDF: the blocks of its page, in the same
// order and the same words, in the site's type and colours. It follows
// `base.typ` and `formula.typ`.

#let tint = rgb("#F1EFEA")
#let words = data.words

#set document(title: data.title, author: data.name)
#set page(
  paper: "a4",
  margin: (x: 24mm, top: 20mm, bottom: 22mm),
  footer: context {
    set text(size: 6.6pt)
    grid(
      columns: (1fr, auto),
      label(link(data.address)[#data.address_label]),
      label(counter(page).display("1 / 1", both: true)),
    )
  },
)
// What the site's type does not draw (arrows, signs) comes from the other.
#set text(font: (..sans, math-font), size: 10pt, fill: ink, lang: data.lang)
#set par(leading: 0.72em, spacing: 1.15em)
#set list(marker: text(fill: accent)[▪], indent: 0pt, body-indent: 2.6mm, spacing: 0.9em)
#set enum(
  numbering: n => text(fill: accent, weight: 600, [#n.]),
  indent: 0pt,
  body-indent: 2.6mm,
  spacing: 0.9em,
)
#show math.equation: set text(font: math-font, size: 1.06em)
#show raw: set text(font: (..mono-font, math-font), size: 7.6pt)
#show heading: set text(font: display-font, weight: 700, tracking: -0.02em)
#show heading.where(level: 1): set text(size: 25pt)
#show heading.where(level: 2): set text(size: 15pt)
#show heading.where(level: 3): set text(size: 11.4pt)
#show heading.where(level: 1): set block(below: 5mm)
#show heading.where(level: 2): set block(above: 9mm, below: 3.6mm)
#show heading.where(level: 3): set block(above: 6mm, below: 3mm)

// The site's sans has no italic: each word leans, so that lines still break.
#let leaning(body) = {
  show regex("\S+"): word => box(skew(ax: -10deg, word))
  body
}

#let absolute(href) = {
  if href.starts-with("/") {
    data.origin + href
  } else if href.starts-with("#") {
    data.address + href
  } else {
    href
  }
}

#let inline(parts) = {
  parts
    .map(part => {
      if part.type == "text" {
        part.text
      } else if part.type == "strong" {
        strong(inline(part.children))
      } else if part.type == "emphasis" {
        leaning(inline(part.children))
      } else if part.type == "code" {
        box(fill: tint, inset: (x: 2pt), outset: (y: 2.4pt), radius: 2pt, raw(part.text))
      } else if part.type == "link" {
        link(absolute(part.href), text(fill: accent, inline(part.children)))
      }
    })
    .join()
}

#let captioned(body, caption) = block(
  width: 100%,
  above: 6mm,
  below: 6mm,
  breakable: false,
  {
    align(center, body)
    if caption != none {
      v(1mm)
      align(center, text(size: 8.4pt, fill: graphite, caption))
    }
  },
)

#let sheet(body, bar: rule, fill: none) = block(
  width: 100%,
  above: 5mm,
  below: 5mm,
  inset: (left: 4.4mm, right: 4mm, y: 3.4mm),
  fill: fill,
  stroke: (left: 2pt + bar),
  body,
)

#let fact(name, body) = {
  label(name)
  v(1.5mm, weak: true)
  body
}

#let shown(part) = {
  if part.type == "heading" {
    heading(level: part.level, part.text)
  } else if part.type == "paragraph" {
    par(inline(part.children))
  } else if part.type == "list" {
    let kind = if part.ordered { enum } else { list }
    kind(..part.items.map(inline))
  } else if part.type == "quote" {
    sheet(bar: accent, text(font: display-font, weight: 700, size: 11.6pt, inline(part.children)))
  } else if part.type == "code" {
    block(
      width: 100%,
      above: 5mm,
      below: 5mm,
      inset: 3.6mm,
      radius: 3pt,
      fill: tint,
      {
        set par(leading: 0.62em)
        raw(part.source, lang: part.language, block: true)
      },
    )
  } else if part.type == "image" {
    captioned(image(part.image, alt: part.alt), part.caption)
  } else if part.type == "drawing" {
    captioned(image(bytes(part.svg), format: "svg", alt: part.alt), part.caption)
  } else if part.type == "formula" {
    captioned(math.equation(block: true, alt: part.alt, formula(part.tree)), part.caption)
  } else if part.type == "missing" {
    sheet(text(fill: graphite, part.alt))
  } else if part.type == "callout" {
    let bar = if part.tone == "note" { graphite } else { accent }
    sheet(bar: bar, fill: tint, {
      label(words.tones.at(part.tone), fill: bar)
      for paragraph in part.paragraphs { par(inline(paragraph)) }
    })
  } else if part.type == "key_figure" {
    block(above: 6mm, below: 6mm, breakable: false, {
      text(font: display-font, weight: 700, size: 24pt, fill: accent, part.value)
      v(2.2mm, weak: true)
      text(fill: graphite, part.label)
    })
  } else if part.type == "decision" {
    sheet(bar: ink, {
      fact(words.decision, strong(part.choice))
      parbreak()
      fact(words.reason, part.reason)
      if part.alternatives != none {
        parbreak()
        fact(words.alternatives, part.alternatives)
      }
    })
  } else if part.type == "before_after" {
    block(above: 5mm, below: 5mm, breakable: false, grid(
      columns: (1fr, 1fr),
      column-gutter: 4mm,
      stroke: (left: 2pt + rule),
      inset: (left: 4mm, y: 2mm),
      fact(words.before, part.before),
      fact(words.after, part.after),
    ))
  } else if part.type == "timeline" {
    block(above: 5mm, below: 5mm, grid(
      columns: (auto, 1fr),
      column-gutter: 6mm,
      row-gutter: 3.4mm,
      ..part.steps.map(step => (mono(step.when, fill: accent), step.what)).flatten(),
    ))
  } else if part.type == "technology" {
    sheet({
      label(words.technology)
      v(1.5mm, weak: true)
      if part.link != none { link(part.link, strong(part.name)) } else { strong(part.name) }
      if part.note != none {
        linebreak()
        part.note
      }
    })
  }
}

#label(data.kind, fill: accent)
#v(1mm)
#heading(level: 1, data.title)
#if data.summary != none {
  text(size: 11.6pt, fill: graphite, data.summary)
}
#v(1mm)
#mono((data.name, ..data.dates).join(" · "))
#v(1.6mm)
#line(length: 100%, stroke: 0.7pt + ink)
#v(3mm)

#for part in data.parts { shown(part) }
