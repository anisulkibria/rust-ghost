#!/usr/bin/env python3
"""Rewrite crates/vuuut-core/assets/google-fonts.txt from Google's own list.

    python3 tools/fonts/google-fonts.py            # download the list and write
    python3 tools/fonts/google-fonts.py --check    # also ask Google for every family

One family per line, most popular first:

    Name|kind|styles|scripts

kind     n sans serif, s serif, d display, e display drawn with serifs,
         h handwriting, m monospace
styles   weights, comma separated; `100..900` is a variable font's range and a
         leading `i` is italic: `400,700,i400` or `300..800,i300..800`
scripts  the writing systems it covers beyond Latin, comma separated
"""
import json, pathlib, sys, time, urllib.parse, urllib.request

LIST = "https://fonts.google.com/metadata/fonts"
OUT = pathlib.Path(__file__).resolve().parents[2] / "crates/vuuut-core/assets/google-fonts.txt"
PLAIN = {"menu", "latin", "latin-ext", "math", "symbols", "symbols2", "music", "emoji"}
KINDS = {"Sans Serif": "n", "Serif": "s", "Display": "d", "Handwriting": "h", "Monospace": "m"}
# Pictures and notation, not a typeface somebody can set a heading in.
SKIP = ("Noto Color Emoji", "Noto Emoji", "Noto Music", "Noto Sans Symbols", "Noto Sans Math", "Noto Znamenny")


def get(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 Chrome/130.0.0.0 Safari/537.36"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read().decode()


def styles(family):
    axis = next((a for a in family["axes"] if a["tag"] == "wght"), None)
    upright = sorted(int(k) for k in family["fonts"] if not k.endswith("i"))
    italic = sorted(int(k[:-1]) for k in family["fonts"] if k.endswith("i"))
    if axis:
        span = f"{int(axis['min'])}..{int(axis['max'])}"
        return ([span] if upright else []) + ([f"i{span}"] if italic else [])
    return [str(w) for w in upright] + [f"i{w}" for w in italic]


def line(family):
    kind = KINDS[family["category"]]
    if kind == "d" and "Serif" in (family["stroke"] or "") and "Sans" not in family["stroke"]:
        kind = "e"
    scripts = sorted(s for s in family["subsets"] if s not in PLAIN)
    return "|".join([family["family"], kind, ",".join(styles(family)), ",".join(scripts)])


def spec(row):
    """The css2 `family=` value, as `vuuut_core::fonts` builds it."""
    name, _, marks, _ = row.split("|")
    marks = marks.split(",")
    upright = [m for m in marks if not m.startswith("i")]
    italic = [m[1:] for m in marks if m.startswith("i")]
    name = urllib.parse.quote_plus(name)
    if not italic:
        return f"{name}:wght@" + ";".join(upright)
    return f"{name}:ital,wght@" + ";".join([f"0,{w}" for w in upright] + [f"1,{w}" for w in italic])


def check(rows):
    bad = []
    for start in range(0, len(rows), 15):
        batch = rows[start : start + 15]
        url = "https://fonts.googleapis.com/css2?" + "&".join("family=" + spec(r) for r in batch) + "&text=a"
        try:
            get(url)
        except Exception:
            for row in batch:
                try:
                    get("https://fonts.googleapis.com/css2?family=" + spec(row) + "&text=a")
                except Exception as error:
                    bad.append((row, str(error)))
        time.sleep(0.1)
    print(f"checked {len(rows)} families, {len(bad)} refused")
    for row, error in bad:
        print("  ", row, error)


families = json.loads(get(LIST))["familyMetadataList"]
families = [f for f in families if f["isOpenSource"] and not f["family"].startswith(SKIP)]
rows = [line(f) for f in sorted(families, key=lambda f: f["popularity"])]
OUT.write_text("\n".join(rows) + "\n")
print(f"{len(rows)} families, {OUT.stat().st_size // 1024} KB")
if "--check" in sys.argv:
    check(rows)
