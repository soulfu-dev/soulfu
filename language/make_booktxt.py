#!/usr/bin/env python3
# Builds datadir/=BOOKTXT.PCX: the book font (=BOOKFNT.PCX) for black window text, with
# book-style letters at the codes the window font (=ASCII.PCX) has letters for
# above 0x7F, made from the window font's glyphs.  (=BOOKFNT's upper half holds
# picture tiles for the books.)
# Usage: language/make_booktxt.py datadir/=ASCII.PCX datadir/=BOOKFNT.PCX datadir/=BOOKTXT.PCX
import sys
from PIL import Image
ascii_font, book_font, out = sys.argv[1:4]
a = Image.open(ascii_font); b = Image.open(book_font)
ap = a.getpalette(); bp = b.getpalette()
key = [254, 2, 254]
def rgb(pal, i): return pal[i*3:i*3+3]
trans = next(i for i in range(256) if rgb(bp, i) == key)
black = min((i for i in set(b.tobytes()) if i != trans), key=lambda i: sum(rgb(bp, i)))
res = b.copy()
codes = [0xA1, 0xBF] + list(range(0xD0, 0xDA)) + list(range(0xE0, 0x100))
for code in codes:
    r, c = divmod(code, 16)
    x0, y0 = c*16, r*16
    fill = set()
    for y in range(16):
        for x in range(16):
            p = rgb(ap, a.getpixel((x0+x, y0+y)))
            if p != key and sum(p) > 300:
                fill.add((x, y))
    # Thicken the strokes sideways only, so accents stay apart from the letter
    ink = fill | {(x+1, y) for x, y in fill} | {(x-1, y) for x, y in fill}
    for y in range(16):
        for x in range(16):
            # one pixel right, like the book font's letters
            res.putpixel((x0+x, y0+y), black if (x-1, y) in ink else trans)
res.save(out)
