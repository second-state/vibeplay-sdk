#!/usr/bin/env python3
"""Draw the cover of mathstar: 96×80 pixel art, saved as examples/mathstar/assets/cover.png.

    python3 tools/covers/mathstar.py

The method is the same as in tools/game-covers.py: the code draws each pixel. The colors and the sprites are those of the app (src/art.rs).
There is no name on the cover: the home screen shows the name below it, in the system language.
"""

import math
from pathlib import Path

from PIL import Image

W, H = 96, 80
ROOT = Path(__file__).resolve().parent.parent.parent

# A 4×4 ordered dither table: two colors mix cell by cell where they meet.
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]

# The colors are those of PALETTE in src/art.rs.
SKY = "#24306c"
SKY_HI = "#34448c"
INK = "#100c24"
WHITE = "#faf6ec"
YELLOW = "#ffd23f"
YELLOW_HI = "#fff4a0"
ORANGE = "#ff9420"
PINK = "#ff80b0"
GREEN = "#40c068"
CYAN = "#70d8ff"
PURPLE = "#9c6ce0"
GRAY = "#7884b8"
HILL = "#2c8c70"
HILL_HI = "#48b084"


def hexc(s):
    s = s.lstrip("#")
    return tuple(int(s[i : i + 2], 16) for i in (0, 2, 4))


class Canvas:
    def __init__(self, bg="#000000"):
        self.px = [[hexc(bg)] * W for _ in range(H)]

    def set(self, x, y, c):
        if 0 <= x < W and 0 <= y < H and c is not None:
            self.px[y][x] = hexc(c) if isinstance(c, str) else c

    def rect(self, x, y, w, h, c):
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                self.set(xx, yy, c)

    def gradient(self, y0, y1, colors):
        """A vertical gradient from y0 to y1, with dithering between the colors."""
        n = len(colors) - 1
        for y in range(y0, y1):
            t = (y - y0) / max(1, y1 - y0 - 1) * n
            i = min(int(t), n - 1)
            f = t - i
            for x in range(W):
                self.set(x, y, colors[i + 1] if f * 16 > BAYER[y % 4][x % 4] else colors[i])

    def blit(self, spr, x, y):
        for yy, row in enumerate(spr):
            for xx, c in enumerate(row):
                if c is not None:
                    self.set(x + xx, y + yy, c)

    def outline(self, spr, x, y, c):
        """Draw an outline of `c` around the sprite, so that it is clear on a busy background."""
        h, w = len(spr), len(spr[0])
        for yy in range(-1, h + 1):
            for xx in range(-1, w + 1):
                inside = 0 <= yy < h and 0 <= xx < w and spr[yy][xx] is not None
                if not inside and any(
                    0 <= yy + dy < h and 0 <= xx + dx < w and spr[yy + dy][xx + dx] is not None
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                ):
                    self.set(x + xx, y + yy, c)

    def save(self, path):
        im = Image.new("RGB", (W, H))
        im.putdata([c for row in self.px for c in row])
        im.save(path)
        return im


def art(rows, keys):
    """Turn character art into a sprite: one color for each character. Characters that are not in keys are transparent."""
    return [[keys.get(ch) for ch in r] for r in rows]


def scale(spr, k):
    return [[c for c in row for _ in range(k)] for row in spr for _ in range(k)]


# The same as buddy() in src/art.rs.
BUDDY = [
    ".......o.......",
    "......oyo......",
    "......oyo......",
    ".....oyhyo.....",
    "oooooyhyyyooooo",
    "oyyyyhyyyyyyyyo",
    ".oyyyyyyyyyyyo.",
    "..oyyiyyyiyyo..",
    "..oyyiyyyiyyo..",
    "..opyiyyyiypo..",
    "...oyyiiiyyo...",
    "...oyyyoyyyo...",
    "..oyyyo.oyyyo..",
    "..oyyo...oyyo..",
    ".oyyo.....oyyo.",
    ".ooo.......ooo.",
]
# The same as star() in src/art.rs.
STAR = ["....o....", "...oyo...", "...oyo...", "oooyyyooo", ".oyyhyyo.", "..oyyyo..", "..oyoyo..", ".oyo.oyo.", ".oo...oo."]
KEYS = {"o": ORANGE, "y": YELLOW, "h": YELLOW_HI, "i": INK, "p": PINK}

# Math signs, 5×5: plus, minus, equals. They are signs, not a name.
PLUS = ["..x..", "..x..", "xxxxx", "..x..", "..x.."]
MINUS = [".....", ".....", "xxxxx", ".....", "....."]
EQUALS = [".....", "xxxxx", ".....", "xxxxx", "....."]


def mathstar():
    c = Canvas()
    c.gradient(0, H, [INK, SKY, SKY_HI])
    # Small stars that twinkle.
    for i in range(30):
        x, y = (i * 83) % W, (i * 47) % 60
        c.set(x, y, YELLOW_HI if i % 3 == 0 else GRAY)
    # A small hill at the bottom.
    for x in range(W):
        h = 9 + int(3 * math.sin(x / 9))
        c.rect(x, H - h, 1, h, HILL)
        c.set(x, H - h, HILL_HI)
    # Math signs that float, two times larger, each in its own color.
    for spr, col, x, y in ((PLUS, PINK, 8, 12), (MINUS, CYAN, 76, 16), (EQUALS, GREEN, 10, 46), (PLUS, PURPLE, 78, 46)):
        s = scale(art(spr, {"x": col}), 2)
        c.outline(s, x, y, INK)
        c.blit(s, x, y)
    # Three stars that the player got, in an arc.
    star = scale(art(STAR, KEYS), 1)
    for x, y in ((26, 8), (43, 3), (60, 8)):
        c.outline(star, x, y, INK)
        c.blit(star, x, y)
    # The hero, three times larger, stands on the hill.
    b = scale(art(BUDDY, KEYS), 3)
    bx, by = (W - len(b[0])) // 2, 22
    c.outline(b, bx, by, INK)
    c.blit(b, bx, by)
    return c


def main():
    out = ROOT / "examples" / "mathstar" / "assets" / "cover.png"
    mathstar().save(out)
    print(f"{out.relative_to(ROOT)}: {W}×{H}")


if __name__ == "__main__":
    main()
