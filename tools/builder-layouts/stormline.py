import os, sys, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
import roofing as R

SRC = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'snapshots', 'stormline.html')).read()
FONTS = ('https://fonts.googleapis.com/css2?family=Archivo:ital,wdth,wght@0,62..125,100..900;1,62..125,100..900'
         '&family=Hanken+Grotesk:ital,wght@0,100..900;1,100..900&display=swap')
HOUSE = 'https://images.unsplash.com/photo-1449844908441-8829872d2607?w=1800&q=80'
AFTER = 'https://images.unsplash.com/photo-1512917774080-9991f1c4c750?w=1400&q=80'

ADAPT = FALLBACK_CSS + r"""
.vb-page{color:var(--text);font-size:16.5px;line-height:1.6;font-family:var(--sans)}
.rc-content .vb-page :is(h1,h2,h3,h4){color:inherit}
main:has(.vb-page) > .rc-estimate{display:none}
main:has(.vb-page) .rc-article{padding:0}
main:has(.vb-page) .rc-article > header, main:has(.vb-page) .rc-article-img{display:none}
.vbx-design-sec{display:none!important}
.vb-page .vb-w[class*="rc-"] .vb-h, .vb-page .vb-w[class*="rcb-"] .vb-h{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w[class*="rc-"] .vb-text, .vb-page .vb-w[class*="rcb-"] .vb-text{line-height:inherit}
.vb-page .vb-w[class*="rc-"] .vb-text p{margin:0}
.vb-page .vb-h em{font-style:normal;color:var(--copper-text)}
.vb-page .vb-w.rc-kicker{display:flex}
.vb-page .vb-w.rc-kicker .vb-h{display:inline-flex;align-items:center;gap:10px}
.vb-page .vb-w.rc-kicker .vb-h::before{content:"";width:22px;height:2px;background:currentColor}
.vb-page .vb-w.rc-kicker::before{display:none}
.vb-page .vb-w.rc-eyebrow .vb-h{display:inline-flex;align-items:center;gap:10px}
.vb-page .vb-w.rc-eyebrow .vb-h::before{content:"";width:9px;height:9px;border-radius:50%;background:#3ccf7a;box-shadow:0 0 0 4px rgba(60,207,122,.2)}
.vb-page .vb-w.rc-eyebrow{align-self:flex-start}
/* section heads */
.vb-page .vb-w.rcb-head{margin-bottom:28px}
.vb-page .vb-w.rcb-head .rc-sec-note{max-width:42ch;margin-left:auto}
.vb-page .vb-w.rcb-head-c{text-align:center}
.vb-page .vb-w.rcb-head-c .rc-kicker{justify-content:center}
/* buttons */
.vb-page .vb-w.rcb-btn .vb-btn{height:48px;padding:0 22px;border:0;border-radius:10px;font:700 15.5px/1 var(--sans);transition:transform .25s var(--ease),box-shadow .25s,background .25s}
.vb-page .vb-w.rcb-btn .vb-btn-filled{background:var(--copper);color:var(--copper-on);box-shadow:inset 0 1px 0 rgba(255,255,255,.25),0 10px 24px -10px color-mix(in srgb,var(--copper) 85%,transparent)}
.vb-page .vb-w.rcb-btn .vb-btn-filled:hover{transform:translateY(-2px);filter:none}
.vb-page .vb-w.rcb-btn .vb-btn-outline{background:var(--paper);color:var(--text);box-shadow:inset 0 0 0 1.5px var(--line-2)}
.vb-page .vb-w.rcb-btn-link .vb-btn{height:auto;padding:0;background:none!important;box-shadow:none!important;color:var(--copper-text);gap:6px}
.vb-page .rc-work .vb-w.rcb-btn-link .vb-btn{color:var(--on-dark)}
/* hero */
.vb-page .vb-s.rc-hero{padding:clamp(56px,7vw,110px) 24px 0}
.vb-page .rc-hero .vb-in,.vb-page .rc-hero .vb-in > .vb-row,.vb-page .rc-hero .vb-in > .vb-row > .vb-col,.vb-page .rc-hero .vb-w:has(> .rc-hero-media){position:static}
.vb-page .rc-hero .vb-w:has(> .rc-hero-media){height:0}
.vb-page .rc-hero .vb-w.rc-display{color:#fff;margin-top:10px}
.vb-page .rc-hero .vb-w.rc-eyebrow{color:var(--on-dark-2)}
.vb-page .rc-hero .rcb-hero-in{position:relative;z-index:1}
.vb-page .rc-hero .rc-instant{margin-top:14px}
.vb-page .rc-hero .vb-w.rc-hero-lede{margin-top:12px}
.vb-page .rc-hero .rc-stats{margin-top:56px}
/* services: cards */
.vb-page .rcb-svcs .vb-posts{gap:1px;background:var(--line);border-radius:var(--r-lg);overflow:hidden;box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);counter-reset:svc}
.vb-page .rcb-svcs .vb-pc{counter-increment:svc;position:relative;isolation:isolate;overflow:hidden;display:flex;flex-direction:column;gap:16px;padding:30px 28px 28px;min-height:300px;background:var(--paper);border-radius:0;transition:color .3s}
.vb-page .rcb-svcs .vb-pc > *{padding:0!important}
.vb-page .rcb-svcs .vb-pc::before{content:counter(svc,decimal-leading-zero);order:-2;font:800 15px var(--display);font-stretch:72%;letter-spacing:.1em;color:var(--copper-text)}
.vb-page .rcb-svcs .vb-pc::after{content:"";position:absolute;inset:0;z-index:-1;background:var(--slate);clip-path:polygon(0 100%,100% 100%,100% 100%,0 100%);transition:clip-path .5s var(--ease)}
.vb-page .rcb-svcs .vb-pc:hover::after{clip-path:polygon(0 0,100% 0,100% 100%,0 100%)}
.vb-page .rcb-svcs .vb-pc:hover{color:var(--on-dark)}
.vb-page .rcb-svcs .vb-pc-img{order:-1;display:block;aspect-ratio:16/9;border-radius:10px;overflow:hidden;background:var(--stone-2);margin:-4px 0 4px}
.vb-page .rcb-svcs .vb-pc-img:empty{display:none}
.vb-page .rcb-svcs .vb-pc-img img{width:100%;height:100%;object-fit:cover;transition:transform .8s var(--ease)}
.vb-page .rcb-svcs .vb-pc:hover .vb-pc-img img{transform:scale(1.05)}
.vb-page .rcb-svcs h3{font:800 27px/.98 var(--display);font-stretch:80%;text-transform:uppercase}
.vb-page .rcb-svcs h3 a::after{content:"";position:absolute;inset:0;z-index:1}
.vb-page .rcb-svcs p{color:var(--text-2);font-size:15.5px;line-height:1.55;opacity:1;transition:color .3s}
.vb-page .rcb-svcs .vb-pc:hover p{color:var(--on-dark-2)}
.vb-page .rcb-svcs .vb-pc-more{margin-top:auto;display:inline-flex;gap:6px;font-weight:700;font-size:15px;color:var(--copper-text)!important}
.vb-page .rcb-svcs .vb-pc-meta,.vb-page .rcb-posts .vb-pc-meta,.vb-page .rcb-projects .vb-pc-meta,.vb-page .rcb-areas .vb-pc-meta{display:none}
/* projects */
.vb-page .rcb-projects .vb-posts{grid-template-columns:1fr;gap:10px}
.vb-page .rcb-projects .vb-pc{position:relative;display:grid;grid-template-columns:88px minmax(0,1fr) auto;grid-template-areas:"i t g" "i p g";gap:4px 16px;align-items:center;padding:12px;border-radius:14px;background:var(--slate-2);box-shadow:inset 0 0 0 1px var(--line-d);transition:background .25s,transform .25s var(--ease)}
.vb-page .rcb-projects .vb-pc:hover{background:var(--slate-3);transform:translateX(4px)}
.vb-page .rcb-projects .vb-pc::after{content:"›";grid-area:g;font-size:22px;color:var(--copper-text);padding-right:4px}
.vb-page .rcb-projects .vb-pc-img{grid-area:i;display:block;aspect-ratio:4/3;border-radius:10px;overflow:hidden;background:var(--slate-3)}
.vb-page .rcb-projects .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .rcb-projects h3{grid-area:t;align-self:end;font:700 16px/1.3 var(--sans);color:#fff}
.vb-page .rcb-projects h3 a{color:#fff}
.vb-page .rcb-projects h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-projects p{grid-area:p;align-self:start;color:var(--on-dark-2);font-size:13.5px;line-height:1.4;opacity:1}
/* steps */
.vb-page .vb-w.rcb-steps > .vb-row{position:relative;gap:20px}
.vb-page .vb-w.rcb-steps > .vb-row::before{content:"";position:absolute;left:10%;right:10%;top:34px;height:2px;background:repeating-linear-gradient(90deg,var(--copper) 0 10px,transparent 10px 18px);opacity:.5}
.vb-page .vb-w.rcb-steps .vb-col{align-items:center;text-align:center;gap:8px}
.vb-page .vb-w.rcb-steps .vb-w.rc-step-n{margin-bottom:10px}
.vb-page .vb-w.rcb-steps .vb-col:last-child .rc-step-n{background:var(--copper)}
.vb-page .vb-w.rcb-step-t{font:800 21px/1.1 var(--display);font-stretch:82%;text-transform:uppercase}
.vb-page .vb-w.rcb-step-p{color:var(--text-2);font-size:15px}
/* reviews */
.vb-page .vb-w.rcb-reviews-in > .vb-row{align-items:start}
.vb-page .vb-w.rcb-reviews-in .rc-score{position:sticky;top:110px}
.vb-page .vb-w.rcb-review{height:100%}
.vb-page .rcb-review .vb-quote{height:100%;margin:0;padding:26px;border-radius:var(--r-lg);background:var(--paper);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);display:flex;flex-direction:column;gap:14px;transition:transform .3s var(--ease),box-shadow .3s}
.vb-page .rcb-review .vb-quote:hover{transform:translateY(-3px);box-shadow:var(--sh-2),inset 0 0 0 1px var(--line)}
.vb-page .rcb-review .vb-stars{color:#f5b324;gap:1px;font-size:16px}
.vb-page .rcb-review blockquote{margin:0;font-size:17px;line-height:1.6;color:var(--text)}
.vb-page .rcb-review blockquote::before,.vb-page .rcb-review blockquote::after{content:"\201C"}
.vb-page .rcb-review blockquote::after{content:"\201D"}
.vb-page .rcb-review figcaption{margin-top:auto;padding-top:14px;border-top:1px solid var(--line)}
.vb-page .rcb-review figcaption b{font-size:15.5px}
.vb-page .rcb-review small{color:var(--text-3);font-size:13px;opacity:1}
/* financing + claim */
.vb-page .vb-w.rcb-money > .vb-row{gap:22px;align-items:stretch}
.vb-page .vb-w.rcb-money .rc-fin{height:100%}
.vb-page .vb-col.rcb-claim{padding:clamp(28px,3.4vw,40px);border-radius:var(--r-lg);background:var(--slate);color:var(--on-dark);position:relative;overflow:hidden;isolation:isolate;box-shadow:var(--sh-2);gap:0}
.vb-page .vb-col.rcb-claim::after{content:"";position:absolute;inset:0;z-index:-1;background:repeating-linear-gradient(105deg,transparent 0 26px,rgba(255,255,255,.03) 26px 27px)}
.vb-page .vb-col.rcb-claim .rc-kicker{color:var(--copper-text)}
.vb-page .vb-col.rcb-claim .vb-w.rc-h3{margin:8px 0 18px}
.vb-page .vb-w.rcb-claim-steps ol{list-style:none;margin:0 0 26px;padding:0;display:grid;gap:16px;counter-reset:cs}
.vb-page .vb-w.rcb-claim-steps li{counter-increment:cs;position:relative;min-height:44px;padding:2px 0 0 58px;color:var(--on-dark-2);font-size:15.5px}
.vb-page .vb-w.rcb-claim-steps li::before{content:counter(cs);position:absolute;left:0;top:0;display:grid;place-items:center;width:44px;height:44px;border-radius:12px;background:rgba(255,255,255,.06);color:var(--copper-text);box-shadow:inset 0 0 0 1px var(--line-d);font:800 18px var(--display);font-stretch:78%}
.vb-page .vb-w.rcb-claim-steps b{color:#fff}
.vb-page .vb-col.rcb-claim .vb-w.rcb-btn{align-self:flex-start}
/* areas */
.vb-page .rcb-areas .vb-posts{display:flex;flex-wrap:wrap;gap:10px}
.vb-page .rcb-areas .vb-pc{position:relative;display:inline-flex;flex-direction:row;align-items:center;gap:7px;padding:10px 16px 10px 12px;border-radius:999px;background:var(--paper);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);transition:background .25s,color .25s,transform .25s var(--ease)}
.vb-page .rcb-areas .vb-pc::before{content:"";width:14px;height:14px;background:var(--copper);-webkit-mask:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2'%3E%3Cpath d='M12 21s7-6.2 7-12a7 7 0 0 0-14 0c0 5.8 7 12 7 12z'/%3E%3Ccircle cx='12' cy='9' r='2.5'/%3E%3C/svg%3E") center/contain no-repeat;mask:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2'%3E%3Cpath d='M12 21s7-6.2 7-12a7 7 0 0 0-14 0c0 5.8 7 12 7 12z'/%3E%3Ccircle cx='12' cy='9' r='2.5'/%3E%3C/svg%3E") center/contain no-repeat}
.vb-page .rcb-areas .vb-pc:hover{background:var(--slate);color:#fff;transform:translateY(-2px)}
.vb-page .rcb-areas .vb-pc-img,.vb-page .rcb-areas p{display:none}
.vb-page .rcb-areas h3{font:600 14.5px/1.2 var(--sans)}
.vb-page .rcb-areas h3 a::after{content:"";position:absolute;inset:0}
.vb-page .vb-w.rcb-areas-in > .vb-row{gap:56px}
/* FAQ */
.vb-page .vb-w.rcb-faq .vb-acc{display:grid;gap:10px;border:0}
.vb-page .vb-w.rcb-faq .vb-acc-i{border:0;border-radius:14px;background:var(--paper);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);overflow:hidden;margin:0}
.vb-page .vb-w.rcb-faq summary{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:22px 24px;cursor:pointer;list-style:none;font-weight:700;font-size:17.5px;color:var(--text)}
.vb-page .vb-w.rcb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.rcb-faq .vb-acc-x{display:inline-grid;place-items:center;flex:none;width:34px;height:34px;border-radius:50%;background:var(--stone);transition:transform .3s var(--ease),background .3s;position:relative}
.vb-page .vb-w.rcb-faq .vb-acc-x::before,.vb-page .vb-w.rcb-faq .vb-acc-x::after{content:"";position:absolute;left:11px;right:11px;top:50%;width:auto;height:2px;margin-top:-1px;background:currentColor;border:0;transform:none}
.vb-page .vb-w.rcb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.rcb-faq details[open] .vb-acc-x{transform:rotate(45deg);background:var(--copper);color:var(--copper-on)}
.vb-page .vb-w.rcb-faq .vb-acc-a{padding:0 24px 22px;color:var(--text-2)}
.vb-page .vb-w.rcb-faq-head{position:sticky;top:110px}
/* guides */
.vb-page .rcb-posts .vb-posts{gap:22px}
.vb-page .rcb-posts .vb-pc{position:relative;padding:0;border-radius:var(--r-lg);background:var(--paper);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);overflow:hidden;gap:8px;transition:transform .35s var(--ease),box-shadow .35s}
.vb-page .rcb-posts .vb-pc:hover{transform:translateY(-4px);box-shadow:var(--sh-2),inset 0 0 0 1px var(--line)}
.vb-page .rcb-posts .vb-pc-img{display:block;aspect-ratio:16/10;overflow:hidden;background:repeating-linear-gradient(0deg,#222c37 0 2px,transparent 2px 20px),repeating-linear-gradient(90deg,#26313d 0 30px,#2c3845 30px 31px,#26313d 31px 62px),var(--slate-2)}
.vb-page .rcb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .rcb-posts .vb-pc > :not(.vb-pc-img){padding:0 24px!important}
.vb-page .rcb-posts h3{margin-top:14px;font:800 22px/1.05 var(--display);font-stretch:82%;text-transform:uppercase}
.vb-page .rcb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-posts p{color:var(--text-2);font-size:15px;opacity:1;padding-bottom:24px!important}
/* stats inside the hero */
.vb-page .vb-w.rcb-stats > .vb-row{gap:0;margin-top:clamp(48px,6vw,80px);border-top:1px solid var(--line-d)}
.vb-page .vb-w.rcb-stats .vb-col{padding:30px 24px 36px}
.vb-page .vb-w.rcb-stats .vb-col + .vb-col{border-left:1px solid var(--line-d)}
.vb-page .vb-w.rcb-stats .vb-stat{flex-direction:column-reverse;gap:8px}
.vb-page .vb-w.rcb-stats .vb-stat-l{font-size:12.5px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--on-dark-3)}
.vb-page .vb-w.rcb-stats .vb-stat-n{font:800 clamp(40px,4.6vw,64px)/.9 var(--display);font-stretch:75%;color:#fff}
.vb-page .vb-w.rcb-stats .rcb-lic .vb-stat-n{font-size:clamp(24px,2.4vw,34px);padding-top:12px;color:var(--copper-text)}
/* estimate */
.vb-page .vb-s.rc-estimate{margin-top:0;padding:clamp(70px,8vw,120px) 24px}
.vb-page .rc-estimate .vb-row{align-items:center}
.vb-page .vb-w.rcb-checks ol{list-style:none;margin:24px 0 0;padding:0;display:grid;gap:12px}
.vb-page .vb-w.rcb-checks li{display:flex;gap:12px;align-items:flex-start;font-weight:600}
.vb-page .vb-w.rcb-checks li::before{content:"";flex:none;width:24px;height:24px;margin-top:1px;border-radius:50%;background:var(--copper) url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='white' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M20 6 9 17l-5-5'/%3E%3C/svg%3E") center/14px no-repeat}
.vb-page .vb-w.rcb-contact{margin-top:10px}
.vb-page .vb-col.rc-quote{gap:0}
.vb-page .vb-w.rcb-quote-t{font:800 22px/1.1 var(--display);font-stretch:85%;text-transform:uppercase}
.vb-page .vb-w.rcb-quote-m{margin:4px 0 18px;color:var(--text-3);font-size:13px}
.vb-page .vb-w.rcb-quote-foot{margin-top:16px;color:var(--text-3);font-size:13px}
@media (max-width:1100px){
  .vb-page .vb-w.rcb-stats .vb-col + .vb-col{border-left:0}
  .vb-page .vb-w.rcb-steps > .vb-row::before{display:none}
}
"""


def head(label, title, note=None, link=None, center=False, light=False):
    left = [heading(label, 'p', 'rc-kicker'), heading(title, 'h2', 'rc-h2' + (' rc-on-dark' if light else ''))]
    if center:
        items = left + ([text(f'<p>{note}</p>', 'rc-sec-note', align='center')] if note else [])
        return inner([col(items, align='center')], cls='rcb-head rcb-head-c')
    right = []
    if note:
        right.append(text(f'<p>{note}</p>', 'rc-sec-note'))
    if link:
        right.append(button(link[0], link[1], 'rcb-btn rcb-btn-link', align='right', **ARROW))
    return inner([col(left, w=2)] + ([col(right, w=1)] if right else []), cls='rcb-head', gap=60, valign='bottom')


def media():
    return ('<div class="rc-hero-media" aria-hidden="true"><img src="' + HOUSE + '" alt="" fetchpriority="high"></div>')


def build():
    S = [design('Stormline', FONTS, prefix_css(theme_css('stormline')), guarded_js(theme_js('stormline', 'ridgecap.js'), 'js/ridgecap.js'), "b.classList.add('rc');", ADAPT)]

    card = outer(SRC, 'rc-hero-card')
    S.append(section([col([
        raw(media()),
        inner([
            col([heading('Inspectors on call today', 'p', 'rc-eyebrow'),
                 heading('Built to take the storm.', 'h1', 'rc-display'),
                 text('<p>Roof replacement, repair and storm restoration across Central Texas — licensed, insured and backed by a lifetime workmanship warranty.</p>', 'rc-hero-lede'),
                 raw(outer(SRC, 'rc-instant')),
                 raw(outer(SRC, 'rc-proof'))], w=13 // 1 if False else 7),
            col([raw(card)], w=5, valign='bottom'),
        ], cls='rcb-hero-in', gap=64, valign='center'),
        inner([col([stat(n, l, cls='rcb-lic' if l == 'License' else None)]) for n, l in R.STATS], cls='rcb-stats', gap=0, stack='mobile'),
    ])], cls='rc-hero', pt=88, pb=0))

    S.append(section([col([
        head('What we do', 'One crew for the whole roof |— and everything it protects.', 'Every job is run by an in-house project manager and installed by our own crews. We never subcontract your roof.'),
        posts('hash-service', 'page', 8, 'oldest', 'cards', 3, cls='rcb-svcs', read_more='Learn more'),
    ])], pt=110, pb=110))

    S.append(section([col([
        head("What's under your shingles", 'A roof is a system, |not a surface.', 'Most leaks start in a layer you can\'t see. Tap through what we install — every layer, every time.'),
        raw(outer(SRC, 'rc-layers')),
    ])], cls='rc-layers-sec', pt=110, pb=110))

    S.append(section([col([
        head('Choose your material', 'Four roofs, honestly compared.', "Price is only half the decision. Here's how long each lasts, what wind it takes, and who it's right for."),
        raw(outer(SRC, 'rc-mats')),
    ])], pt=110, pb=110))

    ba = outer(SRC, 'rc-ba')
    ba = re.sub(r'<div class="rc-ba-after rc-ba-art rc-ba-art-after">.*?</svg>\s*</div>', f'<img class="rc-ba-after" src="{AFTER}" alt="After: new roof">', ba, flags=re.S)
    S.append(section([col([
        head('Recent work', 'Same house. |Different roof.', 'Drag the handle. Every project is photographed before, during and after — you get the full set.', light=True),
        inner([
            col([raw(ba)], w=3),
            col([posts('projects', 'post', 4, 'newest', 'list', 1, cls='rcb-projects'),
                 button('See every project', '/tag/projects/', 'rcb-btn rcb-btn-link', **ARROW)], w=2),
        ], gap=28, valign='stretch'),
    ])], cls='rc-work', pt=110, pb=110))

    S.append(section([col([
        head('How it works', 'From first call to final nail |in five steps.', center=True),
        inner([col([heading(n[-1], 'p', 'rc-step-n'), heading(t, 'h3', 'rcb-step-t'), text(f'<p>{p}</p>', 'rcb-step-p')], align='center') for n, t, p in R.STEPS], cls='rcb-steps', gap=20),
    ])], pt=110, pb=110))

    reviews = [quote(q, n, 'Verified customer · Nov 2026', cls='rcb-review') for q, n in R.REVIEWS]
    S.append(section([col([inner([
        col([raw(outer(SRC, 'rc-score'))], w=2),
        col(reviews[0::2], w=3, gap=18),
        col(reviews[1::2], w=3, gap=18),
    ], cls='rcb-reviews-in', gap=22)])], cls='rc-reviews-sec', pt=100, pb=100))

    S.append(section([col([inner([
        col([raw(outer(SRC, 'rc-fin'))]),
        col([heading('Storm damage?', 'p', 'rc-kicker'),
             heading('We handle the insurance claim with you.', 'h2', 'rc-h3'),
             text(R.CLAIM, 'rcb-claim-steps'),
             button('Book a storm inspection', '#estimate', 'rcb-btn', **ARROW)], cls='rcb-claim'),
    ], cls='rcb-money', gap=22, valign='stretch')])], pt=110, pb=0))

    S.append(section([col([inner([
        col([raw(outer(SRC, 'rc-areas-map'))]),
        col([heading('Service area', 'p', 'rc-kicker'),
             heading('Local crews, |all over Central Texas.', 'h2', 'rc-h2'),
             text('<p>Find your city for local permit rules, recent jobs nearby and the crew that covers you.</p>', 'rc-sec-note'),
             posts('hash-area', 'page', 24, 'title', 'minimal', 4, image=False, excerpt=False, cls='rcb-areas', margin='12 0 0 0')]),
    ], cls='rcb-areas-in', gap=56, valign='center')])], pt=110, pb=0))

    S.append(section([
        col([heading('Questions', 'p', 'rc-kicker'), heading('Straight answers.', 'h2', 'rc-h2'),
             text('<p>Still wondering about something? Call — a real person picks up.</p>', 'rc-sec-note'),
             button(R.PHONE, R.TEL, 'rcb-btn', style='outline', **PHONE)], w=2, cls='rcb-faq-head'),
        col([accordion(R.FAQS, cls='rcb-faq')], w=3),
    ], pt=110, pb=0, gap=56))

    S.append(section([col([
        head('Roofing guides', 'Know your roof.', link=('All guides', '/tag/guides/')),
        posts('guides', 'post', 3, 'newest', 'cards', 3, cls='rcb-posts'),
    ])], pt=110, pb=110))

    S.append(section([
        col([heading('Free · No obligation · 24-hour response', 'p', 'rc-kicker'),
             heading('Get your roof looked at |by tomorrow.', 'h2', 'rc-h2 rc-on-dark'),
             text('<p>A licensed inspector walks your roof, photographs every problem and gives you a written, line-item estimate — usually the next business day.</p>', 'rc-estimate-lede'),
             text('<ol><li>Drone and hands-on inspection with photo report</li><li>Fixed written price — no surprise change orders</li><li>We meet your insurance adjuster on site</li></ol>', 'rcb-checks'),
             raw(outer(SRC, 'rc-estimate-contact'), 'rcb-contact')], w=1),
        col([heading('Request your free estimate', 'p', 'rcb-quote-t'),
             heading('Takes under a minute', 'p', 'rcb-quote-m'),
             *form_block(R.PHONE, R.TEL, 'Tell us where you are and what\'s going on — a project manager calls you back within the hour.', 'rcb-btn'),
             heading('Licensed TX RC-48219 · Fully insured · Your details are never sold.', 'p', 'rcb-quote-foot')], w=1, cls='rc-quote'),
    ], cls='rc-estimate', pt=110, pb=110, gap=80, anchor='estimate'))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'stormline', 'builder', 'stormline-homepage.json'), build()))
