#!/usr/bin/env python3
"""Draw the pictures of the Tola demo.

    python3 tools/demos/tola-studio/render.py WORK_DIR THEME_DIR PLAYWRIGHT_INDEX OIDN [part of a name …]

WORK_DIR gets the PNG files and holds node_modules (see shoot.mjs, and run
patch.py once); THEME_DIR is the theme, whose assets/images/ gets the WebP
files. About a minute per picture. A PNG that is there is not drawn again.
"""
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import tola_catalogue as cat


def mix(a, b, t):
    return '#' + ''.join(f'{round(int(a[i:i + 2], 16) * (1 - t) + int(b[i:i + 2], 16) * t):02x}' for i in (0, 2, 4))


def bottle(o, kind='flask', **m):
    return {'kind': kind, 'oil': '#' + o['oil'], 'dens': o['dens'] * 1.45, 'name': o['title'], **m}


DEEP = {'taif-rose': '7d3b35', 'sylhet-oud': '3a2a22', 'vetiver': '3f4a26', 'saffron': '97401a', 'amber': '9a6420', 'white-musk': '6f7b78'}


def jobs():
    out = []
    add = lambda name, items, **k: out.append({'name': name, 'items': items, 'spp': 44, 'max': 90, 'exposure': .66, **k})
    for n, o in enumerate(cat.OILS):
        wall, h, turn = mix(o['wall'], 'b4b1a7', .38), o['handle'], (.24, -.24)[n % 2]
        add(f'products/{h}', [bottle(o, ry=turn)], ground=wall)
        add(f'products/{h}-roll', [bottle(o, 'roll', k=1.24)], ground=wall, w=800, h=1000, at=[0, 33, 0], spp=36)
        add(f'products/{h}-sizes', [bottle(o, x=-25, z=-6, ry=.2), bottle(o, k=.8, x=16, z=4, ry=-.15), bottle(o, 'roll', x=42, z=14, k=.92)], ground=wall, cam=[0, 86, 425], at=[2, 36, 0], spp=36)
    for h in cat.HERO:
        o, deep = cat.BY[h], mix(DEEP[h], '6b665c', .22)
        stone = dict(kind='slab', w=92, d=60, h=14, color=deep)
        add(f'hero/{h}', [stone, dict(kind='slab', w=52, d=44, h=9, color=deep, y=14, z=-4), bottle(o, y=23, z=-2, ry=.26)], ground=deep, w=960, h=1240, cam=[0, 96, 440], at=[0, 58, 0], exposure=.8, key=[-190, 250, -90])
    # the right half of the wide hero: room on the left for the words and above for the header
    for h, g, turn in (('taif-rose', '#6b3530', .26), ('sylhet-oud', '#3f3028', .26), ('jasmine', '#424a29', .26)):
        add(f'duo/{h}', [dict(kind='disc', R=54, h=16, color=g), bottle(cat.BY[h], y=16, ry=turn)], ground=g, w=1400, h=1400, cam=[-25, 96, 500], at=[-20, 55, 0], exposure=.8, key=[-190, 250, -90], max=150)
    moss, green = '#8b8f74', '#24352a'
    B = cat.BY
    add('products/layering-pair', [bottle(B['taif-rose'], x=-17, z=-3, ry=.2, k=.86), bottle(B['sandalwood'], x=20, z=5, ry=-.18, k=.86)], ground='#a9998c', cam=[0, 82, 400], at=[0, 32, 0])
    add('products/gift-box', [dict(kind='tray', w=98, d=42, h=22, color=green), *[bottle(B[h], x=x, y=11.5, k=.62) for h, x in (('white-musk', -30), ('amber', 0), ('taif-rose', 30))]], ground=moss, cam=[0, 140, 460], at=[0, 28, 0])
    add('products/oud-chips', [dict(kind='jar', name='Oud Chips', colors=['#5b3a22', '#7a5230', '#432a19', '#8b6540'])], ground='#9c8a78', at=[0, 29, 0], cam=[0, 92, 330])
    add('products/amber-bakhoor', [dict(kind='jar', name='Amber Bakhoor', colors=['#3b2113', '#532d17', '#2c180e'], fill=26, lid='brass')], ground='#b8a07a', at=[0, 29, 0], cam=[0, 92, 330])
    add('products/incense-burner', [dict(kind='burner', color='#c8b79a')], ground='#a59a88', at=[0, 34, 0], cam=[0, 96, 330])
    add('products/incense-burner-moss', [dict(kind='burner', color='#5f6a43')], ground='#a59a88', at=[0, 34, 0], cam=[0, 96, 330])
    add('products/rose-water', [dict(kind='tall', name='Rose Water', oil='#f3dcd6', dens=60)], ground='#bba19a', at=[0, 52, 0], cam=[0, 92, 430])
    add('products/empty-roll-ons', [dict(kind='roll', empty=True, x=x, z=z, k=1.05) for x, z in ((-23, -4), (1, 5), (25, -3))], ground='#a3a79a', at=[0, 30, 0], cam=[0, 80, 360])
    # wide pictures
    wide = dict(w=1800, h=1125, spp=30, max=170)
    line = ['white-musk', 'orange-blossom', 'amber', 'taif-rose', 'sylhet-oud', 'vetiver', 'jasmine', 'saffron']
    add('scenes/bottles', [bottle(B[h], x=-157 + i * 45, z=(-6, 6)[i % 2], ry=(.18, -.14)[i % 2]) for i, h in enumerate(line)], ground=moss, cam=[0, 92, 770], at=[0, 40, 0], exposure=1.05, soft=60, key=[-230, 230, -170], **wide)
    add('scenes/open', [bottle(B['sandalwood'], open=True, x=-26, ry=.25), dict(kind='stopper', x=38, z=26, ry=-.35)], ground='#9d9a80', cam=[10, 98, 445], at=[13, 32, 0], **{**wide, 'w': 1500, 'h': 1180})
    five = [('taif-rose', -44), ('amber', -22), ('vetiver', 0), ('saffron', 22), ('jasmine', 44)]
    add('scenes/vials', [dict(kind='vial', oil='#' + B[h]['oil'], dens=B[h]['dens'] * 1.4, x=x, z=(i % 2) * 7) for i, (h, x) in enumerate(five)], ground='#a7a58d', cam=[0, 42, 240], at=[0, 19, 0], **{**wide, 'w': 1600, 'h': 860})
    add('scenes/fill', [bottle(B[h], x=x, z=z, ry=r) for h, x, z, r in (('sylhet-oud', -58, -30, .3), ('amber', -8, 12, .16), ('taif-rose', 44, -22, -.2))], ground='#4a3c30', cam=[0, 92, 470], at=[0, 36, 0], exposure=.8, **{**wide, 'w': 1400, 'h': 1250})
    return out


def main():
    work, theme, playwright, oidn = sys.argv[1:5]
    only = sys.argv[5:]
    todo = [j for j in jobs() if not only or any(p in j['name'] for p in only)]
    os.makedirs(work, exist_ok=True)
    listing = os.path.join(work, 'jobs.json')
    json.dump(todo, open(listing, 'w'))
    subprocess.run(['node', os.path.join(HERE, 'shoot.mjs'), work, listing, os.path.join(work, 'png'), playwright, oidn], check=True)
    for j in todo:
        to = os.path.join(theme, 'assets/images', j['name'] + '.webp')
        os.makedirs(os.path.dirname(to), exist_ok=True)
        subprocess.run(['cwebp', '-quiet', '-q', '84', os.path.join(work, 'png', j['name'] + '.png'), '-o', to], check=True)


if __name__ == '__main__':
    main()
