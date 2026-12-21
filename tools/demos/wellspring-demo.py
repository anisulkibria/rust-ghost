#!/usr/bin/env python3
"""Build content/themes/wellspring/demo/wellspring-demo.json.

    python3 tools/demos/wellspring-demo.py

An independent magazine for the Wellspring theme: 38 stories across nine
sections by five writers, six of them featured (the Highlight header
lists them), About and Contact pages, and a ten-item menu so the masthead shows
its "•••" dropdown after the ninth item. Photographs are Unsplash (checked
to resolve on 2026-12-21); replace them with your own.
Load with Tools → Demo content, or `vuuut import-content FILE [--with-settings]`.
"""
import importlib.util, json, os, random

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

THEME = 'wellspring'


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def face(pid):
    return f'https://images.unsplash.com/photo-{pid}?w=300&h=300&q=80&auto=format&fit=crop&crop=faces'


LAKE_BOAT = '1501785888041-af3ef285b470'
MISTY_HILLS = '1470071459604-3b5ec3a7fe05'
FOREST_PATH = '1441974231531-c6227db76b6e'
DESERT_ROAD = '1500530855697-b586d89ba3ee'
VALLEY_MIST = '1469474968028-56623f02e42e'
ABOVE_CLOUD = '1506905925346-21bda4d32df4'
FOREST_BRIDGE = '1447752875215-b2761acb3c5d'
WATERFALL = '1433086966358-54859d0ed716'
BEACH = '1507525428034-b723cf961d3e'
SURF_AERIAL = '1505142468610-359e7d316be0'
HIGH_VALLEY = '1464822759023-fed622ff2c3b'
FIELD_SUNSET = '1500382017468-9049fed747ef'
SEEDLINGS = '1523348837708-15d4a09cfac2'
HANDS_SOIL = '1542601906990-b4d3fb778b09'
WIND = '1466611653911-95081537e5b7'
PYLONS = '1473341304170-971dccb5ac1e'
SOLAR = '1509391366360-2e959784a276'
SOLAR_FARM = '1497435334941-8c899ee9e8e9'
COFFEE = '1495474472287-4d71bcdd2085'
MARKET = '1488459716781-31db52582fe9'
BOWL = '1512621776951-a57141f2eefd'
GREENS = '1543362906-acfc16c67564'
STREET = '1449824913935-59a10b8d2000'
CITY_COAST = '1477959858617-67f85cf4f1df'
CITY_SUNSET = '1480714378408-67cf0d13bc1b'
CITY_NIGHT = '1496568816309-51d7c20e3b21'
FRIENDS_HILL = '1529156069898-49953e39b3ac'
CHILDREN = '1488521787991-ed7bbaae773c'
BINS = '1532996122724-e3c354a0b15b'
WAVE = '1559827260-dc66d52bef19'
ASTRONAUT = '1454789548928-9efd52dc4031'
EARTH = '1446776811953-b23d57bd21aa'
LAB_GLASS = '1532094349884-543bc11b234d'
ENGINEER = '1581091226825-a6a2a5aee158'
NEWSPAPERS = '1504711434969-e33886168f5c'
READER = '1495020689067-958852a7765e'
TYPEWRITER = '1585829365295-ab7cd400c167'
BOOKS = '1516979187457-637abb4f9353'
DUSK_RIDGES = '1500964757637-c85e8a162699'
FOG_FOREST = '1418065460487-3e41a6c84dc5'
GRANITE = '1426604966848-d7adac402bff'
COAST_DUSK = '1475924156734-496f6cac6ec1'

FACES = ['1494790108377-be9c29b29330', '1507003211169-0a1dd7228f2d', '1438761681033-6461ffad8d80',
         '1500648767791-00dcc994a43e', '1534528741775-53994a69daeb']

SECTIONS = [
    ('Climate', 'How a changing climate reaches the ground: forests, ice, weather and the people reading them.'),
    ('Water', 'Rivers, lakes, rain and the long work of keeping water clean and close.'),
    ('Energy', 'Wind, sun and the grid that has to carry it all.'),
    ('Food', 'Markets, kitchens, seeds and what it takes to eat well and fairly.'),
    ('Cities', 'Streets, buildings and the everyday systems that make a city work.'),
    ('Science', 'Instruments, laboratories and the slow business of finding out.'),
    ('People', 'Profiles of the neighbours, volunteers and builders behind the stories.'),
    ('Travel', 'Slow journeys through landscapes worth the effort.'),
    ('Opinion', 'Columns and essays from our writers and readers.'),
]

# Paragraphs each section's stories draw on, so the articles read like the
# section they sit in. Picked with a fixed seed: same text every run.
LINES = {
    'Climate': [
        'The records go back further than most people expect: diaries kept by farmers, ships’ logs, the notebooks of a parish priest who wrote down the first frost every year for forty years.',
        'Put together, those small observations say the same thing the satellites say, only more slowly and in a voice people recognise.',
        'Scientists in the field are careful with the word “unprecedented”. They prefer to show the measurements and let the line on the chart do the talking.',
        'What changes first is rarely dramatic. It is the date the ice goes out, the week the swallows arrive, the month the well runs low.',
        'Adaptation is already happening, mostly without headlines: a different seed, a later harvest, a road rebuilt a metre higher than before.',
    ],
    'Water': [
        'Every river is a record of the land it drains. Read it carefully and it tells you what happened upstream last week and last century.',
        'The engineers we spoke to were less interested in big dams than in small, patient fixes: a mended pipe, a restored bank, a meadow allowed to flood again.',
        'Clean water is a system, not a substance. It depends on soil, on forests, on the habits of people who will never see the tap it reaches.',
        'Volunteers walk the same stretch of bank every month, testing, photographing and writing down what they find in a shared notebook.',
        'When the rains came back, the town did not celebrate. It started measuring, so that next time it would know earlier.',
    ],
    'Energy': [
        'The turbines turn slowly enough to count. Up close they hum rather than roar, and the sheep beneath them do not look up.',
        'Generating clean power turned out to be the easy part. Moving it to where people need it, at the moment they need it, is the real work.',
        'Local ownership changed the argument. When the profits pay for the village hall, the view from the ridge looks different.',
        'Engineers talk about the grid the way sailors talk about weather: something to respect, plan around and never fully control.',
        'Storage is getting cheaper every year, and with it the old objection that the sun goes down and the wind drops.',
    ],
    'Food': [
        'By six the stalls are up and the first customers are the other traders, buying breakfast from each other before the crowds arrive.',
        'A good market is an argument about value. Price matters, but so does knowing who grew it and when it came out of the ground.',
        'The best cooks we met shared one habit: they shop first and decide what to make afterwards.',
        'Saving seed is the oldest form of plant breeding. Each year’s choice of which plants to keep shapes next year’s garden.',
        'Waste is mostly a planning problem. The kitchens that throw away least are the ones that write things down.',
    ],
    'Cities': [
        'A street is a shared room. Who gets to use it, and how fast, is a decision someone made and someone else can change.',
        'The changes that residents noticed most were small: a bench, a tree, a crossing that waits long enough for an older walker.',
        'City data is only useful when people can see it. The best projects published everything, including what did not work.',
        'Night shift workers keep the city running while it sleeps, and they see a version of it most of us never will.',
        'Density done well feels generous: corner shops, short walks, neighbours who recognise each other.',
    ],
    'Science': [
        'Most of science is maintenance. Instruments drift, sensors foul, software ages, and someone has to notice before the data goes wrong.',
        'The lab is quieter than you might imagine. People talk in low voices, and the loudest thing in the room is the air handling.',
        'A good measurement includes its own uncertainty. The researchers we met were proudest of the error bars.',
        'From orbit, the planet looks calm. The detail only appears when you compare one year’s pictures with the next.',
        'Open data has changed who gets to do research. A student with a laptop can now ask questions that once needed a ship.',
    ],
    'People': [
        'She has lived on the same street for fifty years and keeps a list of everyone who has moved in, with the date they arrived.',
        'Nobody asked them to start. They noticed a problem, found three friends and turned up the next Saturday with gloves and a wheelbarrow.',
        'The children did most of the planting. The adults carried water and tried not to give too much advice.',
        'Asked why he keeps going, he shrugs and points at the hill: it was bare when he started and now it is not.',
        'Community work rarely looks heroic. It looks like a rota, a group chat and someone who always remembers the biscuits.',
    ],
    'Travel': [
        'Go slowly. The landscape rewards anyone willing to stop, and most of what is worth seeing is a short walk from the car park.',
        'The guesthouse had no signal and a shelf of other travellers’ books. By the third day nobody missed the signal.',
        'Mornings are best: cool air, empty paths, and the light coming low across the valley.',
        'Local guides know which trails are crowded and which are quietly better. It is worth asking, and worth paying them well.',
        'Take the train if you can. The journey becomes part of the trip rather than the gap before it.',
    ],
    'Opinion': [
        'We should be honest about what this costs and who pays for it.',
        'There is a better argument here than either side is making, and it starts with listening to the people closest to the problem.',
        'The evidence points somewhere less comfortable than the slogans, which is usually a sign it is pointing somewhere true.',
        'None of this is inevitable. All of it is a choice, made by people who can be persuaded to choose differently.',
        'Slowness is not a flaw in good work. It is often the reason the work is good.',
    ],
}

HEADS = ['What we found', 'How it works', 'The long view', 'What happens next', 'On the ground', 'A closer look']


def story(section, excerpt, rng):
    pool = LINES[section]
    heads = rng.sample(HEADS, 2)
    p = rng.sample(pool, 5)
    return [
        ('p', excerpt),
        ('p', p[0]), ('p', p[1]),
        ('h2', heads[0]), ('p', p[2]),
        ('quote', p[3]),
        ('h2', heads[1]), ('p', p[4]),
        ('p', 'We will keep following this story. If you have seen something we should know about, write to us. We read every message.'),
    ]


def main():
    e = tdc.Export(THEME)
    rng = random.Random(21)

    amara = e.user('Amara Okafor', 'Editor of Wellspring. Writes about water, land and the people who look after them.', 'Lisbon', face(FACES[0]))
    tomas = e.user('Tomas Lindqvist', 'Climate and science correspondent. Previously a field technician in the Arctic.', 'Tromsø', face(FACES[1]))
    lucia = e.user('Lucía Moreno', 'Cities and travel writer. Walks everywhere she can.', 'Valencia', face(FACES[2]))
    kenji = e.user('Kenji Watanabe', 'Energy reporter. Likes grids, maps and long train journeys.', 'Osaka', face(FACES[3]))
    priya = e.user('Priya Raman', 'Food editor and keeper of the office seed library.', 'Bristol', face(FACES[4]))

    for name, desc in SECTIONS:
        e.tag(name, desc)

    # (title, section, excerpt, photo, author, featured)
    stories = [
        ('Where the river begins', 'Water', 'We followed a river from the sea back to a spring in the hills, and met the people who keep it running clean.', WATERFALL, amara, True),
        ('The wind farm next door', 'Energy', 'A village voted to own its turbines. Five years later, the money pays for the bus, the hall and the broadband.', WIND, kenji, True),
        ('Looking back at the planet', 'Science', 'Thirty years of satellite pictures, compared one season at a time, show a world changing in plain sight.', EARTH, tomas, True),
        ('The market at six in the morning', 'Food', 'Before the city wakes, the traders have already eaten, argued about prices and sold their best tomatoes to each other.', MARKET, priya, False),
        ('Streets that slow down', 'Cities', 'One neighbourhood lowered its speed limit, planted trees and widened the pavements. Here is what changed.', STREET, lucia, False),
        ('The year the glaciers spoke up', 'Climate', 'Mountain guides keep the most detailed records of retreating ice. Scientists have started to listen.', ABOVE_CLOUD, tomas, True),
        ('In praise of the local newspaper', 'Opinion', 'A town without its own paper loses more than news. It loses the habit of paying attention to itself.', READER, amara, False),
        ('The lake that came back', 'Water', 'Twenty years after it was declared lifeless, the lake has fish, swimmers and a waiting list for boats.', LAKE_BOAT, amara, True),
        ('Solar on every roof, and then what?', 'Energy', 'Rooftop panels are now the cheapest power most households can buy. The harder question is what the grid does at noon.', SOLAR, kenji, False),
        ('The children who planted a hill', 'People', 'A school class planted two hundred trees on a bare hillside. Ten years on, they came back to count them.', CHILDREN, lucia, True),
        ('Seeds as an inheritance', 'Food', 'In a library of jars and envelopes, gardeners swap the varieties their grandparents grew.', SEEDLINGS, priya, False),
        ('A week in the high valleys', 'Travel', 'No car, no signal and a different guesthouse every night: walking between villages in the mountains.', HIGH_VALLEY, lucia, False),
        ('What a warmer winter does to a forest', 'Climate', 'Mild winters sound pleasant. For the trees, the insects and the people who manage them, they are anything but.', FOG_FOREST, tomas, False),
        ('A city that learned to drink its rain', 'Water', 'Green roofs, rain gardens and a lot of patient engineering turned a flood problem into a water supply.', CITY_COAST, lucia, False),
        ('The grid is the story', 'Energy', 'Power lines are not glamorous, but every promise about clean energy depends on them.', PYLONS, kenji, False),
        ('A kitchen garden in forty square feet', 'Food', 'You do not need a field to grow food. You need a sunny wall, good soil and a notebook.', GREENS, priya, False),
        ('Inside a lab that grows nothing', 'Science', 'The clean room where water samples from a hundred rivers are tested, one careful step at a time.', LAB_GLASS, tomas, False),
        ('The city at night, measured', 'Cities', 'Light, noise, footsteps and buses: a year of sensors shows what the city does while it sleeps.', CITY_NIGHT, lucia, False),
        ('Write it down: the case for slow journalism', 'Opinion', 'The best reporting takes time. Readers can tell, and more of them are willing to wait for it.', TYPEWRITER, amara, False),
        ('Hands in the soil', 'People', 'Meet the volunteers who rebuild a neglected allotment every spring, and the neighbours who join them.', HANDS_SOIL, priya, False),
        ('Bridges in the rainforest', 'Travel', 'Walkways through the canopy let visitors in without wearing a path through the forest floor.', FOREST_BRIDGE, lucia, False),
        ('Counting carbon in a single field', 'Climate', 'A farmer and a soil scientist spent three years measuring one field. The answer was more interesting than the headline.', FIELD_SUNSET, tomas, False),
        ('Reading the tide tables', 'Water', 'Fishers, surfers and harbour masters all read the same tables, and each sees something different.', SURF_AERIAL, amara, False),
        ('Fields of glass', 'Energy', 'Solar farms and sheep can share a field. The farmers who tried it explain how.', SOLAR_FARM, kenji, False),
        ('Eating with the seasons, honestly', 'Food', 'Seasonal eating is easy to praise and harder to practise. A month of trying, with recipes.', BOWL, priya, False),
        ('The engineers who fix the instruments', 'Science', 'Behind every climate record is a technician with a toolbox, a spare sensor and a long drive.', ENGINEER, tomas, False),
        ('Bins, bags and the art of sorting', 'Cities', 'Recycling works when it is simple. One city made it simple, and the numbers moved.', BINS, lucia, False),
        ('Friends, a hill and a long view', 'People', 'Every Sunday for ten years, the same group has walked up the same hill. They have started a record of what they see.', FRIENDS_HILL, amara, False),
        ('Granite and pine', 'Travel', 'An autumn week among cliffs and old forest, and the rangers who keep the trails open.', GRANITE, lucia, False),
        ('We need fewer dashboards and more walks', 'Opinion', 'You learn more about a place from an afternoon on foot than from a month of charts.', DUSK_RIDGES, kenji, False),
        ('The quiet return of the wetlands', 'Climate', 'Farmers are letting low fields flood again. The birds noticed first.', MISTY_HILLS, tomas, False),
        ('Notes from a dry valley', 'Water', 'After three dry summers, a valley is rethinking every drop, from the reservoir to the kitchen tap.', DESERT_ROAD, amara, False),
        ('The economics of a cup of coffee', 'Food', 'Where the money goes, from the farm to the café counter, and why the grower sees so little of it.', COFFEE, priya, False),
        ('Skylines and the people beneath them', 'Cities', 'Towers make the postcards, but the city is lived at street level. A walk through both.', CITY_SUNSET, lucia, False),
        ('A small step for a weather model', 'Science', 'Better forecasts start with better data. A new generation of instruments is going up, and out.', ASTRONAUT, kenji, False),
        ('The coast at the end of the day', 'Travel', 'Low tide, long light and a path that follows the shore for twenty miles.', COAST_DUSK, lucia, False),
        ('Read the old books', 'Opinion', 'Many of today’s arguments about land and water were had a century ago, and settled better.', BOOKS, amara, False),
        ('The valley in the morning', 'Climate', 'Mist, cold air and a weather station on a rock: how a mountain valley makes its own climate.', VALLEY_MIST, tomas, False),
    ]
    for i, (title, section, excerpt, photo, author, featured) in enumerate(stories):
        e.post(title, story(section, excerpt, rng), tags=[section], authors=[author], excerpt=excerpt,
               image=img(photo), featured=featured, days_ago=i * 2)

    e.page('About', [
        ('p', 'Wellspring is an independent magazine about water, land, food and the places we live. We publish reported stories, essays and photographs, and we are paid for by our readers.'),
        ('h2', 'What we believe'),
        ('ul', ['Slow is fine if it is right', 'Show the evidence, including the uncertainty', 'People closest to a problem usually understand it best']),
        ('h2', 'The team'),
        ('p', 'Five writers in five cities, working with photographers and contributors around the world.'),
    ], 'about', 'An independent magazine about water, land, food and the places we live.', [amara])
    e.page('Contact', [
        ('p', 'Story tips, corrections and letters are all welcome. We read every message, and we reply to most.'),
        ('h2', 'Tips and letters'), ('p', 'editors@example.com'),
        ('h2', 'Partnerships'), ('p', 'partners@example.com'),
    ], 'contact', 'Tips, corrections and letters.', [amara])

    e.setting('title', 'Wellspring')
    e.setting('description', 'An independent magazine about water, land, food and the places we live.')
    # Ten items: nine on the bar, the tenth under the masthead's "•••".
    e.menu('navigation', [(n, f'/tag/{tdc.slugify(n)}/') for n, _ in SECTIONS] + [('About', '/about/')])
    e.menu('secondary_navigation', [('About', '/about/'), ('Contact', '/contact/'), ('Opinion', '/tag/opinion/'),
                                    ('RSS', '/rss/')])
    e.write()

    path = os.path.join(tdc.ROOT, THEME, 'demo', f'{THEME}-demo.json')
    data = json.load(open(path))
    # Tools → Demo content reads this header for the card's words.
    data['vuuut'] = {
        'theme': THEME,
        'title': 'Independent magazine',
        'description': 'A magazine with 38 stories in nine sections by five writers.',
        'tools': [],
        'theme_settings': {},
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
