#!/usr/bin/env python3
"""Turn cut-out photos and the drawn packs into the Trug demo's pictures.

    python3 tools/demos/trug-studio/pictures.py CUT_DIR PACK_DIR THEME_DIR [name …]

CUT_DIR holds one transparent PNG for each photo in items.py (cut.swift makes
them on a Mac), PACK_DIR the PNGs of render.py. Every product stands at the
same visual size on a transparent square, with a soft shadow under it.
"""
import os, sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from items import ITEMS, PACKS

S = 880


def cutout(cuts, pid, part=None, seed=None):
    m = Image.open(os.path.join(cuts, pid + '.png')).convert('RGBA')
    if part == 'peaches':  # three in a column: a whole one on each side, the half in front
        t = m.height // 3
        a, b, c = (m.crop((0, i * t, m.width, (i + 1) * t)) for i in range(3))
        w, m = m.width, Image.new('RGBA', (int(m.width * 1.95), int(t * 1.28)))
        for x, y, e in ((0, 0, a), (int(w * .93), 0, c), (int(w * .47), int(t * .27), b)):
            m.alpha_composite(e, (x, y))
    elif part:
        m = m.crop((int(part[0] * m.width), int(part[1] * m.height), int(part[2] * m.width), int(part[3] * m.height)))
    if max(m.size) > 1600:
        m.thumbnail((1600, 1600), Image.LANCZOS)
    if seed:  # only the piece that this point is in
        k = m.getchannel('A').point(lambda v: 255 if v > 90 else 0)
        ImageDraw.floodfill(k, (int(seed[0] * m.width), int(seed[1] * m.height)), 128)
        k = k.point(lambda v: 255 if v == 128 else 0).filter(ImageFilter.MaxFilter(5))
        m.putalpha(ImageChops.multiply(m.getchannel('A'), k))
    # a hair off the edge, so that nothing of the old background is left
    a = m.getchannel('A').filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(.8))
    m.putalpha(a)
    return m.crop(a.point(lambda v: 255 if v > 40 else 0).getbbox())


def stand(m, size, side=S, low=.93, dark=.30):
    """The cut-out in a square: as big as its area allows, on a soft shadow."""
    k = size * side / max(m.size)
    # long, thin things would look small beside round ones
    m = m.resize((max(1, round(m.width * k)), max(1, round(m.height * k))), Image.LANCZOS)
    x, y = (side - m.width) // 2, round((side - m.height) / 2)
    out = Image.new('RGBA', (side, side))
    a = Image.new('L', (side, side))
    a.paste(m.getchannel('A'), (x, y))
    soft = ImageChops.offset(a, 0, round(side * .022)).filter(ImageFilter.GaussianBlur(side * .024))
    near = ImageChops.offset(a, 0, round(side * .006)).filter(ImageFilter.GaussianBlur(side * .007))
    sh = ImageChops.lighter(soft.point(lambda v: int(v * dark)), near.point(lambda v: int(v * dark * .7)))
    out.paste((38, 34, 24, 255), (0, 0), sh)
    out.alpha_composite(m, (x, y))
    return out


if __name__ == '__main__':
    cuts, packs, theme, only = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
    dest = os.path.join(theme, 'assets/images/products')
    os.makedirs(dest, exist_ok=True)
    total = 0
    for n in list(ITEMS) + list(PACKS):
        if only and n not in only:
            continue
        if n in PACKS:
            m = Image.open(os.path.join(packs, n + '.png')).convert('RGBA')
            m, size = m.crop(m.getchannel('A').point(lambda v: 255 if v > 40 else 0).getbbox()), PACKS[n]
        else:
            pid, size, *part = ITEMS[n]
            m = cutout(cuts, pid, *part)
        f = os.path.join(dest, n + '.webp')
        stand(m, size).save(f, 'WEBP', quality=80, alpha_quality=85, method=6)
        total += os.path.getsize(f)
    print(total // 1024, 'KB')
