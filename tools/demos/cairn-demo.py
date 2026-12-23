#!/usr/bin/env python3
"""Build content/themes/cairn/demo/ (the pages as Markdown and the site).

    python3 tools/demos/cairn-demo.py

Cairn's sample is the documentation of a made-up mapping API: thirty-three
guides in eight sections, ten answers and six updates (cairn_pages.py). The
pictures are drawn by the theme's own map (cairn-studio/pictures.mjs).
"""
import importlib.util, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from cairn_pages import D

spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
demo = os.path.join(tdc.ROOT, 'cairn', 'demo')
# a colon in a summary would end the front matter, so every text is quoted
quote = lambda m: f'{m[1]}: {json.dumps(m[2], ensure_ascii=False)}'
for name, text in D.items():
    text = re.sub(r'^(title|summary|description|keywords): ([^"\n].*)$', quote, text.split('\n---\n', 1)[0], flags=re.M) + '\n---\n' + text.split('\n---\n', 1)[1]
    path = os.path.join(demo, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w').write(text)
kept = {os.path.join(demo, n) for n in D}
extra = [os.path.join(r, f) for r, _, fs in os.walk(demo) for f in fs if f.endswith('.md') and os.path.join(r, f) not in kept]
if extra:
    print('no longer written, remove by hand:', *extra, sep='\n  ')

e = tdc.Export('cairn')
team = e.user('Cairn team', 'We write the documentation of Cairn.')
e.post('About these docs', [('p', 'This sample shows the Cairn theme with the documentation of a made-up mapping service. Nothing in it can be ordered.'), ('h2', 'How to use it'), ('ul', ['The documentation is arranged in sections. Each section is a summit on the map.', 'The helpdesk answers one question at a time.', 'Updates say what changed and when.']), ('h2', 'Your own pages'), ('p', 'Write and arrange them under Apps, Docs & Updates, or import a folder of Markdown files. The map changes with them.')], authors=[team], kind='page', slug='about', excerpt='A sample for the Cairn theme.', days_ago=20)
for k, v in (('title', 'Cairn'), ('description', 'Tiles, routes and heights for every place on earth, from one small API.')):
    e.setting(k, v)
e.menu('navigation', [('Documentation', '/docs/'), ('API reference', '/docs/introduction/'), ('Helpdesk', '/helpdesk/'), ('Updates', '/updates/')])
e.menu('secondary_navigation', [('About', '/about/'), ('Report a mistake', '/helpdesk/wrong-name/')])
help_ = {'contact_text': 'Tell us what you were trying to do. A person reads every message.', 'contact_label': 'Contact support', 'contact_url': 'mailto:help@cairn.example'}
e.vuuut = {
    'theme': 'cairn', 'title': 'Documentation with a map', 'description': 'The documentation of a mapping API: 33 guides in eight sections with a two-column reference, a helpdesk and product updates.',
    'tools': [], 'theme_settings': {'hero_heading': 'Build with maps that know the ground', 'reference_sections': 'api-reference'},
    'docs': [
        {'folder': 'docs', 'kind': 'guide', 'path': 'docs', 'name': 'Documentation', 'intro': 'Guides, examples and the complete API reference.', 'search_hint': 'Search the documentation', **help_},
        {'folder': 'helpdesk', 'kind': 'help', 'path': 'helpdesk', 'name': 'Helpdesk', 'intro': 'Short answers to what people ask us most.', 'search_hint': 'Search the answers', **help_},
        {'folder': 'updates', 'kind': 'updates', 'path': 'updates', 'name': 'Updates', 'intro': 'What changed in Cairn, newest first.', 'search_hint': 'Search the updates'}],
}
e.write()
print(len(D), 'Markdown files')
