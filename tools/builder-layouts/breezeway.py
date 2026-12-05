import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
import hvac as V

SRC = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'snapshots', 'breezeway.html')).read()
FONTS = ('https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wdth,wght@12..96,75..100,200..800'
         '&family=Manrope:wght@200..800&display=swap')

ICON = lambda d: ("url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'%3E" + d + "%3C/svg%3E\")")
SNOW = ICON("%3Cpath d='M12 2v20M4.9 6l14.2 12M19.1 6 4.9 18M9 3.5l3 2.5 3-2.5M9 20.5l3-2.5 3 2.5'/%3E")
FLAME = ICON("%3Cpath d='M12 22c4 0 7-2.7 7-7 0-3-1.5-5.4-3.5-7.5-.3 2-1.3 3.3-2.7 3.8.4-3.6-1.3-6.8-4.3-9.3.2 3.4-1.6 5.6-3.2 7.6C3.9 11.3 5 13.6 5 15c0 4.3 3 7 7 7z'/%3E")
WIND = ICON("%3Cpath d='M3 8h11a3 3 0 1 0-3-3M3 12h16a3 3 0 1 1-3 3M3 16h7'/%3E")
PIN = ICON("%3Cpath d='M12 21s7-6.2 7-12a7 7 0 0 0-14 0c0 5.8 7 12 7 12z'/%3E%3Ccircle cx='12' cy='9' r='2.5'/%3E")
CHECK = ICON("%3Cpath d='M20 6 9 17l-5-5'/%3E")

ADAPT = FALLBACK_CSS + r"""
.vb-page{color:var(--ink);font-size:16.5px;line-height:1.6;font-family:var(--sans)}
.tp-content .vb-page :is(h1,h2,h3,h4){color:inherit}
main:has(.vb-page) > .tp-book{display:none}
main:has(.vb-page) .tp-article{padding:0}
main:has(.vb-page) .tp-article > header,main:has(.vb-page) .tp-article-img{display:none}
.vbx-design-sec{display:none!important}
.vb-page .vb-w[class*="tp-"] .vb-h,.vb-page .vb-w[class*="tpb-"] .vb-h{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w[class*="tp-"] .vb-text,.vb-page .vb-w[class*="tpb-"] .vb-text{line-height:inherit}
.vb-page .vb-w[class*="tp-"] .vb-text p{margin:0}
.vb-page .vb-h em{font-style:normal;background:linear-gradient(100deg,color-mix(in srgb,var(--mode) 90%,#000) 0%,var(--mode) 45%,var(--mode-2) 100%);-webkit-background-clip:text;background-clip:text;color:transparent;padding-right:.04em}
.vb-page .vb-w.tp-kicker{align-self:flex-start}
.vb-page .vb-w.tp-kicker .vb-h{display:inline-flex;align-items:center;gap:8px}
.vb-page .vb-w.tp-kicker .vb-h::before{content:"";width:6px;height:6px;border-radius:50%;background:currentColor}
.vb-page .vb-w.tpb-head{margin-bottom:28px}
.vb-page .vb-w.tpb-head-c .vb-col{align-items:center;text-align:center}
.vb-page .vb-w.tpb-head-c .vb-w.tp-kicker{align-self:center}
.vb-page .vb-w.tpb-head-c .vb-w.tp-h2{max-width:20ch}
.vb-page .vb-w.tpb-head-c .vb-w.tp-sec-note{max-width:54ch}
.vb-page .vb-w.tp-sec-note{margin-top:4px}
/* buttons */
.vb-page .vb-w.tpb-btn .vb-btn{height:48px;padding:0 22px;border:0;border-radius:999px;font:700 15.5px/1 var(--sans);transition:transform .25s var(--ease),box-shadow .25s}
.vb-page .vb-w.tpb-btn .vb-btn:hover{transform:translateY(-2px);filter:none}
.vb-page .vb-w.tpb-btn .vb-btn-filled{color:#fff;background:linear-gradient(180deg,color-mix(in srgb,var(--mode) 72%,#fff) 0%,var(--mode) 55%,color-mix(in srgb,var(--mode) 86%,#000) 100%);box-shadow:inset 0 1px 0 rgba(255,255,255,.45),inset 0 -1px 0 rgba(0,0,0,.12),0 0 0 1px color-mix(in srgb,var(--mode) 70%,#000),0 14px 30px -12px color-mix(in srgb,var(--mode) 80%,transparent)}
.vb-page .vb-w.tpb-btn .vb-btn-outline{color:var(--ink);background:rgba(255,255,255,.62);backdrop-filter:blur(12px);box-shadow:inset 0 0 0 1px rgba(255,255,255,.95),0 0 0 1px rgba(10,26,43,.08),0 10px 24px -16px rgba(10,26,43,.35)}
.vb-page .vb-w.tpb-btn-lg .vb-btn{height:58px;padding:0 28px;font-size:16.5px}
.vb-page .vb-w.tpb-btn-link .vb-btn{height:auto;padding:0;background:none!important;box-shadow:none!important;color:var(--primary)}
/* hero */
.vb-page .vb-s.tp-hero{padding:clamp(48px,6vw,88px) 24px 0}
.vb-page .tp-hero .vb-in,.vb-page .tp-hero .vb-in > .vb-row,.vb-page .tp-hero .vb-in > .vb-row > .vb-col,.vb-page .tp-hero .vb-w:has(> .tp-hero-glow){position:static}
.vb-page .tp-hero .vb-w:has(> .tp-hero-glow){height:0}
.vb-page .tp-hero .tpb-hero-in{position:relative;z-index:1}
.vb-page .vb-w.tp-display{margin-top:2px}
.vb-page .vb-w.tp-lede{margin-top:6px}
.vb-page .vb-w.tpb-btn-lg{margin-top:16px}
.vb-page .vb-w.tpb-figures{position:relative;z-index:1}
.vb-page .vb-w.tpb-figures > .vb-row{gap:0;margin-top:clamp(40px,5vw,70px);padding:8px;border-radius:var(--r-lg) var(--r-lg) 0 0;background:rgba(255,255,255,.7);backdrop-filter:blur(16px) saturate(1.4);box-shadow:inset 0 0 0 1px rgba(255,255,255,.95),0 -20px 50px -30px rgba(10,26,43,.25)}
.vb-page .vb-w.tpb-figures .vb-col{padding:22px 24px}
.vb-page .vb-w.tpb-figures .vb-col + .vb-col{border-left:1px solid var(--line)}
.vb-page .vb-w.tpb-figures .vb-stat{flex-direction:column-reverse;gap:6px}
.vb-page .vb-w.tpb-figures .vb-stat-l{font-size:13px;font-weight:600;color:var(--ink-3)}
.vb-page .vb-w.tpb-figures .vb-stat-n{font:700 clamp(34px,3.6vw,50px)/1 var(--display);font-stretch:85%;letter-spacing:-.04em;color:var(--ink)}
.vb-page .vb-w.tpb-figures .tpb-lic .vb-stat-n{background:linear-gradient(90deg,var(--cool),#52a8ff);-webkit-background-clip:text;background-clip:text;color:transparent}
/* services */
.vb-page .vb-w.tpb-seg{align-self:flex-end}
.vb-page .tpb-svcs .vb-posts{gap:16px}
.vb-page .tpb-svcs .vb-pc{--t:var(--cool);position:relative;isolation:isolate;overflow:hidden;display:flex;flex-direction:column;gap:10px;padding:28px!important;border-radius:var(--r-lg);background:var(--card);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);transition:transform .3s var(--ease),box-shadow .3s}
.vb-page .tpb-svcs .vb-pc > *{padding:0!important}
.vb-page .tpb-svcs .vb-pc[data-tags~="heating"]:not([data-tags~="cooling"]){--t:var(--warm)}
.vb-page .tpb-svcs .vb-pc[data-tags~="air-quality"]{--t:var(--leaf)}
.vb-page .tpb-svcs .vb-pc::after{content:"";position:absolute;right:-40px;top:-40px;width:160px;height:160px;border-radius:50%;z-index:-1;background:radial-gradient(closest-side,color-mix(in srgb,var(--t) 18%,transparent),transparent);transition:transform .6s var(--ease)}
.vb-page .tpb-svcs .vb-pc:hover{transform:translateY(-4px);box-shadow:var(--sh-3),inset 0 0 0 1px var(--line)}
.vb-page .tpb-svcs .vb-pc:hover::after{transform:scale(1.6)}
.vb-page .tpb-svcs .vb-pc.is-hidden{display:none}
.vb-page .tpb-svcs .vb-pc-img{display:grid;place-items:center;width:54px;height:54px;margin-bottom:8px;border-radius:16px;background:color-mix(in srgb,var(--t) 12%,#fff);aspect-ratio:auto}
.vb-page .tpb-svcs .vb-pc-img img{display:none}
.vb-page .tpb-svcs .vb-pc-img::before{content:"";width:24px;height:24px;background:var(--t);-webkit-mask:var(--ic,SNOW) center/contain no-repeat;mask:var(--ic,SNOW) center/contain no-repeat}
.vb-page .tpb-svcs .vb-pc[data-tags~="heating"]:not([data-tags~="cooling"]) .vb-pc-img{--ic:FLAME}
.vb-page .tpb-svcs .vb-pc[data-tags~="air-quality"] .vb-pc-img{--ic:WIND}
.vb-page .tpb-svcs h3{font:700 25px/1.05 var(--display);font-stretch:88%;letter-spacing:-.03em}
.vb-page .tpb-svcs h3 a::after{content:"";position:absolute;inset:0;z-index:2}
.vb-page .tpb-svcs p{color:var(--ink-2);font-size:15.5px;opacity:1}
.vb-page .tpb-svcs .vb-pc-more{margin-top:auto;padding-top:10px!important;font-weight:800;font-size:14.5px;color:var(--primary)!important}
.vb-page .tpb-svcs .vb-pc-meta,.vb-page .tpb-areas .vb-pc-meta{display:none}
.vb-page .tpb-posts .vb-pc-img{order:-2}
.vb-page .tpb-posts .vb-pc-tag{order:-1;margin-top:14px;font-size:12px;font-weight:800;color:var(--primary);text-transform:none;letter-spacing:0}
.vb-page .tpb-posts .vb-pc-meta{font-size:12.5px;color:var(--ink-3)}
/* plans */
.vb-page .tp-club-sec .vb-w.tp-kicker{color:#cfe3ff;background:rgba(255,255,255,.08)}
.vb-page .vb-w.tpb-plans > .vb-row{gap:18px;align-items:stretch}
.vb-page .tpb-plan .vb-price{position:relative;height:100%;gap:0;padding:32px;border:0;border-radius:var(--r-lg);background:rgba(255,255,255,.05);box-shadow:inset 0 0 0 1px var(--line-d);backdrop-filter:blur(10px);color:#fff}
.vb-page .tpb-plan .vb-badge{position:absolute;top:-13px;left:32px;padding:6px 12px;border-radius:999px;background:linear-gradient(90deg,var(--cool),var(--warm));color:#fff;font-size:12px;font-weight:800;letter-spacing:.04em}
.vb-page .tpb-plan .vb-price h3{margin:0;font:800 15px var(--sans);letter-spacing:.12em;text-transform:uppercase;color:#a8bad0}
.vb-page .tpb-plan .vb-price-amt{margin:12px 0 4px;display:flex;align-items:baseline}
.vb-page .tpb-plan .vb-price-amt b{font:700 68px/1 var(--display);font-stretch:85%;letter-spacing:-.05em}
.vb-page .tpb-plan .vb-price-amt span{margin-left:4px;font:600 16px var(--sans);color:#a8bad0}
.vb-page .tpb-plan .vb-price > p,.vb-page .tpb-plan .vb-price-note{margin:0 0 22px;color:#a8bad0;font-size:15px}
.vb-page .tpb-plan .vb-list{flex:1;list-style:none;margin:0 0 28px;padding:0;display:grid;gap:12px;align-content:start}
.vb-page .tpb-plan .vb-list li{display:flex;align-items:center;gap:10px;font-weight:600;font-size:15px}
.vb-page .tpb-plan .vb-li-ic{flex:none;width:22px;height:22px;padding:4px;border-radius:50%;background:color-mix(in srgb,var(--ok) 25%,transparent);color:#5fe39a;display:grid;place-items:center;font-size:14px}
.vb-page .tpb-plan .vb-btn{margin-top:auto;height:48px;border:0;border-radius:999px;background:rgba(255,255,255,.08);color:#fff;box-shadow:inset 0 0 0 1px var(--line-d);font:700 15.5px var(--sans)}
.vb-page .tpb-plan .vb-price-feat{background:#fff;color:var(--ink);box-shadow:0 40px 80px -30px rgba(0,0,0,.6);transform:translateY(-12px)}
.vb-page .tpb-plan .vb-price-feat h3{color:var(--primary)}
.vb-page .tpb-plan .vb-price-feat .vb-price-amt span,.vb-page .tpb-plan .vb-price-feat > p,.vb-page .tpb-plan .vb-price-feat .vb-price-note{color:var(--ink-3)}
.vb-page .tpb-plan .vb-price-feat .vb-li-ic{background:color-mix(in srgb,var(--ok) 14%,#fff);color:var(--ok)}
.vb-page .tpb-plan .vb-price-feat .vb-btn{color:#fff;background:linear-gradient(180deg,color-mix(in srgb,var(--primary) 88%,#fff),var(--primary));box-shadow:inset 0 1px 0 rgba(255,255,255,.3),0 10px 24px -10px color-mix(in srgb,var(--primary) 85%,transparent)}
/* reviews */
.vb-page .vb-w.tpb-reviews > .vb-row,.vb-page .vb-w.tpb-reviews .vb-col{gap:18px}
.vb-page .tpb-review .vb-quote{padding:26px;border-radius:var(--r-lg);background:var(--card);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line)}
.vb-page .tpb-review .vb-stars{display:flex;align-items:center;gap:2px;color:#f6b21b}
.vb-page .tpb-review .vb-stars::after{content:"Verified";margin-left:auto;font-size:12px;font-weight:800;color:var(--ok);background:color-mix(in srgb,var(--ok) 12%,transparent);padding:4px 9px;border-radius:999px}
.vb-page .tpb-review blockquote{margin:16px 0 20px;font-size:17px;line-height:1.6;color:var(--ink)}
.vb-page .tpb-review figcaption b{font-size:15px}
.vb-page .tpb-review small{color:var(--ink-3);font-size:13px;opacity:1}
.vb-page .tpb-review figcaption::before{content:"";flex:none;width:42px;height:42px;border-radius:50%;background:linear-gradient(135deg,var(--cool-2),var(--cool))}
.vb-page .tpb-reviews .vb-col:nth-child(2) .tpb-review figcaption::before{background:linear-gradient(135deg,var(--warm-2),var(--warm))}
/* areas */
.vb-page .tpb-areas .vb-posts{grid-template-columns:repeat(2,1fr);gap:10px}
.vb-page .tpb-areas .vb-pc{position:relative;display:flex;flex-direction:row;align-items:center;gap:12px;padding:16px 18px!important;border-radius:16px;background:var(--card);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);transition:transform .25s var(--ease),box-shadow .25s}
.vb-page .tpb-areas .vb-pc::before{content:"";flex:none;width:34px;height:34px;border-radius:10px;background:color-mix(in srgb,var(--primary) 10%,transparent)}
.vb-page .tpb-areas .vb-pc h3::before{content:"";position:absolute;left:27px;top:50%;width:16px;height:16px;margin-top:-8px;background:var(--primary);-webkit-mask:PIN center/contain no-repeat;mask:PIN center/contain no-repeat}
.vb-page .tpb-areas .vb-pc::after{content:"\203A";margin-left:auto;font-size:20px;color:var(--ink-4)}
.vb-page .tpb-areas .vb-pc:hover{transform:translateY(-2px);box-shadow:var(--sh-2),inset 0 0 0 1px var(--line)}
.vb-page .tpb-areas .vb-pc-img,.vb-page .tpb-areas p{display:none}
.vb-page .tpb-areas h3{font:700 15.5px var(--sans)}
.vb-page .tpb-areas h3 a::after{content:"";position:absolute;inset:0}
/* FAQ */
.vb-page .vb-w.tpb-faq{width:min(860px,100%);margin-inline:auto}
.vb-page .vb-w.tpb-faq .vb-acc{display:grid;gap:10px;border:0}
.vb-page .vb-w.tpb-faq .vb-acc-i{border:0;border-radius:18px;background:var(--card);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);margin:0}
.vb-page .vb-w.tpb-faq summary{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:22px 24px;cursor:pointer;list-style:none;font-weight:700;font-size:17.5px;color:var(--ink)}
.vb-page .vb-w.tpb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.tpb-faq .vb-acc-x{position:relative;flex:none;width:34px;height:34px;border-radius:50%;background:var(--bg-2);transition:transform .3s var(--ease),background .3s,color .3s}
.vb-page .vb-w.tpb-faq .vb-acc-x::before,.vb-page .vb-w.tpb-faq .vb-acc-x::after{content:"";position:absolute;left:11px;right:11px;top:50%;width:auto;height:2px;margin-top:-1px;background:currentColor;border:0;transform:none}
.vb-page .vb-w.tpb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.tpb-faq details[open] .vb-acc-x{transform:rotate(45deg);background:var(--primary);color:#fff}
.vb-page .vb-w.tpb-faq .vb-acc-a{padding:0 24px 22px;color:var(--ink-2)}
/* tips */
.vb-page .tpb-posts .vb-posts{gap:20px}
.vb-page .tpb-posts .vb-pc{position:relative;padding:0 0 24px;gap:8px;overflow:hidden;border-radius:var(--r-lg);background:var(--card);box-shadow:var(--sh-1),inset 0 0 0 1px var(--line);transition:transform .35s var(--ease),box-shadow .35s}
.vb-page .tpb-posts .vb-pc:hover{transform:translateY(-4px);box-shadow:var(--sh-2)}
.vb-page .tpb-posts .vb-pc-img{display:block;aspect-ratio:16/10;overflow:hidden;background:linear-gradient(135deg,var(--cool-2),var(--cool) 50%,var(--warm-2) 90%)}
.vb-page .tpb-posts .vb-pc:nth-child(2) .vb-pc-img{background:linear-gradient(135deg,var(--warm-2),var(--warm))}
.vb-page .tpb-posts .vb-pc:nth-child(3) .vb-pc-img{background:linear-gradient(135deg,#7fe0b0,var(--leaf))}
.vb-page .tpb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .tpb-posts .vb-pc > :not(.vb-pc-img){padding:0 24px!important}
.vb-page .tpb-posts h3{margin-top:14px;font:700 23px/1.12 var(--display);font-stretch:90%;letter-spacing:-.03em}
.vb-page .tpb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .tpb-posts p{color:var(--ink-2);font-size:15px;opacity:1}
/* book */
.vb-page .vb-s.tp-book{margin-top:0;padding:clamp(70px,8vw,120px) 24px}
.vb-page .tp-book .vb-w.tp-kicker{color:#cfe3ff;background:rgba(255,255,255,.08)}
.vb-page .tp-book .vb-w.tp-h2{color:#fff}
.vb-page .vb-col.tp-book-card{gap:0}
.vb-page .vb-w.tpb-card-foot{margin-top:16px;font-size:13px;color:var(--ink-3)}
@media (max-width:1040px){
  .vb-page .tpb-svcs .vb-posts{grid-template-columns:repeat(2,minmax(0,1fr))}
  .vb-page .vb-w.tpb-figures .vb-col + .vb-col{border-left:0}
  .vb-page .tpb-plan .vb-price-feat{transform:none}
}
@media (max-width:640px){
  .vb-page .tpb-svcs .vb-pc:last-child{grid-column:auto!important}
  .vb-page .tpb-svcs .vb-posts,.vb-page .tpb-areas .vb-posts{grid-template-columns:minmax(0,1fr)!important}
  .vb-page .tpb-svcs .vb-posts,.vb-page .tpb-areas .vb-posts{grid-template-columns:minmax(0,1fr)}
}
""".replace('SNOW', SNOW).replace('FLAME', FLAME).replace('WIND', WIND).replace('PIN', PIN)


def head(label, title, note=None, center=False, extra=None, light=False):
    k = heading(label, 'p', 'tp-kicker')
    h = heading(title, 'h2', 'tp-h2')
    if center:
        items = [k, h] + ([text(f'<p>{note}</p>', 'tp-sec-note' + (' tp-on-dark-2' if light else ''), align='center')] if note else [])
        return inner([col(items, align='center')], cls='tpb-head tpb-head-c')
    right = []
    if note:
        right.append(text(f'<p>{note}</p>', 'tp-sec-note'))
    if extra:
        right.append(extra)
    return inner([col([k, h], w=2)] + ([col(right, w=1, valign='bottom')] if right else []), cls='tpb-head', gap=48, valign='bottom')


SEG = ('<div class="tp-seg" role="tablist" aria-label="Filter services" data-tp-filter><button type="button" class="on" data-f="all">All</button>'
       '<button type="button" data-f="cooling">Cooling</button><button type="button" data-f="heating">Heating</button><button type="button" data-f="air-quality">Air quality</button></div>')


def build():
    S = [design('Breezeway', FONTS, prefix_css(theme_css('breezeway')), guarded_js(theme_js('breezeway', 'tempra.js'), 'js/tempra.js'),
                "b.classList.add('tp');if(!b.dataset.tpMode)b.dataset.tpMode='cool';" + V.FILTER_JS, ADAPT)]

    S.append(section([col([
        raw(outer(SRC, 'tp-hero-glow')),
        inner([
            col([raw(outer(SRC, 'tp-pill')),
                 heading('Perfect comfort, |on call.', 'h1', 'tp-display'),
                 text('<p>Air conditioning, heating and indoor air quality across the Phoenix Valley — same-day service, upfront pricing and technicians who show up on time.</p>', 'tp-lede'),
                 button('Book service', '#book', 'tpb-btn tpb-btn-lg', V.PHONE, V.TEL, **ARROW),
                 raw(outer(SRC, 'tp-promises'))], w=11),
            col([raw(outer(SRC, 'tp-dial-wrap'))], w=9),
        ], cls='tpb-hero-in', gap=64, valign='center'),
        inner([col([stat(n, l, cls='tpb-lic' if 'Licensed' in l else None)]) for n, l in
               [('31', 'Years keeping homes comfortable'), ('4.9', 'Average rating'), ('3,420', 'Reviews from neighbors'), ('ROC 318442', 'Licensed & insured')]],
              cls='tpb-figures', gap=0, stack='mobile'),
    ])], cls='tp-hero', pt=72, pb=0))

    S.append(section([col([
        head('Quick diagnosis', "What's going on at home?", "Pick what you're noticing. We'll tell you the usual causes — and whether it can wait.", center=True),
        raw(outer(SRC, 'tp-diag-tray')),
        raw(outer(SRC, 'tp-diag-panels')),
    ])], cls='tp-diag', pt=110, pb=0))

    S.append(section([col([
        head('Services', 'Everything that keeps your home comfortable.', extra=raw(SEG, 'tpb-seg')),
        posts('hash-service', 'page', 9, 'oldest', 'cards', 3, cls='tpb-svcs', read_more='Details'),
    ])], pt=110, pb=110, anchor='services'))

    plans = [col([pricing(n, f'${p}', '/mo', items, f'Join {n}', '#book', featured=best, badge='Most chosen' if best else None, note=f_, cls='tpb-plan')])
             for n, p, f_, items, off, best in V.PLANS]
    S.append(section([col([
        head('Comfort Club', 'Never pay for a breakdown you could have prevented.', 'Two precision tune-ups a year, priority scheduling and member pricing on every repair. Cancel any time.', center=True, light=True),
        inner(plans, cls='tpb-plans', gap=18, valign='stretch'),
    ])], cls='tp-club-sec', pt=110, pb=110))

    S.append(section([col([raw(outer(SRC, 'tp-save'))])], pt=40, pb=0))

    reviews = [quote(q, n, 'November 2026', cls='tpb-review') for q, n in V.REVIEWS]
    S.append(section([col([
        head('Reviews', '4.9 stars from 3,420 neighbors.', center=True),
        inner([col(reviews[i::3]) for i in range(3)], cls='tpb-reviews', gap=18),
    ])], pt=110, pb=0))

    S.append(section([col([raw(outer(SRC, 'tp-why'))])], pt=40, pb=0))

    S.append(section([
        col([heading('Service area', 'p', 'tp-kicker'), heading('Trucks stocked and nearby.', 'h2', 'tp-h2'),
             text('<p>Our vans carry the parts for most repairs, so the first visit is usually the only visit.</p>', 'tp-sec-note')], w=17 if False else 4),
        col([posts('hash-area', 'page', 24, 'title', 'minimal', 2, image=False, excerpt=False, cls='tpb-areas')], w=5),
    ], pt=110, pb=0, gap=48))

    S.append(section([col([head('Questions', 'Good to know.', center=True), accordion(V.FAQS, cls='tpb-faq')])], pt=110, pb=0))

    S.append(section([col([
        head('Comfort tips', 'From our technicians.', extra=button('All tips', '/tag/tips/', 'tpb-btn tpb-btn-link', align='right', **ARROW)),
        posts('tips', 'post', 3, 'newest', 'cards', 3, cls='tpb-posts', show_tags=True, show_meta=True),
    ])], pt=110, pb=110))

    S.append(section([
        col([heading('Book service', 'p', 'tp-kicker'),
             heading('Comfortable again |by tonight.', 'h2', 'tp-h2'),
             raw(outer(SRC, 'tp-book-lede')),
             raw(outer(SRC, 'tp-book-steps')),
             raw(outer(SRC, 'tp-callcard'))], w=1),
        col([raw(outer(SRC, 'tp-book-head')),
             *form_block(V.PHONE, V.TEL, "Call and we'll book you into the next available window — usually today.", 'tpb-btn'),
             heading('Licensed ROC 318442 · Background-checked technicians', 'p', 'tpb-card-foot')], w=1, cls='tp-book-card'),
    ], cls='tp-book', pt=110, pb=110, gap=72, anchor='book'))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'breezeway', 'builder', 'breezeway-homepage.json'), build()))
