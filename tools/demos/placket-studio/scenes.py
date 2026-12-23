#!/usr/bin/env python3
"""The wide pictures of the Placket demo: several models in front of one wall.

    python3 tools/demos/placket-studio/scenes.py CUT_DIR THEME_DIR

Prints where each figure stands, in percent, for the + buttons of the slider.
"""
import os, sys
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from studio import backdrop, figure, stand

cuts, theme = sys.argv[1:3]
W, H = 2100, 1320


def window(m, warm=(255, 236, 205), power=.42, tilt=-.22):
    """Sun through a tall window: bright panes on the wall."""
    w, h = m.size
    p = Image.new('L', (w, h))
    d = ImageDraw.Draw(p)
    for i in range(3):
        for j in range(4):
            x, y = w * (.42 + i * .17), h * (-.12 + j * .27)
            q = [(x, y), (x + w * .15, y + h * .05), (x + w * .15, y + h * .29), (x, y + h * .24)]
            d.polygon([(a + b * tilt, b) for a, b in q], fill=255)
    p = p.filter(ImageFilter.GaussianBlur(16))
    # the panes fade towards the floor
    fade = Image.linear_gradient('L').resize((w, h)).point(lambda v: 255 - int(v * .75))
    m.paste(Image.new('RGB', (w, h), warm), (0, 0), ImageChops.multiply(p, fade).point(lambda v: int(v * power)))
    return m


def scene(name, tone, people, w=W, h=H, floor=False, sun=True, power=.42):
    m = backdrop(tone, w, h, floor=floor)
    if sun:
        m = window(m, power=power)
    for pid, x, foot, tall in people:
        f = figure(cuts, pid)
        left, top, fw, fh = stand(m, f, x * w, foot * h, tall * h, floor=floor)
        print(f'{name} {pid}: {100 * (left + fw / 2) / w:.0f}% {100 * (top + fh * .42) / h:.0f}%')
    f = os.path.join(theme, 'assets/images/scenes', name + '.webp')
    os.makedirs(os.path.dirname(f), exist_ok=True)
    m.save(f, 'WEBP', quality=82, method=6)
    print(name, os.path.getsize(f) // 1024, 'KB')


scene('trio', '#d9cfc3', [('b38', .52, 1.72, 1.58), ('d49', .2, 1.06, .95), ('c7', .81, 1.1, .98)])
scene('camel', '#b98467', [('c94', .24, .96, .84), ('c93', .5, .97, .87), ('c92', .74, .96, .85)], floor=True, power=.24)
scene('dresses', '#cfd8d6', [('b65', .2, .95, .8), ('b58', .49, .97, .87), ('c17', .78, .96, .83)], floor=True, power=.36)
scene('dress-tall', '#c9a79a', [('b58', .5, 1.62, 1.5)], 1440, 1600, power=.3)
scene('layer-tall', '#a9b0ac', [('c95', .5, 1.06, .97)], 1440, 1600, power=.3)
scene('knit', '#c7ab7f', [('d38', .5, 1.05, .98)], 1000, 1500, power=.3)
scene('mustard', '#8d9a94', [('c25', .5, 1.05, .98)], 1000, 1500, power=.25)
scene('satin', '#b79f8c', [('b48', .5, .97, .88)], 1000, 1500, floor=True, power=.26)
scene('monochrome', '#cbc3b8', [('c42', .5, .97, .9)], 1000, 1500, floor=True, power=.34)
scene('denim', '#b4bfc6', [('c79', .5, .97, .88)], 1000, 1500, floor=True, power=.32)
