#!/usr/bin/env python3
"""Build content/themes/overprint/demo/overprint-demo.json.

    python3 tools/demos/overprint-demo.py

A digital agency for the Overprint theme: four services (#service), six
case studies (tag work, the newest one featured), journal posts (tag
journal), three testimonials (#testimonial), a studio page (slug studio,
so an existing About page is never replaced), a contact page, four staff
and the menus. Photographs are Unsplash (checked to resolve on
2026-12-18); replace them with your own.
Load with `vuuut import-content FILE [--with-settings]`.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def face(pid):
    return f'https://images.unsplash.com/photo-{pid}?w=600&h=750&q=80&auto=format&fit=crop&crop=faces'


SWATCHES = '1561070791-2526d30994b5'
TABLET_TYPE = '1558655146-9f40138edfeb'
DESK_TOP = '1541462608143-67571c6738dd'
SCREEN_WEB = '1559028012-481c04fa702d'
SKETCH = '1581291518857-4e27b48ff24e'
TABLET_DRAW = '1572044162444-ad60f128bdea'
BLUEPRINT = '1600132806370-bf17e65e942f'
DEV = '1542744094-3a31f272c490'
LAPTOP_COPY = '1507238691740-187a5b1d37b8'
STUDIO_DESK = '1492724441997-5dc865305da7'
WIREFRAME = '1586717791821-3f44a563fa4c'
WAVES = '1618005182384-a83a8bd57fbe'
GLOW = '1620641788421-7a1c342ea42e'
STUDIO_TEAM = '1557804506-669a67965ba0'
STUDIO_ROOM = '1524758631624-e2822e304c36'
TEAM_LAUGH = '1522202176988-66273c2fd55f'
WALL_PLAN = '1531403009284-440f080d1e12'
WHITEBOARD = '1553877522-43269d4ea984'
PRESENTATION = '1542744173-8e7e53415bb0'

FACES = ['1494790108377-be9c29b29330', '1507003211169-0a1dd7228f2d', '1438761681033-6461ffad8d80',
         '1500648767791-00dcc994a43e', '1534528741775-53994a69daeb', '1472099645785-5658abf4ff4e',
         '1544005313-94ddf0286df2', '1506794778202-cad84cf45f1d']


def case(e, title, client, ex, disciplines, pic, team, days, featured=False):
    e.post(title, [
        ('p', ex),
        ('h2', 'The brief'), ('p', f'{client} came to us with a product people loved and a brand nobody remembered. The ask was simple to say and hard to do: be recognised in one glance, on a phone, in a crowded feed.'),
        ('h2', 'What we made'), ('p', 'We ran two weeks of interviews and workshops, then put three rough directions in front of real customers. The winner was the loudest one. From there we built the identity, the design system and the site in weekly proofs.'),
        ('ul', ['A new wordmark and a two-colour palette', 'A design system of 140 components', 'A new website, built and launched in eleven weeks', 'Launch campaign across social, outdoor and email']),
        ('quote', 'They showed us real work in week one, and every week after. Nothing was a surprise on launch day.'),
        ('h2', 'What changed'), ('ul', ['Brand recall up 3.4× in six months', 'Sign-ups up 61% in the first quarter', 'The team ships pages without us now, which was the point']),
        ('p', 'Want something like this? Tell us what you are making.')],
        tags=['work'] + disciplines, authors=team, excerpt=ex, image=img(pic), featured=featured, days_ago=days)


def main():
    e = tdc.Export('overprint')

    ines = e.user('Inès Moreau', 'Founder and creative director. Has opinions about kerning and will share them.', 'Creative director', face(FACES[0]))
    kofi = e.user('Kofi Mensah', 'Strategy lead. Turns long meetings into one clear sentence.', 'Strategy', face(FACES[1]))
    lena = e.user('Lena Vogel', 'Design lead. Draws systems, then breaks them on purpose.', 'Design', face(FACES[2]))
    sam = e.user('Sam Okoro', 'Engineering lead. Makes the beautiful thing load in under a second.', 'Engineering', face(FACES[3]))

    # ---- services (#service), oldest first so the list keeps this order
    services = [
        ('Brand identity', 'Names, logos, type and colour that people remember after one glance, and systems that keep them consistent.', SWATCHES),
        ('Websites & apps', 'Fast, accessible sites and products, designed and built by the same team, and easy for yours to update.', SCREEN_WEB),
        ('UX & product design', 'Research, flows and prototypes that make complicated products feel obvious on the first try.', SKETCH),
        ('Campaigns & motion', 'Launches, social and video with one idea at the centre, cut for every screen it will run on.', GLOW),
    ]
    for i, (title, ex, pic) in enumerate(services):
        e.post(title, [('p', ex),
                       ('h2', 'What you get'), ('ul', ['A kickoff workshop and a one-line brief we all sign', 'Weekly proofs you can comment on', 'Files, guidelines and a handover session']),
                       ('h2', 'How long it takes'), ('p', 'Most projects run six to twelve weeks. We will give you a schedule and an honest range after the first call.')],
               tags=['#service'], authors=[kofi], excerpt=ex, image=img(pic), kind='page', days_ago=120 - i)

    # ---- testimonials (#testimonial): title = person, excerpt = quote, photo = portrait
    quotes = [
        ('Priya Nair, CMO at Halcyon', 'They found the one idea in our forty-page deck and made the whole brand out of it. Our sales team actually uses the new slides.'),
        ('Tom Becker, Founder of Parcel & Co', 'Weekly proofs changed everything. We saw real work on day five and never once wondered what they were doing.'),
        ('Elena Sousa, Head of Digital at Kestrel', 'The new site is twice as fast, and for the first time our team can publish without filing a ticket.'),
    ]
    for i, (who, q) in enumerate(quotes):
        e.post(who, [('p', q)], tags=['#testimonial'], excerpt=q, image=face(FACES[(i + 4) % len(FACES)]), kind='page', days_ago=100 - i)

    # ---- work (tag work; the second and third tags are the disciplines)
    case(e, 'A louder, kinder identity for Halcyon Health', 'Halcyon',
         'A clinic network that looked like every other one now owns a colour, a voice and a shape patients spot from across the street.',
         ['Brand identity', 'Campaigns & motion'], TABLET_DRAW, [ines, lena], 6, featured=True)
    case(e, 'Parcel & Co: a storefront that ships itself', 'Parcel & Co',
         'A new e-commerce site and design system for a delivery start-up, built to launch a product a week.',
         ['Websites & apps', 'UX & product design'], DESK_TOP, [lena, sam], 18)
    case(e, 'Kestrel’s banking app, redrawn for one hand', 'Kestrel',
         'We rebuilt every flow of a mobile bank around the thumb. Support tickets fell by a third.',
         ['UX & product design', 'Websites & apps'], WIREFRAME, [kofi, sam], 30)
    case(e, 'Northwind: a typeface for a freight company', 'Northwind',
         'A custom wordmark and a display face cut for trucks, boxes and very small screens.',
         ['Brand identity', 'Typography'], TABLET_TYPE, [ines], 42)
    case(e, 'Mosaic’s launch film in 40 cuts', 'Mosaic',
         'One idea, forty edits: a launch campaign sized for every screen from billboards to phone stories.',
         ['Campaigns & motion', 'Brand identity'], WAVES, [ines, kofi], 54)
    case(e, 'Fieldnote: research that changed the roadmap', 'Fieldnote',
         'Forty interviews, one wall of sticky notes and a roadmap the whole company agreed on in a day.',
         ['UX & product design', 'Strategy'], WALL_PLAN, [kofi], 66)

    # ---- journal
    journal = [
        ('Why we show clients real work in week one', 'Process', 'Mood boards are a way to postpone decisions. Rough real work gets better answers, sooner.', TEAM_LAUGH, ines, True),
        ('Two colours are enough', 'Design', 'Constraints make brands memorable. A short case for fewer inks and louder ideas.', SWATCHES, lena, False),
        ('A design system nobody has to police', 'Design', 'Name things for what they do, document the why, and make the right choice the easy one.', WHITEBOARD, lena, False),
        ('The one-line brief', 'Strategy', 'If we cannot say what you do in one line, nobody else will either. How we get there.', PRESENTATION, kofi, False),
        ('Fast is a feature: our performance budget', 'Engineering', 'Every page we ship loads its first view in under a second on a mid-range phone. Here is how.', DEV, sam, False),
        ('Inside the studio: a week of proofs', 'Studio', 'What actually happens between kickoff and launch, day by day.', STUDIO_ROOM, ines, False),
    ]
    for i, (title, topic, ex, pic, author, feat) in enumerate(journal):
        e.post(title, [
            ('p', ex),
            ('h2', 'Start rough, start early'), ('p', 'The first proof is always wrong in useful ways. Showing it on day five means the second proof is right in ways nobody could have planned.'),
            ('h2', 'Decide in the room'), ('p', 'Every review ends with a decision and an owner. If a question needs more thinking, it gets a date, not a shrug.'),
            ('quote', 'Make it loud, then make it kind.'),
            ('h3', 'A small example'), ('p', 'For Halcyon we put three logo directions on the clinic’s real signage, photographed them, and asked patients which one they would walk into. The answer took ten minutes.'),
            ('h2', 'Keep the files tidy'), ('p', 'Nothing kills momentum like a folder called final-final-v3. One source of truth, named components, and a changelog anyone can read.')],
            tags=['journal', topic], authors=[author], excerpt=ex, image=img(pic), featured=feat, days_ago=2 + i * 8)

    # ---- pages (slug studio, so an existing About page is never replaced)
    studio = e.page('Fourteen years of making brands people remember', [
        ('p', 'We are an independent studio of designers, strategists, writers and engineers. We sit in one room, work in short runs and show our clients real work every week.'),
        ('h2', 'What we believe'), ('ul', ['One clear idea beats ten clever ones', 'Show the work early and often', 'Accessible and fast are part of beautiful']),
        ('h2', 'Who we work with'), ('p', 'Start-ups finding their voice, and established companies that have outgrown theirs. Health, finance, logistics, culture and everything in between.')],
        'studio', 'Twenty-four people, one press. Strategy, design and code under one roof, so the idea survives all the way to launch.', [ines])
    for p in e.posts:
        if p['id'] == studio:
            p['feature_image'] = img(STUDIO_TEAM)
    e.page('Contact', [('p', 'Tell us what you are making, when you need it and roughly what you would like to spend. We reply within a working day with questions, a rough plan and an honest range.'),
                       ('h2', 'New projects'), ('p', 'hello@example.com'), ('h2', 'Visit'), ('p', '12 Press Yard, London. Coffee is on us.')],
           'contact', 'Start a project, or just say hello.', [kofi])

    # ---- settings + menus
    e.setting('title', 'Overprint')
    e.setting('description', 'An independent digital studio. Strategy, identity, websites and campaigns for brands that would rather be remembered.')
    e.menu('navigation', [('Work', '/tag/work/'), ('Services', '/#services'), ('Studio', '/studio/'),
                          ('Team', '/#team'), ('Journal', '/tag/journal/'), ('Contact', '/contact/')])
    e.menu('secondary_navigation', [('Work', '/tag/work/'), ('Brand identity', '/brand-identity/'), ('Websites & apps', '/websites-and-apps/'),
                                    ('UX & product', '/ux-and-product-design/'), ('Campaigns', '/campaigns-and-motion/'), ('Studio', '/studio/'),
                                    ('Journal', '/tag/journal/'), ('Contact', '/contact/')])

    e.write()
    path = os.path.join(tdc.ROOT, 'overprint', 'demo', 'overprint-demo.json')
    data = json.load(open(path))
    # Tools → Demo content reads this header: the card's words and the
    # theme settings it fills where they are empty (here the hero prints).
    data['vuuut'] = {
        'title': 'Overprint digital agency demo',
        'description': 'A digital studio: services, six case studies, a team, testimonials, a journal and a studio page.',
        'theme_settings': {'hero_image': img(TEAM_LAUGH, 1400), 'hero_image_2': img(TABLET_DRAW, 800)},
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
