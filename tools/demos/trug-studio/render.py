#!/usr/bin/env python3
"""Draw the packaged goods of the Trug demo.

    python3 tools/demos/trug-studio/render.py WORK_DIR OUT_DIR PLAYWRIGHT_INDEX [name …]

WORK_DIR holds `node_modules/three` (0.188); OUT_DIR gets one PNG for each
product, which pictures.py turns into the theme's WebP files.
"""
import json, os, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
work, out, playwright, only = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
label = lambda bg, name, size, art, **k: {'bg': bg, 'name': name, 'size': size, 'art': art, **k}
PACKS = {
    'whole-milk': {'kind': 'carton', 'cap': '#1e4a36', 'label': label('#a5c9df', 'Whole Milk', 'Half gallon', 'drop', ink='#17261d', ny=.87, as_=.27, ty=.21)},
    'oat-drink': {'kind': 'carton', 'cap': '#f6c945', 'label': label('#e8c17a', 'Oat Drink', '32 fl oz', 'grain', ink='#17261d', ny=.87, ty=.21, as_=.32)},
    'cold-brew': {'kind': 'can', 'r': 27, 'h': 126, 'label': label('#2b1b14', 'Cold Brew', '8.4 fl oz', 'bean', ink='#f3dcc0', disc='#e9c79c', ny=.88)},
    'sparkling-lemon': {'kind': 'can', 'r': 27, 'h': 126, 'label': label('#1e6a52', 'Sparkling|Lemon', '8.4 fl oz', 'lemon', ny=.9, ay=.5, ty=.2)},
    'strawberry-jam': {'kind': 'food', 'r': 33, 'h': 78, 'fill': '#8f1424', 'lid': '#c92f3c', 'label': label('#fbeee6', 'Strawberry Jam', '12 oz', 'berry', ink='#6d1420', ny=.8, ay=.48, as_=.17, ty=.25, big=.3, ns=.12)},
    'tomato-sauce': {'kind': 'food', 'r': 34, 'h': 122, 'nk': 25, 'fill': '#b5301b', 'lid': '#1e4a36', 'label': label('#f6c945', 'Tomato & Basil', '24 oz', 'tomato', ink='#4a1a10', ny=.86, ay=.53, as_=.22, big=.34)},
    'house-coffee': {'kind': 'pouch', 'label': label('#d9542b', 'House Coffee', 'Whole bean, 12 oz', 'bean', ink='#fff3e2', disc='#f4c9a0', ny=.88, ty=.2)},
    'granola': {'kind': 'pouch', 'label': label('#1e4a36', 'Honey Granola', '14 oz', 'grain', ink='#f8eccb', ny=.88, ty=.2, as_=.24)},
    'basmati-rice': {'kind': 'pouch', 'w': 88, 'h': 138, 'label': label('#4a1a35', 'Basmati Rice', '2 lb', 'rice', ink='#f7dfe0', disc='#7a3459', ny=.88, ty=.2, as_=.3)},
}
for p in PACKS.values():
    if 'as_' in p['label']:
        p['label']['as'] = p['label'].pop('as_')
jobs = [{'name': n, 'o': o, 'v': {'n': 72, 'el': .1, 'turn': -.34 if o['kind'] == 'carton' else 0, 'shadow': 0}} for n, o in PACKS.items() if not only or n in only]
shutil.copy(os.path.join(HERE, 'studio.html'), os.path.join(work, 'glasses.html'))
json.dump(jobs, open(os.path.join(work, 'jobs.json'), 'w'))
subprocess.run(['node', os.path.join(HERE, '../halogen-studio/shoot.mjs'), work, os.path.join(work, 'jobs.json'), out, playwright], check=True)
print(len(jobs), 'pictures')
