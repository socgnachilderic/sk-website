
// A formula, from the tree the server reads in its LaTeX: each node says
// what it is (`is`), and is composed with Typst's own mathematics.

#let math-font = "New Computer Modern Math"

// What aligns the lines of a formula, as `&` does in its own notation.
#let align-point = $&$.body

#let glyph(text) = text.clusters().map(symbol).join()

#let math-styles = (
  bold: math.bold,
  italic: math.italic,
  upright: math.upright,
  cal: math.cal,
  frak: math.frak,
  bb: math.bb,
  mono: math.mono,
  sans: math.sans,
  display: math.display,
  text: math.inline,
  script: math.script,
  script_script: math.sscript,
)

#let braces = (
  over: (
    line: math.overline,
    brace: math.overbrace,
    bracket: math.overbracket,
    paren: math.overparen,
    shell: math.overshell,
  ),
  under: (
    line: math.underline,
    brace: math.underbrace,
    bracket: math.underbracket,
    paren: math.underparen,
    shell: math.undershell,
  ),
)

#let formula(node) = {
  // Something unseen between the letters: side by side, `ab` would be read as
  // one word and set upright.
  let row(nodes) = nodes.map(formula).join(metadata(none))
  let maybe(node) = if node != none { formula(node) }

  if node.is == "row" {
    row(node.children)
  } else if node.is == "symbol" {
    let drawn = glyph(node.text)
    if node.stretchy { drawn = math.stretch(drawn) }
    if node.class == none { drawn } else { math.class(node.class, drawn) }
  } else if node.is == "words" {
    text(font: sans, node.text)
  } else if node.is == "number" {
    text(node.text)
  } else if node.is == "function" {
    math.op(text(node.text))
  } else if node.is == "delimiter" {
    math.lr(size: node.size * 1em, math.class(node.class, glyph(node.text)))
  } else if node.is == "fenced" {
    let fence(class, text) = if text != none { math.class(class, glyph(text)) }
    math.lr(fence("opening", node.open) + row(node.children) + fence("closing", node.close))
  } else if node.is == "fraction" {
    let (above, below) = (formula(node.above), formula(node.below))
    if node.bar {
      math.frac(above, below)
    } else {
      math.vec(delim: none, above, below)
    }
  } else if node.is == "root" {
    math.root(maybe(node.index), formula(node.body))
  } else if node.is == "scripts" {
    let base = formula(node.base)
    let placed = if node.place == "beside" {
      math.scripts(base)
    } else {
      math.limits(base, inline: node.place == "stacked")
    }
    let sides = (:)
    if node.above != none { sides.t = formula(node.above) }
    if node.below != none { sides.b = formula(node.below) }
    math.attach(placed, ..sides)
  } else if node.is == "accent" {
    math.accent(formula(node.base), node.mark)
  } else if node.is == "brace" {
    braces.at(node.side).at(node.shape)(formula(node.base))
  } else if node.is == "styled" {
    node.styles.fold(row(node.children), (body, style) => math-styles.at(style)(body))
  } else if node.is == "coloured" {
    let colour = rgb(node.colour)
    let body = row(node.children)
    if node.target == "text" {
      text(fill: colour, body)
    } else if node.target == "border" {
      box(stroke: 0.5pt + colour, inset: 3pt, baseline: 3pt, math.equation(body))
    } else {
      box(fill: colour, inset: 2pt, baseline: 2pt, math.equation(body))
    }
  } else if node.is == "space" {
    h(node.width * 1em)
  } else if node.is == "negated" {
    math.cancel(length: 120%, formula(node.base))
  } else if node.is == "lines" {
    // Columns by pairs, the right side of one against the left of the next.
    math.vec(
      delim: none,
      gap: 0.7em,
      ..node.rows.map(cells => math.display(
        cells
          .enumerate()
          .map(((i, cell)) => {
            if i > 0 { align-point }
            if i > 0 and calc.even(i) { h(2em) }
            formula(cell)
          })
          .join(),
      )),
    )
  } else if node.is == "cases" {
    math.cases(
      reverse: node.reverse,
      ..node.rows.map(cells => cells
        .enumerate()
        .map(((i, cell)) => {
          // An empty column keeps each one aligned on its left.
          if i > 0 { align-point + h(1em) }
          align-point
          formula(cell)
        })
        .join()),
    )
  } else if node.is == "matrix" {
    let sides = (
      left: cell => align-point + cell,
      center: cell => cell,
      right: cell => cell + align-point,
    )
    math.mat(
      delim: none,
      augment: if node.across.len() + node.down.len() > 0 {
        (hline: node.across, vline: node.down, stroke: 0.4pt)
      },
      ..node.rows.map(cells => cells
        .enumerate()
        .map(((i, cell)) => sides.at(node.columns.at(i, default: "center"))(formula(cell)))),
    )
  }
}
