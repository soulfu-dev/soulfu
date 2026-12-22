#!/usr/bin/env python3
# Builds the fonts made from datadir/=ASCII.PCX (the window font) and
# datadir/=BOOKFNT.PCX (the book font, whose upper half holds box pieces and
# picture tiles for the books):
#
#   =BOOKTXT.PCX   black window text: the book font with book-style copies of the
#                  window font's letters above 0x7F, at the same codes
#   =BOOK<n>.PCX   the books of translation <n>: the book font with that
#                  language's letters in the codes no book uses (language/books/FONTS.txt)
#
# Usage: language/make_fonts.py        (from the repository root; needs Pillow)
import os, sys
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATADIR = os.path.join(ROOT, 'datadir')
SLOTS = list(range(0x10, 0x1E)) + [0x1F, 0x8C]          # as slc's book_slot_codes
POLISH = 'ąćęłńśźżŁŻ'                                    # window font codes 0xD0-0xD9
KEY = [254, 2, 254]

ascii_font = Image.open(os.path.join(DATADIR, '=ASCII.PCX'))
book_font = Image.open(os.path.join(DATADIR, '=BOOKFNT.PCX'))
ap, bp = ascii_font.getpalette(), book_font.getpalette()
rgb = lambda pal, i: pal[i*3:i*3+3]
trans = next(i for i in range(256) if rgb(bp, i) == KEY)
black = min((i for i in set(book_font.tobytes()) if i != trans), key=lambda i: sum(rgb(bp, i)))

def window_code(letter):
    if letter in POLISH:
        return 0xD0 + POLISH.index(letter)
    code = ord(letter)
    if code in (0xA1, 0xBF) or (0xE0 <= code <= 0xFF and code != 0xF7):
        return code
    sys.exit('The window font has no %s' % letter)

def copy_letter(font, code, to_code):
    # The window glyph's fill (not its black outline), thickened sideways only so
    # accents stay apart from the letter, one pixel right like the book letters.
    x0, y0 = (code % 16) * 16, (code // 16) * 16
    fill = set()
    for y in range(16):
        for x in range(16):
            p = rgb(ap, ascii_font.getpixel((x0+x, y0+y)))
            if p != KEY and sum(p) > 300:
                fill.add((x, y))
    ink = fill | {(x+1, y) for x, y in fill} | {(x-1, y) for x, y in fill}
    tx, ty = (to_code % 16) * 16, (to_code // 16) * 16
    for y in range(16):
        for x in range(16):
            font.putpixel((tx+x, ty+y), black if (x-1, y) in ink else trans)

def save(font, name):
    font.save(os.path.join(DATADIR, name))
    print('wrote datadir/' + name)

booktxt = book_font.copy()
for code in [0xA1, 0xBF] + list(range(0xD0, 0xDA)) + [c for c in range(0xE0, 0x100) if c != 0xF7]:
    copy_letter(booktxt, code, code)
save(booktxt, '=BOOKTXT.PCX')

with open(os.path.join(ROOT, 'language', 'books', 'FONTS.txt'), encoding='utf-8') as table:
    lines = table.read().splitlines()
for line in lines:
    if not line[:1].isalpha():
        continue
    name, number, *letters = line.split()
    if len(letters) > len(SLOTS):
        sys.exit('%s has more than %d letters' % (name, len(SLOTS)))
    font = book_font.copy()
    for letter, slot in zip(letters, SLOTS):
        copy_letter(font, window_code(letter), slot)
    save(font, '=BOOK%s.PCX' % number)
