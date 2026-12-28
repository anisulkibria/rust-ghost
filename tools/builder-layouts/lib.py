"""Shared helpers for turning a theme homepage into a Vuuut page-builder layout.

A layout is {"page": {...}, "sections": [{"s": {...}, "cols": [{"s": {...}, "items": [widget...]}]}]}.
Widgets are {"t": kind, "s": settings}. Settings keys come from the builder spec.
"""
import json, os, re, html as H
from html.parser import HTMLParser

THEMES = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'content', 'themes'))
VOID = {'area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr',
        'circle', 'path', 'rect', 'line', 'stop', 'polygon', 'polyline', 'ellipse', 'use'}


class _Finder(HTMLParser):
    """Records the source span of every element so one can be cut out whole."""
    def __init__(self, src):
        super().__init__(convert_charrefs=False)
        self.src = src
        self.lines = [0]
        for m in re.finditer('\n', src):
            self.lines.append(m.end())
        self.stack, self.found = [], []

    def pos(self):
        line, col = self.getpos()
        return self.lines[line - 1] + col

    def handle_starttag(self, tag, attrs):
        start = self.pos()
        raw = self.get_starttag_text() or ''
        if tag in VOID or raw.endswith('/>'):
            self.found.append((tag, dict(attrs), start, start + len(raw)))
            return
        self.stack.append((tag, dict(attrs), start))

    def handle_startendtag(self, tag, attrs):
        start = self.pos()
        self.found.append((tag, dict(attrs), start, start + len(self.get_starttag_text() or '')))

    def handle_endtag(self, tag):
        end = self.src.index('>', self.pos()) + 1
        for i in range(len(self.stack) - 1, -1, -1):
            if self.stack[i][0] == tag:
                t, a, s = self.stack[i]
                del self.stack[i:]
                self.found.append((t, a, s, end))
                return


def elements(src):
    f = _Finder(src)
    f.feed(src)
    return sorted(f.found, key=lambda e: e[2])


def outer(src, cls=None, attr=None, nth=0, tag=None):
    """The outer HTML of the nth element whose class list has `cls` (or that has `attr`)."""
    hits = []
    for t, a, s, e in elements(src):
        if tag and t != tag:
            continue
        if cls and cls not in (a.get('class') or '').split():
            continue
        if attr and attr not in a:
            continue
        hits.append(src[s:e])
    if len(hits) <= nth:
        raise KeyError(f'no element {cls or attr} #{nth}')
    return hits[nth]


# ── widgets ──────────────────────────────────────────────────────────────────
def adv(s, cls=None, **kw):
    if cls:
        s['class'] = cls
    s.update({k: v for k, v in kw.items() if v is not None})
    return s

def heading(text, tag='h2', cls=None, **kw):
    return {'t': 'heading', 's': adv({'text': text, 'tag': tag}, cls, **kw)}

def text(html, cls=None, **kw):
    return {'t': 'text', 's': adv({'html': html}, cls, **kw)}

def button(label, href, cls=None, label2=None, href2=None, style='filled', size='m', **kw):
    s = {'text': label, 'href': href, 'style': style, 'size': size}
    if label2:
        s.update({'text2': label2, 'href2': href2})
    return {'t': 'button', 's': adv(s, cls, **kw)}

def raw(code, cls=None, **kw):
    return {'t': 'html', 's': adv({'code': code}, cls, **kw)}

def stat(number, label, cls=None, suffix=None, animate=False, **kw):
    s = {'number': number, 'label': label, 'animate': animate}
    if suffix:
        s['suffix'] = suffix
    return {'t': 'stat', 's': adv(s, cls, **kw)}

def posts(tag=None, kind='page', count=6, order='oldest', layout='cards', columns=3, image=True, excerpt=True, cls=None, **kw):
    s = {'source': 'tag' if tag else 'latest', 'kind': kind, 'count': count, 'order': order, 'layout': layout,
         'columns': columns, 'show_image': image, 'show_excerpt': excerpt, 'show_meta': False, 'show_tags': False}
    if tag:
        s['tag'] = tag
    return {'t': 'posts', 's': adv(s, cls, **kw)}

def accordion(items, cls=None, **kw):
    return {'t': 'accordion', 's': adv({'items': [{'q': q, 'a': a, 'open': i == 0} for i, (q, a) in enumerate(items)],
                                         'open_first': True, 'single': True, 'schema': True, 'icon': 'plus'}, cls, **kw)}

def quote(q, name, role='', stars=5, cls=None, **kw):
    return {'t': 'testimonial', 's': adv({'quote': q, 'name': name, 'role': role, 'stars': stars}, cls, **kw)}

def pricing(title, price, period, items, button_text, href, featured=False, badge=None, note=None, cls=None, **kw):
    s = {'title': title, 'price': price, 'period': period, 'items': [{'text': i} for i in items],
         'button': button_text, 'href': href, 'featured': featured}
    if badge:
        s['badge'] = badge
    if note:
        s['note'] = note
    return {'t': 'pricing', 's': adv(s, cls, **kw)}

def form(cls=None, **kw):
    return {'t': 'form', 's': adv({}, cls, **kw)}


def col(items, w=None, cls=None, **kw):
    s = {}
    if w:
        s['w'] = w
    return {'s': adv(s, cls, **kw), 'items': items}

def section(cols, cls=None, pt=None, pb=None, width=1280, gap=None, valign=None, **kw):
    s = {'layout': 'boxed', 'width': width, 'stack': 'tablet'}
    if pt is not None:
        s['pt'] = pt
    if pb is not None:
        s['pb'] = pb
    if gap is not None:
        s['gap'] = gap
    if valign:
        s['valign'] = valign
    return {'s': adv(s, cls, **kw), 'cols': cols}


# ── the design system block ──────────────────────────────────────────────────
HELPER_JS = r"""
(function(){var go=function(){
  var b=document.body;%(body)s
  // A heading written "Built to take |the storm." sets everything after | as the accent.
  document.querySelectorAll('.vb-page .vb-h').forEach(function(h){
    if(h.dataset.vbSplit)return; var t=h.textContent; var i=t.indexOf('|'); if(i<0)return;
    h.dataset.vbSplit='1'; h.textContent=t.slice(0,i);
    var em=document.createElement('em'); em.textContent=t.slice(i+1); h.appendChild(em);
  });
};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',go);else go();})();
"""

def design(theme, fonts_url, css, js, body_js, extra_css):
    """The first, invisible section: fonts, the theme's stylesheet, adapters and scripts."""
    code = (f'<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>'
            # a plain stylesheet link: the editor canvas runs no scripts, so an
            # onload swap would leave it on fallback fonts (display=swap keeps it fast)
            f'<link rel="stylesheet" href="{fonts_url}">'
            f'<style>/* {theme}: theme stylesheet */\n{css}\n/* {theme}: page-builder adapters (below the panel\'s settings) */\n{soften(extra_css)}</style>'
            f'<script>{HELPER_JS % {"body": body_js}}</script>'
            f'<script>/* {theme}: theme behaviour */\n{js}</script>')
    return section([col([raw(code, cls='vbx-design')])], cls='vbx-design-sec', pt=0, pb=0)


def theme_css(theme):
    css = open(f'{THEMES}/{theme}/assets/css/screen.css').read()
    # @font-face rules live in default.hbs, so nothing to strip; asset urls are not used in CSS.
    return css

def theme_js(theme, name):
    return open(f'{THEMES}/{theme}/assets/js/{name}').read()


def layout(sections, page_css=''):
    doc = {'v': 2, 'page': {'css': page_css} if page_css else {}, 'sections': sections}
    return doc

def _apply_ratios(node):
    """Posts widgets take the crop their adapter CSS used to pin, as the
    panel's own Image crop (16/10 is the widget's default already)."""
    if isinstance(node, dict):
        st = node.get('s') or {}
        if node.get('t') == 'posts' and st.get('class'):
            for c in st['class'].split():
                r = RATIOS.get(c)
                if r and r != '16/10' and 'ratio' not in st:
                    st['ratio'] = r if r in ('1/1', '4/3', '3/4', '16/9') else 'auto'
        for v in node.values(): _apply_ratios(v)
    elif isinstance(node, list):
        for v in node: _apply_ratios(v)


def _tag_theme(node, theme):
    """Every Theme block records the theme it comes from, so a site without
    that theme installed can say which one to install."""
    if isinstance(node, dict):
        if node.get('t') == 'theme-block':
            node.setdefault('s', {})['theme'] = theme
        for v in node.values():
            _tag_theme(v, theme)
    elif isinstance(node, list):
        for v in node:
            _tag_theme(v, theme)


def write(path, doc):
    _tag_theme(doc, os.path.basename(path).split('-homepage')[0].split('-home')[0])
    _apply_ratios(doc)
    s = json.dumps(doc, ensure_ascii=False, indent=1)
    open(path, 'w').write(s)
    return len(s)

def inner(cols, cls=None, gap=None, valign=None, stack='tablet', **kw):
    s = {'stack': stack}
    if gap is not None:
        s['gap'] = gap
    if valign:
        s['valign'] = valign
    return {'t': 'inner', 's': adv(s, cls, **kw), 'cols': cols}

ARROW = {'icon': 'arrow', 'icon_pos': 'after'}
PHONE = {'icon': 'phone', 'icon_pos': 'before'}


def prefix_css(css, prefix='.vb-page'):
    """Scope a theme stylesheet under the builder page: every plain rule gets
    `prefix ` in front, so it also outranks the builder's own resets. Global
    selectors (html, body, :root, *) and @keyframes/@font-face stay as they are."""
    out, i, n = [], 0, len(css)
    def block_end(j):
        depth = 0
        while j < n:
            c = css[j]
            if c == '{': depth += 1
            elif c == '}':
                depth -= 1
                if depth == 0: return j
            j += 1
        return n - 1
    while i < n:
        j = css.find('{', i)
        if j < 0:
            out.append(css[i:]); break
        head = css[i:j]
        k = block_end(j)
        stripped = head.strip()
        body = css[j + 1:k]
        lead = head[:len(head) - len(head.lstrip())]
        # keep comments that precede the selector
        comments = ''
        while stripped.startswith('/*'):
            e = stripped.find('*/') + 2
            comments += stripped[:e]
            stripped = stripped[e:].strip()
        if stripped.startswith('@media') or stripped.startswith('@supports'):
            out.append(f'{lead}{comments}{stripped}{{{prefix_css(body, prefix)}}}')
        elif stripped.startswith('@'):
            out.append(f'{lead}{comments}{stripped}{{{body}}}')
        else:
            sels = []
            for s in stripped.split(','):
                s = s.strip()
                if not s or s.startswith(('html', 'body', ':root', '*', '::selection')):
                    sels.append(s)
                else:
                    sels.append(f'{prefix} {s}')
            out.append(f'{lead}{comments}{", ".join(sels)}{{{body}}}')
        i = k + 1
    return ''.join(out)


RATIOS = {}

def soften(css):
    """Page-builder adapter CSS sets the theme's look; the panel's own
    settings beat it anyway (widget rules are anchored on the layout's id).
    What it must not do is pin what only the panel decides: the Posts
    widget's date / read-more visibility and its image crop."""
    import re
    out, i, n = [], 0, len(css)
    def block_end(j):
        depth = 0
        while j < n:
            c = css[j]
            if c == '{': depth += 1
            elif c == '}':
                depth -= 1
                if depth == 0: return j
            j += 1
        return n - 1
    while i < n:
        j = css.find('{', i)
        if j < 0:
            out.append(css[i:]); break
        head = css[i:j]; k = block_end(j); body = css[j + 1:k]
        stripped = head.strip()
        lead = head[:len(head) - len(head.lstrip())]
        comments = ''
        while stripped.startswith('/*'):
            e = stripped.find('*/') + 2
            comments += stripped[:e]; stripped = stripped[e:].strip()
        if stripped.startswith(('@media', '@supports', '@container')):
            out.append(f'{lead}{comments}{stripped}{{{soften(body)}}}')
        elif stripped.startswith('@'):
            out.append(f'{lead}{comments}{stripped}{{{body}}}')
        else:
            raw_sels = [x.strip() for x in stripped.split(',')]
            # what the Posts widget's panel controls is not the adapter's to pin:
            # its date / read-more visibility and its image crop
            if all(re.search(r'\.vb-pc-(meta|more)$', x) for x in raw_sels):
                body = re.sub(r'(^|;)\s*display:\s*none\s*(!important)?\s*(?=;|$)', r'\1', body)
            if all(x.endswith('.vb-pc-img') for x in raw_sels):
                m2 = re.search(r'aspect-ratio:\s*([0-9.]+)\s*/\s*([0-9.]+)', body)
                if m2:
                    for x in raw_sels:
                        c = re.search(r'\.([a-z][\w-]*)\s+\.vb-pc-img$', x)
                        if c:
                            RATIOS[c.group(1)] = f'{m2.group(1)}/{m2.group(2)}'
                    body = re.sub(r'aspect-ratio:\s*[0-9.]+\s*/\s*[0-9.]+\s*;?', '', body)
            sels = raw_sels
            out.append(f'{lead}{comments}{", ".join(sels)}{{{body}}}')
        i = k + 1
    return ''.join(out)


def block(name, cls=None, **settings):
    """A Theme block: the active theme draws builder/NAME.hbs on the server."""
    return {'t': 'theme-block', 's': adv(dict({'block': name}, **settings), cls)}


def guarded_js(js, src_hint):
    """Run the theme's script after the page has loaded, and only when the theme
    itself is not active (its own copy would already be wiring the page)."""
    return ("(function(){if(document.querySelector('script[src*=\"" + src_hint + "\"]'))return;"
            "var run=function(){\n" + js + "\n};"
            "if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run);else run();})();")


def form_block(phone, tel, lead, btn_cls, form_name=None):
    """A form widget plus a call-button fallback that hides itself once a form
    is drawn. `form_name` lets the widget find the theme demo's form by name
    on import (e.g. "Project brief"), so no one has to pick it by hand."""
    return [form(cls='vbx-form', form_name=form_name),
            text(f'<p>{lead}</p>', 'vbx-form-fallback vbx-form-note'),
            button(f'Call {phone}', tel, btn_cls + ' vbx-form-fallback', size='l', width_mode='full', **PHONE)]

FALLBACK_CSS = """
.vb-page .vb-quote blockquote{padding:0;border:0;background:none;box-shadow:none;border-radius:0;font-style:normal}
.vb-page .vb-col:has(.vf-form) .vbx-form-fallback{display:none}
.vb-page .vbx-form-fallback.vb-w-button .vb-btns,.vb-page .vbx-form-fallback.vb-w-button .vb-btn{width:100%}
.vb-page .vbx-form-note{margin:0 0 6px;opacity:.8}
"""


# ── a theme stylesheet that keeps to the builder page ────────────────────────
# `prefix_css` above keeps `:root`, `html` and `body` rules global, so a layout
# used under another theme repaints that theme's header and footer too. The
# helpers below keep everything inside the page, and drop what it does not use.
SCOPE = '.vb-page.vb-page'


# What an article's own styles (`.gh-content blockquote`, `.post figcaption`…)
# would still say inside the page; the theme's scoped rules come after it.
ARTICLE_RESET = """
li{margin:0}
blockquote,figcaption{padding:0;border:0;font:inherit;color:inherit;text-align:inherit;opacity:1}
:is(h1,h2,h3,h4)+*{margin-top:0}
"""


def split_selectors(s):
    """Split a selector list at its own commas, not the ones in `:is(a,b)`."""
    out, depth, cur = [], 0, ''
    for c in s:
        depth += (c in '([') - (c in ')]')
        if c == ',' and depth == 0:
            out.append(cur.strip()); cur = ''
        else:
            cur += c
    return [x for x in out + [cur.strip()] if x]


def css_rules(css):
    """(head, body) for every rule at the top level of `css`."""
    css = re.sub(r'/\*.*?\*/', '', css, flags=re.S)
    i, n, out = 0, len(css), []
    while i < n:
        j = css.find('{', i)
        k = css.find(';', i)
        if j < 0:
            break
        if 0 <= k < j and css[i:k].strip().startswith('@'):   # @import …;
            i = k + 1
            continue
        depth, e = 0, j
        while e < n:
            depth += (css[e] == '{') - (css[e] == '}')
            if depth == 0:
                break
            e += 1
        out.append((css[i:j].strip(), css[j + 1:e]))
        i = e + 1
    return out


def scope_css(css, used=None, prefix='', root_attrs=(), skip=(), scope=SCOPE, stars=False):
    """The stylesheet, for the builder page only.

    `:root` and `body` become the page itself; a state on the root element
    (`.js`, `[data-scheme=dark]`: name the attributes in `root_attrs`) stays in
    front. With `used`, rules for the theme's own classes (`prefix`-…) that no
    block or widget has are left out; so are the selectors that match a pattern
    in `skip`, for rules that would hit the builder's own boxes (`.x-band div`).
    `stars` keeps the `*` rules: it is set inside `prefers-reduced-motion`, so a
    visitor who asks for less motion gets it under every theme."""
    attr = '|'.join(map(re.escape, root_attrs)) or 'data-none'
    state = re.compile(r'^((?:html|:root)?(?:\.js|\[(?:%s)[^\]]*\])+)(?=\s|$)' % attr)

    def keep(sel):
        if any(re.search(p, sel) for p in skip):
            return False
        if used is None or not prefix:
            return True
        names = lambda t: re.findall(r'\.(%s-[\w-]+)' % prefix, t)
        inner = re.findall(r':(?:is|where)\(([^()]*)\)', sel)
        outer_part = re.sub(r':(?:is|where|not|has)\((?:[^()]|\([^()]*\))*\)', '', sel)
        if any(c not in used for c in names(outer_part)):
            return False
        return all(not names(g) or any(c in used for c in names(g)) for g in inner)

    def one(sel):
        if stars and sel in ('*', '*::before', '*::after', '::before', '::after'):
            return f'{scope} {sel}'
        if sel.startswith(('*', '::before', '::after', 'html:not')) or sel in ('html', 'main'):
            return None
        if sel in (':root', 'body'):
            return scope
        lead = ''
        m = state.match(sel)
        if m:
            lead, sel = m.group(1) + ' ', sel[m.end():].strip()
            if not sel:
                return f'{lead}{scope}'
        if sel.startswith(('html', 'body')):
            return None
        if sel == 'button':     # not the editor's own "Add section"
            sel = 'button:where(:not(.vbx-add *))'
        return f'{lead}{scope} {sel}' if keep(sel) else None

    out = []
    for head, body in css_rules(css):
        if head.startswith(('@media print', '@view-transition', '@font-face')):
            continue
        if head.startswith(('@media', '@supports', '@container')):
            inside = scope_css(body, used, prefix, root_attrs, skip, scope, 'prefers-reduced-motion' in head)
            if inside.strip():
                out.append(f'{head}{{\n{inside}\n}}')
        elif head.startswith('@'):
            out.append(f'{head}{{{body.strip()}}}')
        else:
            sels = [x for x in map(one, split_selectors(head)) if x]
            if sels:
                out.append(f'{",".join(sels)}{{{body.strip()}}}')
    return '\n'.join(out)


def used_classes(theme, prefix, sections, more=()):
    """Every `prefix-…` class the layout can show: in its widgets, its Theme
    blocks and the partials those draw."""
    import glob
    text_ = json.dumps(sections) + ' '.join(more)
    seen, todo = set(), sorted(glob.glob(f'{THEMES}/{theme}/builder/*.hbs'))
    while todo:
        p = todo.pop()
        if p in seen or not os.path.exists(p):
            continue
        seen.add(p)
        src = open(p).read()
        text_ += src
        todo += [f'{THEMES}/{theme}/partials/{n}.hbs' for n in re.findall(r'\{\{>\s*"([\w/-]+)"', src)]
    return set(re.findall(r'\b(%s-[\w-]+)' % prefix, text_))


def scoped_design(theme, fonts_url, css, extra_css, js, look=None):
    """The invisible first section: fonts, the scoped stylesheet, the adapters
    and the theme's script, plus the block that reads the theme's settings."""
    items = [raw('<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>'
                 f'<link rel="stylesheet" href="{fonts_url}">'
                 f'<style>/* {theme}: the theme\'s stylesheet, for this page only */\n{css}\n'
                 f'/* {theme}: how the builder\'s own widgets take its look */\n{extra_css}</style>'
                 f'<script>/* {theme}: its behavior, when the theme itself is not active */\n{js}</script>', cls='vbx-design')]
    if look:
        items.append(block(look))
    return section([col(items)], cls='vbx-design-sec', pt=0, pb=0)


def attrs(**kw):
    """data-* attributes for a widget: attrs(data_in='') -> {'attrs': [...]}"""
    return {'attrs': [{'name': k.replace('_', '-'), 'value': v} for k, v in kw.items()]}


def link_list(items, cls=None, icon='none', **kw):
    return {'t': 'list', 's': adv({'icon': icon, 'items': [{'text': t, 'link': u} if u else {'text': t} for t, u in items]}, cls, **kw)}
