import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
import roofing as R

SRC = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'snapshots', 'ridgecap.html')).read()
FONTS = ('https://fonts.googleapis.com/css2?family=Newsreader:ital,opsz,wght@0,6..72,200..800;1,6..72,200..800'
         '&family=Familjen+Grotesk:wght@400..700&family=JetBrains+Mono:wght@400..700&display=swap')

ADAPT = FALLBACK_CSS + r"""
/* the theme's article styles sit around a builder page: reset what leaks in */
.vb-page{color:var(--ink);font-size:17px;line-height:1.6;font-family:var(--sans)}
.rc-content .vb-page :is(h1,h2,h3,h4){color:inherit}
.vb-page .vb-s.rc-estimate{padding:120px 24px}
.vb-page .rc-fin{counter-increment:rcn}
.vb-page .vb-w.rcb-star .vb-h::before{content:"\2726";color:var(--mark-n);font-weight:600;padding-right:12px;margin-right:12px;border-right:1px solid var(--line-n)}
.vb-page .vb-w.rc-score-n{margin-top:18px}
.vb-page .rcb-posts .vb-pc,.vb-page .rcb-svcs .vb-pc,.vb-page .rcb-projects .vb-pc,.vb-page .rcb-areas .vb-pc{background:none;border-radius:0;box-shadow:none}
.vb-page .rcb-posts .vb-pc{padding:0;border:0;overflow:visible}
.vb-page .rcb-posts .vb-pc > :not(.vb-pc-img){padding:0}
.vb-page .rcb-projects h3 a{color:var(--on-night)}
/* hide the theme's own page chrome around a builder page */
main:has(.vb-page) > .rc-estimate{display:none}
main:has(.vb-page) .rc-article{padding:0}
main:has(.vb-page) .rc-article > header, main:has(.vb-page) .rc-article-img{display:none}
.vbx-design-sec{display:none!important}
.vb-page{counter-reset:rcn}
/* builder headings and text take the type of the theme class on their wrapper */
.vb-page .vb-w[class*="rc-"] .vb-h, .vb-page .vb-w[class*="rcb-"] .vb-h{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w[class*="rc-"] .vb-text, .vb-page .vb-w[class*="rcb-"] .vb-text{line-height:inherit}
.vb-page .vb-w[class*="rc-"] .vb-text p{margin:0}
.vb-page .vb-h em{font-style:italic;font-weight:300;color:var(--mark)}
.vb-page .rc-work .vb-h em,.vb-page .rc-estimate .vb-h em,.vb-page .rc-claim .vb-h em{color:var(--mark-n)}
.vb-page .rc-blueprint .vb-h em{color:var(--bp-mark)}
/* kickers: mono, numbered by section */
.vb-page .vb-w.rc-k .vb-h{display:flex;align-items:center}
.vb-page .vb-w.rcb-num .vb-h::before{counter-increment:rcn;content:counter(rcn,decimal-leading-zero);color:var(--mark);font-weight:600;padding-right:12px;margin-right:12px;border-right:1px solid var(--rule-2)}
.vb-page .rc-work .vb-w.rcb-num .vb-h::before,.vb-page .rc-estimate .vb-w.rcb-num .vb-h::before,.vb-page .rc-claim .vb-w.rcb-num .vb-h::before{color:var(--mark-n);border-color:var(--line-n)}
.vb-page .rc-blueprint .vb-w.rcb-num .vb-h::before{color:var(--bp-mark);border-color:currentColor}
.vb-page .vb-w.rcb-live .vb-h::before{content:"";width:8px;height:8px;margin-right:12px;border-radius:50%;background:#2f8a4c;box-shadow:0 0 0 4px rgba(47,138,76,.18)}
/* section heads */
.vb-page .vb-w.rcb-head{margin-bottom:40px;padding-top:18px;border-top:1px solid var(--ink)}
.vb-page .vb-w.rcb-head .vb-w.rc-k{margin-bottom:24px}
.vb-page .vb-w.rcb-head-light{border-top-color:currentColor}
.vb-page .vb-w.rcb-head-light .rc-k,.vb-page .vb-w.rcb-head-light .rc-sec-note{opacity:.75;color:inherit}
/* buttons */
.vb-page .vb-w.rcb-btn .vb-btn{height:50px;padding:0 22px;border:1px solid var(--ink);border-radius:0;background:transparent;color:var(--ink);font:600 15.5px/1 var(--sans);transition:background .25s,color .25s,border-color .25s}
.vb-page .vb-w.rcb-btn .vb-btn:hover{transform:none;filter:none;background:var(--ink);color:var(--paper)}
.vb-page .vb-w.rcb-btn .vb-btn-filled{background:var(--mark);border-color:var(--mark);color:#fff}
.vb-page .vb-w.rcb-btn .vb-btn-filled:hover{background:var(--ink);border-color:var(--ink)}
.vb-page .vb-w.rcb-btn-light .vb-btn-outline{border-color:rgba(236,230,218,.4);color:var(--on-night)}
.vb-page .vb-w.rcb-btn-link .vb-btn{height:auto;padding:0 0 3px;border:0;border-bottom:1px solid currentColor;background:none!important;color:inherit}
.vb-page .vb-w.rcb-btn-link .vb-btn:hover{color:var(--mark)}
/* hero */
.vb-page .vb-s.rcb-hero{overflow:hidden}
.vb-page .vb-s.rcb-hero::before{content:"";position:absolute;top:0;bottom:0;left:50%;width:min(1280px,calc(100% - 48px));transform:translateX(-50%);pointer-events:none;border-inline:1px solid var(--rule);background:linear-gradient(to right,var(--rule) 1px,transparent 1px) 0 0/calc(100% / 6) 100%;-webkit-mask:linear-gradient(#000 40%,transparent);mask:linear-gradient(#000 40%,transparent);opacity:.7}
.vb-page .vb-w.rc-display{margin:4px 0 4px}
.vb-page .rcb-hero .rc-instant{margin-top:12px}
.vb-page .rcb-hero .rc-proof{margin-top:8px}
/* title block */
.vb-page .vb-w.rcb-tb > .vb-row{gap:0;margin:5px;border:1px solid var(--ink);outline:1px solid var(--ink);outline-offset:4px;background:var(--sheet)}
.vb-page .vb-w.rcb-tb .vb-col{padding:14px 22px 16px}
.vb-page .vb-w.rcb-tb .vb-col + .vb-col{border-left:1px solid var(--ink)}
.vb-page .vb-w.rcb-tb .vb-stat{flex-direction:column-reverse;gap:6px}
.vb-page .vb-w.rcb-tb .vb-stat-l{font:500 10.5px var(--mono);letter-spacing:.14em;text-transform:uppercase;color:var(--ink-3)}
.vb-page .vb-w.rcb-tb .vb-stat-n{font:300 clamp(34px,3.2vw,46px)/1 var(--serif);letter-spacing:-.02em;color:var(--ink)}
.vb-page .vb-w.rcb-tb .rcb-lic .vb-stat-n{font:600 clamp(18px,1.7vw,24px)/1 var(--mono);letter-spacing:.02em;color:var(--mark);padding-top:10px}
/* posts: services index */
.vb-page .rcb-svcs .vb-posts{grid-template-columns:repeat(2,minmax(0,1fr));column-gap:56px;row-gap:0;border-bottom:1px solid var(--ink);counter-reset:svc}
.vb-page .rcb-svcs .vb-pc{counter-increment:svc;position:relative;display:grid;grid-template-columns:44px minmax(0,1fr) 96px;grid-template-areas:"n t i" "n p i";column-gap:22px;row-gap:8px;align-items:center;padding:26px 0;border-top:1px solid var(--rule-2)}
.vb-page .rcb-svcs .vb-pc:nth-child(-n+2){border-top-color:transparent}
.vb-page .rcb-svcs .vb-pc::before{content:counter(svc,decimal-leading-zero);grid-area:n;align-self:start;padding-top:9px;font:500 11px var(--mono);letter-spacing:.12em;color:var(--mark)}
.vb-page .rcb-svcs .vb-pc-img{grid-area:i;display:block;width:96px;aspect-ratio:4/3;overflow:hidden;border:1px solid var(--rule-2);background:repeating-linear-gradient(45deg,transparent 0 5px,var(--rule) 5px 6px)}
.vb-page .rcb-svcs .vb-pc-img img{width:100%;height:100%;object-fit:cover;filter:grayscale(1) contrast(1.05);transition:filter .5s}
.vb-page .rcb-svcs .vb-pc:hover .vb-pc-img img{filter:none}
.vb-page .rcb-svcs h3{grid-area:t;align-self:end;font:400 30px/1.05 var(--serif);letter-spacing:-.02em}
.vb-page .rcb-svcs h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-svcs .vb-pc:hover h3 a{color:var(--mark)}
.vb-page .rcb-svcs p{grid-area:p;align-self:start;font-size:15px;line-height:1.5;color:var(--ink-2);opacity:1}
.vb-page .rcb-svcs .vb-pc-meta,.vb-page .rcb-posts .vb-pc-meta,.vb-page .rcb-projects .vb-pc-meta,.vb-page .rcb-areas .vb-pc-meta{display:none}
/* posts: projects on the night sheet */
.vb-page .rcb-projects .vb-posts{grid-template-columns:1fr;gap:0;border-top:1px solid var(--on-night);counter-reset:prj}
.vb-page .rcb-projects .vb-pc{counter-increment:prj;position:relative;display:grid;grid-template-columns:52px minmax(0,1fr) 88px;grid-template-areas:"n t i" "n p i";gap:6px 18px;align-items:center;padding:20px 0;border-bottom:1px solid var(--line-n)}
.vb-page .rcb-projects .vb-pc::before{content:"P-" counter(prj,decimal-leading-zero);grid-area:n;align-self:start;padding-top:6px;font:500 10.5px var(--mono);letter-spacing:.12em;color:var(--mark-n)}
.vb-page .rcb-projects h3{grid-area:t;align-self:end;font:400 21px/1.2 var(--serif)}
.vb-page .rcb-projects h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-projects p{grid-area:p;align-self:start;font-size:13.5px;color:var(--on-night-2);opacity:1}
.vb-page .rcb-projects .vb-pc-img{grid-area:i;display:block;width:88px;aspect-ratio:4/3;overflow:hidden;background:var(--night-2)}
.vb-page .rcb-projects .vb-pc-img img{width:100%;height:100%;object-fit:cover;filter:grayscale(1)}
/* posts: guides */
.vb-page .rcb-posts .vb-posts{gap:40px 32px}
.vb-page .rcb-posts .vb-pc{position:relative;gap:0}
.vb-page .rcb-posts .vb-pc-img{display:block;aspect-ratio:4/3;overflow:hidden;border:1px solid var(--ink);background:repeating-linear-gradient(45deg,transparent 0 7px,var(--rule) 7px 8px),var(--sheet)}
.vb-page .rcb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .rcb-posts h3{margin-top:18px;font:400 26px/1.12 var(--serif);letter-spacing:-.015em}
.vb-page .rcb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-posts .vb-pc:hover h3 a{color:var(--mark)}
.vb-page .rcb-posts p{margin-top:10px;font-size:15px;color:var(--ink-2);opacity:1}
/* posts: city index */
.vb-page .rcb-areas .vb-posts{grid-template-columns:repeat(4,minmax(0,1fr));column-gap:32px;row-gap:0;border-bottom:1px solid var(--ink);counter-reset:area}
.vb-page .rcb-areas .vb-pc{counter-increment:area;position:relative;display:grid;grid-template-columns:32px minmax(0,1fr) 18px;align-items:center;gap:8px;padding:20px 0;border-top:1px solid var(--rule-2)}
.vb-page .rcb-areas .vb-pc::before{content:counter(area);font:500 10.5px var(--mono);color:var(--mark)}
.vb-page .rcb-areas .vb-pc::after{content:"→";color:var(--ink-3)}
.vb-page .rcb-areas .vb-pc-img,.vb-page .rcb-areas p{display:none}
.vb-page .rcb-areas h3{font:400 20px/1.25 var(--serif);letter-spacing:-.01em}
.vb-page .rcb-areas h3 a::after{content:"";position:absolute;inset:0}
.vb-page .rcb-areas .vb-pc:hover h3 a{color:var(--mark)}
/* steps on a measuring tape */
.vb-page .vb-w.rcb-steps > .vb-row{position:relative;gap:0}
.vb-page .vb-w.rcb-steps > .vb-row::before{content:"";position:absolute;left:0;right:0;top:0;height:14px;border-top:2px solid var(--ink);background:repeating-linear-gradient(90deg,var(--ink) 0 1px,transparent 1px 12px) top/100% 7px no-repeat,repeating-linear-gradient(90deg,var(--ink) 0 1px,transparent 1px 60px) top/100% 12px no-repeat}
.vb-page .vb-w.rcb-steps .vb-col{position:relative;padding:46px 28px 0 0;gap:12px}
.vb-page .vb-w.rcb-steps .vb-col::before{content:"";position:absolute;left:0;top:0;width:2px;height:30px;background:var(--ink)}
.vb-page .vb-w.rcb-step-n{font:600 12px var(--mono);letter-spacing:.1em;color:var(--mark)}
.vb-page .vb-w.rcb-step-t{font:400 25px/1.1 var(--serif);letter-spacing:-.015em}
.vb-page .vb-w.rcb-step-p{font-size:15px;color:var(--ink-2)}
/* reviews */
.vb-page .vb-w.rcb-score{margin-bottom:56px;padding-bottom:40px;border-bottom:1px solid var(--ink)}
.vb-page .vb-w.rcb-score-meta{font:400 26px/1.25 var(--serif);letter-spacing:-.01em;color:var(--ink-2)}
.vb-page .vb-w.rcb-score-meta b{color:var(--ink);font-weight:500}
.vb-page .vb-w.rcb-reviews .vb-col{gap:56px}
.vb-page .vb-w.rcb-reviews .vb-col + .vb-col{padding-left:32px;border-left:1px solid var(--rule-2)}
.vb-page .rcb-review .vb-stars{display:none}
.vb-page .rcb-review blockquote{font:italic 300 21px/1.45 var(--serif);letter-spacing:-.005em;margin:0}
.vb-page .rcb-review blockquote::before{content:"\201C";display:block;height:40px;font-style:normal;font-size:72px;line-height:1;color:var(--mark)}
.vb-page .rcb-review figcaption{margin-top:22px;padding-top:14px;border-top:1px solid var(--rule)}
.vb-page .rcb-review figcaption b{font-weight:600;font-size:15px}
.vb-page .rcb-review small{font:500 10px var(--mono);letter-spacing:.12em;text-transform:uppercase;color:var(--ink-3);opacity:1}
/* financing + claim */
.vb-page .vb-w.rcb-money > .vb-row{gap:0;align-items:stretch}
.vb-page .vb-col.rc-claim{gap:0}
.vb-page .vb-col.rc-claim .rc-h3{margin-top:32px}
.vb-page .vb-w.rc-claim-steps ol,.vb-page .vb-w.rc-checks ol{list-style:none;margin:0;padding:0}
.vb-page .vb-w.rc-claim-steps li,.vb-page .vb-w.rc-checks li{counter-increment:rcc}
.vb-page .vb-w.rc-claim-steps,.vb-page .vb-w.rc-checks{counter-reset:rcc}
.vb-page .vb-w.rc-claim-steps li::before{content:"0" counter(rcc)}
.vb-page .vb-w.rc-checks li::before{content:"0" counter(rcc)}
.vb-page .vb-col.rc-claim .rcb-btn{margin-top:2px}
/* FAQ */
.vb-page .vb-w.rcb-faq .vb-acc{border-top:1px solid var(--ink);border-bottom:1px solid var(--ink);counter-reset:faq}
.vb-page .vb-w.rcb-faq .vb-acc-i{counter-increment:faq;border:0;border-radius:0;background:none;box-shadow:none;margin:0;padding:0}
.vb-page .vb-w.rcb-faq .vb-acc-i + .vb-acc-i{border-top:1px solid var(--rule-2)}
.vb-page .vb-w.rcb-faq summary{display:grid;grid-template-columns:44px minmax(0,1fr) 22px;gap:10px;align-items:baseline;padding:24px 0;font:400 23px/1.25 var(--serif);letter-spacing:-.01em;color:var(--ink);background:none;cursor:pointer;list-style:none}
.vb-page .vb-w.rcb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.rcb-faq summary::before{content:"Q" counter(faq);font:500 10.5px var(--mono);letter-spacing:.12em;color:var(--mark)}
.vb-page .vb-w.rcb-faq summary:hover{color:var(--mark)}
.vb-page .vb-w.rcb-faq .vb-acc-x{position:relative;width:16px;height:16px;align-self:center;border:0;background:none;transform:none!important}
.vb-page .vb-w.rcb-faq .vb-acc-x::before,.vb-page .vb-w.rcb-faq .vb-acc-x::after{content:"";position:absolute;left:0;right:0;top:50%;width:auto;height:1.5px;margin-top:-.75px;background:var(--ink);border:0;transform:none;transition:transform .3s var(--ease)}
.vb-page .vb-w.rcb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.rcb-faq details[open] .vb-acc-x::after{transform:rotate(0)}
.vb-page .vb-w.rcb-faq .vb-acc-a{padding:0 32px 26px 54px;color:var(--ink-2);font-size:16.5px}
/* estimate */
.vb-page .vb-s.rc-estimate .vb-col.rc-quote{gap:0}
.vb-page .vb-w.rcb-quote-t{font:400 30px/1.05 var(--serif);letter-spacing:-.02em}
.vb-page .vb-w.rcb-quote-m{margin:6px 0 22px;padding-bottom:18px;border-bottom:1px dashed var(--rule-2);font-size:10px;color:var(--ink-3)}
.vb-page .vb-w.rc-bigphone{margin-top:6px}
.vb-page .vb-w.rc-bigphone a{color:inherit;text-decoration:none}
.vb-page .vb-w.rcb-mono-s{margin-top:34px;font:500 10.5px var(--mono);letter-spacing:.14em;text-transform:uppercase;color:var(--on-night-2)}
@media (max-width:1020px){
  .vb-page .rcb-svcs .vb-posts{grid-template-columns:minmax(0,1fr)}
  .vb-page .rcb-svcs .vb-pc:nth-child(2){border-top-color:var(--rule-2)}
  .vb-page .rcb-areas .vb-posts{grid-template-columns:repeat(2,minmax(0,1fr))}
  .vb-page .vb-w.rcb-reviews .vb-col + .vb-col{padding-left:0;border-left:0}
  .vb-page .vb-w.rcb-tb .vb-col + .vb-col{border-left:0;border-top:1px solid var(--ink)}
  .vb-page .vb-w.rcb-steps > .vb-row::before{display:none}
  .vb-page .vb-w.rcb-steps .vb-col{padding-top:22px;border-top:2px solid var(--ink)}
  .vb-page .vb-w.rcb-steps .vb-col::before{display:none}
  .vb-page .vb-col.rc-claim{border-left:1px solid var(--night)}
}
@media (max-width:640px){
  .vb-page .rcb-areas .vb-posts,.vb-page .rcb-posts .vb-posts{grid-template-columns:minmax(0,1fr)}
  .vb-page .rcb-svcs .vb-pc{grid-template-columns:30px minmax(0,1fr) 72px;column-gap:14px}
  .vb-page .rcb-svcs .vb-pc-img{width:72px}
  .vb-page .rcb-svcs h3{font-size:24px}
}
"""


def head(n_label, title, note=None, light=False, link=None):
    left = [heading(n_label, 'p', 'rc-k rcb-num'), heading(title, 'h2', 'rc-h2')]
    right = []
    if note:
        right.append(text(f'<p>{note}</p>', 'rc-sec-note'))
    if link:
        right.append(button(link[0], link[1], 'rcb-btn rcb-btn-link', align='right', **ARROW))
    cols = [col(left, w=2)] + ([col(right, w=1)] if right else [])
    return inner(cols, cls='rcb-head' + (' rcb-head-light' if light else ''), gap=24, valign='bottom')


def build():
    S = []
    S.append(design('Ridgecap', FONTS, prefix_css(theme_css('ridgecap')), guarded_js(theme_js('ridgecap', 'ridgecap.js'), 'js/ridgecap.js'), "b.classList.add('rc');", ADAPT))

    # hero
    S.append(section([
        col([
            heading('Inspectors on call today', 'p', 'rc-k rcb-live'),
            heading('Built to take |the storm.', 'h1', 'rc-display'),
            text('<p>Roof replacement, repair and storm restoration across Central Texas — licensed, insured and backed by a lifetime workmanship warranty.</p>', 'rc-hero-lede'),
            raw(outer(SRC, 'rc-instant')),
            raw(outer(SRC, 'rc-proof')),
        ]),
        col([raw(outer(SRC, 'rc-hero-plate'))]),
    ], cls='rcb-hero', pt=44, pb=0, gap=64, valign='center'))
    S.append(section([col([inner([col([stat(n, l, cls='rcb-lic' if l == 'License' else None)]) for n, l in R.STATS], cls='rcb-tb', gap=0, stack='mobile')])], pt=44, pb=0))

    # services
    S.append(section([col([
        head('What we do', 'One crew for the whole roof, |and everything under it.', 'Every job is run by an in-house project manager and installed by our own crews. We never subcontract your roof.'),
        posts('hash-service', 'page', 8, 'oldest', 'list', 2, cls='rcb-svcs'),
    ])], pt=120, pb=120))

    # roof layers on a blueprint
    S.append(section([col([
        head("What's under your shingles", 'A roof is a system, |not a surface.', 'Most leaks start in a layer you never see. Step through what goes on every roof we build.', light=True),
        raw(outer(SRC, 'rc-layers')),
    ])], cls='rc-blueprint', pt=120, pb=120))

    # materials
    S.append(section([col([
        head('Choose your material', 'Four roofs, |honestly compared.', "Price is only half the decision. How long each lasts, what wind it takes, and who it's right for."),
        raw(outer(SRC, 'rc-spec')),
    ])], pt=120, pb=120))

    # recent work
    S.append(section([col([
        head('Recent work', 'Same house. |Different roof.', 'Drag the line. Every project is photographed before, during and after — you get the full set.', light=True),
        inner([
            col([raw(outer(SRC, 'rc-ba-fig'))], w=7),
            col([posts('projects', 'post', 4, 'newest', 'list', 1, cls='rcb-projects'),
                 button('Every project', '/tag/projects/', 'rcb-btn rcb-btn-link', **ARROW)], w=5),
        ], gap=56),
    ])], cls='rc-work', pt=120, pb=120))

    # steps
    S.append(section([col([
        head('How it works', 'First call to final nail, |in five steps.'),
        inner([col([heading(n, 'p', 'rcb-step-n'), heading(t, 'h3', 'rcb-step-t'), text(f'<p>{p}</p>', 'rcb-step-p')]) for n, t, p in R.STEPS], cls='rcb-steps', gap=0),
    ])], pt=120, pb=120))

    # reviews
    left = [quote(q, n, 'Verified · Nov 2026', cls='rcb-review') for q, n in R.REVIEWS]
    S.append(section([col([
        inner([
            col([heading('Reviews', 'p', 'rc-k rcb-num'), heading('4.9', 'p', 'rc-score-n')], w=4),
            col([raw(outer(SRC, 'rc-stars')), text('<p>Average from <b>1,280</b> verified homeowner reviews</p>', 'rcb-score-meta')], w=5),
            col([], w=3),
        ], cls='rcb-score', gap=24, valign='bottom'),
        inner([col(left[i::3]) for i in range(3)], cls='rcb-reviews', gap=0),
    ])], cls='rc-reviews-sec', pt=120, pb=120))

    # financing + insurance
    S.append(section([col([inner([
        col([raw(outer(SRC, 'rc-fin'))]),
        col([heading('Storm damage', 'p', 'rc-k rcb-num'),
             heading('We work the insurance claim |with you.', 'h2', 'rc-h3'),
             text(R.CLAIM, 'rc-claim-steps'),
             button('Book a storm inspection', '#estimate', 'rcb-btn', **ARROW)], cls='rc-claim'),
    ], cls='rcb-money', gap=0, valign='stretch')])], pt=120, pb=120))

    # service area
    S.append(section([col([
        head('Service area', 'Local crews, |all over Central Texas.', 'Find your city for local permit rules, recent jobs nearby and the crew that covers you.'),
        posts('hash-area', 'page', 24, 'title', 'minimal', 4, image=False, excerpt=False, cls='rcb-areas'),
    ])], pt=0, pb=120))

    # FAQ
    S.append(section([
        col([inner([col([
            heading('Questions', 'p', 'rc-k rcb-num'),
            heading('Straight |answers.', 'h2', 'rc-h2'),
            text('<p>Still wondering about something? Call — a real person picks up.</p>', 'rc-sec-note'),
            button(R.PHONE, R.TEL, 'rcb-btn', style='outline', **PHONE),
        ])], cls='rcb-head', gap=0)], w=5),
        col([accordion(R.FAQS, cls='rcb-faq')], w=7),
    ], pt=0, pb=120, gap=64))

    # guides
    S.append(section([col([
        head('Roofing guides', 'Know your |roof.', link=('All guides', '/tag/guides/')),
        posts('guides', 'post', 3, 'newest', 'cards', 3, cls='rcb-posts'),
    ])], pt=0, pb=120))

    # estimate
    S.append(section([
        col([
            heading('Free · No obligation · 24-hour response', 'p', 'rc-k rcb-star'),
            heading('Get your roof looked at |by tomorrow.', 'h2', 'rc-h2', margin='36 0 0 0'),
            text('<p>A licensed inspector walks your roof, photographs every problem and gives you a written, line-item estimate — usually the next business day.</p>', 'rc-estimate-lede'),
            text(R.CHECKS, 'rc-checks'),
            heading('Rather talk? A real person answers', 'p', 'rcb-mono-s'),
            text(f'<p><a href="{R.TEL}">{R.PHONE}</a></p>', 'rc-bigphone'),
            heading('Mon–Sat 7am–7pm · 24/7 emergency tarping', 'p', 'rc-hours rc-mono'),
        ], w=1),
        col([
            heading('Request your free estimate', 'p', 'rcb-quote-t'),
            heading('Form E-1 · under a minute', 'p', 'rcb-quote-m rc-mono'),
            *form_block(R.PHONE, R.TEL, 'Tell us where you are and what\'s going on — a project manager calls you back within the hour.', 'rcb-btn'),
            heading('Licensed TX RC-48219 · Fully insured · Never sold', 'p', 'rc-quote-foot rc-mono'),
        ], w=1, cls='rc-quote'),
    ], cls='rc-estimate', pt=120, pb=120, gap=80, anchor='estimate'))
    return layout(S)


if __name__ == '__main__':
    doc = build()
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'ridgecap', 'builder', 'ridgecap-homepage.json'), doc))
