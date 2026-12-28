#!/bin/bash
# pictures.sh WORK THEME_DIR PLAYWRIGHT_INDEX: draws every picture of the Nudge demo.
# WORK needs `npm i three@0.188` run in it and the theme's two Funnel fonts.
set -e; S=$(cd "$(dirname "$0")" && pwd); W=$1; T=$2/assets/images/work; mkdir -p "$W/out" "$T"
cp "$S"/*.html "$2"/assets/fonts/funnel-*.woff2 "$W/"
N="solmar tumla havnebad tonik papirhus loop morgen"; J=(); for n in $N; do J+=("${n}:cover:1800x1200" "${n}:detail:1200x1200" "${n}:tall:900x1200"); done
node "$S/shoot.mjs" "$W" "$W/out" "$3" 128 "${J[@]}"
node "$S/sites.mjs" "$W" "$3" $N
for n in $N; do for v in cover detail tall site; do cwebp -quiet -q 82 "$W/out/$n-$v.png" -o "$T/$n-$v.webp" & done; wait; done; du -sh "$T"
