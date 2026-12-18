#!/usr/bin/env python3
"""Build content/themes/brightside/demo/brightside-demo.json.

    python3 tools/brightside-demo.py

A digital agency for the Brightside theme: four services (#service), six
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
    e = tdc.Export('brightside')

    ines = e.user('Inès Moreau', 'Founder and creative director. Has opinions about kerning and will share them.', 'Creative director', face(FACES[0]))
    kofi = e.user('Kofi Mensah', 'Strategy lead. Turns long meetings into one clear sentence.', 'Strategy', face(FACES[1]))
    lena = e.user('Lena Vogel', 'Design lead. Draws systems, then breaks them on purpose.', 'Design', face(FACES[2]))
    sam = e.user('Sam Okoro', 'Engineering lead. Makes the beautiful thing load in under a second.', 'Engineering', face(FACES[3]))

    # ---- services (#service), oldest first so the list keeps this order
    services = [
        ('Web & mobile', 'Fast, friendly websites and apps that work on every screen, and that your team can update in minutes.', LAPTOP_COPY),
        ('UX design', 'Research, flows and prototypes that make complicated products feel obvious the first time.', SKETCH),
        ('Video production', 'Launch films, explainers and social clips, planned, shot and edited by one small crew.', STUDIO_DESK),
        ('Digital marketing', 'Search, social and email campaigns that bring the right people to your door and keep them coming back.', GLOW),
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
         ['Web design', 'Branding'], DEV, [ines, lena], 6, featured=True)
    case(e, 'Parcel & Co: a storefront that ships itself', 'Parcel & Co',
         'A new e-commerce site and design system for a delivery start-up, built to launch a product a week.',
         ['Web design', 'E-commerce'], DESK_TOP, [lena, sam], 18)
    case(e, 'Kestrel’s banking app, redrawn for one hand', 'Kestrel',
         'We rebuilt every flow of a mobile bank around the thumb. Support tickets fell by a third.',
         ['App design', 'UX design'], WIREFRAME, [kofi, sam], 30)
    case(e, 'Northwind: a typeface for a freight company', 'Northwind',
         'A custom wordmark and a display face cut for trucks, boxes and very small screens.',
         ['Branding', 'Typography'], TABLET_TYPE, [ines], 42)
    case(e, 'Mosaic’s launch film in 40 cuts', 'Mosaic',
         'One idea, forty edits: a launch campaign sized for every screen from billboards to phone stories.',
         ['Video', 'Digital marketing'], WAVES, [ines, kofi], 54)
    case(e, 'Fieldnote: research that changed the roadmap', 'Fieldnote',
         'Forty interviews, one wall of sticky notes and a roadmap the whole company agreed on in a day.',
         ['UX design', 'Strategy'], WALL_PLAN, [kofi], 66)

    # ---- journal
    journal = [
        ('Why we show clients real work in week one', 'Process', 'Mood boards are a way to postpone decisions. Rough real work gets better answers, sooner.', TEAM_LAUGH, ines, True),
        ('Five website fixes that lift sign-ups', 'Tips & Tricks', 'Small changes we make on almost every project, and what each one usually does to conversion.', SWATCHES, lena, False),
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
            ('quote', 'Show the work early, and the work gets better.'),
            ('h3', 'A small example'), ('p', 'For Halcyon we put three logo directions on the clinic’s real signage, photographed them, and asked patients which one they would walk into. The answer took ten minutes.'),
            ('h2', 'Keep the files tidy'), ('p', 'Nothing kills momentum like a folder called final-final-v3. One source of truth, named components, and a changelog anyone can read.')],
            tags=['Journal', topic], authors=[author], excerpt=ex, image=img(pic), featured=feat, days_ago=2 + i * 8)

    # ---- pages (slug studio, so an existing About page is never replaced)
    studio = e.page('We help brands grow online', [
        ('p', 'We are an independent studio of designers, strategists, writers and engineers. We sit in one room, work in short runs and show our clients real work every week.'),
        ('h2', 'What we believe'), ('ul', ['One clear idea beats ten clever ones', 'Show the work early and often', 'Accessible and fast are part of beautiful']),
        ('h2', 'Who we work with'), ('p', 'Start-ups finding their voice, and established companies that have outgrown theirs. Health, finance, logistics, culture and everything in between.')],
        'studio', 'Twenty-four designers, developers and marketers under one roof. We plan, build and grow websites, apps and brands for companies of every size.', [ines])
    for p in e.posts:
        if p['id'] == studio:
            p['feature_image'] = img(STUDIO_TEAM)
    e.page('Contact', [('p', 'Tell us what you are making, when you need it and roughly what you would like to spend. We reply within a working day with questions, a rough plan and an honest range.'),
                       ('h2', 'New projects'), ('p', 'hello@example.com'), ('h2', 'Visit'), ('p', '12 Press Yard, London. Coffee is on us.')],
           'contact', 'Start a project, or just say hello.', [kofi])

    # ---- settings + menus
    e.setting('title', 'Brightside')
    e.setting('description', 'An independent digital agency. We design and build websites, apps and brands that people enjoy using, and help them grow.')
    e.menu('navigation', [('Home', '/'), ('The studio', '/studio/'), ('Services', '/#services'),
                          ('Projects', '/tag/work/'), ('Team', '/#team'), ('Magazine', '/tag/journal/')])
    e.menu('secondary_navigation', [('Projects', '/tag/work/'), ('Web & mobile', '/web-and-mobile/'), ('UX design', '/ux-design/'),
                                    ('Video production', '/video-production/'), ('Digital marketing', '/digital-marketing/'), ('The studio', '/studio/'),
                                    ('Magazine', '/tag/journal/'), ('Contact', '/contact/')])

    e.write()
    path = os.path.join(tdc.ROOT, 'brightside', 'demo', 'brightside-demo.json')
    data = json.load(open(path))
    # Tools → Demo content reads this header: the card's words and the
    # theme settings it fills where they are empty (here the hero prints).
    data['vuuut'] = {
        'title': 'Brightside digital agency demo',
        'description': 'A digital agency: services, six projects, a team, client reviews, a magazine and a studio page.',
        'theme_settings': {'hero_image': img(TEAM_LAUGH, 1200), 'hero_image_2': img(DESK_TOP, 800)},
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
