#!/usr/bin/env python3
"""Draw the cover of pixelpup: 96×80 pixel art, saved as examples/pixelpup/assets/cover.png.

    python3 tools/covers/pixelpup.py

The method is the same as in tools/game-covers.py: the code draws each pixel. The colors and the sprites are those of the app (src/art.rs).
There is no name on the cover: the home screen shows the name below it, in the system language.
"""

from pathlib import Path

from PIL import Image

W, H = 96, 80
ROOT = Path(__file__).resolve().parent.parent.parent

# A 4×4 ordered dither table: two colors mix cell by cell where they meet.
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]

# The colors are those of PALETTE in src/art.rs.
INK = "#1a1424"
CREAM = "#f6e0b2"
BROWN = "#a4643c"
RED = "#d83c3c"
PINK = "#f08ca0"
WHITE = "#fff8e8"
WALL = "#7cb4a8"
WALL2 = "#6ca498"
FLOOR = "#b07848"
FLOOR2 = "#946038"
SKY = "#8cd0f8"
SKY_LO = "#b8e4fc"
FRAME = "#f0e8d2"
CUSHION = "#6a5aa8"
BOWL = "#4878d0"
KIBBLE = "#8c5030"

DOG = {"k": INK, "c": CREAM, "b": BROWN, "r": RED, "p": PINK, "w": WHITE}
# From head(true) and body(true) in art.rs.
HEAD = [".kkk......", "kbbck.....", "kbccckkk..", "kbcwkcccck", ".kcccccckk", "..kcccpk.."]
BODY = [
    "..k.......krrrrk..",
    ".kck....kkcccccck.",
    ".kck...kccccccccck",
    "..kck.kcbbccccccck",
    "...kkkcbbbcccccck.",
    ".....kcbbcccccccck",
    ".....kccccccccccck",
    ".....kcckcckcckcck",
    ".....kcck.kck.kcck",
    ".....kkkk.kkk.kkkk",
]
BOWL_ART = ["...ooooooo....", "kkkkkkkkkkkkkk", "kbbbbbbbbbbbbk", ".kbwbbbbbbbbk.", "..kbbbbbbbbk..", "...kkkkkkkk..."]
HEART = [".pp.pp.", "pppwppp", "ppppppp", ".ppppp.", "..ppp..", "...p..."]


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

    def gradient(self, x0, y0, w, y1, colors):
        """A block with a vertical gradient: two colors with dithering between them."""
        for y in range(y0, y1):
            f = (y - y0) / max(1, y1 - y0 - 1)
            for x in range(x0, x0 + w):
                self.set(x, y, colors[1] if f * 16 > BAYER[y % 4][x % 4] else colors[0])

    def blit(self, spr, x, y):
        for yy, row in enumerate(spr):
            for xx, c in enumerate(row):
                if c is not None:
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


def cover():
    c = Canvas(WALL)
    # The wall: vertical stripes.
    for x in range(0, W, 12):
        c.rect(x, 0, 6, 58, WALL2)
    # The window: blue sky and one cloud.
    c.rect(6, 6, 32, 28, FRAME)
    c.gradient(8, 8, 28, 32, [SKY, SKY_LO])
    c.rect(11, 14, 10, 3, WHITE)
    c.rect(14, 12, 5, 2, WHITE)
    c.rect(21, 8, 2, 24, FRAME)
    c.rect(8, 19, 28, 2, FRAME)
    # The floor.
    c.rect(0, 58, W, 22, FLOOR)
    c.rect(0, 57, W, 1, INK)
    for y in (65, 73):
        c.rect(0, y, W, 1, FLOOR2)
    for x, y in ((14, 58), (61, 58), (37, 66), (84, 66), (22, 74), (70, 74)):
        c.rect(x, y, 1, 7, FLOOR2)
    # The mat, the puppy, the food bowl and a heart.
    c.rect(10, 70, 58, 6, CUSHION)
    c.rect(12, 68, 54, 2, CUSHION)
    k = 3
    dx, dy = 12, 26
    c.blit(scale(art(BODY, DOG), k), dx, dy + 6 * k)
    c.blit(scale(art(HEAD, DOG), k), dx + 8 * k, dy)
    c.blit(scale(art(BOWL_ART, {"k": INK, "b": BOWL, "w": WHITE, "o": KIBBLE}), 2), 66, 62)
    c.blit(scale(art(HEART, {"p": PINK, "w": WHITE}), 2), 70, 10)
    return c


def main():
    out = ROOT / "examples" / "pixelpup" / "assets" / "cover.png"
    cover().save(out)
    print(f"{out.relative_to(ROOT)}: {W}×{H}")


if __name__ == "__main__":
    main()
