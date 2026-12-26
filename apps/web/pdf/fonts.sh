#!/usr/bin/env bash
# Makes the PDF's fonts from the site's own: Typst reads neither WOFF2 nor
# variable axes, so each family is cut into the static weights the template
# uses, as TrueType files embedded in the server. The latin-ext subsets get
# their own family names, listed after the latin ones as fallbacks.
#
# `fonts/new-cm-math-regular.otf` (New Computer Modern Math, GUST Font License)
# is not made here: it comes as is from the `typst-assets` crate, and sets the
# formulas of the figures.
#
# Needs Python with fonttools and brotli:
#   python3 -m venv /tmp/fontenv && /tmp/fontenv/bin/pip install fonttools brotli
#   PYTHON=/tmp/fontenv/bin/python apps/web/pdf/fonts.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
"${PYTHON:-python3}" -I - "$here/../public/fonts" "$here/fonts" <<'PY'
import sys
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

source, target = Path(sys.argv[1]), Path(sys.argv[2])
target.mkdir(exist_ok=True)

# (file stem, family, weights)
FAMILIES = [
    ("albert-sans", "Albert Sans", [400, 600, 700]),
    ("familjen-grotesk", "Familjen Grotesk", [700]),
    ("martian-mono", "Martian Mono", [400, 500]),
]
STYLES = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}

for stem, family, weights in FAMILIES:
    for subset, suffix in (("latin", ""), ("latin-ext", " Ext")):
        for weight in weights:
            font = TTFont(source / f"{stem}-{subset}.woff2")
            font = instantiateVariableFont(font, {"wght": weight})
            font.flavor = None
            name = f"{family}{suffix}"
            style = STYLES[weight]
            table = font["name"]
            for record in list(table.names):
                if record.nameID in (16, 17, 21, 22, 25):
                    table.removeNames(nameID=record.nameID)
            table.setName(name, 1, 3, 1, 0x409)
            table.setName(style, 2, 3, 1, 0x409)
            table.setName(f"{name} {style}", 4, 3, 1, 0x409)
            table.setName(f"{name.replace(' ', '')}-{style}", 6, 3, 1, 0x409)
            table.setName(name, 16, 3, 1, 0x409)
            table.setName(style, 17, 3, 1, 0x409)
            font["OS/2"].usWeightClass = weight
            out = target / f"{stem}-{subset}-{weight}.ttf"
            font.save(out)
            print(out.name, out.stat().st_size)
PY
