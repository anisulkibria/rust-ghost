"""Limewash's homepage as a page-builder layout, matching the theme exactly.

Headings, paragraphs, buttons, the process, the founder's note, the brief's
copy, client letters and the journal are native widgets an editor can change.
Everything that comes from the tools is drawn live in the browser:
/portfolio/catalog.json gives the hero mood board, the founder, the work
index, the transformations, the material library and the commissions;
/book/catalog.json the discovery-call link. Then Limewash's own script runs
over the finished page, so the before/after sliders, room filter, quiz and
brief wizard behave exactly as in the theme.
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

FONTS = 'https://fonts.googleapis.com/css2?family=Italiana&family=Cormorant+Garamond:ital,wght@1,400;1,500&family=Albert+Sans:ital,wght@0,300..800;1,300..800&display=swap'
SIG = 'https://fonts.gstatic.com/s/mrssaintdelafield/v14/v6-IGZDIOVXH9xtmTZfRagunqBw5WC62QKknL-mYF20.woff2'
CALL = '/book/free-discovery-call/'


def ic(name):
    return open(f'{THEMES}/limewash/partials/icons/{name}.hbs').read().strip()


PLAN = open(f'{THEMES}/limewash/home.hbs').read().split('<svg class="plan"', 1)[1].split('</svg>', 1)[0]
PLAN = '<svg class="plan"' + PLAN + '</svg>'

ADAPT = f'@font-face{{font-family:"Signature";font-style:normal;font-weight:400;font-display:swap;src:url("{SIG}") format("woff2")}}\n' + FALLBACK_CSS + r"""
.vbx-design-sec{display:none!important}
/* the builder's base styles (img{height:auto}, link colours) must not win over the theme's */
.vb-page .ba img,.vb-page .board-detail img,.vb-page .index-frame img,.vb-page .idx-thumb img,.vb-page .note-portrait img,.vb-page .person-art img,.vb-page .quiz-img img{height:100%;max-width:none}
.vb-page a.btn,.vb-page a.btn:hover{color:var(--linen)}
.vb-page a.btn-ghost{color:var(--ink)}
.vb-page a.tlink{color:var(--ink)}
.vb-page a.tlink:hover{color:var(--accent)}
.vb-page a.more{color:var(--ink)}
.vb-page a.more-light{color:var(--linen)}
.vb-page .idx-link,.vb-page .commissions a,.vb-page .hero-cap,.vb-page .person{color:var(--ink)}
.vb-page .fig a{color:var(--ink)}
.vb-page .quiz-intro h2{font-size:clamp(36px,4vw,60px);line-height:1.02}
.vb-page .quiz-result h3{font-size:clamp(44px,5vw,74px)}
.vb-page{color:var(--ink);font:400 16.5px/1.65 var(--sans)}
/* Limewash's own page wrapper, when Limewash is the active theme */
main:has(.vb-page).article{padding:0}
main:has(.vb-page) .art-head,main:has(.vb-page) .art-cover{display:none}
main:has(.vb-page) .wrap-text.prose{width:auto;max-width:none;margin:0;font-size:16.5px;line-height:1.65;color:var(--ink)}
main:has(.vb-page) .wrap-text.prose > p:first-child{font:inherit}
/* typography carried by widget classes */
.vb-page .vb-w.lwt .vb-h,.vb-page .vb-w.lwt .vb-text{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w.lwt .vb-text p{margin:0}
.vb-page .vb-h em{font-family:var(--italic);font-style:italic;font-weight:400;color:var(--accent)}
.vb-page .vb-w.lwb-h2{font:400 clamp(40px,5vw,76px)/1.02 var(--display);letter-spacing:-.015em}
.vb-page .vb-w.lwb-note{color:var(--muted);font-size:15.5px;max-width:40ch}
.vb-page .vb-w.lwb-eyebrow .eyebrow{margin-bottom:0}
.vb-page .vb-w.lwb-head{margin-bottom:clamp(32px,4vw,60px)}
.vb-page .vb-w.lwb-head > .vb-row{align-items:end}
.vb-page .vb-w.lwb-head .vb-col:last-child:not(:first-child){align-items:flex-end}
.vb-page .vb-w.lwb-head .vb-col{gap:18px}
/* buttons: the theme's square, spaced capitals */
.vb-page .vb-w.lwb-btn .vb-btn{min-height:52px;padding:0 30px;border:0;border-radius:0;background:var(--ink);color:var(--linen);font:600 11.5px/1 var(--sans);letter-spacing:.22em;text-transform:uppercase;box-shadow:none;transition:background .3s}
.vb-page .vb-w.lwb-btn .vb-btn:hover{background:var(--accent);transform:none;filter:none}
.vb-page .vb-w.lwb-btn-light .vb-btn{background:var(--linen);color:var(--ink)}
/* native replacements for the theme's plain HTML bits */
.vb-page .vb-w.lwb-cta{margin-top:40px}
.vb-page .vb-w.lwb-cta .vb-btns{gap:16px 34px;align-items:center}
.vb-page .vb-w.lwb-cta .vb-btn + .vb-btn,.vb-page .vb-w.lwb-tlink .vb-btn{min-height:0;height:auto;padding:0 0 4px;border:0;border-bottom:1px solid currentColor;border-radius:0;background:none;box-shadow:none;color:var(--ink);font:600 11.5px/1 var(--sans);letter-spacing:.22em;text-transform:uppercase}
.vb-page .vb-w.lwb-cta .vb-btn + .vb-btn:hover,.vb-page .vb-w.lwb-tlink .vb-btn:hover{color:var(--accent);background:none;transform:none}
.vb-page .vb-w.lwb-tlink{margin-top:34px}
.vb-page .vb-w.lwb-ticks ul{list-style:none;margin:26px 0 0;padding:0;display:grid;gap:10px;font-size:15px}
.vb-page .vb-w.lwb-ticks li{display:flex;align-items:center;gap:10px;margin:0}
.vb-page .vb-w.lwb-ticks li::before{content:"";flex:none;width:14px;height:8px;margin:-4px 2px 0;border:solid var(--accent);border-width:0 0 1.5px 1.5px;transform:rotate(-45deg)}
.vb-page .vb-w.brief-alt{margin-top:22px;font-size:15px}
.vb-page .vb-w.brief-alt a{font-weight:600;color:var(--accent)}
.vb-page .vb-w.lwb-plan{height:0}
/* selected work: heading left (two lines), room filter right, ruled */
.vb-page .vb-w.works-head-b{padding-bottom:26px;border-bottom:1px solid var(--ink)}
.vb-page .vb-w.works-head-b .vb-col:last-child{align-items:flex-end}
.vb-page .vb-w.works-h em{display:block}
.vb-page .vb-w.lwb-rooms{width:100%}
.vb-page .vb-w.lwb-rooms .works-filter{justify-content:flex-end;margin-left:auto}
.vb-page .lwb-works .index{margin-top:0}
@media (max-width:1100px){.vb-page .vb-w.lwb-rooms .works-filter{justify-content:flex-start;margin-left:0}}
/* hero */
.vb-page .vb-s.hero{position:relative;isolation:isolate;overflow:hidden}
.vb-page .vb-s.hero > .vb-row{align-items:center}
.vb-page .vb-w.hero-title{font:400 clamp(52px,6.2vw,100px)/.96 var(--display);letter-spacing:-.02em}
.vb-page .vb-w.hero-title em{display:block;font-size:1.05em}
.vb-page .vb-w.hero-text{margin-top:28px;font-size:clamp(17px,1.3vw,19px);line-height:1.7;color:var(--ink-2);max-width:28em}
.vb-page .vb-col.hero-copy{gap:0}
.vb-page .vb-col.hero-copy .hero-kicker{margin-bottom:30px}
/* founder note */
.vb-page .vb-s.note-band > .vb-row{align-items:center}
.vb-page .vb-w.note-quote .vb-text{font:italic 400 clamp(26px,2.3vw,36px)/1.38 var(--italic);color:var(--ink);margin:18px 0 0}
.vb-page .vb-w.note-quote .vb-text p::first-letter{font:400 2.6em/.82 var(--display);float:left;margin:.08em .08em 0 0;color:var(--accent);font-style:normal}
/* transformations */
.vb-page .vb-s.transform{margin-top:clamp(72px,9vw,140px)}
.vb-page .vb-s.transform .vb-w.lwb-h2{color:var(--linen)}
.vb-page .vb-s.transform .vb-w.lwb-h2 em{color:#e3a47f}
.vb-page .vb-s.transform .eyebrow{color:var(--linen)}
.vb-page .vb-s.transform .vb-w.lwb-note{color:rgba(247,243,236,.65)}
/* process: five native columns */
.vb-page .vb-w.steps-row > .vb-row{gap:0}
.vb-page .vb-w.steps-row .vb-col{padding:0 24px 0 0;gap:0}
.vb-page .vb-w.steps-row .vb-col + .vb-col{padding-left:24px;border-left:1px solid var(--line-2)}
.vb-page .vb-w.lwb-step-h{font:400 26px/1.1 var(--display);margin-bottom:10px}
.vb-page .vb-w.lwb-step-p{color:var(--ink-2);font-size:15px}
/* brief */
.vb-page .vb-s.brief-band{margin-top:clamp(72px,9vw,140px)}
.vb-page .vb-col.brief-side{gap:0}
.vb-page .vb-w.brief-copy{margin-top:18px;color:var(--ink-2);max-width:42ch}
.vb-page .vb-col.brief-card{gap:0}
/* letters: native testimonials as signed letters */
.vb-page .vb-w.lwb-letters > .vb-row{gap:30px}
.vb-page .lwb-letter .vb-quote{margin:0;padding:40px 34px 30px;border:0;border-radius:0;background:#fffdf9;box-shadow:0 1px 1px rgba(0,0,0,.04),0 24px 40px -32px rgba(36,33,29,.5);display:flex;flex-direction:column;gap:26px}
.vb-page .vb-w.lwb-letters .vb-col:nth-child(2) .vb-quote{transform:translateY(30px) rotate(.6deg)}
.vb-page .vb-w.lwb-letters .vb-col:nth-child(3) .vb-quote{transform:rotate(-.5deg)}
.vb-page .lwb-letter .vb-stars,.vb-page .lwb-letter figcaption img,.vb-page .lwb-letter .vb-avatar{display:none}
.vb-page .lwb-letter blockquote{margin:0;padding:0;border:0;font:italic 400 22px/1.5 var(--italic);color:var(--ink-2)}
.vb-page .lwb-letter figcaption{margin:auto 0 0}
.vb-page .lwb-letter figcaption b{display:block;font:400 40px/1 "Signature",cursive;color:var(--ink)}
.vb-page .lwb-letter figcaption small{font:600 10px var(--sans);letter-spacing:.2em;text-transform:uppercase;color:var(--muted);opacity:1}
/* journal: the Posts widget's own panel settings (skin, columns, gap, crop, read more,
   typography) stay in charge; Limewash only dresses the Cards skin as plain note cards. */
.vb-page .lwb-posts .vb-pc-img{background:var(--plaster-2);border-radius:0}
.vb-page .lwb-posts .vb-pc-img img{transition:transform 1s var(--ease)}
.vb-page .lwb-posts .vb-pk-cards .vb-pc{position:relative;gap:10px;padding:0;border-radius:0;background:none;overflow:visible}
.vb-page .lwb-posts .vb-pk-cards .vb-pc > :not(.vb-pc-img){padding:0}
.vb-page .lwb-posts .vb-pk-cards .vb-pc-img{margin-bottom:8px}
.vb-page .lwb-posts .vb-pk-cards h3 a::after{content:"";position:absolute;inset:0}
.vb-page .lwb-posts .vb-pk-cards .vb-pc-more{position:relative;z-index:1}
.vb-page .lwb-posts h3{font-family:var(--display);font-weight:400;font-size:28px;line-height:1.12}
.vb-page .lwb-posts .vb-pk-minimal h3,.vb-page .lwb-posts .vb-pk-list h3{font-size:24px}
.vb-page .lwb-posts .vb-pc:hover h3{color:var(--accent)}
.vb-page .lwb-posts .vb-posts-wrap:not(.vb-pk-overlay) p{color:var(--ink-2);opacity:1}
.vb-page .lwb-posts .vb-pc-meta{font:600 10.5px var(--sans);letter-spacing:.18em;text-transform:uppercase;color:var(--muted);opacity:1}
.vb-page .lwb-posts .vb-pc-tag{font:600 10.5px var(--sans);letter-spacing:.18em;text-transform:uppercase;color:var(--accent)}
.vb-page .lwb-posts .vb-pc-more{font:600 11px var(--sans);letter-spacing:.2em;text-transform:uppercase}
.vb-page .lwb-posts .vb-pk-overlay .vb-pc-meta,.vb-page .lwb-posts .vb-pk-overlay .vb-pc-tag,.vb-page .lwb-posts .vb-pk-overlay h3{color:#fff}
@media (max-width:1100px){
  .vb-page .vb-w.lwb-head .vb-col:last-child:not(:first-child){align-items:flex-start}
  .vb-page .vb-w.steps-row > .vb-row{display:grid;grid-template-columns:repeat(3,1fr);row-gap:36px}
  .vb-page .vb-w.steps-row .vb-col:nth-child(4){padding-left:0;border-left:0}
}
@media (max-width:760px){
  .vb-page .vb-w.steps-row > .vb-row{grid-template-columns:1fr}
  .vb-page .vb-w.steps-row .vb-col + .vb-col{padding-left:0;border-left:0;border-top:1px solid var(--line-2);padding-top:22px}
  .vb-page .vb-w.lwb-letters .vb-col:nth-child(n) .vb-quote{transform:none}
}
"""


def block(name, cls=None):
    return {'t': 'theme-block', 's': adv({'block': name}, cls)}


def eyebrow(label, light=False):
    return heading(label, 'p', 'eyebrow lwt lwb-eyebrow')


def head(label, title, note=None):
    left = [eyebrow(label), heading(title, 'h2', 'lwb-h2 lwt')]
    cols = [col(left, w=8)]
    if note:
        cols.append(col([text(f'<p>{note}</p>', 'lwb-note lwt')], w=4))
    return inner(cols, cls='lwb-head', gap=40, valign='bottom')


def journal_posts():
    w = posts(None, 'post', 4, 'newest', 'cards', 4, cls='lwb-posts', read_more='Read')
    # every look is a panel setting, so the sidebar changes it (no CSS pins these)
    w['s'].update({'show_meta': True, 'show_tags': True, 'gap': 24, 'ratio': '4/3', 'read_more': ''})
    return w


def build():
    # the theme's stylesheet (scoped to .vb-page) and script travel with the
    # layout, so it looks and behaves right whichever theme is active; the
    # script skips itself when Limewash's own is on the page. Its Theme blocks
    # are drawn with the Limewash templates even when another theme is active.
    js = ("(function(){var run=function(){if(document.querySelector('script[src*=\"js/limewash.js\"]'))return;\n"
          + theme_js('limewash', 'limewash.js') + "\n};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run);else run();})();")
    S = [design('Limewash', FONTS, prefix_css(theme_css('limewash')), js, '', ADAPT)]

    # 1 · hero: copy, live signature, live mood board
    S.append(section([
        col([raw(PLAN, 'lwb-plan'), heading('Interior design studio — Since 2014', 'p', 'hero-kicker lwt lwb-kicker'),
             heading('Homes that feel like you, |only calmer', 'h1', 'hero-title lwt'),
             text('<p>A small studio designing calm, layered, lived-in homes — from one room to the whole house.</p>', 'hero-text lwt'),
             button('Begin your project', '#brief', 'lwb-btn lwb-cta', label2='Find your style →', href2='#quiz'), block('lw-signature')], w=5, cls='hero-copy'),
        col([block('lw-mood-board')], w=7),
    ], cls='hero', pt=60, pb=90, gap=72, valign='center', width=1320))

    # 2 · a note from the studio
    S.append(section([
        col([block('lw-founder')], w=5),
        col([eyebrow('A note from the studio'),
             text("<p>Every home we design starts with a long conversation and a short list: what you love, what isn't working, and how you want to feel when you walk through the door. Then we make it calm, make it last, and make it yours.</p>", 'note-quote'),
             block('lw-founder-sign'),
             button('Meet the studio →', '/portfolio/about/', 'lwb-tlink')], w=7, cls='note-letter'),
    ], cls='note-band', pt=120, pb=0, gap=110, valign='center', width=1320))

    # 3 · selected work: the editorial index
    S.append(section([col([
        # projects from Portfolio → Projects; the filter is their categories
        inner([col([eyebrow('Selected work'), heading("Rooms we've |loved making", 'h2', 'lwb-h2 lwt works-h')], w=6),
               col([block('lw-rooms', 'lwb-rooms')], w=6)], cls='lwb-head works-head-b', gap=40, valign='bottom'),
        block('lw-works', 'lwb-works'),
    ])], cls='works', pt=130, pb=0, width=1320, anchor='work'))

    # 4 · before & after
    S.append(section([col([
        head('Transformations', 'Before, |and after.', 'The same walls, the same windows. Drag across each room to see what changed — and what it took.'),
        block('lw-transformations'),
    ])], cls='transform', pt=110, pb=110, width=1320))

    # 5 · the material library
    S.append(section([col([
        head('The material library', 'What our rooms |are made of', 'Lime, stone, timber and cloth — chosen to age well and feel better than they photograph. Come and handle them in the studio.'),
        block('lw-library'),
    ])], cls='library', pt=130, pb=0, width=1320))

    # 6 · style quiz (the theme's quiz, unchanged)
    quiz = ('<div class="quiz" data-quiz><div class="quiz-intro"><p class="eyebrow">Style quiz · 60 seconds</p><h2 id="quiz-h">Which room would you <em>rather wake up in?</em></h2>'
            "<p>Five quick choices between two rooms. We'll name your style, show you its palette — and carry it into your project brief so your designer knows before the first call.</p>"
            '<p class="quiz-progress" aria-live="polite"><span data-quiz-step>1</span> / 5</p></div>'
            '<div class="quiz-stage" data-quiz-stage><button type="button" class="quiz-pick" data-quiz-pick="0"><span class="quiz-img arch"><img src="https://images.unsplash.com/photo-1618221195710-dd6b41faaea6?w=700&amp;h=930&amp;fit=crop&amp;q=75" alt="A room in the Warm minimal style"></span><span class="quiz-lbl">This one</span></button>'
            '<span class="quiz-or" aria-hidden="true">or</span><button type="button" class="quiz-pick" data-quiz-pick="1"><span class="quiz-img arch"><img src="https://images.unsplash.com/photo-1615873968403-89e068629265?w=700&amp;h=930&amp;fit=crop&amp;q=75" alt="A room in the Bold &amp; eclectic style"></span><span class="quiz-lbl">This one</span></button></div>'
            '<div class="quiz-result" data-quiz-result hidden><p class="eyebrow">Your style</p><h3 data-quiz-name></h3><p data-quiz-text></p><ul class="quiz-palette" data-quiz-palette aria-label="Palette"></ul>'
            f'<div class="quiz-cta"><a class="btn" href="#brief" data-quiz-use>Use this in my brief {ic("arrow")}</a><a class="btn btn-ghost" href="{CALL}">Book a free call</a><button class="link-btn" type="button" data-quiz-again>Start again</button></div></div></div>')
    S.append(section([col([raw(quiz, 'lwb-quiz')])], cls='quiz-band', pt=130, pb=0, width=1320, anchor='quiz'))

    # 7 · commissions
    S.append(section([col([
        head('Commissions', 'Ways to |work with us', 'A fixed design fee, agreed in writing before we begin — never a percentage of what you spend.'),
        block('lw-commissions'),
    ])], pt=130, pb=0, width=1320, anchor='services'))

    # 8 · the process: five native columns
    steps = [('01', 'Discovery call', 'Twenty free minutes. We listen, look at photos and tell you honestly what it would take.'),
             ('02', 'Concept', 'Mood boards, a palette and layouts — two directions to react to, not a sales pitch.'),
             ('03', 'Design', 'Plans, materials, lighting and every piece of furniture, with a clear budget.'),
             ('04', 'Delivery', 'We order, manage the trades and keep you posted every week.'),
             ('05', 'Install day', 'You leave in the morning and come home to a finished room. Flowers included.')]
    S.append(section([col([
        inner([col([eyebrow('The process'), heading('From first call |to the last cushion', 'h2', 'lwb-h2 lwt')])], cls='lwb-head', gap=0),
        inner([col([heading(n, 'p', 'step-n lwt'), heading(t, 'h3', 'lwb-step-h lwt'), text(f'<p>{p}</p>', 'lwb-step-p lwt')]) for n, t, p in steps], cls='steps-row', gap=0),
    ])], pt=130, pb=0, width=1320))

    # 9 · the brief: copy, live designer, the form on letterhead
    S.append(section([
        col([eyebrow('Start your project'), heading('Tell us about |your home.', 'h2', 'lwb-h2 lwt'),
             text('<p>A few quick questions — about two minutes. Your designer reads every brief and replies within one working day with times for a free discovery call.</p>', 'brief-copy lwt'),
             text('<ul><li>No obligation, no sales call</li><li>A fixed design fee in writing</li><li>Your details stay with the studio</li></ul>', 'lwb-ticks'),
             block('lw-brief-person'), text(f'<p>Rather talk first? <a href="{CALL}">Book a free 20-minute call →</a></p>', 'brief-alt lwt')], w=5, cls='brief-side'),
        col([raw('<div class="letterhead" aria-hidden="true"><span class="lh-name">Atelier Vale</span><span>Design questionnaire</span><span data-lh-no>No. 0001</span></div>', 'lwb-letterhead'),
             *form_block('(512) 555-0136', CALL, 'Choose your “Project brief” form for this widget (Tools → Forms). Until then, visitors can book a free call:', 'lwb-btn', form_name='Project brief')], w=7, cls='brief-card'),
    ], cls='brief-band', pt=110, pb=110, gap=90, valign='top', width=1320, anchor='brief'))

    # 10 · letters from clients (native testimonials)
    letters = [("Clara listened for an hour before she drew a thing. The room feels like us — just the version of us that puts things away.", 'Maya & Tom Laurel', 'Laurel Street'),
               ("We were nervous about knocking down a wall. Atelier Vale planned every detail and the builders said it was the clearest set of drawings they'd seen.", 'Daniel Okafor', 'Bouldin'),
               ("We flew in from London to a finished home. Even the beds were made. I still can't quite believe it.", 'Harriet Moss', 'Westlake')]
    S.append(section([col([
        inner([col([eyebrow('Letters from clients'), heading('Kind words, |kept', 'h2', 'lwb-h2 lwt')])], cls='lwb-head', gap=0),
        inner([col([quote(q, a, r, cls='lwb-letter')]) for q, a, r in letters], cls='lwb-letters', gap=30),
    ])], pt=130, pb=0, width=1320))

    # 11 · journal (native posts, four across)
    S.append(section([col([
        inner([col([eyebrow('Journal'), heading('Notes on |living well', 'h2', 'lwb-h2 lwt')])], cls='lwb-head', gap=0),
        journal_posts(),
    ])], pt=130, pb=130, width=1320))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'limewash', 'builder', 'limewash-homepage.json'), build()))
