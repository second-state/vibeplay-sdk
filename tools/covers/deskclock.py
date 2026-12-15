#!/usr/bin/env python3
"""Draw the cover of deskclock: 96×80 pixel art, saved as examples/deskclock/assets/cover.png.

The method is the same as in tools/game-covers.py: the code draws each pixel. The colors, the bitmap digits and the fish are those of the app.
The top half is a clock with large bitmap digits (the mint theme). The bottom half is the fish tank by day. There is no name on the cover.

    python3 tools/covers/deskclock.py
"""

from pathlib import Path

from PIL import Image

W, H = 96, 80
ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "examples" / "deskclock" / "assets" / "cover.png"

# A 4×4 ordered dither table: two colors mix cell by cell where they meet.
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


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

    def gradient(self, y0, y1, colors, x0=0, x1=W):
        """A vertical gradient from y0 to y1, with dithering between the colors."""
        n = len(colors) - 1
        for y in range(y0, y1):
            t = (y - y0) / max(1, y1 - y0 - 1) * n
            i = min(int(t), n - 1)
            f = t - i
            for x in range(x0, x1):
                c = colors[i + 1] if f * 16 > BAYER[y % 4][x % 4] else colors[i]
                self.set(x, y, c)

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


def flip(spr):
    return [list(reversed(r)) for r in spr]


def scale(spr, k):
    return [[c for c in r for _ in range(k)] for r in spr for _ in range(k)]


# The same bitmap digits as DIGITS in the app: 5×8.
DIGITS = {
    "0": [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    "1": ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."],
    "2": [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#....", "#####"],
    "3": [".###.", "#...#", "....#", "..##.", "....#", "....#", "#...#", ".###."],
    "4": ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.", "...#."],
    "5": ["#####", "#....", "####.", "....#", "....#", "....#", "#...#", ".###."],
    "6": ["..##.", ".#...", "#....", "####.", "#...#", "#...#", "#...#", ".###."],
    "7": ["#####", "....#", "...#.", "...#.", "..#..", "..#..", "..#..", "..#.."],
    "8": [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", "#...#", ".###."],
    "9": [".###.", "#...#", "#...#", "#...#", ".####", "....#", "...#.", ".##.."],
}

# The mint theme: background, bright dots, dark dots.
BG, ON, OFF = "#0e161a", "#84f0bc", "#1a322c"

# The same fish as in the app, facing right.
FISH = ["....ff.....", "ff.fbbsb...", "fbfbbbsbbb.", "fbbbbbsbbeb", "fbfbbbsbbb.", "ff..bbsb...", "....ff....."]


def digit(c, ch, x, y):
    """One bitmap digit: each dot is 2×2, with 1 pixel between dots."""
    for r, row in enumerate(DIGITS[ch]):
        for k, bit in enumerate(row):
            c.rect(x + k * 3, y + r * 3, 2, 2, ON if bit == "#" else OFF)


def plant(c, x, h, lean):
    """A water plant: the stem bends to one side, with a leaf every few pixels."""
    for i in range(h):
        dx = lean * i * i // (h * h)
        y = 74 - i
        c.set(x + dx, y, "#247840")
        c.set(x + dx + 1, y, "#48b058")
        if i % 5 == 2 and i > 2:
            side = -1 if (i // 5) % 2 else 2
            c.set(x + dx + side, y - 1, "#48b058")
            c.set(x + dx + side * 2 - (1 if side > 0 else 0), y - 2, "#48b058")


def deskclock():
    c = Canvas(BG)
    # The top half: "10:08" in large bitmap digits, with the colon on.
    x = 11
    for i, ch in enumerate("1008"):
        digit(c, ch, x, 6)
        x += 17 if i != 1 else 0
        if i == 1:
            c.rect(x + 17, 12, 2, 2, ON)
            c.rect(x + 17, 21, 2, 2, ON)
            x += 25
    # The bottom half: the fish tank. The glass, the light above it, the water by day.
    c.rect(2, 34, 92, 46, "#465460")
    c.rect(2, 34, 92, 2, "#fafadc")
    c.gradient(37, 74, ["#78c8f0", "#48a0e0", "#2878c8", "#1c58a8"], 4, 92)
    # Slanted light.
    for y in range(37, 60):
        for x in range(4, 92):
            if (x + (y - 37) // 2) % 30 < 3 and (x + y) % 2 == 0:
                c.set(x, y, "#b0e6fc")
    # Sand and small stones.
    for y in range(74, 80):
        for x in range(4, 92):
            c.set(x, y, "#b09460" if (y - 74) * 3 > BAYER[y % 4][x % 4] + 4 else "#d6ba80")
    for x, y in [(10, 77), (30, 78), (52, 76), (70, 78), (84, 77)]:
        c.rect(x, y, 2, 1, "#827468")
    # Rocks and water plants.
    rock = art(
        ["...hhhh...", ".hhrrrrhh.", "hrrrrrrrrr", "rrrrrr..rr", "rrrrrrr.rr"],
        {"h": "#9696a6", "r": "#686878"},
    )
    c.blit(rock, 44, 70)
    plant(c, 9, 30, 3)
    plant(c, 15, 20, -2)
    plant(c, 80, 32, -3)
    plant(c, 86, 22, 2)
    # Bubbles come out of the rocks.
    for x, y, big in [(50, 64, 0), (49, 56, 1), (51, 47, 1), (49, 40, 1)]:
        if big:
            c.rect(x, y, 3, 1, "#dcf4ff")
            c.rect(x, y + 2, 3, 1, "#dcf4ff")
            c.set(x - 1, y + 1, "#dcf4ff")
            c.set(x + 3, y + 1, "#dcf4ff")
        else:
            c.rect(x, y, 2, 2, "#dcf4ff")
    # Three fish: orange, yellow and blue. One of them is two times larger.
    fish = [
        ({"b": "#ff8028", "f": "#ffdcc8", "s": "#ffffff", "e": "#101018"}, 2, 22, 42, False),
        ({"b": "#ffd440", "f": "#e87828", "s": "#282838", "e": "#101018"}, 1, 62, 52, True),
        ({"b": "#50a0ff", "f": "#ffdc40", "s": "#1838a0", "e": "#101018"}, 1, 24, 62, False),
    ]
    for keys, k, x, y, left in fish:
        spr = scale(art(FISH, keys), k)
        c.blit(flip(spr) if left else spr, x, y)
    return c


def main():
    deskclock().save(OUT)
    print(f"{OUT.relative_to(ROOT)}: {W}×{H}")


if __name__ == "__main__":
    main()
