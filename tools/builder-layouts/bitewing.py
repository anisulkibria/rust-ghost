"""Bitewing's homepage as a page-builder layout.

Text, headings, buttons, stats, reviews, the FAQ and the journal are native
widgets, so an editor can change them without code. Everything that comes
from the booking tool — the appointment bar, the reasons, the price list,
the dentists and the next urgent time — is drawn live in the browser from
/book/catalog.json and the booking picker, so prices and people never go
stale in a saved layout.
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

FONTS = 'https://fonts.googleapis.com/css2?family=Young+Serif&family=Hanken+Grotesk:ital,wght@0,300..800;1,300..800&display=swap'
PHONE, TEL = '(503) 555-0148', 'tel:(503) 555-0148'
ADDRESS = '418 Alder Street, Portland, OR 97205'
MAP = 'https://www.openstreetmap.org/search?query=418%20Alder%20Street%2C%20Portland'
URGENT = '/book/emergency-toothache-visit/'
HOURS = 'Mon 08:00-17:00; Tue 08:00-19:00; Wed 08:00-17:00; Thu 08:00-19:00; Fri 08:00-16:00; Sat 09:00-13:00'

def hours_li(spec):
    """Opening hours as list rows, as the theme script draws them, so the editor shows and edits them."""
    names = {'mon': 'Monday', 'tue': 'Tuesday', 'wed': 'Wednesday', 'thu': 'Thursday', 'fri': 'Friday', 'sat': 'Saturday', 'sun': 'Sunday'}
    def clock(t):
        h, m = (int(x) for x in t.split(':'))
        ap = 'pm' if h >= 12 else 'am'
        return f"{h % 12 or 12}{':%02d' % m if m else ''} {ap}"
    week = {}
    for part in spec.split(';'):
        part = part.strip()
        if part:
            d, rng = part.split(None, 1)
            a, b = rng.split('-')
            week[d[:3].lower()] = f'{clock(a)} – {clock(b)}'
    return ''.join(f'<li><span>{n}</span><span{"" if k in week else " class=\"closed\""}>{week.get(k, "Closed")}</span></li>' for k, n in names.items())
HERO_IMG = 'https://images.unsplash.com/photo-1606811841689-23dfddce3e95?w=1200&q=80'


def ic(name):
    return open(f'{THEMES}/bitewing/partials/icons/{name}.hbs').read().strip()


# ── live booking data ─────────────────────────────────────────────────────────
# Runs after the theme script. Reads the public catalogue once and fills every
# [data-bw-*] block; a block whose data is missing hides its whole section.
LIVE_JS = r"""
(function(){ var start = function(){
  var ICONS = %(icons)s;
  var esc = function(s){ return String(s == null ? '' : s).replace(/[&<>"']/g, function(c){ return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]; }); };
  var icon = function(tint){ return ICONS[{red:'alert',amber:'child',pink:'sparkle',purple:'video'}[tint] || 'tooth']; };
  var all = function(s){ return Array.prototype.slice.call(document.querySelectorAll(s)); };
  var hideSection = function(el){ var s = el.closest('.vb-s'); if (s) s.style.display = 'none'; };
  // "booked in a minute": the floss line goes under the last word (with a short word before it).
  all('.vb-page .hero-title em').forEach(function(em){
    if (em.querySelector('.floss')) return;
    var t = em.textContent, cut = t.lastIndexOf(' '), prev = cut > 0 ? t.lastIndexOf(' ', cut - 1) : -1;
    if (cut > 0 && cut - prev - 1 <= 3) cut = prev;
    em.textContent = cut > 0 ? t.slice(0, cut + 1) : '';
    var f = document.createElement('span'); f.className = 'floss'; f.textContent = cut > 0 ? t.slice(cut + 1) : t; em.appendChild(f);
  });
}; if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start(); })();
"""


ADAPT = FALLBACK_CSS + r"""
.vbx-design-sec{display:none!important}
.vb-page{color:var(--ink);font:400 17px/1.6 var(--sans)}
/* Bitewing's own page wrapper, when Bitewing is the active theme */
main:has(.vb-page).article{padding:0}
main:has(.vb-page) .art-head,main:has(.vb-page) .art-cover{display:none}
main:has(.vb-page) .wrap-text.prose{width:auto;max-width:none;margin:0;font-size:17px;line-height:1.6;color:var(--ink)}
/* typography carried by widget classes */
.vb-page .vb-w.bwt .vb-h,.vb-page .vb-w.bwt .vb-text{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w.bwt .vb-text p{margin:0}
.vb-page .vb-w.er-list .vb-text ul{list-style:none;margin:0;padding:0}
.vb-page .vb-w.er-list .vb-text li{margin:0}
.vb-page .vb-w.bwb-h2{font:400 clamp(34px,4.2vw,58px)/1.06 var(--serif);letter-spacing:-.025em}
.vb-page .vb-w.bwb-h2 em{font-style:normal}
.vb-page .vb-w.bwb-note{color:var(--muted);font-size:16px;max-width:38ch}
.vb-page .vb-w.eyebrow{margin-bottom:14px}
.vb-page .vb-w.bwb-head{margin-bottom:clamp(26px,3vw,44px)}
.vb-page .vb-w.bwb-head > .vb-row{align-items:end}
.vb-page .vb-w.bwb-head .vb-col:last-child:not(:first-child){align-items:flex-end}
/* buttons */
.vb-page .vb-w.bwb-btn .vb-btn{min-height:52px;padding:0 24px;border:0;border-radius:999px;font:650 16px/1 var(--sans);background:var(--brand);color:#fff;box-shadow:0 1px 0 rgba(255,255,255,.25) inset,0 10px 22px -12px var(--brand);transition:transform .2s var(--ease)}
.vb-page .vb-w.bwb-btn .vb-btn:hover{transform:translateY(-2px);filter:none}
.vb-page .vb-w.bwb-btn .vb-btn-outline{background:transparent;color:var(--ink);box-shadow:inset 0 0 0 1.5px var(--line-2)}
.vb-page .vb-w.bwb-btn-light .vb-btn{background:var(--enamel);color:var(--brand-deep)}
.vb-page .vb-w.bwb-btn-lg .vb-btn{min-height:58px;padding:0 30px;font-size:17px}
/* hero */
.vb-page .vb-s.hero{padding-bottom:0}
.vb-page .vb-s.hero{position:relative;isolation:isolate;overflow:hidden}
.vb-page .vb-s.hero::before{content:"";position:absolute;inset:0;z-index:-1;pointer-events:none;
  background:radial-gradient(48% 60% at 82% 30%,color-mix(in srgb,var(--mint) 95%,transparent),transparent 70%),radial-gradient(36% 46% at 4% 96%,color-mix(in srgb,var(--sun-soft) 95%,transparent),transparent 70%),radial-gradient(30% 40% at 52% -4%,color-mix(in srgb,var(--rose-soft) 70%,transparent),transparent 70%);
  -webkit-mask-image:linear-gradient(#000 62%,transparent 98%);mask-image:linear-gradient(#000 62%,transparent 98%)}
.vb-page .vb-s.hero::after{content:"";position:absolute;right:6%;top:8%;width:min(38vw,560px);aspect-ratio:1;z-index:-1;border-radius:42% 58% 61% 39%/44% 38% 62% 56%;background:linear-gradient(140deg,color-mix(in srgb,var(--mint) 90%,#fff),color-mix(in srgb,var(--brand) 18%,var(--mint)));opacity:.55;animation:morph 16s ease-in-out infinite alternate}
.vb-page .vb-w.hero-title{font-size:clamp(42px,5vw,72px);line-height:.97;letter-spacing:-.035em;font-family:var(--serif)}
.vb-page .vb-w.hero-text{margin-top:20px}
.vb-page .vb-w.hero-title em{background:linear-gradient(100deg,var(--brand) 10%,color-mix(in srgb,var(--brand) 55%,#4fb79a) 90%);-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
/* stats strip: native stat widgets */
.vb-page .vb-w.hero-stats{display:block;background:none;box-shadow:none;border-radius:0;overflow:visible}
.vb-page .vb-w.hero-stats::before{display:none}
.vb-page .vb-w.hero-stats > .vb-row{position:relative;gap:0;border-radius:28px;background:var(--brand-deep);color:#fff;box-shadow:0 30px 60px -30px color-mix(in srgb,var(--brand-deep) 80%,transparent);overflow:hidden}
.vb-page .vb-w.hero-stats > .vb-row::before{content:"";position:absolute;inset:0;background:radial-gradient(50% 140% at 100% 0%,color-mix(in srgb,var(--brand) 80%,transparent),transparent 70%);pointer-events:none}
.vb-page .vb-w.hero-stats .vb-col{position:relative;padding:22px 30px}
.vb-page .vb-w.hero-stats .vb-col + .vb-col::before{content:"";position:absolute;left:0;top:22px;bottom:22px;width:1px;background:rgba(255,255,255,.14)}
.vb-page .vb-w.hero-stats .vb-stat{display:grid;grid-template-columns:auto 1fr;align-items:center;gap:4px 16px;text-align:left}
.vb-page .vb-w.hero-stats .vb-stat-n{font:400 clamp(28px,2.6vw,38px)/1 var(--serif);letter-spacing:-.02em;color:#fff;white-space:nowrap}
.vb-page .vb-w.hero-stats .vb-stat-n span,.vb-page .vb-w.hero-stats .vb-stat-s{color:var(--mint)}
.vb-page .vb-w.hero-stats .vb-stat-l{margin:0;font-size:14px;color:rgba(255,255,255,.72);line-height:1.35;max-width:16ch;text-transform:none;letter-spacing:0;opacity:1}
/* urgent band: a section of its own */
.vb-page .vb-s.urgent{margin-top:clamp(56px,7vw,104px)}
.vb-page .vb-s.urgent .vb-w.bwb-h2{color:#fff}
.vb-page .vb-s.urgent .vb-w.bwb-h2 em{color:#fff;background:linear-gradient(transparent 74%,rgba(255,255,255,.28) 74%,rgba(255,255,255,.28) 92%,transparent 92%)}
.vb-page .vb-s.urgent .vb-w.bwb-lead{margin-top:18px;font-size:18.5px;max-width:40ch;color:rgba(255,255,255,.92)}
/* comfort band */
.vb-page .vb-s.comfort .vb-w.bwb-h2 em{color:var(--mint);background:none}
.vb-page .vb-s.comfort .vb-w.bwb-lead{margin:20px 0 30px;font-size:18px;color:rgba(255,255,255,.82);max-width:42ch}
/* steps: four native columns */
.vb-page .vb-w.bwb-steps > .vb-row{position:relative;gap:20px}
.vb-page .vb-w.bwb-steps > .vb-row::before{content:"";position:absolute;left:30px;right:30px;top:30px;border-top:2px dashed var(--line-2)}
.vb-page .vb-w.bwb-steps .vb-w.bwb-step-h{font:400 23px/1.1 var(--serif);margin:20px 0 8px}
.vb-page .vb-w.bwb-steps .vb-w.bwb-step-p{color:var(--ink-2);font-size:15.5px}
.vb-page .vb-w.bwb-steps .vb-col:first-child .step-n{background:var(--brand);color:#fff}
/* reviews: native testimonials */
.vb-page .vb-s.reviews-band{margin-top:clamp(56px,7vw,104px)}
.vb-page .vb-w.bwb-reviews > .vb-row{gap:18px}
.vb-page .vb-w.bwb-reviews .vb-col{gap:18px}
.vb-page .bwb-review .vb-quote{display:flex;flex-direction:column;gap:18px;padding:30px 28px 26px;border:0;border-radius:var(--r);background:var(--enamel);box-shadow:var(--shadow)}
.vb-page .bwb-review .vb-stars{color:var(--sun);font-size:15px;letter-spacing:3px}
.vb-page .bwb-review blockquote{margin:0;font:400 19px/1.45 var(--serif);color:var(--ink)}
.vb-page .bwb-review figcaption{margin:0}
.vb-page .bwb-review figcaption b{font:700 14.5px var(--sans);color:var(--muted)}
.vb-page .bwb-review figcaption small{font-size:13px;color:var(--muted)}
/* visit */
.vb-page .vb-w.visit-copy-h{font:400 clamp(32px,3.6vw,50px)/1.06 var(--serif);letter-spacing:-.025em}
/* FAQ: native accordion */
.vb-page .vb-w.bwb-faq{max-width:880px}
.vb-page .vb-w.bwb-faq .vb-acc{border:0}
.vb-page .vb-w.bwb-faq .vb-acc-i{border:0;border-bottom:1px solid var(--line-2);border-radius:0;background:none;margin:0}
.vb-page .vb-w.bwb-faq summary{display:flex;justify-content:space-between;align-items:center;gap:20px;padding:22px 0;list-style:none;cursor:pointer;font:400 clamp(20px,2vw,24px)/1.25 var(--serif);color:var(--ink)}
.vb-page .vb-w.bwb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.bwb-faq .vb-acc-x{position:relative;flex:none;width:38px;height:38px;border-radius:50%;background:var(--enamel);box-shadow:inset 0 0 0 1px var(--line);transform:none!important;transition:background .2s}
.vb-page .vb-w.bwb-faq .vb-acc-x::before,.vb-page .vb-w.bwb-faq .vb-acc-x::after{content:"";position:absolute;left:12px;right:12px;top:50%;width:auto;height:2px;margin-top:-1px;background:var(--brand);border:0;transform:none;transition:transform .3s var(--ease)}
.vb-page .vb-w.bwb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.bwb-faq details[open] .vb-acc-x{background:var(--brand)}
.vb-page .vb-w.bwb-faq details[open] .vb-acc-x::before,.vb-page .vb-w.bwb-faq details[open] .vb-acc-x::after{background:#fff}
.vb-page .vb-w.bwb-faq details[open] .vb-acc-x::after{transform:rotate(0)}
.vb-page .vb-w.bwb-faq .vb-acc-a{padding:0 56px 24px 0;color:var(--ink-2);font-size:16.5px}
/* journal: native posts */
.vb-page .bwb-posts .vb-posts{gap:22px}
.vb-page .bwb-posts .vb-pc{position:relative;display:flex;flex-direction:column;gap:8px;padding:0 0 24px;border-radius:var(--r);background:var(--enamel);overflow:hidden;box-shadow:var(--shadow);transition:transform .3s var(--ease),box-shadow .3s}
.vb-page .bwb-posts .vb-pc:hover{transform:translateY(-5px);box-shadow:var(--shadow-l)}
.vb-page .bwb-posts .vb-pc-img{aspect-ratio:16/10;overflow:hidden;background:var(--mint)}
.vb-page .bwb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover}
.vb-page .bwb-posts .vb-pc > :not(.vb-pc-img){padding:0 24px!important}
.vb-page .bwb-posts h3{margin-top:14px;font:400 23px/1.18 var(--serif)}
.vb-page .bwb-posts h3 a{text-decoration:none}
.vb-page .bwb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .bwb-posts p{font-size:15.5px;color:var(--ink-2);opacity:1}
.vb-page .bwb-posts .vb-pc{padding-bottom:24px}
.vb-page .bwb-posts .vb-pc-img{margin-bottom:14px}
.vb-page .bwb-posts .vb-pc-tag{font-size:12.5px;font-weight:700;letter-spacing:.1em;text-transform:uppercase;color:var(--brand)}
.vb-page .bwb-posts h3{margin-top:0}
.vb-page .bwb-posts .vb-pc-meta{margin-top:auto;padding-top:8px!important;font-size:13.5px;color:var(--muted);opacity:1}
/* closing card: a column */
.vb-page .vb-col.closing-card{align-items:center;gap:0}
.vb-page .vb-col.closing-card .vb-w.bwb-close-h{font:400 clamp(34px,4.6vw,64px)/1.04 var(--serif);letter-spacing:-.03em;max-width:16ch;margin-top:18px;text-align:center}
.vb-page .vb-col.closing-card .vb-w.bwb-close-p{margin:16px auto 30px;color:var(--ink-2);font-size:18.5px;max-width:44ch;text-align:center}
@media (max-width:1060px){
  .vb-page .vb-w.hero-stats > .vb-row{display:grid;grid-template-columns:1fr 1fr}
  .vb-page .vb-w.hero-stats .vb-col:nth-child(3)::before{display:none}
  .vb-page .vb-w.hero-stats .vb-col:nth-child(n+3){border-top:1px solid rgba(255,255,255,.12)}
  .vb-page .vb-w.bwb-steps > .vb-row::before{display:none}
  .vb-page .vb-w.bwb-head .vb-col:last-child:not(:first-child){align-items:flex-start}
}
@media (max-width:760px){
  .vb-page .vb-w.hero-stats .vb-col{padding:20px 18px}
  .vb-page .vb-w.hero-stats .vb-stat-n{font-size:27px}
  .vb-page .vb-w.hero-stats .vb-stat-l{font-size:13px}
}
"""


def head(label, title, note=None):
    left = [heading(label, 'p', 'eyebrow bwt'), heading(title, 'h2', 'bwb-h2 bwt')]
    cols = [col(left, w=8)]
    if note:
        cols.append(col([text(f'<p>{note}</p>', 'bwb-note bwt')], w=4))
    return inner(cols, cls='bwb-head', gap=32, valign='bottom')


def build():
    icons = {k: ic(k) for k in ['tooth', 'alert', 'child', 'sparkle', 'video', 'arrow']}
    live = LIVE_JS % {'icons': json.dumps(icons)}
    js = ("(function(){var run=function(){if(document.querySelector('script[src*=\"js/bitewing.js\"]'))return;\n"
          + theme_js('bitewing', 'bitewing.js') + "\n};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run);else run();})();")
    S = [design('Bitewing', FONTS, prefix_css(theme_css('bitewing')), js + '\n' + live, '', ADAPT)]

    # 1 · hero
    clip = ('<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false"><defs>'
            '<clipPath id="bw-tooth" clipPathUnits="objectBoundingBox"><path d="M.2.02C.32.02.4.075.5.075S.68.02.8.02C.95.02 1.01.16.99.32.97.48.9.58.87.72.83.88.8.99.7.99.6.99.6.7.5.7S.4.99.3.99C.2.99.17.88.13.72.1.58.03.48.01.32-.01.16.05.02.2.02Z"/></clipPath>'
            '<clipPath id="bw-crown" clipPathUnits="objectBoundingBox"><path d="M0 .5C0 .2.12.03.25.03.36.03.42.09.5.09S.64.03.75.03C.88.03 1 .2 1 .5V1H0Z"/></clipPath></defs></svg>')
    kicker = ('<p class="hero-kicker"><span class="pill pill-soft"><span class="pill-dot"></span>Welcoming new patients</span>'
              '<span class="hero-rating"><span class="stars" aria-hidden="true">★★★★★</span><span>4.9 from 600+ patient reviews</span></span></p>')
    qb = (f'<form class="qb" action="/book/" method="get" data-quick-book data-bw-live aria-label="Find an appointment">'
          f'<label class="qb-f"><span class="qb-l">{ic("tooth")} Treatment</span><select name="service" data-qb-service data-bw-qb-services><option value="/book/">All treatments</option></select></label>'
          f'<label class="qb-f"><span class="qb-l">{ic("heart")} Dentist</span><select name="staff" data-qb-staff data-bw-qb-staff><option value="">Any dentist</option></select></label>'
          f'<button class="btn btn-lg qb-go" type="submit">{ic("calendar")}<span>Find a time</span><span class="qb-arrow" aria-hidden="true">{ic("arrow")}</span></button></form>')
    meta = (f'<div class="hero-meta"><a class="hero-call" href="{TEL}"><span class="hero-call-ic">{ic("phone")}</span><span><small>Rather call?</small><b>{PHONE}</b></span></a>'
            f'<ul class="hero-points"><li>{ic("check")} Instant confirmation</li><li>{ic("check")} Free to reschedule</li></ul></div>')
    art = (f'<div class="hero-art"><div class="tooth-frame"><img class="tooth-img" src="{HERO_IMG}" alt="" fetchpriority="high">'
           '<svg class="tooth-line" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><path d="M20 2C32 2 40 7.5 50 7.5S68 2 80 2C95 2 101 16 99 32 97 48 90 58 87 72 83 88 80 99 70 99 60 99 60 70 50 70S40 99 30 99C20 99 17 88 13 72 10 58 3 48 1 32-1 16 5 2 20 2Z"/></svg>'
           '<svg class="tooth-halo" viewBox="0 0 200 200" aria-hidden="true"><circle cx="100" cy="100" r="98"/><circle cx="100" cy="100" r="84"/><circle cx="100" cy="100" r="70"/></svg>'
           '<span class="tooth-floor" aria-hidden="true"></span><span class="shine shine-1" aria-hidden="true">✦</span><span class="shine shine-2" aria-hidden="true">✦</span><span class="shine shine-3" aria-hidden="true">✦</span></div>'
           f'<a class="spin-badge" href="#comfort" aria-label="Gentle care for nervous patients"><svg viewBox="0 0 140 140" aria-hidden="true"><defs><path id="bw-ring" d="M70 70m-52 0a52 52 0 1 1 104 0a52 52 0 1 1-104 0"/></defs><text><textPath href="#bw-ring" textLength="326">GENTLE CARE ✦ HONEST PRICES ✦ SAME-DAY HELP ✦</textPath></text></svg><span class="spin-core">{ic("tooth")}</span></a>'
           f'<a class="float-card float-team" href="#team"><span class="faces" data-bw-faces data-bw-live></span><span><small>Choose who you see</small><b>Meet our dentists</b></span></a>'
           f'<a class="float-card float-urgent" href="{URGENT}" data-next-slot="{URGENT}"><span class="float-ic"><span class="ping" aria-hidden="true"></span>{ic("alert")}</span><span><small>Next urgent appointment</small><b data-slot-label>Checking…</b></span><span class="float-go" aria-hidden="true">{ic("arrow")}</span></a>'
           f'<a class="float-chip" href="#prices">{ic("shield")}<span>Most insurance accepted</span></a></div>')
    S.append(section([
        col([raw(clip + kicker, 'bwb-kicker'),
             heading('Gentle dentistry, |booked in a minute', 'h1', 'hero-title bwt'),
             text('<p>Check-ups, same-day help when it hurts, and care that is calm from the moment you walk in. Choose your dentist and a time that suits you — evenings and Saturdays included.</p>', 'hero-text bwt'),
             block('bw-quick-book', 'bwb-qb'), raw(meta, 'bwb-meta')], w=7),
        col([block('bw-hero-art', 'bwb-art', image=HERO_IMG)], w=5),
    ], cls='hero', pt=72, pb=0, gap=56, valign='center', width=1220))

    stats = [('15', '+', 'years caring for Alder Street'), ('12,000', '+', 'patients looked after'), ('Same day', None, 'urgent appointments'), ('0', '%', 'payment plans over 12 months')]
    S.append(section([col([inner([col([stat(n, l, suffix=sfx)]) for n, sfx, l in stats], cls='hero-stats', gap=0, stack='tablet')])], pt=22, pb=0, width=1220))

    # 2 · what brings you in
    S.append(section([col([head('Start here', 'What brings you |in?', "Pick the closest match — you'll see real free times next, and you can always change your mind."),
                           block('bw-reasons', 'bwb-reasons')])],
                     pt=100, pb=0, width=1220, anchor='reasons'))

    # 3 · in pain
    slot = (f'<div class="slot-card" data-next-slot="{URGENT}"><p class="slot-k">Next free urgent appointment</p><p class="slot-day" data-slot-day>Today</p><p class="slot-time" data-slot-time>Next free time, live from booking</p>'
            f'<a class="btn btn-coral btn-lg btn-block" data-slot-link href="{URGENT}">Take this time {ic("arrow")}</a>'
            f'<a class="btn btn-ghost-light btn-block" href="{TEL}">{ic("phone")} Or call {PHONE}</a>'
            '<p class="slot-note">Out of hours, call us and follow the message for the on-call dentist. In a life-threatening emergency, call 911.</p></div>')
    S.append(section([
        col([heading('Urgent dental care', 'p', 'eyebrow eyebrow-light bwt'),
             heading("Toothache, swelling or a broken tooth? |We'll see you today.", 'h2', 'bwb-h2 bwt'),
             text('<p>We keep appointments free every day for people in pain. The first job is always to stop the pain — then we explain the options, with prices, before anything else.</p>', 'bwb-lead bwt'),
             text('<ul><li><b>Go to the ER instead</b> if swelling reaches your eye or neck, you struggle to breathe or swallow, or you have a high fever with a swollen face.</li></ul>', 'er-list')], w=7),
        col([raw(slot)], w=5),
    ], cls='urgent', pt=80, pb=80, gap=64, valign='center', width=1220, anchor='urgent'))

    # 4 · prices
    cover = (f'<aside class="cover-card"><span class="cover-ic">{ic("shield")}</span><h3>Insurance &amp; payment</h3><p>We\'re in network with most PPO plans and send the claim for you.</p>'
             '<ul class="chips">' + ''.join(f'<li>{n}</li>' for n in ['Delta Dental', 'Cigna', 'Aetna', 'MetLife', 'Guardian', 'United Concordia', 'Medicaid (children)']) + '</ul><hr>'
             f'<ul class="ticks"><li>{ic("card")} 0% payment plans over 12 months</li><li>{ic("check")} A written estimate before any treatment</li><li>{ic("heart")} Uninsured? Ask about our care plan</li></ul></aside>')
    S.append(section([col([head('No surprises', 'Honest prices, |up front', 'Self-pay prices. With insurance you usually pay less — we check your cover before treatment and bill the plan for you.'),
                           inner([col([block('bw-prices')], w=8), col([raw(cover)], w=4)], gap=48, valign='top')])],
                     pt=100, pb=0, width=1220, anchor='prices'))

    # 5 · comfort menu
    items = [('A stop signal', 'always respected', 'Raise your hand and we pause. No questions.'), ('Talk first', '10 min', "Every first visit starts in a chair that doesn't tilt."),
             ('Headphones &amp; ceiling TV', 'free', 'Bring your own playlist, or pick a show.'), ('Weighted blanket', 'free', 'Warm, heavy and surprisingly calming.'),
             ('Numbing gel first', 'free', 'Before any injection, so you barely feel it.'), ('Breaks whenever', 'free', 'Longer appointments so nothing is rushed.'),
             ('Sedation', 'on request', 'Oral or IV sedation for treatment, with a ride home.')]
    menu = ('<div class="menu-card"><p class="menu-title">The Comfort Menu</p><ul class="menu-items">' +
            ''.join(f'<li><b>{a}</b><span class="dots"></span><i>{b}</i><small>{c}</small></li>' for a, b, c in items) + '</ul></div>')
    S.append(section([
        col([heading('For nervous patients', 'p', 'eyebrow eyebrow-light bwt'),
             heading("Nervous? |You're in charge here.", 'h2', 'bwb-h2 bwt'),
             text("<p>One in three adults feels anxious about the dentist. Nothing here happens without your say-so, and everything on this menu is free — just ask, or add it to the notes when you book.</p>", 'bwb-lead bwt'),
             button('Nervous patient chat · free', '/book/nervous-patient-chat/', 'bwb-btn bwb-btn-light', icon='chat', icon_pos='before')], w=5),
        col([raw(menu)], w=7),
    ], cls='comfort', pt=100, pb=100, gap=80, valign='center', width=1220, anchor='comfort'))

    # 6 · dentists
    S.append(section([col([head('Choose who you see', 'Kind hands, |familiar faces', "You'll see the same dentist each time if you like. Pick them when you book."),
                           block('bw-team', 'bwb-team')])],
                     pt=100, pb=0, width=1220, anchor='team'))

    # 7 · first visit
    steps = [('Book online', 'About a minute. Pick the dentist, day and time; the confirmation lands in your inbox straight away.'),
             ('A reminder, and a link', 'We email a reminder before your visit. Plans change — move or cancel with one click.'),
             ('Talk before anything', "Ten minutes in an upright chair: what's bothering you, what you'd like, what worries you."),
             ('A plan, with prices', 'You see your teeth on screen and leave with a written plan and estimate. No pressure to decide today.')]
    S.append(section([col([head('Your first visit', 'What actually |happens'),
                           inner([col([heading(str(i + 1), 'p', 'step-n bwt'), heading(t, 'h3', 'bwb-step-h bwt'), text(f'<p>{p}</p>', 'bwb-step-p bwt')]) for i, (t, p) in enumerate(steps)],
                                 cls='bwb-steps', gap=20)])], pt=100, pb=0, width=1220))

    # 8 · reviews
    reviews = [("I hadn't been to a dentist in eleven years because of fear. Dr Marsh let me sit and talk for the whole first visit. I've now had two fillings and actually didn't mind.", 'Amara O.', 'Patient since 2024'),
               ('Cracked a tooth on a Saturday morning, booked online at 9 and was out by 11 with no pain. Clear price before anything started.', 'Lucas B.', 'Urgent care'),
               ('Dr Navarro is magic with kids. My four-year-old asks when she can go back to “the tooth lady”.', 'Priya R.', 'Mum of two'),
               ("Marcus is the first hygienist who's never made me feel told off. Quick, gentle, and the air polish is so much nicer than scraping.", 'Tomás O.', 'Hygiene'),
               ('They showed me my scan on the screen and talked me through an implant, a bridge and a denture — and the prices of each. No pressure at all.', 'Hannah W.', 'Implant consultation'),
               ("Evening appointments on Tuesdays mean I don't have to take time off work. Booking online takes literally a minute.", 'Kenji W.', 'Check-ups')]
    q = [quote(a, b, c, cls='bwb-review') for a, b, c in reviews]
    S.append(section([col([head('In their words', 'Patients say it |better'),
                           inner([col(q[i::3]) for i in range(3)], cls='bwb-reviews', gap=18)])],
                     cls='reviews-band', pt=90, pb=90, width=1220))

    # 9 · visit
    mapsvg = ('<div class="visit-map" aria-hidden="true"><svg viewBox="0 0 400 300" preserveAspectRatio="xMidYMid slice"><rect width="400" height="300" class="m-bg"/><path class="m-park" d="M250 20h120v90H250z"/>'
              '<path class="m-water" d="M-10 250C80 230 150 270 230 250s140-20 190-5V310H-10z"/><g class="m-road"><path d="M0 150h400M140 0v300M300 0v300M0 70h400"/></g>'
              '<g class="m-road m-road-s"><path d="M0 215h400M60 0v240M220 0v260M360 0v260"/></g><g class="m-pin" transform="translate(140 150)"><circle r="26" class="m-halo"/>'
              '<path d="M0 14S-13 2-13-6a13 13 0 0 1 26 0C13 2 0 14 0 14z"/><circle cy="-6" r="4.5" class="m-dot"/></g></svg>'
              f'<a class="btn btn-sm map-btn" href="{MAP}">{ic("pin")} Directions</a></div>')
    access = ['Step-free entrance and ground-floor rooms', 'Wheelchair-accessible restroom', 'Free parking behind the building', 'Hearing loop at reception']
    visit = (f'<p class="visit-addr">{ic("pin")} <span>{ADDRESS}</span></p><div class="visit-cols">'
             f'<div><h3>Opening hours</h3><ul class="hours-list hours-list-dark">{hours_li(HOURS)}</ul></div>'
             '<div><h3>Access</h3><ul class="ticks">' + ''.join(f'<li>{ic("access")}{a}</li>' for a in access) + '</ul></div></div>')
    S.append(section([
        col([raw(mapsvg)], w=6),
        col([heading('Find us', 'p', 'eyebrow bwt'), heading('Easy to reach, |easy to get in', 'h2', 'visit-copy-h bwt'), raw(visit)], w=6),
    ], pt=100, pb=0, gap=64, valign='center', width=1220, anchor='visit'))

    # 10 · questions
    faqs = [('Do you take my insurance?', "We're in network with most PPO plans, including Delta Dental, Cigna, Aetna, MetLife, Guardian and United Concordia, and we send the claim for you. Not sure? Call us with your plan details and we'll check before your visit."),
            ("I don't have insurance. What will it cost?", "Our self-pay prices are listed above and you'll always get a written estimate before treatment. We also offer 0% payment plans over 12 months and a care plan that covers check-ups and cleans for a monthly fee."),
            ("I'm in pain right now. Can you see me today?", "Very likely. We keep urgent appointments free every day — book one online and you'll see the next free time. If swelling is spreading to your eye or neck, or you're struggling to breathe or swallow, go to the ER."),
            ("I'm really nervous. What can you do?", 'A lot. Start with a free video chat, agree a stop signal, use our headphones and weighted blanket, take breaks whenever you want, and ask about sedation for treatment.'),
            ('Can I choose my dentist?', "Yes. Pick them when you book, and we'll keep you with them for future visits if you like."),
            ('How do I move or cancel my appointment?', 'Use the link in your confirmation email — you can reschedule or cancel online up to 24 hours before. Inside 24 hours, please call us so we can offer the time to someone in pain.'),
            ('Is the practice accessible?', 'Yes: a step-free entrance, ground-floor treatment rooms, an accessible restroom, a hearing loop at reception and free parking behind the building.')]
    S.append(section([col([head('Good to know', 'Questions people |ask us'), accordion(faqs, cls='bwb-faq')])], pt=100, pb=0, width=1220))

    # 11 · journal
    S.append(section([col([head('From the chair', 'Advice worth |reading'), posts(None, 'post', 3, 'newest', 'cards', 3, cls='bwb-posts', show_tags=True, show_meta=True)])],
                     pt=100, pb=0, width=1220))

    # 12 · closing
    S.append(section([col([raw(f'<span class="closing-tooth" aria-hidden="true">{ic("tooth")}</span>'),
                           heading('Overdue for a check-up? |No judgement.', 'h2', 'bwb-close-h bwt'),
                           text("<p>Whether it's been six months or six years, you'll get a warm welcome and a clear plan.</p>", 'bwb-close-p bwt'),
                           button('Find a time', '/book/', 'bwb-btn bwb-btn-lg', icon='calendar', icon_pos='before')], cls='closing-card')],
                     cls='closing', pt=100, pb=110, width=1220))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'bitewing', 'builder', 'bitewing-homepage.json'), build()))
