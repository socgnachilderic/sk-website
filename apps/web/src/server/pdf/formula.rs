//! A LaTeX formula as the tree the PDF's template composes
//! (`apps/web/pdf/formula.typ`), read by the parser that draws it on the
//! page: what a page shows, its PDF shows. The tree is data: nothing of a
//! formula is ever read as Typst code.

use std::iter::Peekable;
use std::vec::IntoIter;

use pulldown_latex::event::{
    ArrayColumn, ColorTarget, ColumnAlignment, Content, DelimiterSize, DelimiterType, Dimension,
    DimensionUnit, EnvironmentFlow, Event, Font, Grouping, ScriptPosition, ScriptType, StateChange,
    Style, Visual,
};
use pulldown_latex::{Parser, Storage};
use serde::Serialize;

/// A part of a formula, named as the template reads it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub(super) enum Node {
    Row {
        children: Vec<Node>,
    },
    Symbol {
        text: String,
        /// Its spacing, when it is not a letter.
        class: Option<&'static str>,
        stretchy: bool,
    },
    Words {
        text: String,
    },
    Number {
        text: String,
    },
    Function {
        text: String,
    },
    /// A delimiter of a size of its own (`\big(`), in ems.
    Delimiter {
        text: String,
        class: &'static str,
        size: f32,
    },
    /// Delimiters as high as what they hold.
    Fenced {
        open: Option<char>,
        close: Option<char>,
        children: Vec<Node>,
    },
    Fraction {
        above: Box<Node>,
        below: Box<Node>,
        bar: bool,
    },
    Root {
        body: Box<Node>,
        index: Option<Box<Node>>,
    },
    Scripts {
        base: Box<Node>,
        above: Option<Box<Node>>,
        below: Option<Box<Node>>,
        /// `beside`, `stacked`, or `movable`: stacked in a displayed formula.
        place: &'static str,
    },
    Accent {
        base: Box<Node>,
        mark: char,
    },
    /// A line or a brace over or under its base.
    Brace {
        base: Box<Node>,
        side: &'static str,
        shape: &'static str,
    },
    Styled {
        styles: &'static [&'static str],
        children: Vec<Node>,
    },
    Coloured {
        target: &'static str,
        /// `#rrggbb`.
        colour: String,
        children: Vec<Node>,
    },
    Space {
        /// In ems.
        width: f32,
    },
    Negated {
        base: Box<Node>,
    },
    /// Lines aligned on their `&`.
    Lines {
        rows: Vec<Vec<Node>>,
    },
    Cases {
        reverse: bool,
        rows: Vec<Vec<Node>>,
    },
    Matrix {
        rows: Vec<Vec<Node>>,
        columns: Vec<&'static str>,
        /// The rows and the columns after which a rule is drawn.
        across: Vec<usize>,
        down: Vec<usize>,
    },
}

/// Reads `source` into its tree.
///
/// # Errors
///
/// What is wrong with the source, as the parser says it.
pub(super) fn read(source: &str) -> Result<Node, String> {
    let storage = Storage::new();
    let events = Parser::new(source, &storage)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    let mut reader = Reader {
        events: events.into_iter().peekable(),
    };
    Ok(row(reader.sequence()))
}

fn row(mut children: Vec<Node>) -> Node {
    if children.len() == 1 {
        children.remove(0)
    } else {
        Node::Row { children }
    }
}

struct Reader<'a> {
    events: Peekable<IntoIter<Event<'a>>>,
}

impl<'a> Reader<'a> {
    /// The elements up to the end of the group or of the cell, which is left
    /// to read. A change of state holds until there.
    fn sequence(&mut self) -> Vec<Node> {
        let mut nodes = Vec::new();

        while let Some(event) = self
            .events
            .next_if(|event| !matches!(event, Event::End | Event::EnvironmentFlow(_)))
        {
            if let Event::StateChange(change) = event {
                let rest = self.sequence();
                nodes.extend(changed(change, rest));
                break;
            }

            nodes.push(self.read(event));
        }

        nodes
    }

    /// The one element that comes next: a base, a script, a numerator.
    fn element(&mut self) -> Node {
        match self.events.next() {
            Some(Event::StateChange(change)) => {
                let next = self.element();
                row(changed(change, vec![next]))
            }
            Some(event) => self.read(event),
            None => row(Vec::new()),
        }
    }

    fn read(&mut self, event: Event<'a>) -> Node {
        match event {
            Event::Content(content) => written(content),
            Event::Begin(grouping) => self.group(grouping),
            Event::Visual(visual) => match visual {
                Visual::SquareRoot => Node::Root {
                    body: Box::new(self.element()),
                    index: None,
                },
                Visual::Root => Node::Root {
                    body: Box::new(self.element()),
                    index: Some(Box::new(self.element())),
                },
                Visual::Fraction(bar) => Node::Fraction {
                    above: Box::new(self.element()),
                    below: Box::new(self.element()),
                    bar: bar.is_none_or(|bar| bar.value > 0.0),
                },
                Visual::Negation => Node::Negated {
                    base: Box::new(self.element()),
                },
            },
            Event::Script { ty, position } => self.scripts(ty, position),
            Event::Space { width, .. } => Node::Space {
                width: width.map_or(0.0, ems),
            },
            // Read by their group, they never come where an element does.
            Event::End | Event::EnvironmentFlow(_) | Event::StateChange(_) => row(Vec::new()),
        }
    }

    fn scripts(&mut self, ty: ScriptType, position: ScriptPosition) -> Node {
        let base = Box::new(self.element());
        let below = (ty != ScriptType::Superscript).then(|| Box::new(self.element()));
        let above = (ty != ScriptType::Subscript).then(|| Box::new(self.element()));

        if position == ScriptPosition::AboveBelow {
            match (above.as_deref(), below.as_deref()) {
                (Some(mark), None) => {
                    if let Some(marked) = marked(&base, mark, "over") {
                        return marked;
                    }
                }
                (None, Some(mark)) => {
                    if let Some(marked) = marked(&base, mark, "under") {
                        return marked;
                    }
                }
                _ => {}
            }
        }

        Node::Scripts {
            base,
            above,
            below,
            place: match position {
                ScriptPosition::Right => "beside",
                ScriptPosition::AboveBelow => "stacked",
                ScriptPosition::Movable => "movable",
            },
        }
    }

    fn group(&mut self, grouping: Grouping) -> Node {
        match grouping {
            Grouping::Normal => {
                let children = self.sequence();
                self.events.next();
                row(children)
            }
            Grouping::LeftRight(open, close) => {
                let children = self.sequence();
                self.events.next();
                Node::Fenced {
                    open,
                    close,
                    children,
                }
            }
            Grouping::Array(columns) => self.array(&columns),
            Grouping::Matrix { alignment } | Grouping::SubArray { alignment } => {
                let (rows, across) = self.rows();
                let columns = rows.iter().map(Vec::len).max().unwrap_or_default();
                Node::Matrix {
                    rows,
                    columns: vec![side(alignment); columns],
                    across,
                    down: Vec::new(),
                }
            }
            Grouping::Cases { left } => Node::Cases {
                reverse: !left,
                rows: self.rows().0,
            },
            Grouping::Equation { .. }
            | Grouping::Align { .. }
            | Grouping::Aligned
            | Grouping::Alignat { .. }
            | Grouping::Alignedat { .. }
            | Grouping::Gather { .. }
            | Grouping::Gathered
            | Grouping::Multline
            | Grouping::Split => Node::Lines {
                rows: self.rows().0,
            },
        }
    }

    fn array(&mut self, columns: &[ArrayColumn]) -> Node {
        let (rows, across) = self.rows();
        let mut sides = Vec::new();
        let mut down = Vec::new();

        for column in columns {
            match column {
                ArrayColumn::Column(alignment) => sides.push(side(*alignment)),
                ArrayColumn::Separator(_) => down.push(sides.len()),
            }
        }

        // A rule is only drawn between two columns.
        down.retain(|after| (1..sides.len()).contains(after));
        down.dedup();
        Node::Matrix {
            rows,
            columns: sides,
            across,
            down,
        }
    }

    /// The cells of an environment, row by row, and the rows after which a
    /// rule is drawn, up to its end, which is read.
    fn rows(&mut self) -> (Vec<Vec<Node>>, Vec<usize>) {
        let mut rows = vec![Vec::new()];
        let mut across = Vec::new();

        loop {
            let cell = row(self.sequence());
            let line = rows.last_mut().expect("there is always a row");

            match self.events.next() {
                Some(Event::EnvironmentFlow(EnvironmentFlow::Alignment)) => line.push(cell),
                Some(Event::EnvironmentFlow(EnvironmentFlow::NewLine {
                    horizontal_lines, ..
                })) => {
                    line.push(cell);

                    if !horizontal_lines.is_empty() {
                        across.push(rows.len());
                    }

                    rows.push(Vec::new());
                }
                // A rule before the first row: the frame is not drawn.
                Some(Event::EnvironmentFlow(EnvironmentFlow::StartLines { .. })) => {}
                _ => {
                    line.push(cell);
                    break;
                }
            }
        }

        // The last line of an environment often ends with `\\`.
        if rows.len() > 1 && rows.last().is_some_and(|line| line == &[row(Vec::new())]) {
            rows.pop();
        }

        across.retain(|after| *after < rows.len());
        (rows, across)
    }
}

fn written(content: Content<'_>) -> Node {
    let symbol = |text: String, class, stretchy| Node::Symbol {
        text,
        class,
        stretchy,
    };

    match content {
        Content::Text(text) => Node::Words {
            text: text.to_owned(),
        },
        Content::Number(text) => Node::Number {
            text: text.to_owned(),
        },
        Content::Function(text) => Node::Function {
            text: text.to_owned(),
        },
        Content::Ordinary { content, stretchy } => symbol(
            drawn(content).into(),
            (!content.is_alphanumeric()).then_some("normal"),
            stretchy,
        ),
        Content::LargeOp { content, .. } => symbol(content.into(), Some("large"), false),
        Content::BinaryOp { content, .. } => symbol(drawn(content).into(), Some("binary"), false),
        Content::Relation { content, .. } => {
            let mut bytes = [0; 8];
            let text = String::from_utf8_lossy(content.encode_utf8_to_buf(&mut bytes)).into_owned();
            symbol(text, Some("relation"), false)
        }
        Content::Punctuation(content) => symbol(content.into(), Some("punctuation"), false),
        Content::Delimiter { content, size, ty } => {
            let class = match ty {
                DelimiterType::Open => "opening",
                DelimiterType::Fence => "fence",
                DelimiterType::Close => "closing",
            };

            match size {
                None => symbol(content.into(), Some(class), false),
                Some(size) => Node::Delimiter {
                    text: content.into(),
                    class,
                    size: match size {
                        DelimiterSize::Big => 1.2,
                        DelimiterSize::BIG => 1.8,
                        DelimiterSize::Bigg => 2.4,
                        DelimiterSize::BIGG => 3.0,
                    },
                },
            }
        }
    }
}

/// The sign mathematics write for what the keyboard types.
fn drawn(typed: char) -> char {
    match typed {
        '-' => '−',
        '*' => '∗',
        '\'' => '′',
        other => other,
    }
}

/// `base` under or over a mark drawn with it: an accent, a line, a brace.
fn marked(base: &Node, mark: &Node, side: &'static str) -> Option<Node> {
    let Node::Symbol { text, .. } = mark else {
        return None;
    };

    let base = Box::new(base.clone());
    let mark = text.chars().next()?;

    let shape = match mark {
        '‾' | '_' => "line",
        '⏞' | '⏟' => "brace",
        '⎴' | '⎵' => "bracket",
        '⏜' | '⏝' => "paren",
        '⏠' | '⏡' => "shell",
        '˚' if side == "over" => return Some(Node::Accent { base, mark: '∘' }),
        '´' | '˘' | 'ˇ' | '˙' | '¨' | '`' | '^' | '~' | '→' | '←' | '↔' | '↼' | '⇀'
            if side == "over" =>
        {
            return Some(Node::Accent { base, mark });
        }
        _ => return None,
    };

    Some(Node::Brace { base, side, shape })
}

/// What follows a change of state, under it.
fn changed(change: StateChange, children: Vec<Node>) -> Vec<Node> {
    let styles: &'static [&'static str] = match change {
        StateChange::Font(None) => return children,
        StateChange::Font(Some(font)) => font_styles(font),
        StateChange::Style(style) => match style {
            Style::Display => &["display"],
            Style::Text => &["text"],
            Style::Script => &["script"],
            Style::ScriptScript => &["script_script"],
        },
        StateChange::Color(change) => {
            let (red, green, blue) = change.color;
            return vec![Node::Coloured {
                target: match change.target {
                    ColorTarget::Text => "text",
                    ColorTarget::Background => "background",
                    ColorTarget::Border => "border",
                },
                colour: format!("#{red:02x}{green:02x}{blue:02x}"),
                children,
            }];
        }
    };

    vec![Node::Styled { styles, children }]
}

fn font_styles(font: Font) -> &'static [&'static str] {
    match font {
        Font::Bold => &["upright", "bold"],
        Font::BoldSymbol => &["bold"],
        Font::BoldItalic => &["italic", "bold"],
        Font::BoldScript => &["cal", "bold"],
        Font::BoldFraktur => &["frak", "bold"],
        Font::BoldSansSerif => &["sans", "upright", "bold"],
        Font::SansSerifBoldItalic => &["sans", "italic", "bold"],
        Font::SansSerifItalic => &["sans", "italic"],
        Font::SansSerif => &["sans", "upright"],
        Font::Fraktur => &["frak"],
        Font::Script => &["cal"],
        Font::Monospace => &["mono"],
        Font::DoubleStruck => &["bb"],
        Font::DoubleStruckItalic => &["bb", "italic"],
        Font::Italic => &["italic"],
        Font::UpRight => &["upright"],
    }
}

fn side(alignment: ColumnAlignment) -> &'static str {
    match alignment {
        ColumnAlignment::Left => "left",
        ColumnAlignment::Center => "center",
        ColumnAlignment::Right => "right",
    }
}

/// A length in ems of the ten-point text a formula sits in.
fn ems(length: Dimension) -> f32 {
    let per_unit = match length.unit {
        DimensionUnit::Em => 1.0,
        DimensionUnit::Mu => 1.0 / 18.0,
        DimensionUnit::Ex => 0.431,
        DimensionUnit::Pt | DimensionUnit::Bp => 0.1,
        DimensionUnit::Dd => 0.107,
        DimensionUnit::Pc => 1.2,
        DimensionUnit::Cc => 1.284,
        DimensionUnit::In => 7.227,
        DimensionUnit::Cm => 2.845,
        DimensionUnit::Mm => 0.2845,
        DimensionUnit::Sp => 0.0,
    };

    length.value * per_unit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(source: &str) -> String {
        serde_json::to_string(&read(source).expect("a valid formula")).expect("serialisable")
    }

    #[test]
    fn a_script_and_a_fraction_keep_their_parts() {
        let Node::Scripts { base, above, .. } = read("x^{2}").expect("read") else {
            panic!("a script");
        };

        assert!(matches!(*base, Node::Symbol { ref text, class: None, .. } if text == "x"));
        assert!(matches!(above.as_deref(), Some(Node::Number { text }) if text == "2"));

        assert!(matches!(
            read(r"\frac{a}{b}").expect("read"),
            Node::Fraction { bar: true, .. }
        ));
    }

    #[test]
    fn a_change_of_font_stops_with_its_group() {
        let Node::Row { children } = read(r"\mathbf{A} x").expect("read") else {
            panic!("two elements");
        };

        assert_eq!(children.len(), 2);
        assert!(
            matches!(&children[0], Node::Styled { styles, .. } if *styles == ["upright", "bold"])
        );
        assert!(matches!(&children[1], Node::Symbol { .. }));
    }

    #[test]
    fn an_environment_is_read_row_by_row() {
        let Node::Lines { rows } =
            read(r"\begin{aligned} a &= b \\ c &= d \\ \end{aligned}").expect("read")
        else {
            panic!("aligned lines");
        };

        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);

        let ruled = json(r"\begin{array}{l|r} a & b \\ \hline c & d \end{array}");
        assert!(
            ruled.contains(r#""columns":["left","right"],"across":[1],"down":[1]"#),
            "{ruled}"
        );
    }

    #[test]
    fn accents_and_braces_are_told_from_what_is_set_over() {
        assert!(json(r"\hat{x}").contains(r#""is":"accent""#));
        assert!(json(r"\overline{ab}").contains(r#""shape":"line""#));
        assert!(json(r"\underbrace{ab}_{n}").contains(r#""shape":"brace""#));
        assert!(json(r"\overset{!}{=}").contains(r#""place":"stacked""#));
    }

    #[test]
    fn a_mistake_is_told() {
        assert!(read(r"\frac{a}{").is_err());
    }
}
