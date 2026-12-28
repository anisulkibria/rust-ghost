"""Autograph's homepage as a page-builder layout, matching the theme exactly.

Every heading, text and button, the four dials and the row of pictures are
native widgets. The headline, the arrow and the location are HTML widgets,
because they carry the theme's interaction and its icons; their words and
links are fields in the panel. The portrait, the signature, services,
projects, experience and posts come from the Portfolio app and the posts
through Theme blocks (`builder/ag-*.hbs`).
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

T = 'autograph'
FONTS = 'https://fonts.googleapis.com/css2?family=Karla:ital,wght@0,200..800;1,200..800&family=Mrs+Saint+Delafield&family=Oswald:wght@200..700&display=swap'
PIC = 'https://images.unsplash.com/photo-%s?w=2000&q=80&auto=format&fit=crop'

KIT = r"""
/* the page's own wrapper in Autograph: beside the bar, from edge to edge */
.ag-any:has(>.vb-page.vb-page){max-width:none!important;padding:0;font-size:16px;line-height:1.6}
.ag-any>.vb-page.vb-page{width:auto!important;max-width:none!important;margin:0!important}
main:has(.vb-page.vb-page.vb-page)+.ag-foot.ag-foot{margin-top:0}
.vbx-design-sec{display:none!important}
"""

ADAPT = r"""
:is(p,li,td) a{text-decoration:none}
a:hover{color:inherit}
/* headings, text and buttons, wherever they are added */
.vb-h{font-family:var(--head);font-weight:500;letter-spacing:0;text-transform:uppercase}
h1.vb-h{font-size:44px;line-height:52px}
h2.vb-h{font-size:36px;line-height:44px}
h3.vb-h{font-size:17px;line-height:24px}
.vb-h em{font-style:normal;color:var(--acc-ink)}
.ag-dark .vb-h em{color:var(--acc)}
.vb-text{line-height:1.6}
.vb-text>*+*{margin-top:1em}
.vb-text ul{padding-left:1.3em;list-style:disc}
.vb-text ol{padding-left:1.3em;list-style:decimal}
.vb-text a{color:inherit;text-decoration:underline;text-decoration-color:var(--acc);text-decoration-thickness:2px;text-underline-offset:4px}
.vb-btn{min-height:48px;padding:10px 26px;border:0;border-radius:0;background:var(--vb-bc,var(--acc));color:var(--vb-bt,var(--on-acc));font:400 15px/22px var(--head);text-transform:uppercase;transition:background .25s,color .25s,background-size .35s var(--ease)}
.vb-btn.vb-btn-s{min-height:40px;padding:6px 18px;font-size:13px}
.vb-btn.vb-btn-l{min-height:56px;padding:14px 34px;font-size:17px}
.vb-btn:hover{transform:none;filter:none;background:var(--ink);color:#fff}
.ag-dark .vb-btn:hover{background:#fff;color:var(--ink)}
.vb-btn.vb-btn-outline{background:none;color:var(--vb-bt,var(--vb-bc,inherit));box-shadow:inset 0 0 0 1px var(--vb-bc,color-mix(in srgb,currentColor 40%,transparent))}
.vb-btn.vb-btn-outline:hover{background:var(--ink);color:#fff}
.ag-dark .vb-btn.vb-btn-outline:hover{background:#fff;color:var(--ink)}
.vb-btn.vb-btn-link{display:inline;min-height:0;padding:0 0 1px!important;background:linear-gradient(var(--vb-bc,var(--ink)),var(--vb-bc,var(--ink))) 0 100%/0 2px no-repeat,linear-gradient(var(--line),var(--line)) 0 100%/100% 2px no-repeat;color:var(--vb-bt,inherit);font:400 16px/24px var(--head);text-transform:none}
.vb-btn.vb-btn-link:hover{background-size:100% 2px,100% 2px;color:var(--vb-bt,inherit);text-decoration:none}
/* sections keep the theme's edges and rhythm until the panel sets others */
.vb-s{padding:var(--vb-pt,var(--gap)) var(--side) var(--vb-pb,0px)}
.vb-s>.vb-in{z-index:auto}
.vb-s .vb-col{gap:var(--vb-wgap,0px)}
.vb-s.agv-svcs{padding:var(--vb-pt,128px) var(--side) var(--vb-pb,128px)}
/* the opening */
.vb-s.ag-hero{display:block;padding:0}
.ag-hero>.vb-in{position:static;height:100%;max-width:none}
.ag-hero .vb-row{height:100%;align-items:stretch}
.ag-hero .vb-col.ag-hero__t{gap:0}
.ag-hero .vb-w.ag-hero__v{height:100%}
.ag-hero h1{font-size:44px;line-height:52px}
.agv-name{margin-top:auto;padding-top:24px}
.agv-intro .vb-text{max-width:487px;margin-top:24px;font-size:15px;line-height:24px;color:var(--soft)}
.agv-signw{padding-bottom:24px}
.agv-place{margin-top:auto}
.vb-w.agv-down{position:static}
.ag-hero__m .vb-text{line-height:inherit;color:var(--mute)}
.ag-hero__m .vb-text a{margin-left:6px;padding-bottom:1px;color:var(--ink);text-decoration:none;background:linear-gradient(var(--ink),var(--ink)) 0 100%/0 2px no-repeat,linear-gradient(var(--line),var(--line)) 0 100%/100% 2px no-repeat;transition:background-size .35s var(--ease)}
.ag-hero__m .vb-text a:hover{background-size:100% 2px,100% 2px}
/* services */
.ag-svcs{padding:0}
/* a heading with a link at its right */
.agv-head{margin-bottom:68px}
.agv-head>.vb-row{display:flex;justify-content:space-between;align-items:end;gap:24px}
.agv-more{flex:none}
.agv-more .vb-btn.vb-btn-link{display:block;border-bottom:2px solid var(--vb-bc,var(--line));background:none;font:400 13px/24px var(--head);text-transform:uppercase;transition:border-color .25s}
.agv-more .vb-btn.vb-btn-link:hover{border-color:var(--ink)}
.agv-in.ag-sec{width:auto;margin:0;padding:0}
/* your story, where you worked, links */
.agv-life{--vb-gap:0 86px}
.agv-life .vb-row[style*="minmax(0,12fr) minmax(0,11fr) minmax(0,6fr)"]{grid-template-columns:409fr 370fr 208fr}
.agv-life .vb-h{margin-bottom:40px}
.agv-about .vb-text{font-size:15px;line-height:24px;color:var(--soft)}
.agv-about .vb-text>*+*{margin-top:14px}
.agv-whole{margin-top:28px}
.agv-whole .vb-btns{display:block}
.agv-whole .vb-btn.vb-btn-link{display:inline-block}
.agv-bar .vb-btn{justify-content:flex-start;padding:8px 28px 8px 20px;background:linear-gradient(var(--vb-bc,var(--acc)),var(--vb-bc,var(--acc))) 0 0/3px 100% no-repeat;color:var(--vb-bt,inherit);font:400 15px/24px var(--head);transition:background-size .4s var(--ease),color .25s}
.agv-bar .vb-btn:hover{background-color:transparent;background-size:100% 100%;color:var(--on-acc)}
/* the dials: Progress bars drawn as filling circles */
.vb-s.agv-dials{margin-top:var(--gap);padding:var(--vb-pt,0px) 0 var(--vb-pb,0px)}
.agv-dials>.vb-in{max-width:none}
.agv-dials{--vb-gap:0px}
.agv-dials .vb-col{align-items:center;justify-content:center;min-height:382px;padding:48px 20px;text-align:center}
.agv-dials .vb-col+.vb-col{border-left:1px solid #ffffff1f}
.agv-dials .vb-prog{position:relative;display:flex;flex-direction:column;align-items:center}
.agv-dials .vb-prog-head{display:contents}
.agv-dials .vb-prog-head span{order:2;font:500 17px/24px var(--head);text-transform:uppercase}
.agv-dials .vb-prog-head b{position:absolute;z-index:1;top:57px;font:500 28px/36px var(--head)}
.agv-dials .vb-bar{order:1;position:relative;width:150px;min-height:150px;margin-bottom:30px;overflow:hidden;border-radius:50%;background:#ffffff1a}
.agv-dials .vb-bar i{position:absolute;inset:auto 0 0;width:100%!important;height:var(--vb-v);border-radius:0;background:var(--acc);transition:height 1.6s var(--ease)}
.agv-dials .vb-bar::after{content:"";position:absolute;inset:4px;border-radius:50%;background:#14151ab8}
.agv-dials .vb-col:nth-child(2) i{transition-delay:.12s}.agv-dials .vb-col:nth-child(3) i{transition-delay:.24s}.agv-dials .vb-col:nth-child(4) i{transition-delay:.36s}
.agv-dials .vb-text{font-size:13px;line-height:20px;color:#fffa}
/* the dark panel */
.vb-s.agv-call{min-height:475px;margin-top:var(--gap);padding:var(--vb-pt,96px) 24px var(--vb-pb,96px);overflow:hidden}
.agv-call :is(.vb-in,.vb-row,.vb-col){position:static}
.agv-call .vb-col{align-items:center;text-align:center}
.agv-call .vb-w{z-index:1;max-width:570px}
.agv-call .agv-ghost{position:absolute;z-index:0;left:50%;top:50%;max-width:none;translate:-50% -50%;padding:.2em .4em;font:400 min(30vw,400px)/1 var(--hand);white-space:nowrap;opacity:.05;pointer-events:none}
.agv-ghost .vb-text{line-height:1}
.agv-mini .vb-text{font:700 12px/20px var(--text);letter-spacing:1px;text-transform:uppercase;color:var(--mute)}
.ag-dark .agv-mini .vb-text{color:#fffb}
.agv-mini+.vb-w .vb-h{margin-top:8px}
.agv-callp{margin-top:20px}
.agv-callp .vb-text{color:#ffffffd0}
.agv-callb{margin-top:36px}
/* posts */
.ag-blog h2.vb-h{font-size:44px;line-height:52px}
/* the row of pictures */
.vb-s.agv-strip{padding-left:0;padding-right:0;text-align:center}
.agv-strip>.vb-in{max-width:none}
.agv-strip .agv-mini+.vb-w .vb-h{margin-top:0;padding-inline:20px}
.agv-row{margin-top:60px}
.agv-row>.vb-row{--vb-gap:0px}
.agv-row .vb-gallery{grid-template-columns:repeat(var(--vb-gc,4),minmax(0,1fr))}
.agv-row .vb-gallery a{position:relative;background:var(--deep);color:#fff}
.agv-row .vb-gallery a:hover img{transform:none}
.agv-row .vb-gallery a::after{content:var(--word,"");position:absolute;inset:0;display:grid;place-items:center;background:#1118;font:400 16px/24px var(--head);opacity:0;transition:opacity .3s}
.agv-row .vb-gallery a:is(:hover,:focus-visible)::after{opacity:1}
.agv-tile .ag-strip__g{display:block;margin:0}
@media (prefers-reduced-motion:no-preference){
  .ag-hero h1{animation:ag-up .8s var(--ease) both .35s}
  .agv-intro{animation:ag-up .8s var(--ease) both .5s}
  .vb-js .agv-dials .vb-progs:not(.vb-seen) .vb-bar i{height:0}
}
@media (max-width:1240px){
  .agv-life{--vb-gap:64px 60px}
  .agv-life .vb-row.vb-stack-n{grid-template-columns:1fr 1fr}
  .agv-life .vb-col:nth-child(3){grid-column:1/-1}
}
@media (max-width:991px){
  .agv-dials .vb-row.vb-stack-n{grid-template-columns:1fr 1fr}
  .agv-dials .vb-col{min-height:320px}
  .agv-dials .vb-col:nth-child(odd){border-left:0}
  .agv-dials .vb-col:nth-child(n+3){border-top:1px solid #ffffff1f}
}
@media (max-width:700px){
  h1.vb-h,.ag-hero h1,.ag-blog h2.vb-h{font-size:36px;line-height:44px}
  h2.vb-h{font-size:30px;line-height:38px}
  .vb-s.ag-hero{height:auto}
  .ag-hero .vb-row{display:flex;flex-direction:column;height:auto}
  .agv-pic{order:-1}
  .ag-hero .vb-w.ag-hero__v{height:min(120vw,68svh)}
  .ag-hero__t>:is(.agv-name,.agv-intro,.agv-signw){order:-1;margin:0;padding:0}
  .ag-hero__t>.agv-signw{padding-bottom:28px}
  .agv-place{margin-top:0}
  .vb-s.agv-svcs{padding-top:var(--vb-pt,64px);padding-bottom:var(--vb-pb,64px)}
  .agv-head{margin-bottom:36px}
  .agv-head>.vb-row{flex-wrap:wrap}
  .agv-life .vb-row.vb-stack-n{grid-template-columns:minmax(0,1fr)}
  .agv-life .vb-h{margin-bottom:24px}
  .agv-dials .vb-col{min-height:250px;padding:36px 12px}
  .agv-dials .vb-bar{width:124px;min-height:124px;margin-bottom:20px}
  .agv-dials .vb-prog-head b{top:44px}
  .agv-call .agv-ghost{font-size:210px}
  .agv-row{margin-top:40px}
  .agv-row>.vb-row.vb-stack-n{grid-template-columns:minmax(0,1fr)}
  .agv-row .vb-gallery{grid-template-columns:repeat(2,minmax(0,1fr))}
}
@media (max-height:700px) and (min-width:701px){
  .ag-hero h1{font-size:36px;line-height:44px}
  .agv-name{padding-top:12px}.agv-signw{padding-bottom:12px}
}
"""


def head(words, link, href, cls=''):
    return inner([col([heading(words)], gap=0), col([button(link, href, 'agv-more', style='link')], gap=0)],
                 ('agv-head ' + cls).strip(), stack='never')


def icon(name):
    return f'<svg class="ag-i" aria-hidden="true"><use href="#i-{name}"/></svg>'


hero = section([
    col([text('<p>Email <a href="mailto:hello@example.com">hello@example.com</a></p>', 'ag-hero__m'),
         raw('<h1>Noah Reyes. <span><a href="/portfolio/services/brand-design/" data-role="0">Designer</a>, <a href="/portfolio/services/photography/" data-role="1">Photographer</a>, <a href="/portfolio/services/workshops/" data-role="2">Teacher</a>.</span></h1>', 'agv-name'),
         text('<p>I give small companies a face: a brand people remember, pictures that show the product as it is, and a website that brings both together.</p>', 'agv-intro'),
         block('ag-sign', 'agv-signw'),
         raw(f'<p class="ag-hero__p">{icon("pin")}<span>based in</span><b>Valencia, Spain</b></p>', 'agv-place'),
         raw(f'<a class="ag-hero__d" href="#next" aria-label="Go to the next part">{icon("down")}</a>', 'agv-down')],
        cls='ag-hero__t', gap=0),
    col([block('ag-photo', 'ag-hero__v')], cls='agv-pic', gap=0),
], cls='ag-hero', gap=0, **attrs(data_ag_hero=''))

services = section([col([block('ag-services')], gap=0)], cls='ag-dark agv-svcs', width=1190, anchor='next')

works = section([col([head('Selected projects', 'All projects', '/portfolio/'), block('ag-works')], gap=0)], width=1160, cls='agv-works')

rise = lambda n: {'anim': 'rise', 'anim_dur': 800, **({'anim_delay': n * 90} if n else {})}
life = section([
    col([heading('About me'),
         text('<p>My parents had a print shop in Valencia, and I grew up in the apartment above it. After school I sorted lead letters, and at some point I began to design menus and labels for the neighbors.</p>'
              '<p>Photography came later. As an assistant in Barcelona I learned how much a picture changes when you move a lamp by a few centimeters. Since then I have not been able to separate the two: I design with pictures in mind, and I take pictures with a layout in mind.</p>'
              '<p>In 2019 I moved back and opened a studio near the harbor. I work alone, with a carpenter, a printer and a stylist I have known for years.</p>', 'agv-about'),
         button('Read the whole story', '/portfolio/about/', 'agv-whole', style='link')], w=12, gap=0, **rise(0)),
    col([heading('Where I worked'), block('ag-jobs')], w=11, gap=0, **rise(1)),
    col([button('Full résumé', '/portfolio/resume/', 'agv-bar'), block('ag-talks')], w=6, cls='ag-life__l', gap=0, **rise(2)),
], cls='agv-life', width=1160)

DIALS = [('Photography', 40, None), ('Brand design', 30, '#ee4869'), ('Websites', 20, '#6165f4'), ('Workshops', 10, '#22c8e1')]
dials = section([col([{'t': 'progress', 's': {'items': [dict({'label': n, 'value': v}, **({'colour': c} if c else {}))], 'show_value': True}},
                      text('<p>of my year</p>')], gap=0) for n, v, c in DIALS], cls='ag-dark agv-dials')

pairs = section([col([block('ag-pairs')], gap=0)], cls='agv-pairs', width=1160)

call = section([col([
    text('<p>Noah Reyes</p>', 'agv-ghost', **attrs(aria_hidden='true')),
    text('<p>Open for new projects from May</p>', 'agv-mini'),
    heading('Shall we talk about your idea?'),
    text('<p>Tell me what you have in mind. A few sentences are enough to begin.</p>', 'agv-callp'),
    button('Write to me', '/portfolio/contact/', 'agv-callb'),
], gap=0)], cls='ag-dark agv-call', width=1160)

stories = section([col([head('Stories', 'All stories', '/stories/'), block('ag-stories')], gap=0)], cls='ag-blog', width=1160)

GALLERY = ['1585208798174-6cedd86e019a', '1516483638261-f4dbaf036963', '1764377850162-62faa4ddda62', '1528164344705-47542687000d']
strip = section([col([
    text('<p>Photo diary</p>', 'agv-mini'),
    heading('Days between projects'),
    inner([
        col([{'t': 'gallery', 's': {'images': [{'src': PIC % g, 'alt': ''} for g in GALLERY], 'columns': 4, 'gap': 0, 'ratio': '1/1', 'lightbox': True,
                                    # the word that shows over a picture; change it here
                                    'css': 'selector{--word:"Enlarge"}'}}], w=4, gap=0),
        col([raw(f'<div class="ag-strip__g"><a class="ag-strip__m" href="/portfolio/photo-diary/">{icon("grid")}<span>More pictures</span></a></div>', 'agv-tile')], w=1, gap=0),
    ], 'agv-row', stack='never'),
], gap=0)], cls='agv-strip')

SECTIONS = [hero, services, works, life, dials, pairs, call, stories, strip]
for s in SECTIONS:
    s['s']['stack'] = 'never'   # the theme's own breakpoints, in the adapters
    if s in (hero, dials, strip):
        s['s'].pop('width'); s['s']['layout'] = 'full'

used = used_classes(T, 'ag', SECTIONS)
css = scope_css(ARTICLE_RESET) + '\n' + scope_css(theme_css(T), used, 'ag')
js = guarded_js(theme_js(T, 'autograph.js'), 'autograph.js')
doc = layout([scoped_design(T, FONTS, css, KIT + scope_css(ADAPT), js, 'ag-look')] + SECTIONS)
print(T, write(f'{THEMES}/{T}/builder/{T}-homepage.json', doc), 'bytes')
