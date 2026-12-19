// A sent presentation as a PDF: the same parts, in the same order and the
// same words as its page, in the site's type and colours. Everything it
// prints comes from `data.json`, read as data: no text of the presentation
// is ever read as markup.

#let data = json("data.json")

#let accent = rgb("#D7261E")
#let ink = rgb("#111110")
#let graphite = rgb("#55534E")
#let rule = rgb("#D8D6D0")

#let sans = ("Albert Sans", "Albert Sans Ext")
#let display-font = ("Familjen Grotesk", "Familjen Grotesk Ext")
#let mono-font = ("Martian Mono", "Martian Mono Ext")

#let mono(body, fill: graphite) = text(
  font: mono-font,
  size: 6.6pt,
  weight: 500,
  tracking: 0.04em,
  fill: fill,
  body,
)
#let label(body, fill: graphite) = mono(upper(body), fill: fill)
#let display(body, size) = text(
  font: display-font,
  weight: 700,
  size: size,
  tracking: -0.02em,
  body,
)

#set document(title: data.label + " · " + data.name, author: data.name)
#set page(
  paper: "a4",
  margin: (x: 18mm, top: 16mm, bottom: 20mm),
  footer: context {
    set text(size: 6.6pt)
    grid(
      columns: (1fr, auto),
      label(link(data.site)[#data.site_label]),
      label(counter(page).display("1 / 1", both: true)),
    )
  },
)
#set text(font: sans, size: 9.6pt, fill: ink, lang: data.lang)
#set par(leading: 0.64em)
#show link: set text(fill: ink)

#let section-heading(body) = {
  v(7mm)
  label(body, fill: accent)
  v(1.6mm)
  line(length: 100%, stroke: 0.4pt + rule)
  v(3.4mm)
}

// The title block: what was sent and to whom it speaks, then the contact.
#grid(
  columns: (1fr, auto),
  column-gutter: 10mm,
  {
    label(data.label, fill: accent)
    v(2.4mm)
    display(data.name, 25pt)
    if data.title != none {
      v(1.6mm)
      text(weight: 600, fill: accent, size: 10.5pt, data.title)
    }
    if data.tagline != none {
      v(1.2mm)
      text(fill: graphite, size: 9pt, data.tagline)
    }
  },
  align(right + bottom, {
    mono(link("mailto:" + data.email)[#data.email])
    linebreak()
    if data.phone != none {
      mono(link(data.phone.href)[#data.phone.text])
      linebreak()
    }
    mono(data.sent)
  }),
)
#v(4.6mm)
#line(length: 100%, stroke: 0.7pt + ink)

#if data.hook != none {
  v(5mm)
  block(
    inset: (left: 4.4mm, y: 1.2mm),
    stroke: (left: 2pt + accent),
    text(size: 10.6pt, data.hook),
  )
}

#if data.summary != none {
  section-heading(data.profile_heading)
  data.summary
}

#section-heading(data.parts_heading)

#for part in data.parts {
  block(
    breakable: true,
    grid(
      columns: (34mm, 1fr),
      column-gutter: 6mm,
      {
        label(part.kind, fill: accent)
        for line in part.when {
          linebreak()
          mono(line)
        }
      },
      {
        let title = if part.link != none { link(part.link, part.title) } else { part.title }
        display(title, 11.6pt)
        if part.at != none {
          v(0.8mm)
          text(fill: graphite, size: 9pt, part.at)
        }
        if part.summary != none {
          v(1.6mm)
          part.summary
        }
        if part.highlights.len() > 0 {
          v(1mm)
          list(marker: text(fill: accent)[–], indent: 0pt, body-indent: 3mm, ..part.highlights)
        }
        if part.tags.len() > 0 {
          v(1.8mm)
          part.tags.map(tag => box(
            inset: (x: 1.6mm, y: 1mm),
            radius: 2pt,
            stroke: 0.4pt + rule,
            mono(tag),
          )).join(h(1.4mm))
        }
      },
    ),
  )
  v(4.8mm)
}
