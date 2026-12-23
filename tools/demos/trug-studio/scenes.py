#!/usr/bin/env python3
"""The three pictures of the Trug slider, put together from the product pictures.

    python3 tools/demos/trug-studio/scenes.py CUT_DIR PACK_DIR THEME_DIR
"""
import os, sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from items import ITEMS, PACKS
from pictures import cutout

cuts, packs, theme = sys.argv[1:4]
W, H = 1900, 756
cache = {}


def piece(n):
    if n not in cache:
        if n in PACKS:
            m = Image.open(os.path.join(packs, n + '.png')).convert('RGBA')
            cache[n] = m.crop(m.getchannel('A').point(lambda v: 255 if v > 40 else 0).getbbox())
        else:
            pid, _, *part = ITEMS[n]
            cache[n] = cutout(cuts, pid, *part)
    return cache[n]


def scene(name, top, bottom, things, tall=False, dark=(40, 44, 30)):
    """things: (piece, center x, center y, longer side, turn, how high it floats)"""
    w, h = (900, 1000) if tall else (W, H)
    S = Image.new('RGB', (1, h))
    t, b = (tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) for c in (top, bottom))
    for y in range(h):
        S.putpixel((0, y), tuple(round(t[i] + (b[i] - t[i]) * y / h) for i in range(3)))
    S = S.resize((w, h)).convert('RGBA')
    for n, x, y, size, turn, up in things:
        m = piece(n)
        k = size / max(m.size)
        m = m.resize((round(m.width * k), round(m.height * k)), Image.LANCZOS)
        if turn:
            m = m.rotate(turn, Image.BICUBIC, expand=True)
        at = (round(x - m.width / 2), round(y - m.height / 2))
        full = Image.new('L', (w, h))
        full.paste(m.getchannel('A'), at)
        for dx, dy, blur, k in ((up * 1.1, up * 1.5, up * 1.2, .26), (up * .25, up * .4, up * .3, .3)):
            sh = Image.new('L', (w, h))
            sh.paste(full, (round(dx), round(dy)))
            S.paste(dark + (255,), (0, 0), sh.filter(ImageFilter.GaussianBlur(blur)).point(lambda v, k=k: int(v * k)))
        layer = Image.new('RGBA', (w, h))
        layer.paste(m, at)
        S.alpha_composite(layer)
    f = os.path.join(theme, 'assets/images/scenes', name + '.webp')
    os.makedirs(os.path.dirname(f), exist_ok=True)
    S.convert('RGB').save(f, 'WEBP', quality=84, method=6)
    print(name, os.path.getsize(f) // 1024, 'KB')


scene('salads', '#d9e6d2', '#c3d6bd', [
    ('salmon-bowl', 1690, 90, 560, 20, 24), ('crunchy-kale-salad', 1660, 700, 520, -30, 24), ('garden-bowl', 1180, 400, 620, 0, 30),
    ('lemons', 1490, 372, 190, 0, 12), ('butterhead-lettuce', 850, 690, 260, 0, 12), ('sweet-peppers-yellow', 850, 86, 190, 10, 12)])
scene('fruit', '#f6dcd2', '#efc6b8', [
    ('pineapple', 1330, 330, 640, 12, 22), ('watermelon', 1690, 420, 600, 0, 24), ('oranges', 1120, 530, 260, 0, 16), ('peaches', 1420, 640, 360, 0, 16),
    ('strawberries', 960, 650, 220, -8, 12), ('kiwis', 1090, 330, 230, -12, 12), ('blueberries', 1720, 690, 300, 0, 16), ('cherries', 860, 470, 170, 14, 10), ('lemons', 1620, 90, 240, 0, 14)])
scene('pantry', '#f8e6b0', '#efd080', [
    ('house-coffee', 1600, 330, 540, 5, 20), ('oat-drink', 1010, 380, 590, 0, 20), ('granola', 1240, 340, 520, -4, 20), ('basmati-rice', 1800, 400, 500, 8, 20), ('tomato-sauce', 1420, 440, 480, 0, 20),
    ('sparkling-lemon', 1150, 510, 410, 0, 16), ('strawberry-jam', 1295, 610, 270, 0, 16), ('cold-brew', 1690, 520, 410, 0, 16), ('butter', 1510, 660, 260, 0, 12), ('lemons', 880, 660, 200, 0, 12)])
