import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
import hvac as V

SRC = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'snapshots', 'tempra.html')).read()
FONTS = 'https://fonts.googleapis.com/css2?family=Host+Grotesk:wght@300..800&family=Geist+Mono:wght@300..600&display=swap'

ICON = lambda d: ("url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'%3E" + d + "%3C/svg%3E\")")
SNOW = ICON("%3Cpath d='M12 2v20M4.9 6l14.2 12M19.1 6 4.9 18M9 3.5l3 2.5 3-2.5M9 20.5l3-2.5 3 2.5'/%3E")
FLAME = ICON("%3Cpath d='M12 22c4 0 7-2.7 7-7 0-3-1.5-5.4-3.5-7.5-.3 2-1.3 3.3-2.7 3.8.4-3.6-1.3-6.8-4.3-9.3.2 3.4-1.6 5.6-3.2 7.6C3.9 11.3 5 13.6 5 15c0 4.3 3 7 7 7z'/%3E")
WIND = ICON("%3Cpath d='M3 8h11a3 3 0 1 0-3-3M3 12h16a3 3 0 1 1-3 3M3 16h7'/%3E")

ADAPT = FALLBACK_CSS + r"""
.vb-page{color:var(--ink);font-size:17px;line-height:1.6;font-family:var(--sans)}
.tp-content .vb-page :is(h1,h2,h3,h4){color:inherit}
main:has(.vb-page) > .tp-book{display:none}
main:has(.vb-page) .tp-article{padding:0}
main:has(.vb-page) .tp-article > header,main:has(.vb-page) .tp-article-img{display:none}
.vbx-design-sec{display:none!important}
.vb-page{counter-reset:tpn}
.vb-page .vb-w[class*="tp-"] .vb-h,.vb-page .vb-w[class*="tpb-"] .vb-h{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w[class*="tp-"] .vb-text,.vb-page .vb-w[class*="tpb-"] .vb-text{line-height:inherit}
.vb-page .vb-w[class*="tp-"] .vb-text p{margin:0}
.vb-page .vb-h em{font-style:normal;color:var(--ink-3)}
.vb-page .vb-w.tp-display .vb-h em,.vb-page .tp-book .vb-h em{color:var(--live);transition:color .4s}
.vb-page .tp-club-sec .vb-h em{color:var(--on-char-2)}
/* section index */
.vb-page .vb-w.tp-idx .vb-h{display:flex;align-items:center;gap:12px}
.vb-page .vb-w.tpb-num .vb-h::before{counter-increment:tpn;content:counter(tpn,decimal-leading-zero);display:inline-grid;place-items:center;min-width:30px;height:22px;padding:0 7px;border-radius:6px;background:var(--ink);color:var(--bg);font-size:10.5px}
.vb-page .tp-club-sec .vb-w.tpb-num .vb-h::before{background:var(--on-char);color:var(--char)}
.vb-page .vb-w.tpb-dot .vb-h::before{content:"\25CF";display:inline-grid;place-items:center;min-width:30px;height:22px;border-radius:6px;background:var(--live);color:#fff;font-size:10px;transition:background .4s}
.vb-page .tp-club-sec .vb-w.tp-idx{color:var(--on-char-2)}
.vb-page .vb-w.tpb-head{margin-bottom:36px}
.vb-page .vb-w.tpb-head .vb-w.tp-idx{margin-bottom:10px}
.vb-page .tp-club-sec .vb-w.tp-sec-note{color:var(--on-char-2)}
/* buttons */
.vb-page .vb-w.tpb-btn .vb-btn{height:50px;padding:0 22px;border:0;border-radius:14px;font:600 15.5px/1 var(--sans);letter-spacing:-.005em;transition:background .4s var(--ease),box-shadow .3s}
.vb-page .vb-w.tpb-btn .vb-btn:hover{transform:none;filter:none}
.vb-page .vb-w.tpb-btn .vb-btn-filled{background:var(--live);color:#fff;box-shadow:inset 0 1px 0 rgba(255,255,255,.28),0 1px 1px rgba(0,0,0,.15),0 10px 24px -12px var(--live)}
.vb-page .vb-w.tpb-btn .vb-btn-outline{background:transparent;color:var(--ink);box-shadow:inset 0 0 0 1px var(--line-2)}
.vb-page .vb-w.tpb-btn .vb-btn-outline:hover{background:var(--panel)}
.vb-page .vb-w.tpb-btn-lg .vb-btn{height:58px;padding:0 26px;font-size:16.5px;border-radius:16px}
.vb-page .vb-w.tpb-btn-link .vb-btn{height:auto;padding:0;background:none!important;box-shadow:none!important;color:var(--ink);font-weight:600}
.vb-page .vb-w.tpb-btn-link .vb-btn:hover{color:var(--live)}
/* hero */
.vb-page .vb-w.tp-display{margin:4px 0}
.vb-page .vb-w.tp-lede{margin-top:4px}
.vb-page .vb-w.tpb-btn-lg{margin-top:14px}
.vb-page .tp-hero-sec .tp-specs{margin-top:20px}
.vb-page .vb-w.tpb-figures > .vb-row{gap:0;margin-top:20px;border-top:1px solid var(--ink)}
.vb-page .vb-w.tpb-figures .vb-col{padding:16px 20px 18px 0}
.vb-page .vb-w.tpb-figures .vb-col + .vb-col{padding-left:22px;border-left:1px solid var(--line-2)}
.vb-page .vb-w.tpb-figures .vb-stat{flex-direction:column-reverse;gap:8px}
.vb-page .vb-w.tpb-figures .vb-stat-l{font:400 10.5px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-3)}
.vb-page .vb-w.tpb-figures .vb-stat-n{font:400 clamp(36px,3.6vw,52px)/1 var(--sans);letter-spacing:-.045em;color:var(--ink)}
.vb-page .vb-w.tpb-figures .tpb-lic .vb-stat-n{font:400 clamp(18px,1.7vw,24px)/1 var(--mono);letter-spacing:.02em;padding-top:12px}
/* services: modules */
.vb-page .vb-w.tpb-seg{align-self:flex-end}
.vb-page .rcb-svcs .vb-posts,.vb-page .tpb-svcs .vb-posts{gap:1px;overflow:hidden;border-radius:28px;background:var(--line-2);box-shadow:0 0 0 1px var(--line-2);counter-reset:svc}
.vb-page .tpb-svcs .vb-pc{counter-increment:svc;position:relative;display:flex;flex-direction:column;gap:10px;min-height:236px;padding:24px 26px 26px!important;background:var(--panel);border-radius:0;transition:background .25s}
.vb-page .tpb-svcs .vb-pc > *{padding:0!important}
.vb-page .tpb-svcs .vb-pc:hover{background:var(--face)}
.vb-page .tpb-svcs .vb-pc.is-hidden{display:none}
.vb-page .tpb-svcs .vb-pc:last-child:nth-child(3n+1){grid-column:span 3}
.vb-page .tpb-svcs .vb-pc:last-child:nth-child(3n+2){grid-column:span 2}
.vb-page .tpb-svcs .vb-pc::before{content:"S\2014" counter(svc,decimal-leading-zero);font:400 10.5px var(--mono);letter-spacing:.08em;color:var(--ink-3);margin-bottom:auto}
.vb-page .tpb-svcs .vb-pc::after{content:"";position:absolute;top:20px;right:24px;width:40px;height:40px;border-radius:50%;background:var(--face);box-shadow:inset 0 1px 0 #fff,0 0 0 1px var(--line),0 4px 10px -6px rgba(0,0,0,.3)}
.vb-page .tpb-svcs .vb-pc-img{position:absolute;top:31px;right:35px;width:18px;height:18px;z-index:1;background:var(--ink);-webkit-mask:var(--ic) center/contain no-repeat;mask:var(--ic) center/contain no-repeat;--ic:SNOW}
.vb-page .tpb-svcs .vb-pc-img img{display:none}
.vb-page .tpb-svcs .vb-pc[data-tags~="heating"]:not([data-tags~="cooling"]) .vb-pc-img{--ic:FLAME}
.vb-page .tpb-svcs .vb-pc[data-tags~="air-quality"] .vb-pc-img{--ic:WIND}
.vb-page .tpb-svcs .vb-pc:hover .vb-pc-img{background:var(--live)}
.vb-page .tpb-svcs h3{margin-top:36px;font:500 24px/1.1 var(--sans);letter-spacing:-.03em}
.vb-page .tpb-svcs h3 a::after{content:"";position:absolute;inset:0;z-index:2}
.vb-page .tpb-svcs p{max-width:30em;padding-right:30px!important;font-size:14.5px;line-height:1.5;color:var(--ink-2);opacity:1}
.vb-page .tpb-svcs .vb-pc-more{position:absolute;right:24px;bottom:22px;font-size:0;color:var(--ink-3)!important}
.vb-page .tpb-svcs .vb-pc-more::after{content:"\2192";font-size:18px;display:inline-block;transform:rotate(-45deg);transition:transform .3s var(--ease),color .2s}
.vb-page .tpb-svcs .vb-pc:hover .vb-pc-more{color:var(--live)!important}
.vb-page .tpb-svcs .vb-pc:hover .vb-pc-more::after{transform:rotate(0)}
.vb-page .tpb-svcs .vb-pc-meta,.vb-page .tpb-posts .vb-pc-meta,.vb-page .tpb-areas .vb-pc-meta{display:none}
/* plans */
.vb-page .vb-w.tpb-plans > .vb-row{gap:16px;align-items:stretch}
.vb-page .tpb-plan .vb-price{height:100%;gap:0;padding:28px 28px 26px;border:0;border-radius:28px;background:var(--char-2);box-shadow:inset 0 0 0 1px var(--line-c);color:var(--on-char)}
.vb-page .tpb-plan .vb-price h3{order:-2;font:500 20px var(--sans);letter-spacing:-.02em}
.vb-page .tpb-plan .vb-badge{position:static;order:-1;align-self:flex-start;margin:8px 0 0;padding:0;background:none;color:var(--on-char-2);font:400 10.5px var(--mono);letter-spacing:.08em;text-transform:uppercase;display:inline-flex;align-items:center;gap:8px}
.vb-page .tpb-plan .vb-price-feat .vb-badge::before{content:"";width:8px;height:8px;border-radius:50%;background:var(--live);box-shadow:0 0 10px var(--live)}
.vb-page .tpb-plan .vb-price-amt{display:flex;align-items:baseline;margin:30px 0 0}
.vb-page .tpb-plan .vb-price-amt b{font:300 76px/.9 var(--sans);letter-spacing:-.06em}
.vb-page .tpb-plan .vb-price-amt span{margin-left:6px;font:400 13px var(--mono);color:var(--on-char-2)}
.vb-page .tpb-plan .vb-price > p,.vb-page .tpb-plan .vb-price-note{margin:12px 0 0;font-size:15px;color:var(--on-char-2)}
.vb-page .tpb-plan .vb-list{flex:1;list-style:none;margin:26px 0 28px;padding:0;border-top:1px solid var(--line-c)}
.vb-page .tpb-plan .vb-list li{display:flex;align-items:center;gap:12px;padding:11px 0;border-bottom:1px solid var(--line-c);font-size:15px}
.vb-page .tpb-plan .vb-li-ic{flex:none;width:7px;height:7px;border-radius:50%;background:var(--ok);box-shadow:0 0 6px var(--ok);font-size:0}
.vb-page .tpb-plan .vb-li-ic{display:none!important}
.vb-page .tpb-plan .vb-list li::before{content:"";position:static;flex:none;width:7px;height:7px;border-radius:50%;background:var(--ok);box-shadow:0 0 6px var(--ok)}
.vb-page .tpb-plan .vb-btn{height:50px;border:0;border-radius:14px;color:var(--on-char);background:transparent;box-shadow:inset 0 0 0 1px rgba(236,235,230,.2);font:600 15.5px var(--sans)}
.vb-page .tpb-plan .vb-price-feat{background:linear-gradient(165deg,#f8f7f4,#ebe9e4 70%);color:var(--ink);box-shadow:var(--sh-unit);transform:translateY(-10px)}
.vb-page .tpb-plan .vb-price-feat .vb-badge,.vb-page .tpb-plan .vb-price-feat .vb-price-amt span,.vb-page .tpb-plan .vb-price-feat > p{color:var(--ink-2)}
.vb-page .tpb-plan .vb-price-feat .vb-list,.vb-page .tpb-plan .vb-price-feat .vb-list li{border-color:var(--line)}
.vb-page .tpb-plan .vb-price-feat .vb-btn{background:var(--live);color:#fff;box-shadow:inset 0 1px 0 rgba(255,255,255,.28),0 10px 24px -12px var(--live)}
/* reviews: masonry */
.vb-page .vb-w.tpb-reviews > .vb-row{gap:16px}
.vb-page .vb-w.tpb-reviews .vb-col{gap:16px}
.vb-page .tpb-review .vb-quote{padding:24px 26px 22px;border-radius:22px;background:var(--panel);box-shadow:inset 0 1px 0 #fff,0 1px 2px rgba(0,0,0,.08)}
.vb-page .tpb-review .vb-stars{display:flex;align-items:center;gap:2px;color:var(--warn);font-size:14px}
.vb-page .tpb-review .vb-stars::after{content:"VERIFIED";margin-left:auto;font:400 10px var(--mono);letter-spacing:.08em;color:var(--ok)}
.vb-page .tpb-review blockquote{margin:16px 0 0;font-size:18px;line-height:1.5;letter-spacing:-.01em}
.vb-page .tpb-review figcaption{margin-top:20px;padding-top:14px;border-top:1px solid var(--line)}
.vb-page .tpb-review figcaption span{flex-direction:row!important;justify-content:space-between;width:100%;align-items:baseline}
.vb-page .tpb-review figcaption b{font-weight:600;font-size:14.5px}
.vb-page .tpb-review small{font:400 10px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-3);opacity:1}
/* areas */
.vb-page .tpb-areas .vb-posts{grid-template-columns:repeat(4,minmax(0,1fr));column-gap:28px;row-gap:0;border-bottom:1px solid var(--line-2)}
.vb-page .tpb-areas .vb-pc{position:relative;display:flex;flex-direction:row;align-items:center;gap:14px;padding:20px 0!important;border-top:1px solid var(--line-2);background:none;border-radius:0}
.vb-page .tpb-areas .vb-pc::before{content:"";flex:none;width:8px;height:8px;border-radius:50%;background:var(--ok);box-shadow:0 0 0 3px color-mix(in srgb,var(--ok) 18%,transparent),0 0 10px var(--ok)}
.vb-page .tpb-areas .vb-pc::after{content:"\2192";margin-left:auto;color:var(--ink-3)}
.vb-page .tpb-areas .vb-pc-img,.vb-page .tpb-areas p{display:none}
.vb-page .tpb-areas h3{font:500 17px var(--sans);letter-spacing:-.015em}
.vb-page .tpb-areas h3 a::after{content:"";position:absolute;inset:0}
/* FAQ */
.vb-page .vb-w.tpb-faq{max-width:920px}
.vb-page .vb-w.tpb-faq .vb-acc{border:0;border-bottom:1px solid var(--line-2)}
.vb-page .vb-w.tpb-faq .vb-acc-i{border:0;border-top:1px solid var(--line-2);border-radius:0;background:none;margin:0}
.vb-page .vb-w.tpb-faq summary{display:flex;align-items:center;justify-content:space-between;gap:20px;padding:22px 0;list-style:none;cursor:pointer;font:500 21px var(--sans);letter-spacing:-.025em;color:var(--ink)}
.vb-page .vb-w.tpb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.tpb-faq .vb-acc-x{position:relative;flex:none;width:34px;height:34px;border-radius:50%;background:var(--panel);box-shadow:inset 0 1px 0 #fff,0 1px 2px rgba(0,0,0,.14);transition:background .3s;transform:none!important}
.vb-page .vb-w.tpb-faq .vb-acc-x::before,.vb-page .vb-w.tpb-faq .vb-acc-x::after{content:"";position:absolute;left:11px;right:11px;top:50%;width:auto;height:1.5px;margin-top:-.75px;background:var(--ink);border:0;transform:none;transition:transform .3s var(--ease)}
.vb-page .vb-w.tpb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.tpb-faq details[open] .vb-acc-x{background:var(--live)}
.vb-page .vb-w.tpb-faq details[open] .vb-acc-x::before,.vb-page .vb-w.tpb-faq details[open] .vb-acc-x::after{background:#fff}
.vb-page .vb-w.tpb-faq details[open] .vb-acc-x::after{transform:rotate(0)}
.vb-page .vb-w.tpb-faq .vb-acc-a{padding:0 60px 24px 0;color:var(--ink-2);font-size:16.5px}
/* tips */
.vb-page .tpb-posts .vb-posts{gap:20px}
.vb-page .tpb-posts .vb-pc{position:relative;padding:0 0 24px;gap:0;overflow:hidden;border-radius:24px;background:var(--panel);box-shadow:inset 0 1px 0 #fff,0 1px 2px rgba(0,0,0,.08);transition:transform .3s var(--ease),box-shadow .3s}
.vb-page .tpb-posts .vb-pc:hover{transform:translateY(-3px);box-shadow:inset 0 1px 0 #fff,0 20px 40px -24px rgba(48,40,28,.45)}
.vb-page .tpb-posts .vb-pc-img{display:block;aspect-ratio:16/10;overflow:hidden;background:radial-gradient(circle at 50% 50%,#fff 0 22px,#e3e0d9 31px,transparent 32px),radial-gradient(circle,rgba(21,21,21,.18) 1.2px,transparent 1.6px) center/10px 10px,var(--well)}
.vb-page .tpb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .tpb-posts .vb-pc > :not(.vb-pc-img){padding:0 22px!important}
.vb-page .tpb-posts .vb-pc-tag{margin-top:18px;font:400 10.5px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-3)}
.vb-page .tpb-posts .vb-pc-tag + h3{margin-top:8px}
.vb-page .tpb-posts h3{margin-top:18px;font:500 21px/1.15 var(--sans);letter-spacing:-.025em}
.vb-page .tpb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .tpb-posts p{margin-top:8px;font-size:14.5px;color:var(--ink-2);opacity:1}
/* book */
.vb-page .vb-s.tp-book{padding:120px 24px}
.vb-page .vb-w.tpb-steps ol{list-style:none;margin:0;padding:0;max-width:500px;border-top:1px solid var(--line-2);counter-reset:tpb}
.vb-page .vb-w.tpb-steps li{counter-increment:tpb;position:relative;padding:14px 0 14px 40px;border-bottom:1px solid var(--line-2);font-size:16.5px}
.vb-page .vb-w.tpb-steps li::before{content:"0" counter(tpb);position:absolute;left:0;top:18px;font:400 11px var(--mono);color:var(--ink-3)}
.vb-page .vb-w.tpb-steps li b{font-weight:500}
.vb-page .vb-col.tp-book-card{gap:0}
.vb-page .vb-w.tpb-card-head{display:flex;justify-content:space-between;align-items:center;padding:0 2px 18px;margin-bottom:20px;border-bottom:1px solid var(--line)}
.vb-page .vb-w.tpb-card-t{font:500 24px var(--sans);letter-spacing:-.03em}
.vb-page .vb-w.tpb-card-foot{margin-top:18px;padding-top:14px;border-top:1px solid var(--line);font:400 9.5px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-3);text-align:center}
@media (max-width:1040px){
  .vb-page .tpb-svcs .vb-posts{grid-template-columns:repeat(2,minmax(0,1fr))}
  .vb-page .tpb-areas .vb-posts{grid-template-columns:repeat(2,minmax(0,1fr))}
  .vb-page .vb-w.tpb-figures .vb-col + .vb-col{padding-left:0;border-left:0}
  .vb-page .tpb-plan .vb-price-feat{transform:none}
}
@media (max-width:640px){
  .vb-page .tpb-svcs .vb-pc:last-child{grid-column:auto!important}
  .vb-page .tpb-svcs .vb-posts,.vb-page .tpb-areas .vb-posts{grid-template-columns:minmax(0,1fr)!important}
  .vb-page .tpb-svcs .vb-posts,.vb-page .tpb-areas .vb-posts{grid-template-columns:minmax(0,1fr)}
}
""".replace('SNOW', SNOW).replace('FLAME', FLAME).replace('WIND', WIND)


def head(title, note=None, extra=None):
    left = [heading('label', 'p', 'tp-idx tpb-num'), heading(title, 'h2', 'tp-h2')]
    right = []
    if note:
        right.append(text(f'<p>{note}</p>', 'tp-sec-note'))
    if extra:
        right.append(extra)
    return inner([col(left, w=2)] + ([col(right, w=1, valign='bottom')] if right else []), cls='tpb-head', gap=24, valign='bottom')


def H(label, title, note=None, extra=None):
    h = head(title, note, extra)
    h['cols'][0]['items'][0]['s']['text'] = label
    return h


SEG = ('<div class="tp-seg" role="tablist" aria-label="Filter services" data-tp-filter><button type="button" class="on" data-f="all">All</button>'
       '<button type="button" data-f="cooling">Cooling</button><button type="button" data-f="heating">Heating</button><button type="button" data-f="air-quality">Air</button></div>')


def build():
    S = [design('Tempra', FONTS, prefix_css(theme_css('tempra')), guarded_js(theme_js('tempra', 'tempra.js'), 'js/tempra.js'),
                "b.classList.add('tp');if(!b.dataset.tpMode)b.dataset.tpMode='cool';" + V.FILTER_JS, ADAPT)]

    S.append(section([
        col([raw(outer(SRC, 'tp-status')),
             heading('Perfect comfort, on |call.', 'h1', 'tp-display'),
             text('<p>Air conditioning, heating and indoor air quality across the Phoenix Valley — same-day service, upfront pricing and technicians who show up on time.</p>', 'tp-lede'),
             button('Book service', '#book', 'tpb-btn tpb-btn-lg', V.PHONE, V.TEL, **ARROW),
             raw(outer(SRC, 'tp-specs'))], w=13 if False else 6),
        col([raw(outer(SRC, 'tp-unit-wrap'))], w=5),
    ], cls='tp-hero-sec', pt=30, pb=0, gap=64, valign='center'))
    S.append(section([col([inner([col([stat(n, l, cls='tpb-lic' if l == 'Licence' else None)]) for n, l in
                                  [('31', 'Years in the Valley'), ('4.9', 'Average rating'), ('3,420', 'Reviews'), ('ROC 318442', 'Licence')]],
                                 cls='tpb-figures', gap=0, stack='mobile')])], pt=20, pb=0))

    S.append(section([col([H('Diagnose', "What's going on |at home?", "Pick what you're noticing. We'll tell you the usual causes — and whether it can wait."),
                           raw(outer(SRC, 'tp-console'))])], pt=120, pb=120))

    S.append(section([col([H('Services', 'Everything that keeps |your home comfortable.', extra=raw(SEG, 'tpb-seg')),
                           posts('hash-service', 'page', 9, 'oldest', 'cards', 3, cls='tpb-svcs', read_more='Details')])],
                     pt=0, pb=120, anchor='services'))

    plans = []
    for name, price, for_, items, off, best in V.PLANS:
        plans.append(col([pricing(name, f'${price}', '/mo', items, f'Join {name}', '#book', featured=best,
                                  badge='Most chosen' if best else f'Plan {"ABC"[V.PLANS.index((name, price, for_, items, off, best))]}',
                                  note=for_, cls='tpb-plan')]))
    S.append(section([col([H('Comfort Club', 'Never pay for a breakdown |you could have prevented.', 'Two precision tune-ups a year, priority scheduling and member pricing on every repair. Cancel any time.'),
                           inner(plans, cls='tpb-plans', gap=16, valign='stretch')])], cls='tp-club-sec', pt=120, pb=120))

    S.append(section([
        col([heading('Energy savings', 'p', 'tp-idx tpb-num'), heading('What would a new system |save you?', 'h2', 'tp-h2'),
             text('<p>Efficiency is measured in SEER2. Slide to compare your current system with a modern one.</p>', 'tp-sec-note')], w=4),
        col([raw(outer(SRC, 'tp-meter'))], w=6),
    ], pt=120, pb=120, gap=64, anchor='savings'))

    reviews = [quote(q, n, 'Nov 2026', cls='tpb-review') for q, n in V.REVIEWS]
    S.append(section([col([H('Reviews', '4.9 stars from |3,420 neighbors.'),
                           inner([col(reviews[i::3]) for i in range(3)], cls='tpb-reviews', gap=16)])], cls='tp-reviews-sec', pt=120, pb=120))

    S.append(section([col([H('Service area', 'Trucks stocked |and nearby.', 'Our vans carry the parts for most repairs, so the first visit is usually the only visit.'),
                           posts('hash-area', 'page', 24, 'title', 'minimal', 4, image=False, excerpt=False, cls='tpb-areas')])], pt=120, pb=0))

    S.append(section([col([H('Questions', 'Good |to know.'), accordion(V.FAQS, cls='tpb-faq')])], pt=120, pb=0))

    S.append(section([col([H('Comfort tips', 'From our |technicians.', extra=button('All tips', '/tag/tips/', 'tpb-btn tpb-btn-link', align='right', **ARROW)),
                           posts('tips', 'post', 3, 'newest', 'cards', 3, cls='tpb-posts', show_tags=True)])], pt=120, pb=120))

    steps = '<ol>' + ''.join(f'<li><b>{t}</b> — {s}</li>' for t, s in V.STEPS) + '</ol>'
    S.append(section([
        col([heading('Book service', 'p', 'tp-idx tpb-dot'),
             heading('Comfortable again |by tonight.', 'h2', 'tp-h2'),
             raw(outer(SRC, 'tp-book-lede')),
             text(steps, 'tpb-steps'),
             raw(outer(SRC, 'tp-callcard'))], w=1),
        col([heading('Request service', 'p', 'tpb-card-t'),
             heading('Replies in minutes', 'p', 'tp-mono tpb-card-m'),
             *form_block(V.PHONE, V.TEL, 'Call and we\'ll book you into the next available window — usually today.', 'tpb-btn'),
             heading('Licensed ROC 318442 · Background-checked technicians', 'p', 'tpb-card-foot')], w=1, cls='tp-book-card'),
    ], cls='tp-book', pt=120, pb=120, gap=72, anchor='book'))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'tempra', 'builder', 'tempra-homepage.json'), build()))
