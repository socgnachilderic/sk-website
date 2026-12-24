"""Run with `python3 -m unittest discover tools/spacing`."""

import unittest

from spacing import missing, spaced


class Spacing(unittest.TestCase):
    def check(self, source: str, expected: str) -> None:
        self.assertEqual(spaced(source), expected)
        self.assertEqual(missing(expected), [], "a second pass changes nothing")

    def unchanged(self, source: str) -> None:
        self.check(source, source)

    def test_sets_a_structure_apart(self):
        self.check(
            "{\n    a();\n    for b in c {\n        d();\n    }\n    e()\n}",
            "{\n    a();\n\n    for b in c {\n        d();\n    }\n\n    e()\n}",
        )

    def test_sets_two_neighbours_apart_once(self):
        self.check("if a {\n    b();\n}\nif c {\n    d();\n}", "if a {\n    b();\n}\n\nif c {\n    d();\n}")

    def test_leaves_the_edges_of_a_block(self):
        self.unchanged("{\n    if a {\n        b();\n    }\n}")

    def test_keeps_the_branches_together(self):
        self.unchanged("{\n    if a {\n        b();\n    } else if c {\n        d();\n    } else {\n        e();\n    }\n}")

    def test_keeps_a_call_on_the_result(self):
        self.check("a();\nmatch b {\n    _ => c,\n}\n.d();\ne();", "a();\n\nmatch b {\n    _ => c,\n}\n.d();\n\ne();")

    def test_sees_a_last_value_with_a_call_on_it(self):
        self.check("{\n    a();\n    match b {\n        _ => c,\n    }\n    .d()\n}", "{\n    a();\n\n    match b {\n        _ => c,\n    }\n    .d()\n}")

    def test_sets_apart_a_let_holding_a_structure(self):
        self.check("a();\nlet b = match c {\n    _ => d,\n};\ne();", "a();\n\nlet b = match c {\n    _ => d,\n};\n\ne();")
        self.check("a();\nlet Some(b) = c else {\n    return;\n};\nd();", "a();\n\nlet Some(b) = c else {\n    return;\n};\n\nd();")

    def test_leaves_the_other_lets(self):
        self.unchanged("a();\nlet b = C {\n    d,\n};\ne();")
        self.unchanged("a();\nlet b = move || {\n    if c { d } else { e }\n};\nf();")

    def test_leaves_what_fits_on_a_line(self):
        self.unchanged("a();\nlet b = if c { d } else { e };\nf();")

    def test_keeps_comments_and_attributes_with_their_structure(self):
        self.check("a();\n// Why.\n#[cfg(test)]\nif b {\n    c();\n}", "a();\n\n// Why.\n#[cfg(test)]\nif b {\n    c();\n}")

    def test_does_not_read_texts_as_code(self):
        self.unchanged('let a = r#"\nb;\nif c {\n    d "}"\n}\ne\n"#;')
        self.unchanged("/*\na;\nif b {\n    c\n}\nd\n*/")

    def test_is_not_misled_by_braces_in_texts(self):
        self.check("if a {\n    b('}', \"}\"); // }\n}\nc::<'a>();", "if a {\n    b('}', \"}\"); // }\n}\n\nc::<'a>();")

    def test_reads_past_the_braces_of_a_pattern(self):
        for head in ("if let A {\n    b,\n} = c\n{", "for A {\n    b,\n} in c\n{"):
            self.check(f"a();\n{head}\n    d();\n}}\ne();", f"a();\n\n{head}\n    d();\n}}\n\ne();")

    def test_sees_the_end_of_a_chained_call(self):
        self.check("a\n    .b()\n    .c();\nif d {\n    e();\n}", "a\n    .b()\n    .c();\n\nif d {\n    e();\n}")

    def test_leaves_the_guard_of_an_arm(self):
        self.unchanged("match a {\n    B {\n        c,\n    }\n    if d => {\n        e();\n    }\n    _ => {}\n}")


if __name__ == "__main__":
    unittest.main()
