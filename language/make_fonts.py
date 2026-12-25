#!/usr/bin/env python3
# Builds the fonts made from datadir/=ASCII.PCX (the window font) and
# datadir/=BOOKFNT.PCX (the book font, whose upper half holds box pieces and
# picture tiles for the books):
#
#   =ASCII.PCX     its accented capitals (CAPITALS below), each made from the plain
#                  capital, two rows shorter, with the accent of the lowercase letter
#                  on top (or its cedilla or ogonek below), and ß
#   =BOOKTXT.PCX   black window text: the book font with book-style copies of the
#                  window font's letters above 0x7F, at the same codes
#   =BOOK<n>.PCX   the books of translation <n>: the book font with that
#                  language's letters in the codes no book uses (language/books/FONTS.txt)
#
# Usage: language/make_fonts.py        (from the repository root; needs Pillow)
import os, sys
import unicodedata
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATADIR = os.path.join(ROOT, 'datadir')
SLOTS = list(range(0x10, 0x1E)) + [0x1F, 0x8C]          # as slc's book_slot_codes
POLISH = 'ąćęłńśźżŁŻ'                                    # window font codes 0xD0-0xD9
KEY = [254, 2, 254]
# The combining mark of each lowercase letter in CAPITALS (to name its capital)
ACCENTS = {}

# Accented capital: (code in the window font, plain capital, lowercase letter whose
# accent it takes).  The Latin-1 ones keep their codes where the font is free
# (0xC0-0xCF); the rest go in free codes.  slc's font_chars matches this table.
CAPITALS = [
    (0xC0, 'A', 'à'), (0xC1, 'A', 'á'), (0xC2, 'A', 'â'), (0xC3, 'A', 'ã'),
    (0xC4, 'A', 'ä'), (0xC5, 'A', 'å'), (0xC7, 'C', 'ç'), (0xC8, 'E', 'è'),
    (0xC9, 'E', 'é'), (0xCA, 'E', 'ê'), (0xCB, 'E', 'ë'), (0xCC, 'I', 'ì'),
    (0xCD, 'I', 'í'), (0xCE, 'I', 'î'), (0xCF, 'I', 'ï'),
    (0x90, 'N', 'ñ'), (0x91, 'O', 'ò'), (0x92, 'O', 'ó'), (0x93, 'O', 'ô'),
    (0x94, 'O', 'õ'), (0x95, 'O', 'ö'), (0x96, 'U', 'ù'), (0x97, 'U', 'ú'),
    (0x98, 'U', 'û'), (0x99, 'U', 'ü'), (0x9A, 'Y', 'ý'), (0x9B, 'Y', 'ÿ'),
    (0x9C, 'A', 'ą'), (0x9D, 'C', 'ć'), (0x9E, 'E', 'ę'), (0x9F, 'N', 'ń'),
    (0xA2, 'S', 'ś'), (0xA3, 'Z', 'ź'), (0xD9, 'Z', 'ż'),
]
SHARP_S = 0xA4                 # ß, drawn below (SHARP_S_ART)
BELOW = 'çąę'                   # marks under the letter
for _, _, lower in CAPITALS:
    ACCENTS[lower] = unicodedata.normalize('NFD', lower)[1:]

ascii_font = Image.open(os.path.join(DATADIR, '=ASCII.PCX'))
book_font = Image.open(os.path.join(DATADIR, '=BOOKFNT.PCX'))
ap, bp = ascii_font.getpalette(), book_font.getpalette()
rgb = lambda pal, i: pal[i*3:i*3+3]
trans = next(i for i in range(256) if rgb(bp, i) == KEY)
black = min((i for i in set(book_font.tobytes()) if i != trans), key=lambda i: sum(rgb(bp, i)))

def window_code(letter):
    if letter in POLISH:
        return 0xD0 + POLISH.index(letter)
    if letter == 'ß':
        return SHARP_S
    for code, plain, lower in CAPITALS:
        if letter == unicodedata.normalize('NFC', plain + ACCENTS[lower]):
            return code
    code = ord(letter)
    if code in (0xA1, 0xBF) or (0xE0 <= code <= 0xFF and code != 0xF7):
        return code
    sys.exit('The window font has no %s' % letter)

def cell(font, code):
    x0, y0 = (code % 16) * 16, (code // 16) * 16
    return [[font.getpixel((x0+x, y0+y)) for x in range(16)] for y in range(16)]

def put_cell(font, code, pixels):
    x0, y0 = (code % 16) * 16, (code // 16) * 16
    for y in range(16):
        for x in range(16):
            font.putpixel((x0+x, y0+y), pixels[y][x])

def make_capital(plain, lower, below):
    # Window glyphs: black outline, shaded fill; capitals have their outline at rows
    # 1 and 12, lowercase accents sit in rows 1-3 over a body outlined from row 4.
    clear = next(i for i in range(256) if rgb(ap, i) == KEY)
    kind = lambda i: '.' if i == clear else ('#' if sum(rgb(ap, i)) > 300 else 'o')
    out = [[clear] * 16 for y in range(16)]
    if below:
        # Full-height capital with the lowercase letter's mark under row 12...
        for y in range(16):
            out[y] = list(plain[y])
        for y in range(12, 16):
            for x in range(16):
                if kind(lower[y][x]) != '.' and (y > 12 or kind(lower[y][x]) == '#'):
                    out[y][x] = lower[y][x]
        return out
    # Two rows shorter: drop the fill rows most like the row above them...
    rows = [list(r) for r in plain[1:13]]
    for _ in range(2):
        diff = lambda i: sum(kind(a) != kind(b) for a, b in zip(rows[i], rows[i-1]))
        drop = min(range(2, len(rows) - 1), key=lambda i: (diff(i), -i))
        del rows[drop]
    for y, r in enumerate(rows):
        out[3 + y] = r
    # ...and the accent one row higher than on the lowercase letter, its bottom
    # resting on the capital's top outline...
    outline = min((i for r in plain for i in r if kind(i) == 'o'), key=lambda i: sum(rgb(ap, i)))
    for y in range(1, 4):
        for x in range(16):
            if kind(lower[y][x]) != '.':
                out[y-1][x] = lower[y][x]
    for x in range(16):
        if kind(lower[3][x]) == '#' and kind(out[3][x]) == '.':
            out[3][x] = outline
    return out

SHARP_S_ART = [            # o outline, # fill (shaded like B's row), . clear
    '................',
    '..oooooooo......',
    '.oo######oo.....',
    '.oo##oooo##o....',
    '.oo##o..o##o....',
    '.oo##o.oo##o....',
    '.oo##o.o##oo....',
    '.oo##o.oo###oo..',
    '.oo##o..ooo###o.',
    '.oo##o....oo##o.',
    '.oo##o.oooo###o.',
    '.oo##o.o#####o..',
    '.oooooooooooo...',
    '................', '................', '................']

def make_sharp_s(b):
    clear = next(i for i in range(256) if rgb(ap, i) == KEY)
    out = [[clear] * 16 for y in range(16)]
    outline = b[1][1]
    for y, row in enumerate(SHARP_S_ART):
        fills = [i for i in b[y] if i != clear and sum(rgb(ap, i)) > 300]
        fill = max(set(fills), key=fills.count) if fills else outline
        for x, ch in enumerate(row):
            if ch == 'o':
                out[y][x] = outline
            elif ch == '#':
                out[y][x] = fill
    return out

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

for code, plain, lower in CAPITALS:
    put_cell(ascii_font, code, make_capital(cell(ascii_font, ord(plain)),
                                            cell(ascii_font, window_code(lower)), lower in BELOW))
put_cell(ascii_font, SHARP_S, make_sharp_s(cell(ascii_font, ord('B'))))
save(ascii_font, '=ASCII.PCX')

booktxt = book_font.copy()
for code in [0xA1, 0xBF] + list(range(0xD0, 0xDA)) + [c for c in range(0xE0, 0x100) if c != 0xF7] \
        + [code for code, plain, lower in CAPITALS] + [SHARP_S]:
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
