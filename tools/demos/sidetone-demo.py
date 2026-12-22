#!/usr/bin/env python3
"""Build content/themes/sidetone/demo/sidetone-demo.json.

    python3 tools/demos/sidetone-demo.py

A true crime show for the Sidetone theme. The show, its sixteen episodes,
hosts, guests, sponsors and listener reviews are not here: they come from the
Podcast app's `podcast-crime` sample, named in the demo header (Rust:
crates/vuuut-admin-ui/src/podcast/sample_crime.rs). This export holds what
belongs to the site: the Hosts, Reviews, Subscribe, Contact and Blog pages the theme
has templates for, six blog posts, settings and menus. Photographs are
Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


ELIAS = '1522075469751-3a6694fb2f61'
NORA = '1614283233556-f35b0c801ef1'
HEADPHONES = '1583394838336-acd977736f90'
FOG = '1418065460487-3e41a6c84dc5'


def main():
    e = tdc.Export('sidetone')
    elias = e.user('Elias Kerr', 'Host of The Quiet Mile. Nine years on a newspaper night desk.', image=img(ELIAS, 400))
    nora = e.user('Nora Vance', 'Producer of The Quiet Mile. Finds the files and makes the calls.', image=img(NORA, 400))

    posts = [
        ('How we check a case before we record it', 'Behind the Show', nora, '1585829365295-ab7cd400c167',
         'Three sources, two phone calls and one rule about families. What happens in the fortnight before an episode.', [
             ('p', 'Most of the work happens before anyone opens a microphone. A case goes on the wall with three empty boxes under it: a document, a person who was there, and somebody who disagrees with both.'),
             ('h2', 'The document'), ('p', 'It is usually dull. A lending record, a work order, a page of a log. Dull papers are the good ones, because nobody bothered to tidy them.'),
             ('h2', 'The people'), ('p', 'We ring the family first, always, and we ask before we tell them which case it is. If they say no, the episode stops there. Seven have.'),
             ('quote', 'If the family says no, there is no episode.'),
             ('h2', 'The disagreement'), ('p', 'Then we look for the person who thinks we have it wrong. About one time in five, they are right.')]),
        ('The microphones we use, and the one we regret', 'Behind the Show', elias, '1590602847861-f357a9332bbc',
         'You keep asking, so here is the whole kit, what it cost and what we would buy again.', [
             ('p', 'We record in a spare room with a duvet on the door. The kit is smaller than you would think, and most of it was second-hand.'),
             ('h2', 'What we use'), ('ul', ['One broadcast microphone for each of us', 'A two-channel recorder that runs on batteries', 'Closed headphones, so nothing leaks', 'A duvet']),
             ('h2', 'What we regret'), ('p', 'A very good, very sensitive studio microphone that picked up next door\'s kettle. It is in episode five if you know where to listen.')]),
        ('Going back to Corrow', 'Field Notes', nora, '1441974231531-c6227db76b6e',
         'A year after the first episode we drove out to the lane again, with a listener\'s photograph and a tape measure.', [
             ('p', 'The lane is shorter than it sounds. You can walk the whole mile in eighteen minutes, and in that time we met one tractor and one very interested dog.'),
             ('h2', 'The marker'), ('p', 'The stone in the photograph is still there, behind the hedge. It gives the distance to a village that has been under the reservoir since 1961.'),
             ('p', 'We took our own pictures, measured the verge, and stood for a while where the car was found. Then the radio in our car changed station by itself, and we went home.')]),
        ('Five shows for a long drive', 'Listening', elias, '1500530855697-b586d89ba3ee',
         'What we put on when we are not making ours. No crime in this list, we promise.', [
             ('p', 'People ask what we listen to. Mostly it is not this. After a week in the files you want somebody to tell you about bread, or the sea.'),
             ('h2', 'For staying awake'), ('p', 'Anything where two people disagree politely. It is much harder to nod off in the middle of an argument.'),
             ('h2', 'For the last ten miles'), ('p', 'The shipping forecast. It has never let us down.')]),
        ('Reading a letter like a linguist', 'Field Notes', nora, '1455390582262-044cdead277a',
         'Dr Amara Osei showed us how she reads an unsigned letter. Start with the punctuation.', [
             ('p', 'People choose their words. They do not choose their commas. That was the first thing Dr Osei told us, and it changed how we read everything in the folder.'),
             ('h2', 'Three things to look for'), ('ul', ['What the writer does before the word "but"', 'How they write a date', 'Which mistakes they make twice']),
             ('p', 'None of it proves anything alone. Together it is like hearing a voice in the next room: you could not swear to it, but you know who it is.')]),
        ('Season two begins', 'Behind the Show', elias, '1519638399535-1b036603ac77',
         'Seven new cases, a city we have never recorded in and a correction we owe you.', [
             ('p', 'We are back, every Wednesday until the end of the year. This season spends more time indoors: a hallway, a library, the front seat of a taxi.'),
             ('p', 'We also have a correction to make about the radio in the first episode. Eleven of you wrote in. You were right, and it matters more than any of us thought.')]),
    ]
    for i, (title, tag, who, pic, ex, blocks) in enumerate(posts):
        e.post(title, blocks, tags=[tag], authors=[who], excerpt=ex, image=img(pic), days_ago=3 + i * 11)

    # its own address, because a new site already has a page at /about/
    about = e.post('Meet the Hosts', [
        ('p', 'The Quiet Mile began as a folder. For nine years Elias worked the night desk of a regional paper, and when a case stopped being news he kept the cutting. By the time he left there were more than two hundred.'),
        ('p', 'Nora was the archivist he kept ringing to ask for things. One evening she asked him what it was all for. The first episode was recorded in her kitchen a month later.'),
        ('h2', 'How we work'),
        ('p', 'Every episode is one case and under ten minutes long. We speak to the family before anyone else, we check every date against a document, and when we get something wrong we say so at the start of the next one.'),
        ('p', 'We end with the question the file never answered. If you know something about it, please write to us.')],
        authors=[elias], kind='page', slug='hosts', days_ago=60, image=img(NORA, 1200),
        excerpt='Two people, one folder of cuttings and a kitchen table.')
    e.post('Reviews', [], authors=[elias], kind='page', slug='reviews', days_ago=60,
           excerpt='What listeners say about the show. Add your own, we read every one.')
    e.post('Subscribe', [], authors=[elias], kind='page', slug='subscribe', days_ago=60,
           excerpt='A new case every Wednesday, wherever you listen.')
    e.post('Blog', [], authors=[elias], kind='page', slug='blog', days_ago=60,
           excerpt='Field notes, corrections and the things that did not fit in an episode.')

    e.post('Contact Us', [], authors=[elias], kind='page', slug='contact', days_ago=60,
           excerpt='A case we should look at, a question for the show, or something we got wrong. We read everything.')

    contact = '/contact/'
    e.setting('title', 'The Quiet Mile')
    e.setting('description', 'A true crime podcast. One unsolved case, told in the time it takes to drive home.')
    e.menu('navigation', [('Home', '/'), ('Hosts', '/hosts/'), ('Episodes', '/podcast/'), ('Reviews', '/reviews/'),
                          ('Blog', '/blog/'), ('Contact Us', contact), ('Subscribe', '/subscribe/')])
    e.menu('secondary_navigation', [('Home', '/'), ('Episodes', '/podcast/'), ('Hosts', '/hosts/'), ('Blog', '/blog/'),
                                    ('Reviews', '/reviews/'), ('Contact', contact)])
    e.write()

    path = os.path.join(tdc.ROOT, 'sidetone', 'demo', 'sidetone-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] == about:
            p['custom_template'] = 'custom-about'
    data['vuuut'] = {
        'title': 'Sidetone true crime podcast',
        'description': 'A true crime show with sixteen episodes, hosts, guests, sponsors and listener reviews.',
        'tools': ['podcast-crime'],
        # Only photos and addresses: the headlines follow the show, so they
        # are right whichever show the site has.
        'theme_settings': {
            'hero_image': img(ELIAS, 1400),
            'join_image': img(HEADPHONES, 1400),
            'newsletter_image': img(FOG),
            'about_url': '/hosts/',
            'subscribe_url': '/subscribe/',
        },
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
