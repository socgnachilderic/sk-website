#!/usr/bin/env python3
"""Sets the control structures of the Rust code apart with blank lines.

rustfmt keeps the blank lines it finds and adds none. This completes it: a
statement written over several lines that is an `if`, a `match`, a `for`, a
`while`, a `loop`, a `let … else` or a `let` holding one of them gets a blank
line before and after it, except at the edges of its block. Blank lines are all
it ever adds.

    spacing.py            rewrites the files of the repository
    spacing.py --check    lists what is missing, and fails if anything is
"""

import argparse
import re
import subprocess
import sys
from bisect import bisect_right
from pathlib import Path

# What must not be read as code: comments, strings, characters.
OPAQUE = re.compile(
    r"""//[^\n]*
    | /\*.*?\*/
    | \b[bc]?r(?P<hashes>\#*)".*?"(?P=hashes)
    | "(?:\\.|[^"\\])*"
    | '(?:\\(?:u\{[^}]*\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'
    """,
    re.DOTALL | re.VERBOSE,
)
STATEMENT = re.compile(r"(?:'\w+:\s*)?(?P<keyword>if|match|for|while|loop|let)\b")
CONTROL_VALUE = re.compile(r"\s*(?:'\w+:\s*)?(?:if|match|for|while|loop)\b")
STEP = re.compile(r"[()\[\]{};]|=>|(?<![=!<>+\-*/%&|^.])=(?!=)|\belse\b")
# What carries a statement on after a closing brace, the one of a pattern
# (`if let A { b } = c`, `for A { b } in c`) included.
CARRIES_ON = re.compile(r"\s*(?:else\b|in\b|[.?;,)=])")


def masked(source: str) -> str:
    """The source, comments blanked out and texts replaced, lines in place."""

    def hide(found: re.Match) -> str:
        text = found.group()
        filler = " " if text.startswith(("//", "/*")) else "_"
        return re.sub(r"[^\n]", filler, text)

    return OPAQUE.sub(hide, source)


def statement_end(code: str, start: int, keyword: str) -> int | None:
    """Where the control structure starting at `start` ends, if it is one."""
    is_let = keyword == "let"
    is_control = not is_let
    has_value = False
    has_body = False
    depth = 0

    for step in STEP.finditer(code, start):
        token = step.group()

        if token in "([{":
            depth += 1
        elif token in ")]}":
            depth -= 1

            if depth < 0:
                # The last value of its block, with calls on the result.
                return len(code[: step.start()].rstrip()) if has_body else None

            closes_block = depth == 0 and token == "}" and not is_let
            has_body = has_body or closes_block

            if closes_block and not CARRIES_ON.match(code, step.end()):
                return step.end()
        elif depth > 0:
            continue
        elif token == ";":
            return step.end() if is_control else None
        elif token == "=>":
            # The guard of a match arm, not a statement.
            return None
        elif token == "=" and is_let and not has_value:
            has_value = True
            is_control = CONTROL_VALUE.match(code, step.end()) is not None
        elif token == "else":
            is_control = True

    return None


def indent(line: str) -> int:
    return len(line) - len(line.lstrip())


def missing(source: str) -> list[int]:
    """The lines, counted from 0, that a blank line should come before."""
    code = masked(source)
    lines = source.split("\n")
    code_lines = code.split("\n")
    starts = [0]

    for line in lines:
        starts.append(starts[-1] + len(line) + 1)

    wanted = set()

    for number, line in enumerate(code_lines):
        depth = indent(line)
        found = STATEMENT.match(line, depth)

        if not found:
            continue

        # Its comments and attributes stay with it.
        first = number

        while first > 0 and lines[first - 1].strip() and (
            not code_lines[first - 1].strip()
            or code_lines[first - 1].lstrip().startswith("#[")
        ):
            first -= 1

        before = code_lines[first - 1] if first > 0 else ""

        if before.strip() and not before.rstrip().endswith((";", "{", "}")):
            continue

        end = statement_end(code, starts[number] + depth, found["keyword"])

        if end is None:
            continue

        last = bisect_right(starts, end - 1) - 1

        if last == number:
            continue

        # A chained call ends deeper than the statement it belongs to.
        closes_neighbour = before.rstrip().endswith("}") and indent(before) == depth

        if before.rstrip().endswith(";") or closes_neighbour:
            wanted.add(first)

        after = lines[last + 1] if last + 1 < len(lines) else ""

        if after.strip() and indent(after) == depth:
            wanted.add(last + 1)

    return sorted(wanted)


def spaced(source: str) -> str:
    wanted = set(missing(source))
    result = []

    for number, line in enumerate(source.split("\n")):
        if number in wanted:
            result.append("")

        result.append(line)

    return "\n".join(result)


def rust_files() -> list[Path]:
    """The Rust files of the repository, new ones included."""
    root = Path(__file__).resolve().parents[2]
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "*.rs"],
        cwd=root,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    files = (root / name for name in listed.split("\0") if name)

    return [file for file in files if file.is_file()]


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--check", action="store_true", help="change nothing, fail on a missing line")
    check = parser.parse_args().check
    failed = False

    for file in rust_files():
        source = file.read_text(encoding="utf-8")
        wanted = missing(source)

        if not wanted:
            continue

        if check:
            failed = True

            for number in wanted:
                print(f"{file}:{number + 1}: a blank line is missing before this line")
        else:
            file.write_text(spaced(source), encoding="utf-8")

    if failed:
        print("Run `make fmt`.", file=sys.stderr)

    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
