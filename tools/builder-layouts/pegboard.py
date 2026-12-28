"""Pegboard's homepage as a page-builder layout, matching the theme exactly.

The name and headline, the introduction, the links beside them, every heading,
the buttons, the four numbers and the contact text are native widgets. The
portrait, the projects, the client quotes, the logos and the contact form come
from the Portfolio app through Theme blocks (`builder/pg-*.hbs`), so they stay
live; the form's words are fields of its block.
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

T = 'pegboard'
FONTS = 'https://fonts.googleapis.com/css2?family=Inconsolata:wght@300..800&family=Lato:ital,wght@0,400;0,700;1,400&display=swap'

KIT = r"""
/* the page's own wrapper in Pegboard, and the header over the color */
.pg-text:has(>.vb-page){max-width:none;padding:0;font-size:17px;line-height:1.6}
body:has(.vb-page .pg-hero) .pg-top.is-first{position:absolute;left:0;right:0;background:none;border-color:transparent}
body:has(.vb-page .pg-hero) .pg-top.is-first .pg-burger{color:var(--on-acc)}
@media (max-width:820px){.pg-text:has(>.vb-page){font-size:16px}body:has(.vb-page .pg-hero) .pg-top.is-first .pg-burger{background:var(--acc)}}
.vbx-design-sec{display:none!important}
/* the dotted panels may reach over the edge, under any theme */
.vb-page.vb-page{overflow-x:clip}
/* the editor runs no scripts: nothing waits to be scrolled to, and the header starts over the color */
.vb-editing [data-in]{opacity:1!important;transform:none!important}
.vb-editing .pg-h::before{transform:none!important}
body:has(.vb-editing .pg-hero) .pg-top{position:absolute;left:0;right:0;background:none;border-color:transparent}
body:has(.vb-editing .pg-hero) .pg-top .pg-burger{color:var(--on-acc)}
"""

ADAPT = r"""
/* headings, text and buttons, wherever they are added */
.vb-h{font-family:var(--mono);letter-spacing:0;line-height:1.16}
h2.vb-h{font-size:clamp(28px,2.5vw,36px);letter-spacing:0}
h1.vb-h{letter-spacing:0}
.vb-h em{font-style:normal;background:linear-gradient(var(--wash) 0 0) 0 100%/100% 38% no-repeat;-webkit-box-decoration-break:clone;box-decoration-break:clone}
.vb-text{line-height:1.6}
.vb-text>*+*{margin-top:1em}
.vb-text ul{padding-left:1.3em;list-style:disc}
.vb-text ol{padding-left:1.3em;list-style:decimal}
.vb-text a{color:inherit;text-decoration:none;background:linear-gradient(currentColor 0 0) 0 100%/0 1px no-repeat;transition:background-size .4s var(--out)}
.vb-text a:hover{background-size:100% 1px}
.vb-btn{position:relative;isolation:isolate;overflow:hidden;min-height:50px;padding:10px 32px;border:2px solid var(--vb-bc,var(--acc));border-radius:0;background:var(--vb-bc,var(--acc));color:var(--vb-bt,var(--on-acc));font:400 20px/26px var(--mono);letter-spacing:.01em;white-space:nowrap;transition:color .3s var(--out)}
.vb-btn::before{content:"";position:absolute;inset:-1px;z-index:-1;background:var(--bg);transform:scaleX(0);transform-origin:0 50%;transition:transform .45s var(--out)}
.vb-btn.vb-btn-s{min-height:42px;padding:6px 22px;font-size:17px}
.vb-btn.vb-btn-l{min-height:60px;padding:14px 42px;font-size:22px}
.vb-btn.vb-btn-outline{background:transparent;border-color:var(--vb-bc,var(--tone));color:var(--vb-bt,var(--vb-bc,var(--tone)))}
.vb-btn.vb-btn-outline::before{background:var(--vb-bc,var(--acc))}
.vb-btn:hover{transform:none;filter:none}
@media (hover:hover){.vb-btn:hover{color:var(--tone)}.vb-btn.vb-btn-outline:hover{color:var(--on-acc)}.vb-btn:hover::before{transform:scaleX(1)}}
/* sections keep the theme's edges and rhythm until the panel sets others */
.vb-s{padding:var(--vb-pt,var(--sec)) 32px var(--vb-pb,var(--sec))}
.vb-s.pg-sec--quotes{padding-top:var(--vb-pt,calc(var(--sec)*.5));padding-bottom:var(--vb-pb,calc(var(--sec)*1.1))}
.vb-s.pg-numbers{padding-top:var(--vb-pt,clamp(56px,5.6vw,80px));padding-bottom:var(--vb-pb,clamp(56px,5.6vw,80px))}
.vb-s:not(.pg-hero)>.vb-in{z-index:auto}
.vb-s:not(.pg-hero) .vb-col{gap:var(--vb-wgap,0px)}
/* section heading: a line, then the words */
.vb-w.pg-h{display:flex}
.pg-h>.vb-h{flex:0 1 auto}
.pg-h::before{content:"";width:120px;height:2px;background:var(--tone);flex:none;transform-origin:0 50%}
.vb-w.pg-mid{display:block}
/* hero */
.vb-s.pg-hero{display:flex;flex-direction:column;align-items:stretch;justify-content:center;padding:var(--vb-pt,112px) 0 var(--vb-pb,100px)}
.pg-hero>.vb-in{position:static;max-width:none;margin:0}
.pg-hero .vb-row{display:block}
.pg-hero .vb-col{position:static}
.pg-hero .vb-col.pg-hero__t{display:block;position:relative}
.pg-hero::before{content:"";position:absolute;z-index:-1;inset:0 0 0 auto;width:var(--b);background:var(--acc);transform-origin:100% 50%}
.pg-hero h1.vb-h{font-size:clamp(38px,3.75vw,72px);line-height:1.12;letter-spacing:-.005em;text-wrap:initial}
.pg-hero .pg-intro{max-width:33em;margin-top:26px;font-size:17px}
.pg-hero .pg-intro .vb-text{line-height:1.55;text-wrap:pretty}
.vb-w.pg-down{display:block}
.pg-down .vb-btn{display:inline-flex;gap:10px;min-height:0;padding:0;border:0;overflow:visible;background:none;color:inherit;font:400 16px/1.4 var(--mono);letter-spacing:normal}
.pg-down .vb-btn::before{content:none}
.pg-down .vb-btn:hover{color:inherit}
.pg-down .vb-btn:not(:has(i))::after{content:"";width:9px;height:12px;background:currentColor;-webkit-mask:var(--pg-down) center/100% 100% no-repeat;mask:var(--pg-down) center/100% 100% no-repeat;overflow:visible}
.pg-down .vb-btn:hover::after{animation:pg-drop .7s var(--out)}
.vb-w.pg-face{position:absolute}
.pg-face [data-look^=Black] img{filter:grayscale(1)}
.vb-w.pg-side{position:absolute;display:block}
.pg-side .vb-list{display:grid;gap:52px}
.pg-side .vb-list li{display:list-item;gap:0}
/* numbers (a class of its own: the theme's .pg-band styles every div in it) */
.pg-numbers{background:var(--acc);color:var(--on-acc)}
.pg-numbers .vb-row{gap:var(--vb-gap)}
.pg-numbers{--vb-gap:40px 24px}
.pg-numbers .vb-stat{align-items:center;gap:0;text-align:center;font-family:var(--mono)}
.pg-numbers .vb-stat-n{font-family:var(--mono);font-size:clamp(44px,3.6vw,54px);font-weight:400;line-height:1.1;letter-spacing:0;color:inherit}
.pg-numbers .vb-stat-l{font-size:clamp(20px,1.6vw,23px);line-height:1.3;margin-top:4px;opacity:1;text-wrap:balance}
/* contact */
.pg-brief{--vb-gap:clamp(48px,9vw,128px)}
.pg-brief__t .vb-h{font-size:clamp(30px,2.9vw,42px);color:var(--tone);text-wrap:pretty}
.pg-mail .vb-text{line-height:inherit}
@media (prefers-reduced-motion:no-preference){
  .pg-hero::before{animation:pg-x .9s var(--out) both}
  .pg-hero .pg-intro{animation:pg-rise .8s .4s var(--out) both}
  .pg-hero h1 em{animation:pg-mark .8s .85s var(--out) both}
  .js .pg-h::before{transition:transform .9s var(--out)}
  .js .pg-h:not(.in)::before{transform:scaleX(0)}
}
@media (max-width:1100px){.vb-w.pg-side{display:none}}
@media (max-width:820px){
  .vb-s{padding-left:28px;padding-right:28px}
  .vb-s.pg-hero{display:grid;align-items:center;justify-items:start;justify-content:normal;align-content:normal;padding:var(--vb-pt,124px) 28px var(--vb-pb,40px)}
  .pg-hero::before{content:none}
  .pg-hero>.vb-in,.pg-hero .vb-row,.pg-hero .vb-col.pg-hero__m{display:contents}
  .pg-hero h1.vb-h{font-size:clamp(36px,10.4vw,56px)}
  .pg-hero .pg-intro{margin-top:20px}
  .vb-w.pg-face{position:relative}
  .vb-w.pg-side{position:static;display:block}
  .pg-side .vb-list{display:flex;justify-content:center;flex-wrap:wrap;gap:8px 32px}
  .pg-h::before{width:clamp(48px,16vw,100px)}
  .pg-numbers .vb-row{grid-template-columns:1fr 1fr;--vb-gap:44px 20px}
  .pg-numbers .vb-col:last-child:nth-child(odd){grid-column:1/-1}
  .pg-brief .vb-row{grid-template-columns:minmax(0,1fr)}
}
"""
# the theme's arrow, as a mask, so it follows the text's color
DOWN = ("url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='-.5 -.5 13 17' fill='none' stroke='%23000' stroke-width='1.73'"
        "%3E%3Cpath d='M6 1v13M1.5 9.5 6 14l4.5-4.5'/%3E%3C/svg%3E\")")

IN = attrs(data_in='')


def pg_heading(words, right=False):
    return heading(words, 'h2', 'pg-h' + (' pg-h--right' if right else ''), **IN)


hero = section([
    col([heading('Malcolm Avery,\nFreelance\n|Product Designer', 'h1'),
         text('<p>I design websites and apps for growing companies. I work from Toronto, with clients in Canada and abroad, and I have been doing this for fifteen years.</p>', 'pg-intro'),
         button('See my work', '#work', 'pg-down', style='link')], cls='pg-hero__t', gap=0),
    col([block('pg-portrait', 'pg-face'),
         link_list([('LinkedIn', 'https://www.linkedin.com/'), ('Dribbble', 'https://dribbble.com/'), ('Instagram', 'https://www.instagram.com/')], 'pg-side')],
        cls='pg-hero__m', gap=0),
], cls='pg-hero', width=0, gap=0, anchor='top')

work = section([col([
    pg_heading('Recent projects'),
    block('pg-works'),
    button('View all projects', '/portfolio/', 'pg-mid', style='outline', align='center'),
], gap=0)], cls='pg-sec', anchor='work', width=1216)

quotes = section([col([pg_heading('What clients say', right=True), block('pg-quotes')], gap=0)],
                 cls='pg-sec pg-sec--quotes', width=1216)

numbers = section([col([stat(n, l, align='center', **IN)], gap=0) for n, l in
                   [('86', 'Projects finished'), ('15', 'Years of experience'), ('41', 'Clients'), ('6', 'Design awards')]],
                  cls='pg-numbers', width=1216)

firms = section([col([pg_heading('Companies I work with'), block('pg-firms')], gap=0)], cls='pg-sec', width=1216)

brief = section([
    col([heading('Planning something new? Tell me about it, and we will find a good way to start.', 'h2'),
         text('<p><a href="mailto:hello@example.com">hello@example.com</a></p>', 'pg-mail')], w=5, cls='pg-brief__t', gap=0, **IN),
    col([block('pg-form')], w=6, gap=0),
], cls='pg-sec pg-brief', width=1216, valign='center', anchor='contact')

SECTIONS = [hero, work, quotes, numbers, firms, brief]
for s in SECTIONS:
    s['s']['stack'] = 'never'   # the theme's own breakpoints, in the adapters
    if not s['s'].get('width'):
        s['s'].pop('width'); s['s']['layout'] = 'full'

used = used_classes(T, 'pg', SECTIONS)
css = scope_css(ARTICLE_RESET) + '\n' + scope_css(theme_css(T), used, 'pg', ('data-scheme', 'data-plain'))
extra = KIT + scope_css(ADAPT) + f'\n{SCOPE}{{--pg-down:{DOWN}}}\n'
js = guarded_js(theme_js(T, 'pegboard.js'), 'pegboard.js')
doc = layout([scoped_design(T, FONTS, css, extra, js, 'pg-look')] + SECTIONS)
print(T, write(f'{THEMES}/{T}/builder/{T}-homepage.json', doc), 'bytes')
