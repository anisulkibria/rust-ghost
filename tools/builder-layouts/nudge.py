"""Nudge's homepage as a page-builder layout, matching the theme exactly.

Every heading, label, text and button and the numbers are native widgets. The
name in its frame and the three steps are HTML widgets, because the theme's
script moves them; their words are fields in the panel. The design and code
card, the fan of projects, clients, projects, the design window, services, the
portrait, reviews, posts and the brief are Theme blocks (`builder/nu-*.hbs`),
drawn from the Portfolio app and the posts.
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

T = 'nudge'
FONTS = 'https://fonts.googleapis.com/css2?family=DM+Mono&family=Funnel+Display:wght@300..800&family=Funnel+Sans:wght@300..800&display=swap'

KIT = r"""
/* the page's own wrapper in Nudge: from edge to edge */
.nu-any:has(>.vb-page.vb-page){max-width:none!important;padding:0;font-size:17px;line-height:1.55}
.nu-any>.vb-page.vb-page{width:auto!important;max-width:none!important;margin:0!important}
.vbx-design-sec{display:none!important}
/* the editor runs no scripts: show what a script brings, and let the badge be clicked */
.vb-editing .nu-mail button[hidden]{display:inline-block!important}
.vb-editing .nuv-badge{pointer-events:auto!important}
"""

GO = "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 20 20' fill='none' stroke='%23000' stroke-width='1.4' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M4.5 15.5 15.5 4.5M7.5 4.5h8v8'/%3E%3C/svg%3E\")"

# an article's own styles inside the page, on top of ARTICLE_RESET
RESET = """
img{border-radius:0}
figcaption{margin:0;font-size:inherit}
code{padding:0;border-radius:0;background:none;font:inherit}
pre{border-radius:0;line-height:inherit}
"""

ADAPT = r"""
:is(p,li,td) a{text-decoration:none}
a:hover{color:inherit}
/* headings, text and buttons, wherever they are added */
.vb-h{font-family:var(--head);font-weight:500;letter-spacing:-.035em;line-height:1.05;text-wrap:balance}
h1.vb-h{font-size:clamp(44px,6.7vw,96px);line-height:.99;letter-spacing:-.05em}
h2.vb-h{font-size:clamp(36px,4.6vw,64px)}
h3.vb-h{font-size:24px;line-height:1.22;letter-spacing:-.025em}
.vb-h em{font-style:normal;color:var(--acc)}
.vb-text{line-height:1.55}
.vb-text>*+*{margin-top:1em}
.vb-text ul{padding-left:1.3em;list-style:disc}
.vb-text ol{padding-left:1.3em;list-style:decimal}
.vb-text a{text-decoration:underline;text-decoration-color:var(--acc);text-decoration-thickness:2px;text-underline-offset:4px}
.vb-btn{gap:10px;min-height:52px;padding:12px var(--btn-p);border:1px solid var(--vb-bc,var(--btn));border-radius:var(--btn-r);background:var(--vb-bc,var(--btn));color:var(--vb-bt,var(--on-btn));font:600 16px/1.2 var(--text);transition:background .25s,color .25s,border-color .25s}
.vb-btn.vb-btn-s{min-height:44px;padding:9px calc(var(--btn-p)*.75);font-size:15px}
.vb-btn.vb-btn-l{min-height:60px;padding:16px calc(var(--btn-p)*1.3);font-size:18px}
.vb-btn:hover{transform:none;filter:none;background:color-mix(in srgb,var(--vb-bc,var(--btn)) 84%,#fff)}
.vb-btn.vb-btn-outline{border-color:var(--vb-bc,var(--ink));background:none;color:var(--vb-bt,var(--vb-bc,var(--ink)))}
.vb-btn.vb-btn-outline:hover{background:var(--vb-bc,var(--ink));color:#fff}
.nu-dark .vb-btn.vb-btn-outline{border-color:var(--vb-bc,#fff);color:var(--vb-bt,#fff)}
.nu-dark .vb-btn.vb-btn-outline:hover{background:#fff;color:var(--ink)}
.vb-btn.vb-btn-link{gap:8px;min-height:0;padding:0 0 5px!important;border:0;border-bottom:1px solid currentColor;border-radius:0;background:none;color:var(--vb-bt,inherit);font-size:16px;line-height:1.55}
.vb-btn.vb-btn-link:hover{background:none;color:var(--vb-bt,inherit);text-decoration:none}
/* the theme's own arrow, for as long as the button's icon is Arrow */
.vb-btn i:has(path[d^="M12 4l-1.41"]){flex:none;width:17px;height:20px;background:currentColor;-webkit-mask:var(--nuv-go) center/17px no-repeat;mask:var(--nuv-go) center/17px no-repeat;transition:translate .3s var(--ease)}
.vb-btn i:has(path[d^="M12 4l-1.41"]) svg{display:none}
.vb-btn:hover i{translate:2px -2px}
.nuv-label .vb-text{margin-bottom:24px;font:400 12px/1.5 var(--mono);letter-spacing:.02em;text-transform:uppercase;opacity:.72}
.nuv-label .vb-text p::before{content:"( "}.nuv-label .vb-text p::after{content:" )"}
/* two buttons next to each other */
.nuv-acts{margin-top:32px}
.nuv-acts>.vb-row{display:flex;flex-wrap:wrap;gap:12px 16px}
/* sections keep the theme's edges and rhythm until the panel sets others */
.vb-s{padding:var(--vb-pt,var(--gap)) var(--side) var(--vb-pb,var(--gap))}
.vb-s>.vb-in{z-index:auto}
.vb-s .vb-col{gap:var(--vb-wgap,0px)}
/* a label, a heading and what stands at its right */
.nuv-head{margin-bottom:64px}
.nuv-head>.vb-row{display:grid;grid-template-columns:1fr auto;gap:0 48px;align-items:end}
.nuv-head h2.vb-h{max-width:14em}
.nuv-lead .vb-text{width:24em;max-width:380px;color:var(--soft);text-wrap:pretty}
.nu-dark .nuv-lead .vb-text{color:var(--deep-soft)}
.nuv-more{margin-top:16px}
/* the opening */
.vb-s.nu-hero{padding:var(--vb-pt,64px) var(--side) var(--vb-pb,0px)}
.nuv-line>.vb-row{display:grid;grid-template-columns:1fr auto 1fr;gap:8px 32px}
.nuv-line .vb-text{font:400 12px/1.55 var(--mono);letter-spacing:.02em;text-transform:uppercase;color:var(--soft)}
.nuv-line .vb-col:nth-child(3){text-align:right}
.nuv-name{container-type:inline-size}
.nu-hero .nuv-name h1{font-size:clamp(96px,18.4cqw,208px);margin-left:-.077em}
.nuv-below{margin-top:64px}
.nuv-below>.vb-row{display:flex;justify-content:space-between;align-items:flex-end;gap:48px}
.nuv-below .vb-col:first-child{display:flex;flex-flow:row wrap;gap:12px 16px;width:520px;padding-bottom:5px}
.nuv-intro{flex:0 0 100%;margin-bottom:20px}
.nuv-act{width:auto;flex:none}
.nuv-intro .vb-text{max-width:21em;font-size:20px;font-weight:400;line-height:1.55;text-wrap:pretty}
.nuv-below>.vb-row>.vb-col:last-child{flex:none}
/* the fan */
.vb-s.nuv-fan{padding:var(--vb-pt,109px) var(--side) var(--vb-pb,158px)}
.nuv-fan .nu-fan{width:auto;margin:0;padding:0}
.nuv-badge.vb-w{position:absolute;z-index:2;right:18px;top:-55px;display:flex;width:156px;height:156px;border-radius:99px;background:var(--acc);color:var(--on-acc);pointer-events:none}
.nuv-badge .vb-stat{flex:1;gap:0;align-items:center;justify-content:center;text-align:center}
.nuv-badge .vb-stat-n{font:500 48px/1 var(--head);letter-spacing:-.02em;color:inherit}
.nuv-badge .vb-stat-l{max-width:13ch;margin-top:7px;font:400 12px/1.35 var(--mono);letter-spacing:.02em;text-transform:uppercase;opacity:.85}
.vb-s.nuv-firms{padding:var(--vb-pt,0px) 0 var(--vb-pb,0px)}
.nuv-firms>.vb-in{max-width:none}
/* how you work */
.vb-s.nu-how{display:block;padding:var(--vb-pt,var(--gap)) var(--side) var(--vb-pb,var(--gap))}
.nu-how .vb-row[style*="minmax(0,7fr) minmax(0,8fr)"]{grid-template-columns:1fr 1.15fr}
.nuv-howp .vb-text{margin-top:24px;max-width:24em;color:#dedcd5}
/* services, and the box below them */
.vb-s.nuv-svcs{padding-bottom:var(--vb-pb,calc(var(--gap) - 56px))}
.vb-s.nuv-unsure{padding-top:var(--vb-pt,0px)}
.nuv-ask{padding:30px 40px;border:1px solid var(--edge);border-radius:var(--R)}
.nuv-ask>.vb-row{display:flex;align-items:center;justify-content:space-between;gap:24px 48px}
.nuv-ask .vb-col:last-child{flex:none}
.nuv-ask h2.vb-h{font-size:25px;letter-spacing:-.025em}
.nuv-ask .vb-text{margin-top:6px;color:var(--soft);font-size:16px}
/* about you */
.nuv-about .vb-row[style*="minmax(0,4fr) minmax(0,6fr)"]{grid-template-columns:.74fr 1.12fr}
.nuv-aboutp .vb-text{margin-top:26px;max-width:32em;color:var(--soft);font-size:18px;text-wrap:pretty}
.nuv-numbers{margin-top:56px;border-top:1px solid var(--line)}
.nuv-numbers>.vb-row{gap:0}
.nuv-numbers .vb-col{padding:26px 20px 0 0}
.nuv-numbers .vb-col+.vb-col{padding-left:28px;border-left:1px solid var(--line)}
.nuv-numbers .vb-stat{gap:0}
.nuv-numbers .vb-stat-n{font:500 clamp(40px,4.5vw,64px)/1 var(--head);letter-spacing:-.05em;color:inherit}
.nuv-numbers .vb-stat-l{margin-top:10px;font:400 12px/1.5 var(--mono);letter-spacing:.02em;text-transform:uppercase;color:var(--mute);opacity:1}
.nuv-about .nuv-acts{margin-top:52px}
/* the brief */
.vb-s.nuv-contact{padding:var(--vb-pt,32px) var(--side) var(--vb-pb,32px)}
.vb-w.nu-brief{display:block;width:auto;margin:0;padding:88px 58px 88px 64px}
.nuv-briefp .vb-text{margin-top:24px;max-width:24em;font-size:18px;opacity:.88}
.nu-brief .vb-text a{text-decoration-color:currentColor}
@media (prefers-reduced-motion:no-preference){
  .js .nuv-below>.vb-row>.vb-col{animation:nu-rise .8s .3s var(--ease) backwards}
  .js .nuv-below>.vb-row>.vb-col:last-child{animation-delay:.42s}
  .js .nuv-badge{animation:nu-pop .6s 1.25s cubic-bezier(.3,1.5,.5,1) backwards}
}
@media (max-width:1240px){
  .vb-s.nu-how>.vb-in>.vb-row{gap:56px}
  .vb-w.nu-brief{padding:72px 44px}
  .nu-brief>.vb-row{gap:44px}
}
@media (max-width:1099px){
  :is(.vb-s.nu-how,.vb-s.nuv-about)>.vb-in>.vb-row,.nu-brief>.vb-row{grid-template-columns:minmax(0,1fr);gap:48px}
  .nuv-about .nu-face{width:calc(100% - 40px)}
  .nuv-below>.vb-row{align-items:flex-start}
  .vb-s.nuv-fan{padding:var(--vb-pt,24px) 0 var(--vb-pb,0px)}
  .nuv-fan>.vb-in{max-width:none}
  .nuv-fan .nu-fan{padding:60px var(--side) 80px}
  .nuv-badge.vb-w{display:none}
}
@media (max-width:760px){
  .vb-s.nu-hero{padding-top:var(--vb-pt,26px)}
  .nuv-line>.vb-row{grid-template-columns:1fr}
  .nuv-line .vb-col:nth-child(3){text-align:left}
  .nu-hero .nuv-name h1{font-size:clamp(96px,31.8cqw,208px)}
  .nuv-below{margin-top:68px}
  .nuv-below>.vb-row{flex-direction:column;gap:40px}
  .nuv-below>.vb-row>.vb-col{width:100%}
  .nuv-intro .vb-text{font-size:19px}
  .nuv-head{margin-bottom:40px}
  .nuv-head>.vb-row{grid-template-columns:minmax(0,1fr)}
  .nuv-lead .vb-text{width:auto;margin-top:18px}
  .nuv-head--btn .nuv-more{margin-top:24px}
  .vb-s.nuv-svcs{padding-bottom:var(--vb-pb,calc(var(--gap) - 40px))}
  .nuv-ask{padding:26px 24px}
  .nuv-ask>.vb-row{flex-direction:column;align-items:flex-start}
  .nuv-about .nu-face{width:100%}
  .nuv-numbers .vb-col{padding-right:8px}
  .nuv-numbers .vb-col+.vb-col{padding-left:14px}
  .nuv-numbers .vb-stat-n{font-size:36px}
  .vb-s.nuv-contact{padding-inline:8px}
  .vb-w.nu-brief{width:auto;padding:48px 12px 12px}
  .nu-brief>.vb-row{gap:36px}
  .nuv-brieft{padding-inline:14px}
}
"""

# The name fills the line. The theme does this next to its heading; a widget has
# no script, so the page's own script does it before the name is first painted.
FIT = r"""
(function(){function fit(h){if(h.classList.contains('fit'))return;var x=document.createElement('canvas').getContext('2d');function f(){var c=h.children,n=0,s=0,i,z,cs;if(!c.length)return;h.style.fontSize='100px';h.style.marginLeft=0;for(i=0;i<c.length;i++)n=Math.max(n,c[i].offsetWidth);s=c[c.length-1].getBoundingClientRect().right-c[0].getBoundingClientRect().left;cs=getComputedStyle(h);x.font=cs.fontWeight+' 100px '+cs.fontFamily;i=(x.measureText(c[0].textContent.trim().charAt(0)).actualBoundingBoxLeft||0)/100;z=Math.floor(Math.min(208,Math.max(96,innerHeight*.232),100*h.parentNode.clientWidth/((innerWidth<761?n*1.05:s*1.015)+i*100)));h.style.fontSize=z+'px';h.style.marginLeft=Math.round(i*z)+'px'}h.classList.toggle('low',/[gjpqy]/.test(h.lastElementChild?h.lastElementChild.textContent:''));h.classList.add('fit');f();if(document.fonts)document.fonts.ready.then(f);addEventListener('resize',f)}
function look(){var h=document.querySelector('.vb-page [data-nu-name]');if(h&&h.querySelector('.nu-cursor')){fit(h);return true}}
if(!look()&&'MutationObserver' in window){var o=new MutationObserver(function(){if(look())o.disconnect()});o.observe(document.documentElement,{childList:true,subtree:true});document.addEventListener('DOMContentLoaded',function(){look();o.disconnect()})}})();
"""


def label(words):
    return text(f'<p>{words}</p>', 'nuv-label')


def link(words, href, cls=None, style='filled'):
    return button(words, href, cls, style=style, icon='arrow', icon_pos='after')


def head(name, words, right):
    btn = right[0]['t'] == 'button'
    return [label(name), inner([col([heading(words)], gap=0), col(right, gap=0)],
                               'nuv-head' + (' nuv-head--btn' if btn else ''), stack='never')]


def lead(words):
    return text(f'<p>{words}</p>', 'nuv-lead')


def acts(*pairs):
    return inner([col([link(w, h, style='outline' if i else 'filled')], gap=0) for i, (w, h) in enumerate(pairs)], 'nuv-acts', stack='never')


hero = section([col([
    inner([col([text(f'<p>{t}</p>')], gap=0) for t in ('Web and brand designer', 'Freelance since 2018', 'Copenhagen, Denmark')], 'nuv-line', stack='never'),
    raw('<h1 data-nu-name><span>Mika</span> <span class="nu-frame" data-nu-frame><span class="nu-frame__w">Lorenz</span><b aria-hidden="true" data-nu-read></b><i></i><i></i><i></i>'
        '<i data-nu-grip role="slider" tabindex="0" aria-label="Weight of the letters" aria-valuemin="300" aria-valuemax="800" aria-valuenow="500"></i>'
        '<svg class="nu-cursor" viewBox="0 0 18 22" aria-hidden="true"><path d="M2 2l5.4 16 2.7-6.3L16.5 9z"/></svg></span></h1>', 'nuv-name'),
    inner([
        col([text('<p>I help small companies explain what they do, with a clear brand and a website that is pleasant to use.</p>', 'nuv-intro'),
             link('Get in touch', '/portfolio/contact/', 'nuv-act'), link('View projects', '/portfolio/', 'nuv-act', 'outline')], gap=0),
        col([block('nu-studio')], gap=0),
    ], 'nuv-below', stack='never'),
], gap=0)], cls='nu-hero', width=1312)

fan = section([col([block('nu-fan'), stat('60', 'projects finished', 'nuv-badge', suffix='+')], gap=0)], cls='nuv-fan', width=1312)

firms = section([col([block('nu-firms')], gap=0)], cls='nuv-firms')

works = section([col([
    *head('Projects', 'Recent projects', [lead('A few things I have made together with my clients.'), link('View all projects', '/portfolio/', 'nuv-more', 'link')]),
    block('nu-works'),
], gap=0)], cls='nuv-works', width=1312)

ON = ' class="on"'
STEPS = [('Shape the design', 'We talk about your goals, then I design the key pages and we adjust them together.'),
         ('Build the website', 'Your texts and pictures go in early, so you can see how everything fits.'),
         ('Go live', 'We test every page on real devices, publish the website and train your team.')]
how = section([
    col([label('Process'), heading('Ready in about six weeks'),
         text('<p>Most projects follow the same plan. You always know what happens next and when I need something from you.</p>', 'nuv-howp'),
         raw('<ol>' + '\n'.join(f'<li{"" if i else ON}><button type="button"><span class="nu-num">0{i + 1}</span><strong>{t}</strong><span class="nu-how__t">{p}</span></button></li>'
                                for i, (t, p) in enumerate(STEPS)) + '</ol>', 'nuv-steps')], w=7, gap=0),
    col([block('nu-window')], w=8, gap=0),
], cls='nu-dark nu-how', width=1312, gap=96, valign='center', **attrs(data_nu_how=''))

services = section([col([
    *head('Services', 'How I can help', [lead('Every service has a starting price, so you can plan ahead.')]),
    block('nu-services'),
], gap=0)], cls='nuv-svcs', width=1312)

unsure = section([col([inner([
    col([heading('Not sure where to start?'), text('<p>Describe your situation in a few sentences. I will suggest a sensible first step.</p>')], gap=0),
    col([link('Ask a question', '/portfolio/contact/', style='outline')], gap=0),
], 'nuv-ask', stack='never')], gap=0)], cls='nuv-unsure', width=1312)

about = section([
    col([block('nu-portrait', words=[{'key': 'first', 'text': '18 years in design'}, {'key': 'second', 'text': 'Lives in Copenhagen'}, {'key': 'third', 'text': 'Works worldwide'}])], w=4, gap=0),
    col([label('About'), heading('Good to meet you'),
         text('<p>I am Mika, a designer with a background in print. I work with a handful of companies each year, and many of them have stayed with me since their first project.</p>', 'nuv-aboutp'),
         inner([col([stat(n, l, suffix=s)], gap=0) for n, l, s in (('60', 'projects finished', '+'), ('18', 'years in design', None), ('5', 'countries', None))], 'nuv-numbers', stack='never', gap=0),
         acts(('Read my story', '/portfolio/about/'), ('Résumé', '/portfolio/resume/'))], w=6, gap=0),
], cls='nu-white nuv-about', width=1312, gap=96, valign='center')

words = section([col([
    *head('Reviews', 'From my clients', [link('Work with me', '/portfolio/contact/', 'nuv-more', 'outline')]),
    block('nu-quotes'),
], gap=0)], cls='nu-words', width=1312)

notes = section([col([
    *head('Articles', 'What I have learned', [lead('Practical advice about brands, websites and working with a designer.')]),
    block('nu-notes'),
], gap=0)], cls='nu-white nuv-notes', width=1312)

brief = section([col([inner([
    col([label('Contact'), heading('Tell me about your plans'),
         text('<p>Send me a few details. I will answer within two working days.</p>', 'nuv-briefp'),
         block('nu-mail'), block('nu-by')], cls='nuv-brieft', gap=0),
    col([block('nu-form')], gap=0),
], 'nu-brief', stack='never', gap=64, valign='center')], gap=0)], cls='nuv-contact', width=1312, anchor='contact')

SECTIONS = [hero, fan, firms, works, how, services, unsure, about, words, notes, brief]
for s in SECTIONS:
    s['s']['stack'] = 'never'   # the theme's own breakpoints, in the adapters
    if s is firms:
        s['s'].pop('width'); s['s']['layout'] = 'full'

used = used_classes(T, 'nu', SECTIONS)
css = scope_css(ARTICLE_RESET + RESET) + '\n' + scope_css(theme_css(T), used, 'nu')
extra = KIT + scope_css(ADAPT) + f'\n{SCOPE}{{--nuv-go:{GO}}}\n'
js = FIT + guarded_js("document.documentElement.classList.add('js');\n" + theme_js(T, 'nudge.js'), 'nudge.js')
doc = layout([scoped_design(T, FONTS, css, extra, js, 'nu-look')] + SECTIONS)
print(T, write(f'{THEMES}/{T}/builder/{T}-homepage.json', doc), 'bytes')
