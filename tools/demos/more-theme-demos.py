#!/usr/bin/env python3
"""Build the demo content for Quire, Wire, Stackline and Wayfinder.

    python3 tools/demos/more-theme-demos.py

- Quire: a many-writer publication (10 writers, 10 topics, 40 stories, four
  editors' picks) with Topics and Writers pages on the theme's templates.
- Wire: a news site organised by time: 36 stories a few hours to a few
  days old, four featured for Editor's choice, eight desks.
- Stackline: a coding school's journal; the courses come from the Courses
  app sample (header tool `courses`).
- Wayfinder: city guides for New York, Lisbon, Tokyo and London; the places
  come from the Directory app sample (header tool `directory`).

Photographs are Unsplash, checked to resolve on 2026-12-21; replace them
with your own. Load with Tools → Demo content or `vuuut seed-theme-demo`.
"""
import importlib.util, json, os, random

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def face(pid):
    return f'https://images.unsplash.com/photo-{pid}?w=300&h=300&q=80&auto=format&fit=crop&crop=faces'


FACES = ['1494790108377-be9c29b29330', '1507003211169-0a1dd7228f2d', '1438761681033-6461ffad8d80',
         '1500648767791-00dcc994a43e', '1534528741775-53994a69daeb', '1472099645785-5658abf4ff4e',
         '1544005313-94ddf0286df2', '1506794778202-cad84cf45f1d', '1531123897727-8f129e1688ce',
         '1519085360753-af0119f7cbe7']

P = {  # every id below was checked on 2026-12-21
    'lake': '1501785888041-af3ef285b470', 'hills': '1470071459604-3b5ec3a7fe05', 'forest': '1441974231531-c6227db76b6e',
    'road': '1500530855697-b586d89ba3ee', 'cloud': '1506905925346-21bda4d32df4', 'falls': '1433086966358-54859d0ed716',
    'beach': '1507525428034-b723cf961d3e', 'valley': '1464822759023-fed622ff2c3b', 'field': '1500382017468-9049fed747ef',
    'seedlings': '1523348837708-15d4a09cfac2', 'wind': '1466611653911-95081537e5b7', 'pylons': '1473341304170-971dccb5ac1e',
    'solar': '1509391366360-2e959784a276', 'coffee': '1495474472287-4d71bcdd2085', 'market': '1488459716781-31db52582fe9',
    'bowl': '1512621776951-a57141f2eefd', 'street': '1449824913935-59a10b8d2000', 'skyline': '1477959858617-67f85cf4f1df',
    'city_night': '1496568816309-51d7c20e3b21', 'friends': '1529156069898-49953e39b3ac', 'bins': '1532996122724-e3c354a0b15b',
    'wave': '1559827260-dc66d52bef19', 'earth': '1446776811953-b23d57bd21aa', 'lab': '1532094349884-543bc11b234d',
    'engineer': '1581091226825-a6a2a5aee158', 'newspapers': '1504711434969-e33886168f5c', 'reader': '1495020689067-958852a7765e',
    'typewriter': '1585829365295-ab7cd400c167', 'books': '1516979187457-637abb4f9353', 'ridges': '1500964757637-c85e8a162699',
    'fog': '1418065460487-3e41a6c84dc5', 'granite': '1426604966848-d7adac402bff', 'coast': '1475924156734-496f6cac6ec1',
    'woman_tech': '1573164713988-8665fc963095', 'shop_pay': '1556742049-0cfed4f6a45d', 'desk': '1531482615713-2afd69097998',
    'tablet_draw': '1572044162444-ad60f128bdea', 'meeting': '1552664730-d307ca884978', 'calm_office': '1524758631624-e2822e304c36',
    'laptop_text': '1507238691740-187a5b1d37b8', 'remote': '1517245386807-bb43f82c33c4', 'phone': '1512941937669-90a1b58e7e9c',
    'team': '1522202176988-66273c2fd55f', 'code_dark': '1555066931-4365d14bab8c', 'dashboard': '1551288049-bebda4e38f71',
    'notes': '1434030216411-0b793f4b4173', 'open_plan': '1504384308090-c894fdcc538d', 'capitol': '1501466044931-62695aada8e9',
    'storm': '1605727216801-e27ce1d0cc28', 'stocks': '1590283603385-17ffb3a7f29f', 'football': '1566577739112-5180d4bf9390',
    'theatre': '1503095396549-807759245b35', 'justice': '1589829545856-d10d557cf95f', 'flood': '1547683905-f686c993aae5',
    'pills': '1584308666744-24d5c474f2ae', 'towers': '1486406146926-c627a92ad1ab', 'parliament': '1529107386315-e1a2ed48a620',
    'classroom': '1503676260728-1c00da094a0b', 'construction': '1541888946425-d81bb19240f5', 'chart': '1611974789855-9c2a0a7236a3',
    'tokyo_street': '1540959733332-eab4deabeeaf', 'clouds': '1534088568595-a066f410bcda', 'money': '1526304640581-d334cdbbf45e',
    'lisbon_tram': '1585208798174-6cedd86e019a', 'london_bridge': '1513635269975-59663e0ac1ad', 'big_ben': '1529655683826-aba9b3e77383',
    'cafe': '1501339847302-ac426a4a7cbb', 'hotel': '1566073771259-6a8506099945', 'restaurant': '1517248135467-4c7edcad34c4',
    'times_square': '1496442226666-8d4d0e62e6e9', 'westminster': '1505761671935-60b3a7427bad', 'canal': '1534351590666-13e3e96b5017',
    'tokyo_neon': '1503899036084-c55cdd92da26', 'laptop_plant': '1517694712202-14dd9538aa97', 'code_angle': '1461749280684-dccba630e2f6',
    'laptop_desk': '1498050108023-c5249f4df085', 'code_python': '1515879218367-8466d910aaa4', 'code_glasses': '1504639725590-34d0984388bd',
    'dev_dark': '1550439062-609e1531270e', 'laptop_books': '1484417894907-623942c8ee29', 'notebook': '1456324504439-367cee3b3c32',
    'typing': '1519337265831-281ec6cc8514', 'pages': '1532153975070-2e9ab71f1b14',
}


def para(rng, pool, n):
    return [('p', line) for line in rng.sample(pool, n)]


def article(rng, standfirst, pool, heads):
    """A short article: standfirst, two sections, a quote."""
    a, b = rng.sample(heads, 2)
    lines = rng.sample(pool, 5)
    return [('p', standfirst), ('p', lines[0]), ('h2', a), ('p', lines[1]), ('p', lines[2]),
            ('quote', lines[3]), ('h2', b), ('p', lines[4])]


def with_header(e, header, extra=None):
    e.write()
    path = os.path.join(tdc.ROOT, e.theme, 'demo', f'{e.theme}-demo.json')
    data = json.load(open(path))
    for k, v in (extra or {}).items():
        data['db'][0]['data'][k] = v
    data['vuuut'] = dict(theme=e.theme, tools=[], theme_settings={}, **header)
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


GENERAL = [
    'The first draft of the idea was simpler than anyone expected, and that turned out to be its strength.',
    'People closest to the problem had been describing it accurately for years; nobody had written it down in one place.',
    'Most of the work happened in small, unglamorous steps: a checklist, a weekly call, a shared spreadsheet that everyone actually used.',
    'The numbers are less dramatic than the headlines, and more useful.',
    'What changed was not the technology but the habit of looking at it every day.',
    'The hardest part was deciding what to stop doing, not what to start.',
    'It is easy to admire from a distance and harder to copy, because the details carry most of the weight.',
    'Several of the people we spoke to asked not to be named, not because the story is secret but because the credit is shared.',
    'There is a better argument here than either side is making, and it starts with the evidence.',
    'Good work rarely looks heroic up close. It looks like a rota and someone who remembers the details.',
    'The next year will show whether the change sticks, and the early signs are encouraging.',
    'None of this is inevitable; all of it is a choice, made by people who can be persuaded to choose differently.',
]
HEADS = ['What changed', 'How it works', 'The long view', 'What happens next', 'On the ground', 'A closer look', 'Why it matters']


# ================================================================ Quire
def quire():
    e = tdc.Export('quire')
    rng = random.Random(11)
    names = [('Hana Okafor', 'Design editor. Writes about objects, interfaces and the people who make them.', 'Lagos'),
             ('Mateo Silva', 'Engineering writer and former site-reliability lead.', 'Porto'),
             ('Ingrid Holm', 'Culture critic: books, film and the odd museum.', 'Oslo'),
             ('Ravi Menon', 'Science and health correspondent.', 'Pune'),
             ('Clara Weiss', 'Cities and transport. Cycles to every interview she can.', 'Berlin'),
             ('Jonah Reyes', 'Food writer and occasional cook.', 'Mexico City'),
             ('Aiko Tanaka', 'Travel essays and long walks.', 'Kyoto'),
             ('Samuel Owusu', 'Work and money: how people earn, spend and save.', 'Accra'),
             ('Leila Haddad', 'Climate and energy reporter.', 'Marseille'),
             ('Tom Becker', 'Books editor. Reads too much, recommends more.', 'Edinburgh')]
    writers = [e.user(n, bio, loc, face(FACES[i])) for i, (n, bio, loc) in enumerate(names)]
    topics = [('Design', 'Objects, interfaces and the craft of making things well.'),
              ('Engineering', 'How software and systems are built, run and repaired.'),
              ('Culture', 'Books, film, music and the ideas around them.'),
              ('Science', 'Research, discovery and the slow work of finding out.'),
              ('Cities', 'Streets, buildings and the systems that make a city work.'),
              ('Food', 'Kitchens, markets and what we choose to eat.'),
              ('Travel', 'Slow journeys and the places worth the effort.'),
              ('Work', 'Careers, money and how people spend their days.'),
              ('Climate', 'Energy, weather and a changing planet.'),
              ('Books', 'Reviews, reading lists and conversations with writers.')]
    for name, desc in topics:
        e.tag(name, desc)
    # (title, topic, writer index, photo, featured)
    stories = [
        ('The case for designing slower software', 'Design', 0, 'calm_office', True),
        ('What a good error message sounds like', 'Engineering', 1, 'code_dark', False),
        ('The museum that lets you touch everything', 'Culture', 2, 'theatre', False),
        ('Why your sleep tracker is probably wrong', 'Science', 3, 'lab', True),
        ('Streets that work for children work for everyone', 'Cities', 4, 'street', False),
        ('The market at six in the morning', 'Food', 5, 'market', False),
        ('A week on foot in the high valleys', 'Travel', 6, 'valley', True),
        ('What four-day weeks did to one small company', 'Work', 7, 'team', False),
        ('The wind farm the village owns', 'Climate', 8, 'wind', False),
        ('Ten books for a long winter', 'Books', 9, 'books', True),
        ('Paper prototypes are still the fastest tool we have', 'Design', 0, 'tablet_draw', False),
        ('Running a database for ten years without drama', 'Engineering', 1, 'dashboard', False),
        ('Why we keep rereading the same novels', 'Culture', 2, 'reader', False),
        ('What the first satellite images still teach us', 'Science', 3, 'earth', False),
        ('The bus route that changed a neighbourhood', 'Cities', 4, 'skyline', False),
        ('Cooking with what is left at the end of the week', 'Food', 5, 'bowl', False),
        ('Granite, pine and an empty trail', 'Travel', 6, 'granite', False),
        ('The quiet return of the paper notebook', 'Work', 7, 'notes', False),
        ('Solar on every roof, and then what?', 'Climate', 8, 'solar', False),
        ('In conversation with a translator', 'Books', 9, 'pages', False),
        ('The design of a good chair', 'Design', 0, 'desk', False),
        ('Code review as a kindness', 'Engineering', 1, 'code_glasses', False),
        ('The return of the local cinema', 'Culture', 2, 'city_night', False),
        ('How a lab decides what to measure', 'Science', 3, 'engineer', False),
        ('Bins, bags and the art of sorting', 'Cities', 4, 'bins', False),
        ('The economics of a cup of coffee', 'Food', 5, 'coffee', False),
        ('The coast at the end of the day', 'Travel', 6, 'coast', False),
        ('Meetings people actually want to attend', 'Work', 7, 'remote', False),
        ('Reading the weather before it arrives', 'Climate', 8, 'clouds', False),
        ('A typewriter, a deadline and a first novel', 'Books', 9, 'typewriter', False),
        ('Small screens, big decisions', 'Design', 0, 'phone', False),
        ('Why boring technology wins', 'Engineering', 1, 'laptop_plant', False),
        ('The newspaper as a public square', 'Culture', 2, 'newspapers', False),
        ('Seeds as an inheritance', 'Food', 5, 'seedlings', False),
        ('A lake that came back to life', 'Travel', 6, 'lake', False),
        ('The grid is the story', 'Climate', 8, 'pylons', False),
        ('Writing every morning for a year', 'Books', 9, 'notebook', False),
        ('Open-plan offices, twenty years on', 'Work', 7, 'open_plan', False),
        ('The engineers who keep the clocks right', 'Engineering', 1, 'engineer', False),
        ('Designing for the reader who is in a hurry', 'Design', 0, 'laptop_text', False),
    ]
    deks = {
        'Design': ['Good design is mostly patience: fewer features, better defaults and time to notice what people actually do.',
                   'The details nobody praises are the ones everybody would miss.',
                   'A field guide to the small decisions that make a thing feel finished.',
                   'What the best tools have in common, and why it is rarely novelty.'],
        'Engineering': ['Reliable systems are built from boring parts and honest notes.',
                        'Lessons from a decade of keeping things running when nobody is watching.',
                        'The craft is in the maintenance, not the launch.',
                        'What we learned the hard way, so you do not have to.'],
        'Culture': ['Why some stories keep finding new audiences long after they were made.',
                    'Notes on what we watch, read and argue about, and why it matters.',
                    'A critic\'s case for paying closer attention.'],
        'Science': ['The measurements are less dramatic than the headlines, and more useful.',
                    'How researchers decide what counts as evidence.',
                    'What the instruments see that we cannot.'],
        'Cities': ['Small changes at street level that residents noticed first.',
                   'How a city decides who its streets are for.',
                   'The everyday systems that make a city work, and who keeps them going.'],
        'Food': ['Shop first, decide what to cook afterwards.',
                 'Where the money goes, from the field to the plate.',
                 'Recipes and arguments from kitchens that waste very little.'],
        'Travel': ['Go slowly; the landscape rewards anyone willing to stop.',
                   'A week without signal, and what it was like to come back.',
                   'The best routes are rarely the fastest ones.'],
        'Work': ['What happens to a team when the calendar gets quieter.',
                 'Careers, money and the habits that hold a working week together.',
                 'The tools change; the habits that make work good do not.'],
        'Climate': ['Generating clean power was the easy part. Moving it is the real work.',
                    'What a changing climate looks like from one valley, one grid, one village.',
                    'The quiet adaptations already under way.'],
        'Books': ['What we are reading this season, and why.',
                  'A writer on the long, unglamorous road to a first book.',
                  'Recommendations from people who read for a living.'],
    }
    seen = {}
    for i, (title, topic, w, photo, featured) in enumerate(stories):
        n = seen.get(topic, 0)
        seen[topic] = n + 1
        standfirst = deks[topic][n % len(deks[topic])]
        e.post(title, article(rng, standfirst, GENERAL, HEADS), tags=[topic], authors=[writers[w]],
               excerpt=standfirst, image=img(P[photo]), featured=featured, days_ago=i)
    topics_page = e.page('Topics', [('p', 'Every topic we cover, with the newest stories in each.')], 'topics', 'Every topic we cover.')
    writers_page = e.page('Writers', [('p', 'Everyone who writes for Quire.')], 'writers', 'Everyone who writes for Quire.')
    e.page('About', [('p', 'Quire is an independent publication with many writers and many topics: design, engineering, culture, science and the places we live.'),
                     ('h2', 'How we work'), ('ul', ['Every story has a named writer', 'We correct mistakes in public', 'Readers pay for it, not advertisers'])],
           'about', 'An independent publication with many writers and many topics.', [writers[0]])
    for p in e.posts:
        if p['id'] == topics_page:
            p['custom_template'] = 'custom-all-topics'
        if p['id'] == writers_page:
            p['custom_template'] = 'custom-all-writers'
    e.setting('title', 'Quire')
    e.setting('description', 'Many writers, many topics: an independent publication.')
    e.menu('navigation', [('Home', '/'), ('Topics', '/topics/'), ('Writers', '/writers/'), ('About', '/about/')])
    e.menu('secondary_navigation', [('About', '/about/'), ('Topics', '/topics/'), ('Writers', '/writers/'), ('RSS', '/rss/')])
    with_header(e, {'title': 'Many-writer publication',
                    'description': 'A magazine with 40 stories by ten writers across ten topics.'})


# ================================================================ Wire
def wire():
    e = tdc.Export('wire')
    rng = random.Random(12)
    staff = [e.user(n, bio, loc, face(FACES[i])) for i, (n, bio, loc) in enumerate([
        ('Nadia Rahman', 'World editor.', 'London'), ('Marcus Hale', 'Politics correspondent.', 'Washington'),
        ('Elena Petrova', 'Business and markets reporter.', 'Frankfurt'), ('Daniel Kim', 'Technology reporter.', 'Seoul'),
        ('Grace Mensah', 'Science and climate reporter.', 'Nairobi'), ('Luis Ortega', 'Sport and culture writer.', 'Madrid')])]
    desks = [('World', 0), ('Politics', 1), ('Business', 2), ('Technology', 3), ('Science', 4), ('Climate', 4), ('Sport', 5), ('Culture', 5)]
    for name, _ in desks:
        e.tag(name, f'{name} news, as it happens.')
    who = dict(desks)
    # newest first: (title, desk, photo, featured)
    stories = [
        ('Leaders agree on a framework for the next round of climate talks', 'Climate', 'clouds', False),
        ('Central bank holds rates and signals patience into the spring', 'Business', 'stocks', False),
        ('Storm system moves east as forecasters extend warnings', 'Science', 'storm', False),
        ('Parliament passes the housing bill after a late-night session', 'Politics', 'parliament', False),
        ('Chipmakers report a stronger quarter as orders recover', 'Technology', 'code_glasses', False),
        ('Final whistle: the derby ends level after a late equaliser', 'Sport', 'football', False),
        ('Inside the court ruling that reshapes public hiring', 'Politics', 'justice', True),
        ('The theatre season opens with three new plays', 'Culture', 'theatre', True),
        ('Floods test a city that spent a decade getting ready', 'Climate', 'flood', True),
        ('How a small app became the city\'s favourite way to pay', 'Technology', 'shop_pay', True),
        ('Markets close higher as energy shares lead', 'Business', 'chart', False),
        ('Ministers meet to discuss the border agreement', 'World', 'capitol', False),
        ('Satellite data shows the fastest ice loss on record', 'Science', 'earth', False),
        ('New rail line opens two years ahead of schedule', 'World', 'skyline', False),
        ('Office towers find tenants as rents fall', 'Business', 'towers', False),
        ('Wind farm approved after a long local debate', 'Climate', 'wind', False),
        ('The new phone everyone is talking about, tested', 'Technology', 'phone', False),
        ('Opposition sets out an alternative budget', 'Politics', 'capitol', False),
        ('Drug prices fall as patents expire', 'Science', 'pills', False),
        ('Club confirms the signing of a young midfielder', 'Sport', 'football', False),
        ('Bookshops report their best December in years', 'Culture', 'books', False),
        ('Trade talks resume with a narrower agenda', 'World', 'parliament', False),
        ('Factory orders rise for a third month', 'Business', 'construction', False),
        ('Researchers map the city\'s heat islands street by street', 'Science', 'city_night', False),
        ('Grid operators prepare for a cold week', 'Climate', 'pylons', False),
        ('Startups turn to slower, steadier growth', 'Technology', 'team', False),
        ('Election officials publish the final turnout figures', 'Politics', 'newspapers', False),
        ('A museum reopens with its collection rehung', 'Culture', 'reader', False),
        ('Marathon organisers add a second start wave', 'Sport', 'street', False),
        ('Ports report record traffic before the holidays', 'World', 'coast', False),
        ('Savers move money as rates stay high', 'Business', 'money', False),
        ('Solar installations double in a year', 'Climate', 'solar', False),
        ('A software outage, explained', 'Technology', 'dashboard', False),
        ('The scientists counting birds in the city', 'Science', 'forest', False),
        ('Film festival announces its opening night', 'Culture', 'city_night', False),
        ('Cup draw sets up three first-round derbies', 'Sport', 'football', False),
    ]
    # Times: the first stories are from the small hours of 21 December
    # (UTC), the rest step back through the previous days.
    deks = {
        'World': ['Officials on both sides described the talks as overdue but workable.', 'Analysts expect neighbouring governments to respond cautiously.',
                  'Implementation is due to begin within ninety days.', 'Diplomats said the text took eleven rounds to agree.'],
        'Politics': ['Aides said the timetable could still slip if amendments multiply.', 'The vote is expected to be close.',
                     'Both parties claimed the outcome as a win.', 'The decision will be reviewed again next year.'],
        'Business': ['Traders said volumes were well above the monthly average.', 'Executives told analysts the outlook remains uneven.',
                     'The move was broadly anticipated, but its timing surprised some investors.', 'Regulators are expected to review the filing within weeks.',
                     'Economists see little change before the spring.'],
        'Technology': ['Smaller developers worry about the cost of compliance.', 'Researchers say the results have not yet been independently replicated.',
                       'The company says a fix is already rolling out.', 'Early reviews are cautiously positive.'],
        'Science': ['The data covers three decades of observations.', 'Forecasters expect the pattern to persist into next week.',
                    'The findings were published in a peer-reviewed journal.', 'Volunteers collected most of the measurements.'],
        'Climate': ['Emergency managers urged residents to check local alerts.', 'The plan sets targets for 2030 and a review every two years.',
                    'Local ownership changed the argument.', 'Operators say supply will hold if demand stays near forecasts.'],
        'Sport': ['The manager said the squad is still short of match fitness.', 'Tickets for the fixtures go on sale next week.',
                  'Organisers expect a record field.', 'The club did not disclose the fee.'],
        'Culture': ['Critics have called it the most ambitious season in years.', 'The programme runs until the end of March.',
                    'Booksellers credit word of mouth more than prizes.', 'Admission is free on the first Sunday of each month.'],
    }
    seen = {}
    minutes = 40
    for i, (title, desk, photo, featured) in enumerate(stories):
        n = seen.get(desk, 0)
        seen[desk] = n + 1
        dek = deks[desk][n % len(deks[desk])]
        pid = e.post(title, article(rng, dek, GENERAL, HEADS), tags=[desk],
                     authors=[staff[who[desk]]], excerpt=dek, image=img(P[photo]),
                     featured=featured)
        p = next(x for x in e.posts if x['id'] == pid)
        t = 21 * 24 * 60 + minutes - i * (35 if i < 6 else 95)  # minutes since 1 Dec, 00:00
        day, rest = divmod(t, 24 * 60)
        p['published_at'] = p['created_at'] = p['updated_at'] = f'2026-12-{day:02d}T{rest // 60:02d}:{rest % 60:02d}:00.000Z'
    e.page('About', [('p', 'Wire is a news site organised by time: the newest story leads, and the day runs down the timeline beside it.'),
                     ('h2', 'Corrections'), ('p', 'We correct mistakes at the foot of the story and note the time.')],
           'about', 'News, organised by time.', [staff[0]])
    e.setting('title', 'Wire')
    e.setting('description', 'The news, as it happens.')
    e.menu('navigation', [(n, f'/tag/{tdc.slugify(n)}/') for n, _ in desks[:5]])
    e.menu('secondary_navigation', [('About', '/about/'), ('Sport', '/tag/sport/'), ('Culture', '/tag/culture/'), ('RSS', '/rss/')])
    with_header(e, {'title': 'News by the hour',
                    'description': 'A news wire with 36 stories across eight desks.'})


# ================================================================ Stackline
def stackline():
    e = tdc.Export('stackline')
    rng = random.Random(13)
    team = [e.user('Priya Nair', 'Head of curriculum. Has taught JavaScript to over two thousand people.', 'Bangalore', face(FACES[4])),
            e.user('Ben Carter', 'Python instructor and data engineer.', 'Manchester', face(FACES[3]))]
    e.tag('Journal', 'Notes from the school: learning, careers and what we are building.')
    e.tag('Careers', 'Getting your first developer job.')
    e.tag('Learning', 'How to learn to code, and keep going.')
    lines = ['Thirty minutes a day beats a whole weekend once a month. Consistency builds the habit; the habit builds the skill.',
             'Read other people\'s code. It is the fastest way to learn what good looks like.',
             'Build something you will use. Motivation is easier when the project solves your own problem.',
             'Get stuck on purpose, then write down how you got unstuck. That note is worth more than any tutorial.',
             'Your first portfolio does not need ten projects. It needs three you can explain line by line.',
             'Ask questions in public. Someone else had the same one and was too shy to ask.',
             'Tests are not extra work; they are how you find out what your code really does.',
             'Version control from day one. Commit small, commit often, write messages for your future self.']
    posts = [('How to learn to code in thirty minutes a day', ['Journal', 'Learning'], 'laptop_plant', 0),
             ('Your first developer portfolio: three projects that matter', ['Journal', 'Careers'], 'laptop_desk', 0),
             ('Python or JavaScript first? A practical answer', ['Journal', 'Learning'], 'code_python', 1),
             ('What our graduates wish they had known on day one', ['Journal', 'Careers'], 'team', 0),
             ('Reading code you did not write', ['Journal', 'Learning'], 'code_glasses', 1),
             ('Inside a code review: what we look for', ['Journal'], 'dev_dark', 1)]
    for i, (title, tags, photo, a) in enumerate(posts):
        dek = lines[i]
        e.post(title, article(rng, dek, lines, HEADS), tags=tags,
               authors=[team[a]], excerpt=dek, image=img(P[photo]), days_ago=i * 4)
    e.page('About', [('p', 'Stackline is an online coding school: short, practical courses taught by working developers, with projects you can show an employer.'),
                     ('h2', 'How it works'), ('ul', ['Learn at your own pace, a lesson at a time', 'Build a project in every course', 'Get feedback from a real instructor'])],
           'about', 'An online coding school taught by working developers.', team)
    e.setting('title', 'Stackline')
    e.setting('description', 'Learn to code with short, practical courses.')
    e.menu('navigation', [('Journal', '/tag/journal/'), ('About', '/about/')])
    e.menu('secondary_navigation', [('All courses', '/courses/'), ('Journal', '/tag/journal/'), ('Careers', '/tag/careers/'), ('About', '/about/')])
    e.write()
    path = os.path.join(tdc.ROOT, 'stackline', 'demo', 'stackline-demo.json')
    data = json.load(open(path))
    data['vuuut'] = {'theme': 'stackline', 'title': 'Coding school',
                     'description': 'Online courses with a journal of learning and career guides.',
                     'tools': ['courses'], 'theme_settings': {}}
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)


# ================================================================ Wayfinder
def wayfinder():
    e = tdc.Export('wayfinder')
    rng = random.Random(14)
    eds = [e.user('Sofia Marques', 'Guide editor. Has eaten her way around Lisbon twice.', 'Lisbon', face(FACES[2])),
           e.user('James Whitaker', 'London and New York correspondent.', 'London', face(FACES[5])),
           e.user('Yuki Mori', 'Tokyo writer and coffee obsessive.', 'Tokyo', face(FACES[8]))]
    e.tag('Guides', 'Weekends, walks and where to start in each city.')
    for city in ['New York', 'Lisbon', 'Tokyo', 'London']:
        e.tag(city, f'Places and guides for {city}.')
    lines = ['Start early, before the crowds: the city is kindest at eight in the morning.',
             'Book the places you care about; leave the rest of the day open for whatever you find.',
             'Walk between neighbourhoods rather than taking the metro. The in-between streets are often the best.',
             'Eat where the queue is made of locals, and ask the person next to you what to order.',
             'Carry a little cash. The smallest places are often the ones worth finding.',
             'Save one evening for doing nothing in particular. It is usually the one you remember.',
             'Check the opening hours twice; many of the best places close on a Monday.',
             'A good café is the best guidebook: sit, listen, ask.']
    guides = [('A perfect weekend in Lisbon', 'Lisbon', 'lisbon_tram', 0, True),
              ('Tokyo after dark: where to eat and drink', 'Tokyo', 'tokyo_neon', 2, True),
              ('New York in three days, without rushing', 'New York', 'times_square', 1, True),
              ('A rainy day in London', 'London', 'big_ben', 1, False),
              ('The best cafés to work from in Lisbon', 'Lisbon', 'cafe', 0, False),
              ('Where to stay in Tokyo for a first visit', 'Tokyo', 'tokyo_street', 2, False),
              ('London along the river, on foot', 'London', 'london_bridge', 1, False),
              ('Brunch in Brooklyn: a short list', 'New York', 'restaurant', 1, False)]
    for i, (title, city, photo, a, featured) in enumerate(guides):
        dek = lines[i]
        e.post(title, article(rng, dek, lines, HEADS), tags=['Guides', city],
               authors=[eds[a]], excerpt=dek, image=img(P[photo]),
               featured=featured, days_ago=i * 3)
    e.page('About', [('p', 'Wayfinder is a city guide: places worth the trip in New York, Lisbon, Tokyo and London, chosen and visited by our editors.'),
                     ('h2', 'How places are chosen'), ('p', 'We visit every place we list, pay our own way, and update listings when they change.')],
           'about', 'A city guide, chosen and visited by our editors.', [eds[0]])
    e.setting('title', 'Wayfinder')
    e.setting('description', 'Places worth the trip, in four cities.')
    e.menu('navigation', [('Places', '/directory/'), ('Guides', '/tag/guides/'), ('New York', '/tag/new-york/'), ('Lisbon', '/tag/lisbon/'),
                          ('Tokyo', '/tag/tokyo/'), ('London', '/tag/london/'), ('About', '/about/')])
    e.menu('secondary_navigation', [('All places', '/directory/'), ('Guides', '/tag/guides/'), ('About', '/about/')])
    e.write()
    path = os.path.join(tdc.ROOT, 'wayfinder', 'demo', 'wayfinder-demo.json')
    data = json.load(open(path))
    data['vuuut'] = {'theme': 'wayfinder', 'title': 'City guide',
                     'description': 'A city guide with 24 places in four cities.',
                     'tools': ['directory'], 'theme_settings': {'places': 'new-york,lisbon,tokyo,london', 'directory_page': '/directory/'}}
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)


if __name__ == '__main__':
    quire()
    wire()
    stackline()
    wayfinder()
