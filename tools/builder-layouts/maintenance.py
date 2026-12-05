"""The premade designs of Tools → Maintenance & Coming soon.

Each design is a page-builder layout, written to
crates/vuuut-core/assets/maintenance/<key>.json and embedded by
vuuut_core::maintenance::PREMADE. Using one copies it into a builder template
of kind "maintenance", which opens in the builder's own editor.

    python3 tools/builder-layouts/maintenance.py

Rules (from README.md, adapted to pages that are not a theme's homepage):
- every word, number, link and photo is a native widget the sidebar edits;
- colours, fonts, backgrounds and sizes are the widgets' own settings, so the
  panels work; the page CSS only adds what no panel has (glows, grids, glass),
  scoped under .vb-page;
- countdowns carry a placeholder date: the tool points every countdown at the
  end time set in the tool, and that is what visitors count down to.
"""
import json, os

OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'crates', 'vuuut-core', 'assets', 'maintenance'))
UNTIL = '2027-01-01T09:00'
IMG = 'https://images.unsplash.com/{}?auto=format&fit=crop&w=2400&q=80'


def w(t, **s):
    return {'t': t, 's': {k: v for k, v in s.items() if v is not None}}

def col(items, **s):
    return {'s': s, 'items': items}

def section(cols, **s):
    base = {'layout': 'boxed', 'stack': 'tablet'}
    base.update(s)
    return {'s': base, 'cols': cols}

def inner(cols, **s):
    base = {'stack': 'mobile'}
    base.update(s)
    return {'t': 'inner', 's': base, 'cols': cols}

def doc(sections, page):
    return {'v': 2, 'page': page, 'sections': sections}

def social(colour, size=20, nets=('instagram', 'x', 'linkedin'), **kw):
    hrefs = {'instagram': 'https://instagram.com/', 'x': 'https://x.com/', 'linkedin': 'https://linkedin.com/',
             'facebook': 'https://facebook.com/', 'youtube': 'https://youtube.com/', 'github': 'https://github.com/'}
    return w('social', items=[{'net': n, 'href': hrefs[n]} for n in nets], size=size, colours='custom', colour=colour, **kw)


# ── 1. Aurora — coming soon ─────────────────────────────────────────────────
def aurora():
    css = """
.vb-page .mx-aurora{isolation:isolate;overflow:hidden}
.vb-page .mx-aurora::before,.vb-page .mx-aurora::after{content:"";position:absolute;z-index:-1;width:62vmax;height:62vmax;border-radius:50%;filter:blur(90px);opacity:.55;pointer-events:none}
.vb-page .mx-aurora::before{background:radial-gradient(circle,#7c5cff 0%,transparent 62%);top:-28vmax;left:-14vmax;animation:mx-drift 18s ease-in-out infinite alternate}
.vb-page .mx-aurora::after{background:radial-gradient(circle,#2de2c4 0%,transparent 60%);bottom:-30vmax;right:-16vmax;animation:mx-drift 22s ease-in-out infinite alternate-reverse}
@keyframes mx-drift{to{transform:translate(8vmax,6vmax) scale(1.12)}}
.vb-page .mx-pill{display:block;width:fit-content;margin-left:auto;margin-right:auto;padding:7px 16px;border-radius:999px;border:1px solid #ffffff2e;background:#ffffff12;backdrop-filter:blur(10px)}
.vb-page .mx-glass .vb-cd-u{backdrop-filter:blur(14px);border:1px solid #ffffff1f}
.vb-page .mx-glass-form input{background:#ffffff10;border-color:#ffffff2a;color:#fff}
.vb-page .mx-glass-form input::placeholder{color:#ffffff99}
@media (prefers-reduced-motion:reduce){.vb-page .mx-aurora::before,.vb-page .mx-aurora::after{animation:none}}
"""
    return doc([
        section([col([
            w('site-logo', height=36, align='center', show='auto', font='sora', fs=22, fw='700'),
            w('spacer', height=56, height_m=32),
            w('heading', text='Launching soon', tag='p', align='center', font='sora', fs=13, fw='600', ls=18, tt='uppercase', colour='#c9c3ff', **{'class': 'mx-pill'}),
            w('heading', text='Something |extraordinary is on its way', tag='h1', align='center', font='sora', size=72, size_t=56, size_m=40, weight='700', lh=11, ls=-2, colour='#ffffff', gradient='#9fd8ff', margin='18 0 0 0'),
            w('text', html='<p>We are putting the finishing touches on a new home for our stories, ideas and community. Leave your email and be the first through the door.</p>', align='center', size=19, size_m=17, colour='#ffffffb3', font='inter', margin='8 0 0 0', self_align='center', width_mode='custom', width_px=620),
            w('spacer', height=28),
            w('countdown', until=UNTIL, labels=True, style='boxes', show_days='on', box_bg='#ffffff14', digit_colour='#ffffff', align='center', font='sora', expired='We are live — refresh the page.', **{'class': 'mx-glass'}),
            w('spacer', height=32),
            w('signup', layout='inline', placeholder='you@example.com', button='Notify me', success='You are on the list. See you at launch!', align='center', colour='#7c5cff', note='No spam. One email when we open.', **{'class': 'mx-glass-form'}),
            w('spacer', height=40),
            social('#ffffffcc', 20, align='center'),
        ], align='center')], min_h=100, valign='center', width=900, pt=72, pb=72, bg='gradient', bg_colour='#0b1026', bg_colour2='#1a1145', bg_angle=160, colour='#ffffff', **{'class': 'mx-aurora'}),
    ], {'bg_colour': '#0b1026', 'colour': '#ffffff', 'font': 'inter', 'hfont': 'sora', 'css': css.strip()})


# ── 2. Broadsheet — coming soon ─────────────────────────────────────────────
def broadsheet():
    css = """
.vb-page .mx-rule-top{border-top:3px solid #1d1a16;padding-top:18px}
.vb-page .mx-dateline{display:flex;justify-content:space-between}
.vb-page .mx-press .vb-h em{font-style:italic;color:#b4432c}
.vb-page .mx-paper-form input{background:#fffdf8;border-color:#1d1a1633;border-radius:0}
.vb-page .mx-paper-form button{border-radius:0}
"""
    return doc([
        section([
            col([w('site-logo', height=30, show='auto', font='fraunces', fs=26, fw='800')], w=6),
            col([w('heading', text='Vol. 1 · No. 1 · Coming soon', tag='p', align='right', align_m='left', font='dm-sans', fs=12, fw='600', ls=14, tt='uppercase', colour='#6b6259')], w=6, valign='center'),
        ], width=1200, pt=28, pb=18, bg='colour', bg_colour='#f3ede3', border_style='solid', border_w='0 0 1 0', border_colour='#1d1a1626'),
        section([
            col([
                w('heading', text='The first edition', tag='p', font='dm-sans', fs=13, fw='700', ls=16, tt='uppercase', colour='#b4432c'),
                w('heading', text='Something new is being |written.', tag='h1', font='fraunces', size=104, size_t=76, size_m=52, weight='800', lh=10, ls=-3, colour='#1d1a16', margin='14 0 0 0', **{'class': 'mx-press'}),
                w('text', html='<p>Independent reporting, long reads worth your evening and a weekly letter from the editor. The presses start soon — sign up and the first issue lands in your inbox the morning we open.</p>', font='source-serif', size=21, size_m=18, colour='#3b352f', margin='22 0 0 0', width_mode='custom', width_px=640),
                w('spacer', height=30),
                w('signup', layout='inline', placeholder='Your email address', button='Reserve my copy', success='Reserved. Watch your inbox.', colour='#1d1a16', note='Free to read. Unsubscribe in one click.', **{'class': 'mx-paper-form'}),
            ], w=7, gap=8),
            col([
                w('heading', text='Press begins in', tag='p', font='dm-sans', fs=12, fw='700', ls=16, tt='uppercase', colour='#6b6259', **{'class': 'mx-rule-top'}),
                w('countdown', until=UNTIL, labels=True, style='minimal', show_days='on', digit_colour='#1d1a16', align='left', font='fraunces', expired='The first edition is out.'),
                w('spacer', height=26),
                w('heading', text='In the first issue', tag='p', font='dm-sans', fs=12, fw='700', ls=16, tt='uppercase', colour='#6b6259', **{'class': 'mx-rule-top'}),
                w('list', icon='number', items=[{'text': 'The long read: a year inside the city’s night markets'}, {'text': 'Essays from twelve new voices'}, {'text': 'The editor’s letter, every Sunday'}], divider=True, gap=12, font='source-serif', size=17, icon_colour='#b4432c'),
            ], w=5, gap=10),
        ], width=1200, gap=72, valign='top', min_h=78, pt=64, pb=72, bg='colour', bg_colour='#f3ede3', colour='#1d1a16'),
        section([
            col([w('heading', text='© Your publication · Printed with care', tag='p', font='dm-sans', fs=13, colour='#6b6259')], w=8),
            col([social('#1d1a16', 18, align='right', align_m='left')], w=4),
        ], width=1200, pt=22, pb=26, bg='colour', bg_colour='#f3ede3', border_style='solid', border_w='1 0 0 0', border_colour='#1d1a1626'),
    ], {'bg_colour': '#f3ede3', 'colour': '#1d1a16', 'font': 'source-serif', 'hfont': 'fraunces', 'css': css.strip()})


# ── 3. Horizon — coming soon ────────────────────────────────────────────────
def horizon():
    css = """
.vb-page .mx-horizon-form input{background:#ffffff1f;border-color:#ffffff4d;color:#fff;backdrop-filter:blur(8px)}
.vb-page .mx-horizon-form input::placeholder{color:#ffffffb3}
.vb-page .mx-horizon .vb-cd-u small{opacity:.85}
"""
    return doc([
        section([col([
            w('site-logo', height=34, align='center', show='auto', font='playfair', fs=24, fw='700'),
            w('spacer', height=60, height_m=36),
            w('heading', text='A new day is almost here', tag='h1', align='center', font='playfair', size=80, size_t=60, size_m=42, weight='600', lh=11, colour='#ffffff', text_shadow='soft'),
            w('text', html='<p>We are getting ready to open. Join the list and we will send you one email the moment the doors are open — with something special for the first readers.</p>', align='center', size=19, size_m=17, colour='#ffffffe0', font='dm-sans', margin='18 0 0 0', self_align='center', width_mode='custom', width_px=600),
            w('spacer', height=30),
            w('countdown', until=UNTIL, labels=True, style='inline', show_days='on', digit_colour='#ffffff', align='center', font='playfair', expired='We are open — come in.'),
            w('spacer', height=30),
            w('signup', layout='inline', placeholder='Email address', button='Keep me posted', success='Thank you — talk soon.', align='center', colour='#f2c48d', **{'class': 'mx-horizon-form'}),
            w('spacer', height=48),
            social('#ffffffd9', 20, align='center'),
        ], align='center')], min_h=100, valign='center', width=860, pt=80, pb=80, bg='image', bg_image=IMG.format('photo-1506905925346-21bda4d32df4'), bg_size='cover', bg_pos='center', kenburns=True, overlay='#0b1622', overlay2='#1b2a3a', overlay_opacity=62, colour='#ffffff', **{'class': 'mx-horizon'}),
    ], {'bg_colour': '#1b2a3a', 'colour': '#ffffff', 'font': 'dm-sans', 'hfont': 'playfair', 'css': css.strip()})


# ── 4. Voltage — coming soon ────────────────────────────────────────────────
def voltage():
    css = """
.vb-page .mx-volt-form input{background:#141414;border-color:#2a2a2a;color:#f5f5f5;border-radius:0}
.vb-page .mx-volt-form button{border-radius:0;color:#0a0a0a}
.vb-page .mx-volt-ticker{border-block:1px solid #c6ff3d40}
.vb-page .mx-volt-ticker .vb-marquee-track>div{gap:3rem}
.vb-page .mx-volt-cards .vb-feature{height:100%}
"""
    feat = lambda icon, title, text: w('feature', icon=icon, title=title, text=text, layout='top', align='left', icon_size=22, icon_shape='square', icon_colour='#0a0a0a', icon_bg='#c6ff3d', title_colour='#f5f5f5', font='space-grotesk', box_bg='colour', box_colour='#121212', border_style='solid', border_w='1', border_colour='#262626', radius_box='0', padding='26 26 26 26')
    return doc([
        section([col([w('marquee', items=[{'text': 'COMING SOON'}, {'text': '✦'}, {'text': 'SOMETHING BOLD'}, {'text': '✦'}, {'text': 'COMING SOON'}, {'text': '✦'}, {'text': 'GET ON THE LIST'}, {'text': '✦'}], colour='#c6ff3d', font='space-grotesk', fs=14, fw='700', ls=20, **{'class': 'mx-volt-ticker'})])], layout='full', pt=14, pb=14, bg='colour', bg_colour='#0a0a0a'),
        section([col([
            w('site-logo', height=32, show='auto', font='space-grotesk', fs=22, fw='700'),
            w('spacer', height=64, height_m=36),
            w('animated-heading', before="We're building", words='something bold\nsomething fast\nsomething new', after='', style='typing', tag='h1', size=84, size_t=62, size_m=42, colour='#f5f5f5', word_colour='#c6ff3d', font='space-grotesk', fw='700', lh=10, ls=-3),
            w('text', html='<p>A faster, sharper way to read what matters. Early members get lifetime founder pricing — the list closes at launch.</p>', size=20, size_m=17, colour='#a3a3a3', font='space-grotesk', margin='18 0 0 0', width_mode='custom', width_px=640),
            w('spacer', height=34),
            inner([
                col([w('countdown', until=UNTIL, labels=True, style='minimal', show_days='on', digit_colour='#c6ff3d', align='left', font='space-grotesk', expired='It is live.')], w=6),
                col([w('signup', layout='stacked', placeholder='name@company.com', button='Claim founder pricing →', success='You are in. Founder pricing locked.', colour='#c6ff3d', **{'class': 'mx-volt-form'})], w=6),
            ], gap=48, valign='center', stack='tablet'),
            w('spacer', height=56),
            inner([
                col([feat('bolt', 'Fast by default', 'Pages that open before you finish the click.')], w=4),
                col([feat('shield', 'Yours, privately', 'No trackers. No ads. Your reading stays yours.')], w=4),
                col([feat('sparkle', 'Made for depth', 'Long reads, audio and notes in one calm place.')], w=4),
            ], gap=16, stack='tablet', **{'class': 'mx-volt-cards'}),
            w('spacer', height=48),
            social('#f5f5f5', 18, nets=('x', 'github', 'linkedin')),
        ])], width=1160, min_h=92, valign='center', pt=56, pb=64, bg='colour', bg_colour='#0a0a0a', colour='#f5f5f5'),
    ], {'bg_colour': '#0a0a0a', 'colour': '#f5f5f5', 'font': 'space-grotesk', 'hfont': 'space-grotesk', 'css': css.strip()})


# ── 5. Greenhouse — maintenance ─────────────────────────────────────────────
def greenhouse():
    css = """
.vb-page .mx-card{backdrop-filter:blur(6px)}
.vb-page .mx-gh-list .vb-list li{align-items:center}
"""
    return doc([
        section([col([
            w('site-logo', height=32, align='center', show='auto', font='nunito', fs=22, fw='800'),
            w('spacer', height=28),
            inner([col([
                w('icon', icon='leaf', size=30, shape='circle', colour='#2f5d50', bg='#dfe9dc', align='center'),
                w('heading', text='We’re tending the garden', tag='h1', align='center', font='nunito', size=44, size_m=32, weight='800', colour='#1f3a33', margin='16 0 0 0'),
                w('text', html='<p>The site is down for a short spell of planned maintenance. Everything you have saved is safe, and we will be back shortly.</p>', align='center', size=17, colour='#4b6158', font='nunito'),
                w('spacer', height=8),
                w('progress', items=[{'label': 'Upgrade in progress', 'value': 72, 'colour': '#2f5d50'}], show_value=True, striped=True, height=10, colour='#2f5d50', track='#e4ece2', font='nunito'),
                w('spacer', height=6),
                w('list', icon='check', items=[{'text': 'Faster pages and search'}, {'text': 'A safer sign-in'}, {'text': 'Fresh coat of paint for the reader'}], icon_colour='#2f5d50', gap=8, size=15, font='nunito', **{'class': 'mx-gh-list'}),
                w('divider', style='solid', width=100, thickness=1, colour='#1f3a331a', gap=10),
                w('heading', text='Expected back in', tag='p', align='center', font='nunito', fs=12, fw='800', ls=14, tt='uppercase', colour='#6b8077'),
                w('countdown', until=UNTIL, labels=True, style='inline', show_days='off', digit_colour='#1f3a33', align='center', font='nunito', expired='Nearly there — refresh in a minute.'),
                w('spacer', height=6),
                w('button', text='Email us', href='mailto:hello@example.com', icon='mail', icon_pos='before', style='soft', size='m', align='center', colour='#2f5d50', font='nunito'),
            ], align='center', gap=14)], box_bg='colour', box_colour='#ffffffd9', radius_box='28', shadow='lg', padding='44 40 40 40', padding_m='32 22 28 22', width_mode='custom', width_px=560, self_align='center', **{'class': 'mx-card'}),
            w('spacer', height=24),
            social('#2f5d50', 18, align='center'),
        ], align='center')], min_h=100, valign='center', width=760, pt=56, pb=56, bg='gradient', bg_colour='#eef3ec', bg_colour2='#dfe8dc', bg_angle=180, colour='#1f3a33'),
    ], {'bg_colour': '#e9efe7', 'colour': '#1f3a33', 'font': 'nunito', 'hfont': 'nunito', 'css': css.strip()})


# ── 6. Blueprint — maintenance ──────────────────────────────────────────────
def blueprint():
    css = """
.vb-page .mx-grid{background-image:linear-gradient(#ffffff12 1px,transparent 1px),linear-gradient(90deg,#ffffff12 1px,transparent 1px),linear-gradient(#ffffff08 1px,transparent 1px),linear-gradient(90deg,#ffffff08 1px,transparent 1px);background-size:96px 96px,96px 96px,24px 24px,24px 24px}
.vb-page .mx-bp-panel{border:1px solid #8fd3ff40;background:#0b2f55cc}
.vb-page .mx-bp-tag{display:block;width:fit-content;border:1px solid #8fd3ff66;padding:4px 10px}
"""
    mono = 'trispace'
    return doc([
        section([
            col([
                w('heading', text='STATUS · SCHEDULED MAINTENANCE', tag='p', font=mono, fs=12, fw='600', ls=20, colour='#8fd3ff', **{'class': 'mx-bp-tag'}),
                w('heading', text='Rebuilding the engine room.', tag='h1', font='space-grotesk', size=68, size_t=54, size_m=38, weight='700', lh=11, ls=-2, colour='#ffffff', margin='18 0 0 0'),
                w('text', html='<p>We are moving to new infrastructure. The site is offline while the work runs; nothing you have published or saved is affected.</p>', size=18, colour='#cfe6ff', font='space-grotesk', width_mode='custom', width_px=560),
                w('spacer', height=18),
                w('heading', text='BACK ONLINE IN', tag='p', font=mono, fs=12, fw='600', ls=20, colour='#8fd3ff'),
                w('countdown', until=UNTIL, labels=True, style='boxes', show_days='off', box_bg='#ffffff10', digit_colour='#ffffff', align='left', font=mono, expired='Systems are coming back up.'),
                w('spacer', height=18),
                social('#cfe6ff', 18, nets=('x', 'github', 'linkedin')),
            ], w=7, gap=10),
            col([
                inner([col([
                    w('heading', text='WORK LOG', tag='p', font=mono, fs=12, fw='600', ls=20, colour='#8fd3ff'),
                    w('progress', items=[{'label': 'Database migration', 'value': 100, 'colour': '#5ee6a8'}, {'label': 'Media transfer', 'value': 84, 'colour': '#8fd3ff'}, {'label': 'Search index rebuild', 'value': 41, 'colour': '#8fd3ff'}, {'label': 'Final checks', 'value': 6, 'colour': '#ffd166'}], show_value=True, height=6, track='#ffffff1a', font=mono, colour='#8fd3ff'),
                    w('divider', style='dashed', width=100, thickness=1, colour='#8fd3ff40', gap=8),
                    w('list', icon='dot', items=[{'text': 'Started 06:00 UTC'}, {'text': 'Window 4 hours'}, {'text': 'Updates on our status feed'}], icon_colour='#8fd3ff', gap=8, size=14, font=mono, **{'class': 'mx-bp-status'}),
                ], gap=16)], padding='28 28 28 28', **{'class': 'mx-bp-panel'}),
            ], w=5, valign='center'),
        ], width=1180, gap=56, min_h=100, valign='center', pt=64, pb=64, bg='colour', bg_colour='#0e3a66', colour='#ffffff', **{'class': 'mx-grid'}),
    ], {'bg_colour': '#0e3a66', 'colour': '#ffffff', 'font': 'space-grotesk', 'hfont': 'space-grotesk', 'css': css.strip()})


# ── 7. Swiss — maintenance ──────────────────────────────────────────────────
def swiss():
    css = """
.vb-page .mx-dot .vb-h em{color:#e30613;font-style:normal}
.vb-page .mx-swiss-meta{border-top:2px solid #111;padding-top:14px}
"""
    return doc([
        section([
            col([w('site-logo', height=28, show='auto', font='inter', fs=18, fw='800')], w=6),
            col([w('heading', text='Service notice', tag='p', align='right', font='inter', fs=13, fw='600', colour='#111111')], w=6, valign='center'),
        ], width=1240, pt=28, pb=0, bg='colour', bg_colour='#ffffff'),
        section([
            col([
                w('heading', text='Down for maintenance|.', tag='h1', font='inter', size=120, size_t=84, size_m=54, weight='800', lh=9, ls=-5, colour='#111111', **{'class': 'mx-dot'}),
            ], w=12),
        ], width=1240, pt=96, pb=40, pt_m=56, bg='colour', bg_colour='#ffffff'),
        section([
            col([w('heading', text='What', tag='p', font='inter', fs=13, fw='700', colour='#111111', **{'class': 'mx-swiss-meta'}), w('text', html='<p>Scheduled improvements to the site. Your account and everything you have saved are untouched.</p>', size=17, colour='#333333', font='inter')], w=3),
            col([w('heading', text='Back in', tag='p', font='inter', fs=13, fw='700', colour='#111111', **{'class': 'mx-swiss-meta'}), w('countdown', until=UNTIL, labels=True, style='inline', show_days='off', digit_colour='#111111', align='left', font='inter', expired='Any moment now.')], w=5),
            col([w('heading', text='Questions', tag='p', font='inter', fs=13, fw='700', colour='#111111', **{'class': 'mx-swiss-meta'}), w('button', text='hello@example.com', href='mailto:hello@example.com', style='link', size='m', colour='#e30613', font='inter'), social('#111111', 18)], w=4),
        ], width=1240, gap=32, pt=24, pb=96, bg='colour', bg_colour='#ffffff', colour='#111111'),
    ], {'bg_colour': '#ffffff', 'colour': '#111111', 'font': 'inter', 'hfont': 'inter', 'css': css.strip()})


# ── 8. Night shift — maintenance ────────────────────────────────────────────
def nightshift():
    css = """
.vb-page .mx-moon .vb-h em{color:#f6c667;font-style:italic}
.vb-page .mx-night .vb-cd-u{border:1px solid #c9d3ff26}
"""
    return doc([
        section([col([
            w('site-logo', height=34, align='center', show='auto', font='fraunces', fs=24, fw='700'),
            w('spacer', height=56, height_m=34),
            w('icon', icon='clock', size=28, shape='circle', colour='#f6c667', bg='#ffffff14', align='center'),
            w('heading', text='We’ll be back before |sunrise.', tag='h1', align='center', font='fraunces', size=72, size_t=56, size_m=40, weight='600', lh=11, colour='#ffffff', margin='18 0 0 0', **{'class': 'mx-moon'}),
            w('text', html='<p>Our team is working through the night on some overdue upgrades. The site will reopen automatically when the work is done.</p>', align='center', size=18, size_m=16, colour='#c9d3ffcc', font='dm-sans', margin='10 0 0 0', self_align='center', width_mode='custom', width_px=560),
            w('spacer', height=30),
            w('countdown', until=UNTIL, labels=True, style='boxes', show_days='off', box_bg='#0d1430b3', digit_colour='#ffffff', align='center', font='fraunces', expired='Good morning — we are back.', **{'class': 'mx-night'}),
            w('spacer', height=30),
            w('button', text='Follow the updates', href='https://x.com/', icon='arrow', icon_pos='after', style='outline', size='m', align='center', colour='#f6c667', font='dm-sans'),
            w('spacer', height=40),
            social('#c9d3ffcc', 18, align='center'),
        ], align='center')], min_h=100, valign='center', width=860, pt=72, pb=72, bg='image', bg_image=IMG.format('photo-1519681393784-d120267933ba'), bg_size='cover', bg_pos='bottom', overlay='#050814', overlay2='#090d1a', overlay_opacity=55, colour='#ffffff'),
    ], {'bg_colour': '#090d1a', 'colour': '#ffffff', 'font': 'dm-sans', 'hfont': 'fraunces', 'css': css.strip()})


DESIGNS = {'aurora': aurora, 'broadsheet': broadsheet, 'horizon': horizon, 'voltage': voltage,
           'greenhouse': greenhouse, 'blueprint': blueprint, 'swiss': swiss, 'nightshift': nightshift}

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for key, make in DESIGNS.items():
        path = os.path.join(OUT, key + '.json')
        s = json.dumps(make(), ensure_ascii=False, indent=1)
        open(path, 'w').write(s + '\n')
        print(f'{key}: {len(s):,} bytes')
