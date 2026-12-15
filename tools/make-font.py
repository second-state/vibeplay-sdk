#!/usr/bin/env python3
"""Make the built-in bitmap font of the vibeplay library (for the maintainers of the SDK; people who write games do not need it).

The font is Fusion Pixel Font 12px monospaced (by TakWolf, OFL-1.1):
  https://github.com/TakWolf/fusion-pixel-font/releases
  Download fusion-pixel-font-12px-monospaced-bdf-v<version>.zip. The font files are not in the repository. The licenses are in vibeplay/fonts/fusion-pixel-font/.

  python3 tools/make-font.py <font .zip or .bdf>

It contains the printable ASCII and all characters of GB2312 (6763 Chinese characters and common symbols). It writes vibeplay/src/font.rs.
"""
import pathlib, re, sys, zipfile

if len(sys.argv) != 2:
    sys.exit(__doc__)
src = pathlib.Path(sys.argv[1])
if src.suffix == ".zip":
    with zipfile.ZipFile(src) as z:
        name = next(n for n in z.namelist() if n.endswith("zh_hans.bdf"))
        bdf = z.read(name).decode("utf-8")
        font_name = name
else:
    bdf = src.read_text(encoding="utf-8")
    font_name = src.name


want = {chr(c) for c in range(0x20, 0x7F)}
for hi in range(0xA1, 0xF8):
    for lo in range(0xA1, 0xFF):
        try:
            want.add(bytes([hi, lo]).decode("gb2312"))
        except UnicodeDecodeError:
            pass
# Read the BDF: FONTBOUNDINGBOX gives the box of 12 rows. The baseline is `descent` rows above the bottom of the box.
m = re.search(r"^FONTBOUNDINGBOX (\d+) (\d+) (-?\d+) (-?\d+)", bdf, re.M)
box_h, descent = int(m.group(2)), -int(m.group(4))
if box_h != 12:
    sys.exit(f"The font must be 12px. This one is {box_h}px")
glyphs = {}
for chunk in bdf.split("STARTCHAR")[1:]:
    enc = int(re.search(r"^ENCODING (-?\d+)", chunk, re.M).group(1))
    if enc < 0 or chr(enc) not in want:
        continue
    dw = int(re.search(r"^DWIDTH (\d+)", chunk, re.M).group(1))
    w, h, xo, yo = map(int, re.search(r"^BBX (-?\d+) (-?\d+) (-?\d+) (-?\d+)", chunk, re.M).groups())
    bits = chunk.split("BITMAP")[1].split("ENDCHAR")[0].split()
    rows = [0] * 12
    top = box_h - descent - (yo + h)
    for r, hexrow in enumerate(bits):
        y = top + r
        if not 0 <= y < 12:
            continue
        v = int(hexrow, 16)
        nbits = len(hexrow) * 4
        for x in range(w):
            if v >> (nbits - 1 - x) & 1 and 0 <= xo + x < 16:
                rows[y] |= 0x8000 >> (xo + x)
    glyphs[chr(enc)] = (dw, rows)

missing = sorted(want - set(glyphs))
if missing:
    print("Not in the font: " + "".join(missing), file=sys.stderr)


def lit(ch):
    return {"'": "\\'", "\\": "\\\\"}.get(ch, ch)


lines = [
    "// Made by tools/make-font.py. Do not edit by hand.",
    f"// The glyphs come from Fusion Pixel Font 12px monospaced ({font_name}), https://github.com/TakWolf/fusion-pixel-font",
    "// Copyright (c) 2022, TakWolf. SIL Open Font License 1.1. The full text and the upstream licenses are in vibeplay/fonts/fusion-pixel-font/.",
    "use qapp::full::{Font, Glyph};",
    "",
    "/// The built-in bitmap font: 12 pixels high, with ASCII and all characters of GB2312.",
    "#[rustfmt::skip]",
    "pub static FONT: Font = Font { glyphs: &[",
]
for ch in sorted(glyphs):
    dw, rows = glyphs[ch]
    lines.append(f"    Glyph {{ ch: '{lit(ch)}', w: {dw}, rows: [{', '.join(f'0x{r:04x}' for r in rows)}] }},")
lines.append("] };")
out = pathlib.Path(__file__).resolve().parent.parent / "vibeplay" / "src" / "font.rs"
out.write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"{out}: {len(glyphs)} characters")
