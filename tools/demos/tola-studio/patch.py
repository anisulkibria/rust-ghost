#!/usr/bin/env python3
"""python3 patch.py WORK_DIR: make three-gpu-pathtracer 0.0.23 work on a Mac.

It squares a number that is negative when light leaves glass with pow(), which
Metal answers with "not a number": all glass turns black."""
import sys
f = sys.argv[1] + '/node_modules/three-gpu-pathtracer/build/index.module.js'
s = open(f).read()
a = 'return pow( ( 1.0 - eta ) / ( 1.0 + eta ), 2.0 );'
n = s.count(a)
s = s.replace(a, 'float q = ( 1.0 - eta ) / ( 1.0 + eta ); return q * q;')
print(n, 'place(s) patched')
open(f, 'w').write(s)
