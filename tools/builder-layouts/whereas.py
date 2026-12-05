"""Whereas's homepage as a page-builder layout.

Text, headings, buttons, stats, fee models, results, promises, testimony,
the FAQ and the notes are native widgets an editor can change without code.
What comes from the booking tool — the booking bar, practice areas, the fee
ledger, the lawyers and the Exhibit A portrait — is drawn live in the
browser from /book/catalog.json, and the next defense time from the booking
picker, so nothing goes stale in a saved layout.
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

FONTS = 'https://fonts.googleapis.com/css2?family=Schibsted+Grotesk:ital,wght@0,400..900;1,400..900&display=swap'
G = 'https://fonts.gstatic.com/s'
FACES = f"""
@font-face{{font-family:"Caslon Display";font-style:normal;font-weight:400;font-display:swap;src:url("{G}/librecaslondisplay/v18/TuGOUUFxWphYQ6YI6q9Xp61FQzxDRKmzr1lWfxlPCz4c.woff2") format("woff2")}}
@font-face{{font-family:"Caslon Display";font-style:italic;font-weight:400;font-display:swap;src:url("{G}/librecaslontext/v5/DdT678IGsGw1aF1JU10PUbTvNNaDMfq95-BDGjG2u9s.woff2") format("woff2")}}
@font-face{{font-family:"Plex Mono";font-style:normal;font-weight:400;font-display:swap;src:url("{G}/ibmplexmono/v23/-F63fjptAgt5VM-kVkqdyU8n1i8q131nj-o.woff2") format("woff2")}}
@font-face{{font-family:"Plex Mono";font-style:normal;font-weight:500;font-display:swap;src:url("{G}/ibmplexmono/v23/-F6qfjptAgt5VM-kVkqdyU8n3twJwlBFgsAXHNk.woff2") format("woff2")}}
"""
PHONE, TEL = '(415) 555-0172', 'tel:(415) 555-0172'
URGENT_PHONE, URGENT_TEL = '(415) 555-0199', 'tel:(415) 555-0199'
ADDRESS = '1200 Larkin Street, Suite 400, San Francisco, CA 94109'
MAP = 'https://www.openstreetmap.org/search?query=1200%20Larkin%20Street%2C%20San%20Francisco'
URGENT = '/book/criminal-defense-consultation/'
HOURS = 'Mon 08:30-18:00; Tue 08:30-18:00; Wed 08:30-18:00; Thu 08:30-19:00; Fri 08:30-17:00; Sat 10:00-13:00'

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


def ic(name):
    return open(f'{THEMES}/whereas/partials/icons/{name}.hbs').read().strip()


# ── live booking data ─────────────────────────────────────────────────────────
LIVE_JS = r"""
(function(){ var start = function(){
  var ICONS = %(icons)s;
  var TINT_ICON = {red:'alert',pink:'users',green:'doc',blue:'briefcase',amber:'scales',teal:'bandage',purple:'globe'};
  var esc = function(s){ return String(s == null ? '' : s).replace(/[&<>"']/g, function(c){ return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]; }); };
  var all = function(s){ return Array.prototype.slice.call(document.querySelectorAll(s)); };
  var hideSection = function(el){ var s = el.closest('.vb-s'); if (s) s.style.display = 'none'; };
}; if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start(); })();
"""


ADAPT = FACES + FALLBACK_CSS + r"""
.vbx-design-sec{display:none!important}
.vb-page{color:var(--ink);font:400 16.5px/1.65 var(--sans)}
/* Whereas's own page wrapper, when Whereas is the active theme */
main:has(.vb-page).article{padding:0}
main:has(.vb-page) .art-head,main:has(.vb-page) .art-cover{display:none}
main:has(.vb-page) .wrap-text.prose{width:auto;max-width:none;margin:0;font-size:16.5px;line-height:1.65;color:var(--ink)}
/* typography carried by widget classes */
.vb-page .vb-w.wrt .vb-h,.vb-page .vb-w.wrt .vb-text{font:inherit;letter-spacing:inherit;line-height:inherit;color:inherit;text-transform:inherit;margin:0}
.vb-page .vb-w.wrt .vb-text p{margin:0}
.vb-page .vb-h em{font-style:italic}
.vb-page .vb-w.wrb-h2{font:400 clamp(36px,4.4vw,64px)/1.06 var(--serif);letter-spacing:-.025em}
.vb-page .vb-w.wrb-note{color:var(--muted);font-size:15.5px;max-width:40ch}
.vb-page .vb-w.wrb-head{margin-bottom:clamp(30px,3.4vw,52px);padding-bottom:22px;border-bottom:1px solid var(--ink)}
.vb-page .vb-w.wrb-head > .vb-row{align-items:end}
.vb-page .vb-w.wrb-head .vb-col:last-child:not(:first-child){align-items:flex-end}
.vb-page .vb-w.wrb-eyebrow{margin-bottom:14px}
.vb-page .vb-w.wrb-eyebrow .vb-h{display:inline-flex;align-items:baseline;gap:10px}
.vb-page .vb-w.wrb-eyebrow .vb-h em{order:-1;font:italic 400 19px/1 var(--serif);letter-spacing:0;text-transform:none;color:var(--brand)}
.vb-page .vb-w.wrb-eyebrow.eyebrow-light .vb-h em{color:rgba(251,248,241,.7)}
.vb-page .vb-w.wrb-more .vb-btn{min-height:0;height:auto;padding:0;border:0;border-radius:0;background:none;box-shadow:none;font:500 12.5px/1 var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--brand)}
.vb-page .vb-w.wrb-more-light .vb-btn{color:var(--brass-soft)}
.vb-page .vb-w.wrb-more .vb-btn:hover{background:none;transform:none}
/* buttons */
.vb-page .vb-w.wrb-btn .vb-btn{min-height:52px;padding:0 26px;border:0;border-radius:2px;font:600 15px/1 var(--sans);background:var(--ink);color:var(--sheet);box-shadow:none;transition:background .25s}
.vb-page .vb-w.wrb-btn .vb-btn:hover{background:var(--brand);transform:none;filter:none}
.vb-page .vb-w.wrb-btn-light .vb-btn{background:var(--sheet);color:var(--ink)}
.vb-page .vb-w.wrb-btn-light .vb-btn:hover{background:var(--brass-soft);color:var(--ink)}
/* hero: the column is the sheet */
.vb-page .vb-s.hero{position:relative;isolation:isolate;overflow:hidden}
.vb-page .vb-col.sheet{display:block}
/* the clip and line numbers belong to the sheet, not to their widget */
.vb-page .vb-col.sheet .vb-w,.vb-page .vb-col.sheet .vb-w > div{position:static}
.vb-page .vb-col.sheet .qb,.vb-page .vb-col.sheet .qb-f{position:relative}
.vb-page .vb-col.sheet > .vb-w + .vb-w{margin-top:0}
.vb-page .vb-w.hero-title{font:400 clamp(40px,4.4vw,64px)/.98 var(--serif);letter-spacing:-.025em}
.vb-page .vb-w.hero-title em{color:var(--brand)}
.vb-page .vb-w.hero-text{margin-top:16px}
.vb-page .vb-w.footnote{margin-top:16px;padding-top:10px;border-top:1px solid var(--line)}
.vb-page .vb-w.footnote p::before{content:"1";position:relative;top:-.4em;margin-right:3px;font-size:.75em;font-weight:700;color:var(--brand)}
/* stats strip: native stat widgets */
.vb-page .vb-w.hero-stats{display:block;border:0}
.vb-page .vb-w.hero-stats > .vb-row{gap:0;border-top:1px solid var(--ink);border-bottom:1px solid var(--ink)}
.vb-page .vb-w.hero-stats .vb-col{padding:18px 24px 16px}
.vb-page .vb-w.hero-stats .vb-col + .vb-col{border-left:1px solid var(--line-2)}
.vb-page .vb-w.hero-stats .vb-stat{display:grid;grid-template-columns:auto 1fr;align-items:center;gap:4px 16px;text-align:left}
.vb-page .vb-w.hero-stats .vb-stat-n{font:400 clamp(34px,3.2vw,48px)/1 var(--serif);letter-spacing:-.02em;color:var(--ink)}
.vb-page .vb-w.hero-stats .vb-stat-s{color:var(--brand);font-style:italic}
.vb-page .vb-w.hero-stats .vb-stat-l{margin:0;max-width:18ch;font:400 11.5px/1.45 var(--mono);letter-spacing:.05em;text-transform:uppercase;color:var(--muted);opacity:1}
/* urgent */
.vb-page .vb-s.urgent .vb-w.wrb-h2{color:var(--sheet)}
.vb-page .vb-s.urgent .vb-w.wrb-h2 em{display:block;color:#f0a593}
.vb-page .vb-s.urgent .vb-w.wrb-lead{margin-top:20px;max-width:46ch;font-size:18px;color:rgba(251,248,241,.8)}
/* fee models: three native columns */
.vb-page .vb-w.fee-models{display:block;border:0}
.vb-page .vb-w.fee-models > .vb-row{gap:0;border:1px solid var(--ink)}
.vb-page .vb-col.fee{padding:30px 30px 28px;gap:12px}
.vb-page .vb-col.fee + .vb-col.fee{border-left:1px solid var(--ink)}
.vb-page .vb-w.wrb-fee-k{font:500 11px/1 var(--mono);letter-spacing:.14em;text-transform:uppercase;color:var(--brand)}
.vb-page .vb-w.wrb-fee-h{font:400 30px/1.06 var(--serif);letter-spacing:-.015em}
.vb-page .vb-w.wrb-fee-p{color:var(--ink-2);font-size:15.5px}
.vb-page .vb-w.wrb-fee-eg{margin-top:auto;padding-top:16px;font:italic 400 18px var(--serif);color:var(--muted)}
.vb-page .vb-col.fee-feat{background:var(--ink);color:var(--sheet)}
.vb-page .vb-col.fee-feat .wrb-fee-k{color:var(--brass)}
.vb-page .vb-col.fee-feat .wrb-fee-h em{color:#f0a593}
.vb-page .vb-col.fee-feat .wrb-fee-p{color:rgba(251,248,241,.78)}
.vb-page .vb-col.fee-feat .wrb-fee-eg{color:var(--brass-soft)}
/* results: native headings and texts */
.vb-page .vb-s.results-band .vb-w.wrb-head{border-color:rgba(251,248,241,.35)}
.vb-page .vb-s.results-band .vb-w.wrb-h2 em{color:var(--brass-soft)}
.vb-page .vb-w.wrb-results > .vb-row{gap:0 56px}
.vb-page .vb-w.wrb-results .vb-col{gap:0}
.vb-page .vb-w.wrb-rno{margin-top:24px;font:400 11.5px/1 var(--mono);letter-spacing:.06em;color:var(--brass)}
.vb-page .vb-w.wrb-rh{margin-top:8px;font:400 clamp(30px,3vw,42px)/1.06 var(--serif);color:#fff;letter-spacing:-.02em}
.vb-page .vb-w.wrb-rb{margin-top:6px;padding-bottom:24px;border-bottom:1px solid rgba(251,248,241,.2);color:rgba(251,248,241,.74);font-size:15px}
.vb-page .vb-w.results-note{margin-top:24px;font:400 11.5px/1.5 var(--mono);letter-spacing:.04em;color:rgba(251,248,241,.55)}
/* promises: four native columns */
.vb-page .vb-w.wrb-promises > .vb-row{gap:0}
.vb-page .vb-w.wrb-promises .vb-col{padding:6px 26px 0 0}
.vb-page .vb-w.wrb-promises .vb-col + .vb-col{padding-left:26px;border-left:1px solid var(--line-2)}
.vb-page .vb-w.wrb-promise-h{margin:20px 0 10px;font:400 24px/1.1 var(--serif)}
.vb-page .vb-w.wrb-promise-p{color:var(--ink-2);font-size:15px}
/* testimony: native testimonials */
.vb-page .vb-w.wrb-reviews > .vb-row{gap:0;border-top:1px solid var(--line-2)}
.vb-page .vb-w.wrb-reviews .vb-col{gap:0;padding:0 30px}
.vb-page .vb-w.wrb-reviews .vb-col:first-child{padding-left:0}
.vb-page .vb-w.wrb-reviews .vb-col + .vb-col{border-left:1px solid var(--line-2)}
.vb-page .wrb-review .vb-quote{display:flex;flex-direction:column;gap:18px;padding:34px 0 30px;border:0;border-radius:0;background:none;box-shadow:none}
.vb-page .wrb-review .vb-quote::before{content:"\201C";font:italic 400 76px/.6 var(--serif);color:var(--brand);height:28px}
.vb-page .wrb-review .vb-stars{display:none}
.vb-page .wrb-review blockquote{margin:0;font:400 22px/1.4 var(--serif);color:var(--ink)}
.vb-page .wrb-review figcaption b{font:500 11.5px/1.4 var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--muted)}
.vb-page .wrb-review figcaption small{font:400 11px var(--mono);letter-spacing:.06em;text-transform:uppercase;color:var(--muted)}
/* office: two native columns */
.vb-page .vb-w.office-grid{display:block;border:0;background:none}
.vb-page .vb-w.office-grid > .vb-row{gap:0;border:1px solid var(--ink);background:var(--sheet)}
.vb-page .vb-col.office-card{padding:clamp(30px,4vw,56px)}
.vb-page .vb-col.office-hours{border-left:1px solid var(--ink)}
.vb-page .vb-w.wrb-office-h{font:400 clamp(34px,3.8vw,54px)/1.06 var(--serif);letter-spacing:-.025em}
/* FAQ: native accordion */
.vb-page .vb-w.wrb-faq{max-width:900px}
.vb-page .vb-w.wrb-faq .vb-acc{border:0}
.vb-page .vb-w.wrb-faq .vb-acc-i{border:0;border-bottom:1px solid var(--line-2);border-radius:0;background:none;margin:0}
.vb-page .vb-w.wrb-faq summary{display:flex;justify-content:space-between;align-items:center;gap:24px;padding:24px 0;list-style:none;cursor:pointer;font:400 clamp(21px,2vw,26px)/1.25 var(--serif);color:var(--ink)}
.vb-page .vb-w.wrb-faq summary::-webkit-details-marker{display:none}
.vb-page .vb-w.wrb-faq .vb-acc-x{position:relative;flex:none;width:36px;height:36px;border:1px solid var(--line-2);border-radius:50%;background:none;transform:none!important;transition:background .25s}
.vb-page .vb-w.wrb-faq .vb-acc-x::before,.vb-page .vb-w.wrb-faq .vb-acc-x::after{content:"";position:absolute;left:11px;right:11px;top:50%;width:auto;height:1.5px;margin-top:-.75px;background:var(--brand);border:0;transform:none;transition:transform .35s var(--ease)}
.vb-page .vb-w.wrb-faq .vb-acc-x::after{transform:rotate(90deg)}
.vb-page .vb-w.wrb-faq details[open] .vb-acc-x{background:var(--brand);border-color:var(--brand)}
.vb-page .vb-w.wrb-faq details[open] .vb-acc-x::before,.vb-page .vb-w.wrb-faq details[open] .vb-acc-x::after{background:#fff}
.vb-page .vb-w.wrb-faq details[open] .vb-acc-x::after{transform:rotate(0)}
.vb-page .vb-w.wrb-faq .vb-acc-a{padding:0 60px 26px 0;color:var(--ink-2)}
/* notes: native posts */
.vb-page .wrb-posts .vb-posts{gap:0 32px}
.vb-page .wrb-posts .vb-pc{position:relative;display:flex;flex-direction:column;gap:10px;padding:0 0 28px;border:0;border-top:1px solid var(--ink);border-radius:0;background:none;box-shadow:none}
.vb-page .wrb-posts .vb-pc-img{aspect-ratio:16/10;overflow:hidden;margin-top:18px;background:var(--paper-2);border-radius:0}
.vb-page .wrb-posts .vb-pc-img img{width:100%;height:100%;object-fit:cover;filter:grayscale(.35);transition:transform .7s var(--ease),filter .5s}
.vb-page .wrb-posts .vb-pc:hover .vb-pc-img img{transform:scale(1.04);filter:none}
.vb-page .wrb-posts .vb-pc > :not(.vb-pc-img){padding:0!important}
.vb-page .wrb-posts h3{margin-top:8px;font:400 26px/1.15 var(--serif)}
.vb-page .wrb-posts h3 a{text-decoration:none}
.vb-page .wrb-posts h3 a::after{content:"";position:absolute;inset:0}
.vb-page .wrb-posts .vb-pc:hover h3{color:var(--brand)}
.vb-page .wrb-posts p{color:var(--ink-2);font-size:15px;opacity:1}
.vb-page .wrb-posts .vb-pc-tag,.vb-page .wrb-posts .vb-pc-meta{order:-1;font:400 11px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--muted);opacity:1}
.vb-page .wrb-posts .vb-pc-tag{color:var(--brand);margin-bottom:-10px}
.vb-page .wrb-posts .vb-pc-img{order:-2}
.vb-page .wrb-posts .vb-pc-more{position:relative;z-index:1;margin-top:auto;padding-top:8px!important;font:500 11px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--brand)!important}
/* closing: a column */
.vb-page .vb-col.closing-card{align-items:center;gap:0}
.vb-page .vb-w.wrb-close-h{margin:12px auto 0;font:400 clamp(30px,3.8vw,54px)/1.06 var(--serif);max-width:20ch;text-align:center;color:var(--sheet)}
.vb-page .vb-w.wrb-close-h em{color:#f0a593}
.vb-page .vb-w.wrb-close-p{margin:18px auto 34px;max-width:48ch;text-align:center;color:rgba(251,248,241,.78);font-size:18px}
@media (max-width:1100px){
  .vb-page .vb-w.wrb-head .vb-col:last-child:not(:first-child){align-items:flex-start}
  .vb-page .vb-w.wrb-promises > .vb-row{display:grid;grid-template-columns:1fr 1fr;row-gap:36px}
  .vb-page .vb-w.wrb-promises .vb-col:nth-child(3){padding-left:0;border-left:0}
  .vb-page .vb-col.office-hours{border-left:0;border-top:1px solid var(--ink)}
}
@media (max-width:880px){
  .vb-page .vb-col.fee + .vb-col.fee{border-left:0;border-top:1px solid var(--ink)}
  .vb-page .vb-w.wrb-reviews .vb-col{padding:0}
  .vb-page .vb-w.wrb-reviews .vb-col + .vb-col{border-left:0}
}
@media (max-width:760px){
  .vb-page .vb-w.hero-stats > .vb-row{display:grid;grid-template-columns:1fr 1fr}
  .vb-page .vb-w.hero-stats .vb-col:nth-child(3){border-left:0}
  .vb-page .vb-w.hero-stats .vb-col:nth-child(n+3){border-top:1px solid var(--line-2)}
  .vb-page .vb-w.hero-stats .vb-stat{grid-template-columns:1fr}
  .vb-page .vb-w.wrb-promises > .vb-row{grid-template-columns:1fr}
  .vb-page .vb-w.wrb-promises .vb-col + .vb-col{padding-left:0;border-left:0;border-top:1px solid var(--line-2);padding-top:24px}
}
"""


def eyebrow(n, label, light=False):
    # "Practice areas|§ 1": the accent part (the section mark) is drawn first by CSS order
    return heading(f'{label} |§ {n}', 'p', f'eyebrow wrt wrb-eyebrow{" eyebrow-light" if light else ""}')


def head(n, label, title, note=None, extra=None):
    left = [eyebrow(n, label), heading(title, 'h2', 'wrb-h2 wrt')]
    right = []
    if note:
        right.append(text(f'<p>{note}</p>', 'wrb-note wrt'))
    if extra:
        right.append(extra)
    return inner([col(left, w=8)] + ([col(right, w=4)] if right else []), cls='wrb-head', gap=32, valign='bottom')


def build():
    icons = {k: ic(k) for k in ['alert', 'users', 'doc', 'briefcase', 'scales', 'bandage', 'globe', 'chat', 'arrow']}
    live = LIVE_JS % {'icons': json.dumps(icons)}
    js = ("(function(){var run=function(){if(document.querySelector('script[src*=\"js/whereas.js\"]'))return;\n"
          + theme_js('whereas', 'whereas.js') + "\n};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run);else run();})();")
    S = [design('Whereas', FONTS, prefix_css(theme_css('whereas')), js + '\n' + live, '', ADAPT)]

    # I · hero: the column is the sheet of pleading paper
    lines = ''.join(f'<li>{i}</li>' for i in range(1, 29))
    sheet_top = ('<svg class="clip" viewBox="0 0 26 74" aria-hidden="true"><defs><linearGradient id="wr-brass" x1="0" x2="1"><stop offset="0" stop-color="#8d6b33"/><stop offset=".45" stop-color="#e6cf98"/><stop offset="1" stop-color="#a1803f"/></linearGradient></defs><path d="M7 20V8a6 6 0 0 1 12 0v52a9 9 0 0 1-18 0V14"/></svg>'
                 f'<ol class="sheet-lines" aria-hidden="true">{lines}</ol>'
                 '<div class="caption" aria-hidden="true"><div class="cap-left"><span>In the matter of</span><b>You,</b><span>— and —</span><b>The problem.</b></div>'
                 '<div class="cap-right"><span>No.</span><b data-case-no>2026-0001</b><span>Request for consultation</span></div></div>')
    qb = (f'<form class="qb" action="/book/" method="get" data-quick-book data-wr-live aria-label="Book a consultation">'
          '<label class="qb-f"><span class="qb-l">What\'s it about?</span><select name="service" data-qb-service data-wr-qb-services><option value="/book/">All consultations</option></select></label>'
          '<label class="qb-f"><span class="qb-l">With</span><select name="staff" data-qb-staff data-wr-qb-staff><option value="">The right lawyer</option></select></label>'
          f'<button class="btn btn-lg qb-go" type="submit"><span>Book</span>{ic("arrow")}</button></form>')
    meta = (f'<div class="hero-meta"><a class="hero-call" href="{TEL}">{ic("phone")}<span>{PHONE}</span></a>'
            f'<span class="hero-point">{ic("lock")} Confidential</span><span class="hero-point">{ic("video")} In person or video</span></div>')
    art = ('<div class="hero-art">'
           '<figure class="exhibit" data-wr-exhibit data-wr-live><img src="" alt="" fetchpriority="high"><span class="exhibit-tag">Exhibit A</span><figcaption></figcaption></figure>'
           '<a class="seal" href="#firm" aria-label="About the firm"><svg viewBox="0 0 160 160" aria-hidden="true"><defs><path id="wr-ring" d="M80 80m-58 0a58 58 0 1 1 116 0a58 58 0 1 1-116 0"/></defs>'
           '<circle cx="80" cy="80" r="76" class="seal-ring"/><circle cx="80" cy="80" r="44" class="seal-ring"/><text><textPath href="#wr-ring" textLength="362">HALLORAN &amp; VEY ✦ EST. 2004 ✦ COUNSEL AT LAW ✦</textPath></text></svg><span class="seal-core">§</span></a>'
           f'<a class="float-card float-urgent" href="{URGENT}" data-next-slot="{URGENT}"><span class="float-ic"><span class="ping" aria-hidden="true"></span>{ic("alert")}</span><span><small>Arrested? Next defense lawyer</small><b data-slot-label>Checking…</b></span><span class="float-go" aria-hidden="true">{ic("arrow")}</span></a>'
           '<a class="float-card float-team" href="#lawyers"><span class="faces" data-wr-faces data-wr-live></span><span><small>Choose who you see</small><b>Our lawyers</b></span></a></div>')
    S.append(section([
        col([raw(sheet_top, 'wrb-sheet-top'),
             heading('Clear counsel, |when it matters most', 'h1', 'hero-title wrt'),
             text("<p>Family, estates, business, employment, injury, immigration and criminal defense. Tell us what's happening, choose the lawyer you'd like to see, and book a consultation in a minute — in person or by video.</p>", 'hero-text wrt'),
             block('wr-quick-book', 'wrb-qb'), raw(meta, 'wrb-meta'),
             text("<p>Booking does not make us your lawyers until we both agree in writing. Please keep confidential details for the meeting — we check for conflicts of interest first.</p>", 'footnote wrt')], w=8, cls='sheet'),
        col([block('wr-hero-art', 'wrb-art')], w=4),
    ], cls='hero', pt=48, pb=0, gap=56, valign='center', width=1240))

    stats = [('20', '+', 'years in practice'), ('4,800', '+', 'clients represented'), ('5', None, 'lawyers, one team'), ('24/7', None, 'line for arrests')]
    S.append(section([col([inner([col([stat(n, l, suffix=sfx)]) for n, sfx, l in stats], cls='hero-stats', gap=0)])], pt=30, pb=0, width=1240))

    # II · practice areas
    S.append(section([col([head(1, 'Practice areas', "What's |happening?", 'Choose the closest match. Every consultation starts with listening — and an honest view of whether you need a lawyer at all.'),
                           block('wr-areas', 'wrb-areas')])],
                     pt=110, pb=0, width=1240, anchor='areas'))

    # III · arrested
    rights = ('<ol class="rights"><li><span><b>Stay calm and polite.</b> Say: “I want to speak to a lawyer.” Then stop talking.</span></li>'
              '<li><span><b>Don\'t discuss the case</b> with anyone — calls and texts from jail are recorded.</span></li>'
              '<li><span><b>Don\'t consent to searches</b>, and don\'t sign anything until we\'ve spoken.</span></li></ol>')
    slot = (f'<div class="slot-card" data-next-slot="{URGENT}"><p class="slot-k">Next free defense consultation</p><p class="slot-day" data-slot-day>Today</p><p class="slot-time" data-slot-time>Next free time, live from booking</p>'
            f'<a class="btn btn-lg btn-block" data-slot-link href="{URGENT}">Take this time {ic("arrow")}</a>'
            f'<a class="btn btn-ghost btn-block" href="{URGENT_TEL}">{ic("phone")} 24 hours: {URGENT_PHONE}</a>'
            '<p class="slot-note">Free and confidential. If someone is in danger, call 911.</p></div>')
    S.append(section([
        col([eyebrow(2, 'Criminal defense', True), heading('Arrested or charged? |Say nothing. Call us.', 'h2', 'wrb-h2 wrt'),
             text('<p>The first hours matter most. A defense lawyer can speak to you today — and often be at the station or court the same day.</p>', 'wrb-lead wrt'),
             raw(rights)], w=7),
        col([raw(slot)], w=5),
    ], cls='urgent', pt=96, pb=96, gap=80, valign='center', width=1240, anchor='urgent'))

    # IV · fees
    fees = [('Flat fee', 'One price, agreed up front', 'Wills and trusts, business formation, uncontested divorce and most immigration filings.', 'e.g. a will from $650', ''),
            ('Contingency', 'No win, |no fee', "Personal injury and most employment claims. We're paid a share of what we recover — nothing if we don't.", 'Free case evaluation', ' fee-feat'),
            ('Hourly', 'Billed in six-minute units', 'Contested family matters, business disputes and litigation — with a written estimate and monthly statements.', 'From $295 an hour', '')]
    fee_cols = [col([heading(k, 'p', 'wrb-fee-k wrt'), heading(h, 'h3', 'wrb-fee-h wrt'), text(f'<p>{p}</p>', 'wrb-fee-p wrt'), heading(e, 'p', 'wrb-fee-eg wrt')], cls='fee' + x) for k, h, p, e, x in fees]
    S.append(section([col([head(3, 'Fees', 'What it costs, |in writing.', "Before any work starts you get an engagement letter with the fee, what it covers and what it doesn't. No surprises at the end of the month."),
                           inner(fee_cols, cls='fee-models', gap=0, valign='stretch'),
                           block('wr-ledger', 'wrb-ledger')])],
                     pt=110, pb=0, width=1240, anchor='fees'))

    # V · lawyers
    S.append(section([col([head(4, 'The lawyers', 'The people |in your corner.', "You'll work with the lawyer you meet — not be handed to someone junior. Choose them when you book."),
                           block('wr-lawyers', 'wrb-lawyers')])],
                     pt=110, pb=0, width=1240, anchor='lawyers'))

    # VI · results
    results = [('$1.2 million', 'Settlement for a cyclist seriously injured by a delivery van. Personal injury · 2026'),
               ('Charges dismissed', 'Felony charges dropped before trial after suppression of an unlawful search. Criminal defense · 2026'),
               ('Joint custody, agreed', 'A parenting plan reached in mediation after a contested year, without a trial. Family law · 2025'),
               ('$340,000', 'Recovered for a warehouse manager fired after reporting safety violations. Employment · 2025')]
    rcols = []
    for half in (results[0::2], results[1::2]):
        items = []
        for t, d in half:
            n = results.index((t, d)) + 1
            items += [heading(f'No. {n:02d}', 'p', 'wrb-rno wrt'), heading(t, 'h3', 'wrb-rh wrt'), text(f'<p>{d}</p>', 'wrb-rb wrt')]
        rcols.append(col(items))
    rhead = inner([col([eyebrow(5, 'Results', True), heading('A record, not a promise.', 'h2', 'wrb-h2 wrt')], w=8),
                   col([button('All results →', '/results/', 'wrb-more wrb-more-light', align='right')], w=4)], cls='wrb-head', gap=32, valign='bottom')
    S.append(section([col([rhead, inner(rcols, cls='wrb-results', gap=56),
                           heading('Prior results do not guarantee a similar outcome. Every case is different.', 'p', 'results-note wrt')])],
                     cls='results-band', pt=96, pb=96, width=1240))

    # VII · promises
    promises = [('I.', 'We listen first', "Your consultation is about your situation, not a sales pitch. You'll leave knowing your options — even if the best one doesn't involve us."),
                ('II.', 'We check for conflicts', 'Before you share anything confidential, we make sure we can act for you without a conflict of interest.'),
                ('III.', 'Fees in writing', "An engagement letter sets out the fee, the scope and what happens if things change. You sign only when it's clear."),
                ('IV.', "You're never chasing us", 'A reply within one working day, a written update at every step and a direct line to your lawyer.')]
    S.append(section([col([head(6, 'How we work', 'Four promises, |kept.'),
                           inner([col([heading(r, 'p', 'roman wrt'), heading(h, 'h3', 'wrb-promise-h wrt'), text(f'<p>{p}</p>', 'wrb-promise-p wrt')]) for r, h, p in promises],
                                 cls='wrb-promises', gap=0)])], pt=110, pb=0, width=1240, anchor='firm'))

    # VIII · testimony
    reviews = [('Margaret got me through the worst year of my life with patience and a sense of humour. I always knew what was happening and what it would cost.', 'R. T.', 'Family law'),
               ('My son was arrested on a Friday night. James called back within twenty minutes and was at the station by eleven.', 'D. M.', 'Criminal defense'),
               ('Elena explained every form in Spanish and never once made me feel rushed. Our green card arrived in nine months.', 'A. G.', 'Immigration'),
               ('Daniel read our partnership agreement and found three problems that would have cost us dearly. Worth every cent.', 'S. K.', 'Business'),
               ("Robert came to my mother's care home to sign her will. Kind, precise and a fixed fee.", 'P. L.', 'Estates'),
               ("The free review told me honestly I had a good case. They didn't charge a thing until it settled.", 'M. O.', 'Personal injury')]
    q = [quote(a, b, c, cls='wrb-review') for a, b, c in reviews]
    S.append(section([col([head(7, 'Testimony', "In our clients' words."),
                           inner([col(q[i::3]) for i in range(3)], cls='wrb-reviews', gap=0)])], pt=110, pb=0, width=1240))

    # IX · the office
    card = [eyebrow(8, 'The office'), heading('Come in, |or call from anywhere.', 'h2', 'wrb-office-h wrt'),
            raw(f'<p class="office-addr">{ic("pin")}<span>{ADDRESS}<a href="{MAP}">Directions {ic("arrow")}</a></span></p>'
                f'<ul class="ticks"><li>{ic("video")} Video consultations for every practice area</li><li>{ic("globe")} We consult in English and Spanish</li>'
                f'<li>{ic("access")} Step-free access, accessible restroom</li><li>{ic("home")} Home and hospital visits when you can\'t come in</li></ul>')]
    hours = raw(f'<div class="office-hours-in"><h3>Office hours</h3><ul class="hours-list hours-list-dark">{hours_li(HOURS)}</ul>'
                f'<p class="office-urgent">{ic("alert")} Arrests and emergencies, any hour: <a href="{URGENT_TEL}">{URGENT_PHONE}</a></p></div>')
    S.append(section([col([inner([col(card, w=7, cls='office-card'), col([hours], w=5, cls='office-hours')], cls='office-grid', gap=0, valign='stretch')])],
                     pt=110, pb=0, width=1240, anchor='office'))

    # X · questions
    faqs = [('Is the first consultation free?', 'Many are: the 15-minute case review, injury, employment, criminal defense and will-planning consultations are free. Others have a fixed fee, shown before you book.'),
            ('Does booking make you my lawyer?', "No. We become your lawyers only when we both sign an engagement letter. Until then, please don't send confidential documents or details — we check for conflicts of interest first."),
            ('Why do you ask who else is involved?', "We can't act for you if we already act for the other side. The names let us check before you tell us anything confidential."),
            ('How much will my case cost?', "We tell you in writing before work starts: a flat fee, an hourly estimate or a contingency percentage. You'll get monthly statements on hourly work."),
            ('Can we meet by video?', 'Yes — every practice area. Immigration consultations are video-only, and we make home and hospital visits when you can\'t come in.'),
            ('Someone I love has been arrested. What do I do?', 'Call our 24-hour line. Tell them not to discuss the case with anyone, including on jail phones, which are recorded.')]
    S.append(section([col([head(9, 'Questions', 'Before you |book.'), accordion(faqs, cls='wrb-faq')])], pt=110, pb=0, width=1240))

    # XI · notes
    S.append(section([col([head(10, 'Notes', 'Plain answers to |legal questions.'), posts(None, 'post', 3, 'newest', 'cards', 3, cls='wrb-posts', read_more='Read the note', show_tags=True, show_meta=True)])],
                     pt=110, pb=0, width=1240))

    # XII · closing
    S.append(section([col([heading('Whereas', 'p', 'closing-whereas wrt'),
                           heading('every case begins |with a conversation,', 'h2', 'wrb-close-h wrt'),
                           text("<p>now, therefore, let's have one. Book a consultation — most are free, and all are confidential.</p>", 'wrb-close-p wrt'),
                           button('Book a consultation', '/book/', 'wrb-btn wrb-btn-light', size='l', **ARROW)], cls='closing-card')],
                     cls='closing', pt=110, pb=120, width=1240))
    return layout(S)


if __name__ == '__main__':
    print(write(sys.argv[1] if len(sys.argv) > 1 else os.path.join(THEMES, 'whereas', 'builder', 'whereas-homepage.json'), build()))
