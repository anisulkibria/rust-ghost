#!/usr/bin/env python3
"""Put every model of the Placket demo into the same studio.

    python3 tools/demos/placket-studio/studio.py CUT_DIR THEME_DIR [name …]

CUT_DIR holds one transparent PNG per photo in picks.json (cut.swift makes
them on a Mac with Apple Vision). Each figure is set on a painted backdrop
with one light from the left, a soft shadow and a little grain, 1000 × 1500.
"""
import os, sys
from PIL import Image, ImageChops, ImageEnhance, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from items import DYE, PICTURES, SPILL

W, H = 1000, 1500
rgb = lambda c: tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def backdrop(tone, w=W, h=H, floor=True):
    """A paper roll: brighter where the light falls, a bend where wall turns into floor."""
    r, g, b = rgb(tone)
    sw, sh = w // 8, h // 8
    m = Image.new('RGB', (sw, sh))
    px = m.load()
    for y in range(sh):
        v = y / sh
        for x in range(sw):
            u = x / sw
            k = 1.055 - .16 * (((u - .36) * w / h * 1.5) ** 2 + (v - .34) ** 2) ** .5
            if floor and v > .8:
                t = (v - .8) / .2
                k += -.03 * (1 - (2 * min(t, .5) - 0) ** 2) * min(1, t * 6) + .05 * t * t
            px[x, y] = tuple(min(255, max(0, round(c * k))) for c in (r, g, b))
    m = m.resize((w, h), Image.BICUBIC)
    grain = Image.effect_noise((w, h), 7).convert('RGB')
    return Image.blend(m, ImageChops.soft_light(m, grain), .35)


def dye(m, how, color):
    """The garment in another color: folds and light stay, the hue changes."""
    r, g, b = rgb(color)
    hue, sat, val = m.convert('RGB').convert('HSV').split()
    if how == 'green':
        mask = ImageChops.multiply(hue.point(lambda v: 255 if 58 < v < 132 else 0), sat.point(lambda v: 255 if v > 60 else 0))
        top, gain = 118, 1.0
    else:
        mask = ImageChops.multiply(sat.point(lambda v: 255 if v < 46 else 0), val.point(lambda v: 255 if v > 96 else 0))
        band = Image.new('L', m.size)
        band.paste(255, (0, int(m.height * (.13 if how == 'white' else 0)), m.width, int(m.height * (.64 if how == 'white' else 1))))
        mask = ImageChops.multiply(mask, band)
        top, gain = 236, 1.0
    mask = mask.filter(ImageFilter.MedianFilter(5)).filter(ImageFilter.MaxFilter(3)).filter(ImageFilter.GaussianBlur(1.2))
    light = m.convert('L')
    out = Image.merge('RGB', [light.point(lambda v, c=c: min(255, round(c * gain * v / top + max(0, v - top) * .5))) for c in (r, g, b)])
    new = m.convert('RGB')
    new.paste(out, (0, 0), mask)
    new = new.convert('RGBA')
    new.putalpha(m.getchannel('A'))
    return new


def figure(cuts, name):
    m = Image.open(os.path.join(cuts, name + '.png')).convert('RGBA')
    if m.height > 2000:
        m = m.resize((round(m.width * 2000 / m.height), 2000), Image.LANCZOS)
    a = m.getchannel('A').filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(.7))
    m.putalpha(a)
    if name in SPILL:  # light from a colored background in the hair and on the edges
        lo, hi = SPILL[name]
        hue = m.convert('RGB').convert('HSV').getchannel('H').point(lambda v: 255 if lo <= v <= hi else 0)
        edge = ImageChops.subtract(a, a.filter(ImageFilter.MinFilter(21)).filter(ImageFilter.GaussianBlur(5)))
        grey = ImageEnhance.Brightness(ImageEnhance.Color(m.convert('RGB')).enhance(.22)).enhance(.72)
        m.paste(grey, (0, 0), ImageChops.multiply(hue, edge).filter(ImageFilter.GaussianBlur(1.5)))
        m.putalpha(a)
    return m.crop(a.point(lambda v: 255 if v > 40 else 0).getbbox())


def stand(frame, m, x, foot, tall, floor=True, dark=(46, 38, 32)):
    """Puts a figure `tall` pixels high into the frame, `x` its middle and `foot` its lowest point."""
    k = tall / m.height
    m = m.resize((round(m.width * k), round(m.height * k)), Image.LANCZOS)
    rgbm = ImageEnhance.Color(m.convert('RGB')).enhance(.93)
    rgbm.putalpha(m.getchannel('A'))
    m = rgbm
    w, h = frame.size
    at = (round(x - m.width / 2), round(foot - m.height))
    full = Image.new('L', (w, h))
    full.paste(m.getchannel('A'), at)
    s = tall / 1350
    if floor:
        # the feet on the paper, and a long, faint shadow behind
        feet = Image.new('L', (w, h))
        cut = max(0, round(foot - 58 * s))
        feet.paste(full.crop((0, cut, w, h)).resize((w, max(1, round((h - cut) * .42)))), (0, round(foot - 26 * s)))
        frame.paste(dark, (0, 0), feet.filter(ImageFilter.GaussianBlur(13 * s)).point(lambda v: int(v * .62)))
        lay = full.transform((w, h), Image.AFFINE, (1, .34, -.34 * foot, 0, 2.7, foot - 2.7 * foot), Image.BILINEAR)
        frame.paste(dark, (0, 0), lay.filter(ImageFilter.GaussianBlur(26 * s)).point(lambda v: int(v * .17)))
    wall = ImageChops.offset(full, round(46 * s), round(18 * s))
    frame.paste(dark, (0, 0), wall.filter(ImageFilter.GaussianBlur(48 * s)).point(lambda v: int(v * (.12 if floor else .2))))
    layer = Image.new('RGBA', (w, h))
    layer.paste(m, at)
    frame.paste(layer, (0, 0), layer)
    return at + m.size


def picture(cuts, name, color=None):
    pid, tone, tall, shift, kind = PICTURES[name]
    m = figure(cuts, pid)
    if color:
        how, values = DYE[name]
        m = dye(m, how, values[color])
    f = backdrop(tone, floor=kind == 'floor')
    t = tall * H
    if kind == 'floor':
        t = min(t, W * .94 * m.height / m.width)
        stand(f, m, W / 2 + shift * W, H * .955, t)
    else:
        stand(f, m, W / 2 + shift * W, H + 6, t, floor=False)
    return f


if __name__ == '__main__':
    cuts, theme, only = sys.argv[1], sys.argv[2], sys.argv[3:]
    dest = os.path.join(theme, 'assets/images/products')
    os.makedirs(dest, exist_ok=True)
    total = n = 0
    for name in PICTURES:
        for color in [None] + list(DYE.get(name, (0, {}))[1]):
            out = f'{name}-{color}' if color else name
            if only and name not in only:
                continue
            f = os.path.join(dest, out + '.webp')
            picture(cuts, name, color).save(f, 'WEBP', quality=80, method=6)
            total += os.path.getsize(f)
            n += 1
    print(n, 'pictures,', total // 1024, 'KB')
