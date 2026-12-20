#!/usr/bin/env python3
"""Build content/themes/brightside/demo/brightside-demo.json.

    python3 tools/demos/brightside-demo.py

A digital agency for the Brightside theme. The projects, services, team,
clients and client reviews are not posts: they come from the Portfolio app,
loaded by the demo header's `agency-studio` tool sample (Rust:
crates/vuuut-admin-ui/src/portfolio/agency.rs). This export holds what Ghost
itself owns: the journal (tag journal), the studio page (slug studio, tag
#studio, its "Studio page" custom fields filled in; the field group is
demo/custom-fields.json), four staff as journal authors, settings and menus.
It also writes demo/brightside-products.csv: six ready-made digital products
(no shipping) for the homepage's products section; the first three are
tagged featured so they lead it. Photographs are Unsplash (checked to
resolve on 2026-12-18); replace them with your own.
Load with `vuuut import-content FILE [--with-settings]`.
"""
import csv, importlib.util, json, os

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


# Ready-made digital products: handle, title, type, price, compare-at, photo, blurb, what's in it.
PRODUCTS = [
    ('launchpad-website-template', 'Launchpad website template', 'Website template', '149.00', '199.00', SCREEN_WEB,
     'A fast, five-page site for a new product or studio, built the way we build client sites.',
     ['Home, about, services, pricing and contact pages', 'Light and dark colour themes', 'Built-in contact and newsletter forms', 'A setup guide you can finish in an afternoon']),
    ('brightline-ui-kit', 'Brightline UI kit', 'UI kit', '89.00', '', WIREFRAME,
     'The component library behind our app projects: 400+ components, ready for your next product.',
     ['Buttons, forms, tables, cards and navigation', 'Auto-layout throughout, light and dark modes', 'Phone, tablet and desktop screens', 'Free updates for a year']),
    ('brand-starter-kit', 'Brand starter kit', 'Brand kit', '59.00', '', SWATCHES,
     'Everything a new brand needs on day one: guidelines, social templates and a logo checklist.',
     ['A 24-page brand guidelines template', '30 social post and story templates', 'Business card and letterhead files', 'A naming and logo brief worksheet']),
    ('pitch-deck-template', 'Pitch deck template', 'Presentation', '39.00', '', PRESENTATION,
     'A 30-slide deck that tells your story in the order investors and clients expect.',
     ['30 slides with speaker notes', 'Charts, timelines and team layouts', 'Works in Keynote, PowerPoint and Google Slides']),
    ('outline-icon-set', 'Outline icon set', 'Icons', '29.00', '', SKETCH,
     '600 icons drawn on one grid, so your product looks like one team made it.',
     ['600 icons in SVG, PNG and an icon font', 'Three stroke weights', 'Free for commercial use']),
    ('email-newsletter-templates', 'Email newsletter templates', 'Email templates', '49.00', '69.00', LAPTOP_COPY,
     'Twelve tested newsletter layouts that look right in every inbox, from Gmail to Outlook.',
     ['12 responsive layouts', 'Tested in 40+ email clients', 'Editable in any email builder or by hand']),
]


def write_products():
    """The Shopify-style CSV Tools → Demo content loads as shop products."""
    path = os.path.join(tdc.ROOT, 'brightside', 'demo', 'brightside-products.csv')
    head = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value',
            'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Variant Taxable', 'Image Src', 'Status']
    with open(path, 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(head)
        for i, (handle, title, kind, price, was, pic, blurb, inside) in enumerate(PRODUCTS):
            body = f'<p>{blurb}</p><h3>What you get</h3><ul>' + ''.join(f'<li>{x}</li>' for x in inside) + \
                   '</ul><p>Instant download after checkout. One licence covers unlimited projects for you or your clients.</p>'
            tags = 'digital, featured' if i < 3 else 'digital'
            w.writerow([handle, title, body, 'Brightside', kind, tags, 'TRUE', 'Title', 'Default Title',
                        price, was, 'FALSE', 'TRUE', img(pic, 1200), 'active'])


def main():
    e = tdc.Export('brightside')

    ines = e.user('Inès Moreau', 'Founder and creative director. Has opinions about kerning and will share them.', 'Creative director', face(FACES[0]))
    kofi = e.user('Kofi Mensah', 'Strategy lead. Turns long meetings into one clear sentence.', 'Strategy', face(FACES[1]))
    lena = e.user('Lena Vogel', 'Design lead. Draws systems, then breaks them on purpose.', 'Design', face(FACES[2]))
    sam = e.user('Sam Okoro', 'Engineering lead. Makes the beautiful thing load in under a second.', 'Engineering', face(FACES[3]))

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

    # ---- the studio page: slug studio (page-studio.hbs), tag #studio (shows
    # the "Studio page" field group in the editor), the fields filled in
    studio = e.post('We help brands grow online', [
        ('p', 'Brightside started in 2015 with three people, one borrowed desk and a client who needed a website by Friday. Today we are twenty-four designers, strategists, writers and engineers in one bright room in Clerkenwell.'),
        ('p', 'We work in short runs and show our clients real work every week, because the work gets better the earlier you show it. Nobody hands your project to a junior after the pitch: the people you meet on the first call are the people who make it.'),
        ('p', 'We work with start-ups finding their voice, and with established companies that have outgrown theirs: health, finance, logistics, culture and everything in between.')],
        tags=['#studio'], authors=[ines], kind='page', slug='studio', days_ago=40,
        excerpt='Twenty-four designers, developers and marketers under one roof. We plan, build and grow websites, apps and brands for companies of every size.')
    for p in e.posts:
        if p['id'] == studio:
            p['feature_image'] = img(STUDIO_TEAM)
            p['fields'] = {
                'kicker': 'Hello! We are Brightside',
                'space_photo': img(STUDIO_ROOM, 900),
                'numbers': ['24 | designers, developers and marketers', '180 | websites, apps and brands launched',
                            '11 | years of making things', '98% | of projects launched on time'],
                'story_heading': 'Small enough to care, big enough to ship',
                'values': ['One clear idea | beats ten clever ones. Every project starts with a one-line brief we all sign.',
                           'Show it early | Real work in week one gets better answers than any mood board.',
                           'Fast is beautiful | Every page we ship loads in under a second on a mid-range phone.',
                           'Built to hand over | Your team can run what we make on day one, without us.'],
                'process': ['Listen | A kickoff workshop with your team, then a one-line brief we all sign.',
                            'Sketch | Rough real work on day five, so the big decisions happen early.',
                            'Build | Weekly proofs you can click and comment on, and nothing hidden.',
                            'Launch | Training for your team, a calm launch day and three months of tweaks.'],
                'space_heading': 'Come and see the studio',
                'space_photo_2': img(STUDIO_DESK, 1400),
                'address': '12 Press Yard, Clerkenwell, London EC1R 0AT',
                'hours': 'Mon–Fri, 9:00–18:00. Coffee is on us.',
                'map_url': 'https://www.openstreetmap.org/search?query=Clerkenwell%20London',
                'hiring': True,
                'hiring_note': 'We are looking for a senior product designer',
                'hiring_url': '/portfolio/contact/',
            }

    # ---- settings + menus
    e.setting('title', 'Brightside')
    e.setting('description', 'An independent digital agency. We design and build websites, apps and brands that people enjoy using, and help them grow.')
    e.menu('navigation', [('Home', '/'), ('The studio', '/studio/'), ('Services', '/portfolio/services/'),
                          ('Projects', '/portfolio/'), ('Team', '/studio/#team'), ('Magazine', '/tag/journal/')])
    e.menu('secondary_navigation', [('Projects', '/portfolio/'), ('Web & mobile', '/portfolio/services/web-mobile/'),
                                    ('UX design', '/portfolio/services/ux-design/'), ('Video production', '/portfolio/services/video-production/'),
                                    ('Digital marketing', '/portfolio/services/digital-marketing/'), ('The studio', '/studio/'),
                                    ('Magazine', '/tag/journal/'), ('Contact', '/portfolio/contact/')])

    e.write()
    write_products()
    path = os.path.join(tdc.ROOT, 'brightside', 'demo', 'brightside-demo.json')
    data = json.load(open(path))
    # Tools → Demo content reads this header: the card's words and the
    # theme settings it fills where they are empty (here the hero prints).
    data['vuuut'] = {
        'title': 'Brightside digital agency demo',
        'description': 'A digital agency: six case studies, four services, the team, clients and reviews in the Portfolio app, a full studio page, a magazine and six digital products in the shop.',
        'tools': ['agency-studio'],
        'theme_settings': {'hero_image': img(TEAM_LAUGH, 1200), 'hero_image_2': img(DESK_TOP, 800), 'contact_url': '/portfolio/contact/'},
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
