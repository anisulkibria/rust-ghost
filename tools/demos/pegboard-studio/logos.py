#!/usr/bin/env python3
"""logos.py THEMES OUT: the client logos of the Pegboard demo as outlined SVGs,
so that they need no font. Needs fonttools and brotli."""
import glob, os, sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen

themes, out = sys.argv[1:3]
C = '#000026'
# name, word, font, axes, letter spacing, mark drawn in a 100 x 100 box
LOGOS = [
    ('ovalen', 'ovalen', 'jost', {'wght': 600}, 0, '<path d="M50 14c28 0 48 14 48 36S78 86 50 86 2 72 2 50s20-36 48-36zm0 17c-17 0-29 7-29 19s12 19 29 19 29-7 29-19-12-19-29-19z"/>'),
    ('relaystack', 'relaystack', 'host-grotesk', {'wght': 700}, -12, '<path d="m50 4 42 21-42 21L8 25zM8 42l42 21 42-21v17L50 80 8 59zM8 72l42 21 42-21v4L50 100 8 78z" transform="translate(0 -2)"/>'),
    ('keyhouse', 'keyhouse', 'figtree', {'wght': 800}, -8, '<path d="M50 4 94 40v56H6V40zm0 30a14 14 0 0 0-8 25.500l-5 22h26l-5-22A14 14 0 0 0 50 34z"/>'),
    ('switchback', 'switchback', 'funnel-display', {'wght': 700}, -6, '<path d="M14 92h62a18 18 0 0 0 0-36H30a7 7 0 0 1 0-14h52V26H30a23 23 0 0 0 0 46h46a2 2 0 0 1 0 4H14z" transform="translate(0 -8)"/>'),
    ('latchkey', 'latchkey', 'manrope', {'wght': 800}, -14, '<path d="M50 6a27 27 0 0 0-27 27v11h-9v50h72V44h-9V33A27 27 0 0 0 50 6zm0 16a11 11 0 0 1 11 11v11H39V33a11 11 0 0 1 11-11z"/>'),
    ('tallybook', 'tallybook', 'red-hat-display', {'wght': 800}, -10, '<path d="M6 92h18V46H6zM32 92h18V8H32zM58 92h18V32H58zM84 92h12V62H84z"/>'),
    ('halden', 'HALDEN', 'epilogue', {'wght': 900}, -24, ''),
    ('nightshift', 'nightshift', 'unbounded', {'wght': 800}, -30, ''),
    ('morrow', 'Morrow', 'instrument-serif', {}, -10, '<path d="M10 18h62v44a26 26 0 0 1-26 26H36a26 26 0 0 1-26-26zM76 28h4a18 18 0 0 1 0 36h-6V53h6a7 7 0 0 0 0-14h-4z"/>'),
]
os.makedirs(out, exist_ok=True)
for name, word, face, axes, track, mark in LOGOS:
    f = TTFont(glob.glob(f'{themes}/*/assets/fonts/{face}.woff2')[0])
    if 'fvar' in f:
        f = instantiateVariableFont(f, {a.axisTag: axes.get(a.axisTag, a.defaultValue) for a in f['fvar'].axes})
    gs, cmap, em = f.getGlyphSet(), f.getBestCmap(), f['head'].unitsPerEm
    k, x0 = 100 / em, 112 if mark else 0
    x, d, box = 0, [], [0, 0]
    for ch in word:
        g = gs[cmap[ord(ch)]]; pen = SVGPathPen(gs, ntos=lambda v: f'{v:.1f}'.rstrip('0').rstrip('.')); b = BoundsPen(gs)
        g.draw(TransformPen(pen, (k, 0, 0, -k, x0 + x * k, 0))); g.draw(b); d.append(pen.getCommands())
        if b.bounds: box = [min(box[0], b.bounds[1] * k), max(box[1], b.bounds[3] * k)]
        x += g.width + track * em / 1000
    top, low = -box[1], -box[0]; h = 110; mid = (-f['OS/2'].sxHeight * k if word.islower() and getattr(f['OS/2'], 'sxHeight', 0) else -box[1]) / 2
    w = x0 + x * k
    m = f'<g transform="translate(0 {mid - 50 * .92:.1f}) scale(.92)" fill-rule="evenodd">{mark}</g>' if mark else ''
    open(f'{out}/{name}.svg', 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {mid - h / 2:.1f} {w:.1f} {h}" width="{w * .44:.0f}" height="{h * .44:.0f}" fill="{C}">{m}<path d="{"".join(d)}"/></svg>')
    print(name, round(w), end='; ')
