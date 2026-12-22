#!/usr/bin/env python3
"""Build content/themes/natter/demo/natter-demo.json.

    python3 tools/demos/natter-demo.py

A podcast network, Good Company, for the Natter theme. Its three shows, their
episodes, hosts, guests, sponsors and reviews are not here: they come from the
Podcast app's `podcast-network` sample, named in the demo header (Rust:
crates/vuuut-admin-ui/src/podcast/sample_network.rs). This export holds what
belongs to the site: the pages the theme has templates for, five blog posts,
settings and menus. Photographs are Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def main():
    e = tdc.Export('natter')
    june = e.user('June Adeyemi', 'Hosts Small Hours. Used to drive the night bus.', image=img('1531123414780-f74242c2b052', 400))
    theo = e.user('Theo Lindgren', 'Half of Second Helpings. Does the washing up.', image=img('1552374196-c4e7ffc6e126', 400))
    hamish = e.user('Hamish Orr', 'Walks The Long Way Round, usually by accident.', image=img('1618077360395-f3068be8e001', 400))

    posts = [
        ('What we learned from two hundred voice messages', 'Second Helpings', theo, '1493770348161-369560ae357d',
         'We asked what you eat when nobody is watching. You told us, at length, with your mouths full.', [
             ('p', 'We expected maybe thirty. By the Friday the inbox was full and Marisol had started a spreadsheet, which is how you know a thing is serious.'),
             ('h2', 'The butter question'), ('p', 'Forty-one of you eat it off the knife. We are not here to judge, and one of us has done it on air.'),
             ('h2', 'The best one'), ('p', 'A man in Galway who lays the table properly, with a candle, and then eats cereal. We rang him. He is delightful.')]),
        ('How to record outside in the wind', 'The Long Way Round', hamish, '1551632811-561732d1e306',
         'A sock, a hedge and a great deal of patience. Everything I know about microphones and weather.', [
             ('p', 'People ask what microphone I use. It is a perfectly ordinary one with a hiking sock over it.'),
             ('h2', 'Find a hedge'), ('p', 'Wind does not stop for you, but it does go round things. Stand on the quiet side of a hedge, a wall or a tall friend.'),
             ('ul', ['Face away from the wind and talk over your shoulder', 'Record a minute of nothing at every stop', 'Eat the sandwich first']),
             ('p', 'If all of it fails, keep the recording. Some of our best moments are mostly gale.')]),
        ('Notes from the last bus', 'Small Hours', june, '1519501025264-65ba15a82390',
         'Six years of the same route, and the things people say when the lights go down.', [
             ('p', 'There is a rule on the night bus. Nobody taught it to me and everybody knows it: after one, you can say hello.'),
             ('quote', 'After one in the morning, you can say hello.'),
             ('p', 'I kept a notebook on the dashboard. Most of the first episode is in it, and so is the woman with the oranges.')]),
        ('Why we only make three shows', 'Good Company', theo, '1556910103-1c02745aae4d',
         'We get asked about the fourth one a lot. Here is why it does not exist.', [
             ('p', 'We could make more. We would also make them worse. Each show has one person who cannot stop thinking about it, and there are only so many of those in the building.'),
             ('p', 'If you have an idea that keeps you up at night, though, write to us. June will be awake.')]),
        ('Three episodes for a rainy Sunday', 'Good Company', june, '1428592953211-077101b2021b',
         'One from each show, in an order we argued about.', [
             ('p', 'Start with the stew, because it takes nine hours and you may as well put it on now. Then the field with no lights. Finish on the ridge, with headphones, when it gets dark.'),
             ('p', 'If it is still raining after that, there is always the biscuit tin.')]),
    ]
    for i, (title, tag, who, pic, ex, blocks) in enumerate(posts):
        e.post(title, blocks, tags=[tag], authors=[who], excerpt=ex, image=img(pic), days_ago=2 + i * 9)

    about = e.post('Who We Are', [
        ('p', 'Good Company is three podcasts and five people above a bicycle shop. We make shows for the parts of the day when you would like somebody to talk to: dinner, the night shift, the walk home.'),
        ('p', 'It started with one microphone that June won in a raffle. Theo borrowed it, Marisol talked over him, and Hamish asked if it worked in the rain.'),
        ('h2', 'What we promise'),
        ('ul', ['We ring people back', 'Nobody shouts', 'If we get something wrong, we say so at the start of the next one']),
        ('p', 'If you have a story, or a biscuit, we would like to hear about it.')],
        authors=[june], kind='page', slug='who-we-are', days_ago=60, image=img('1522202176988-66273c2fd55f', 1400),
        excerpt='Three podcasts, five people and one kettle.')
    for title, slug, ex in [
        ('Reviews', 'reviews', 'Kind words and fair points from the people who listen. Add yours.'),
        ('Follow Along', 'subscribe', 'Every show is free, in whichever app you already use.'),
        ('Blog', 'blog', 'Recipes, routes and the bits we could not fit in.'),
        ('Say Hello', 'contact', 'A question, a story, a correction or a biscuit recipe. A person reads all of them.')]:
        e.post(title, [], authors=[june], kind='page', slug=slug, days_ago=60, excerpt=ex)

    e.setting('title', 'Good Company')
    e.setting('description', 'Three friendly podcasts about food, the night shift and getting lost on purpose.')
    e.menu('navigation', [('Home', '/'), ('Shows', '/podcast/'), ('Who we are', '/who-we-are/'), ('Reviews', '/reviews/'),
                          ('Blog', '/blog/'), ('Contact', '/contact/')])
    e.menu('secondary_navigation', [('Shows', '/podcast/'), ('Who we are', '/who-we-are/'), ('Reviews', '/reviews/'),
                                    ('Blog', '/blog/'), ('Follow along', '/subscribe/'), ('Contact', '/contact/')])
    e.write()

    path = os.path.join(tdc.ROOT, 'natter', 'demo', 'natter-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] == about:
            p['custom_template'] = 'custom-about'
    data['vuuut'] = {
        'title': 'Natter podcast network',
        'description': 'A network of three shows with fifteen episodes, hosts, reviews and a blog.',
        'tools': ['podcast-network'],
        'theme_settings': {
            'hero_text': 'Three friendly podcasts about food, the night shift and getting lost on purpose.',
            'subscribe_url': '/subscribe/',
        },
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
