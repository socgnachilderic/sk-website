// What the site's PDFs share: the data they read, the site's colours and its
// type. Each template comes after it. Everything printed comes from
// `data.json`, read as data: no text of a content is ever read as markup.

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
