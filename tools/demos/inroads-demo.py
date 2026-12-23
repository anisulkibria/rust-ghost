#!/usr/bin/env python3
"""Build content/themes/inroads/demo/: the pages and articles of Wexmoor, a
made-up SEO, growth and marketing agency. Case studies, services, team, clients
and client words come from the portfolio sample `growth-agency`.

    python3 tools/demos/inroads-demo.py
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

img = lambda i, w=1800: f'https://images.unsplash.com/photo-{i}?w={w}&q=80&auto=format&fit=crop'
face = lambda i: f'https://images.unsplash.com/photo-{i}?w=300&h=300&q=80&auto=format&fit=crop&crop=faces'

e = tdc.Export('inroads')
hanna = e.user('Hanna Lindqvist', 'Founder and managing director of Wexmoor.', 'Minneapolis', face('1790575187910-20b6dd3d3ee5'))
daniel = e.user('Daniel Cho', 'Head of SEO at Wexmoor.', 'Minneapolis', face('1790575547092-72c0416fdfc7'))
martin = e.user('Martin Weiss', 'Head of analytics at Wexmoor.', 'Minneapolis', face('1790575169060-aeae367a83bb'))
amir = e.user('Amir Rahimi', 'Head of paid media at Wexmoor.', 'Minneapolis', face('1790575169259-4d47793c31b7'))
e.tag('SEO', 'How to be found by people who are looking for what you offer.')
e.tag('Growth', 'Winning new customers and keeping them.')
e.tag('Marketing', 'Content, advertising and email that work together.')
e.tag('Analytics', 'Numbers that help you decide.')

POSTS = [
    ('How to plan a marketing budget for the new year', ['Marketing'], hanna, '1758873268364-15bef4162221', 'Begin with the number of customers you need, not with last year\u2019s budget.', [
        ('p', 'Many companies take last year\u2019s budget and add ten percent. This is quick, but it does not tell you whether the money will be enough or whether it goes to the right places.'),
        ('h2', 'Begin with your target'), ('p', 'Write down how many new customers you need and how much a customer may cost. Multiply the two numbers. The result is the budget your plan requires.'),
        ('h2', 'Divide it by certainty'), ('p', 'Put about 70 percent into channels that already work. Use 20 percent to improve channels that show first results. Keep 10 percent for tests.'),
        ('h2', 'Check it every quarter'), ('p', 'A budget is a plan, not a promise. Compare the cost per customer of each channel every three months, and move money when the difference is clear.'),
        ('h2', 'What to write down'), ('ul', ['The target for new customers', 'The highest cost per customer you can accept', 'The budget of each channel', 'The date of the next review'])]),
    ('Which pages should you improve first?', ['SEO'], daniel, '1690378820474-b468b8ee64d3', 'A simple way to sort hundreds of pages in one afternoon.', [
        ('p', 'Most websites have more pages than anyone can look after. The good news is that a small part of them brings in most of the results.'),
        ('h2', 'Collect three numbers'), ('p', 'Export all pages with their visits, their average position in search and the sales they bring in. A spreadsheet is enough.'),
        ('h2', 'Look for pages that are almost there'), ('p', 'Pages between position four and fifteen are the best place to begin. People already see them, and a small improvement can double the number of visits.'),
        ('h2', 'Compare them with the first result'), ('p', 'Open the page in first place and yours next to it. What does it explain that yours does not? Add an example, a table or a clear answer at the top.'),
        ('h2', 'Give it time'), ('p', 'Wait four to six weeks before you judge the result, and change one thing at a time.')]),
    ('Five numbers every online store should know', ['Analytics', 'Growth'], martin, '1753161618037-e6a8f740fd47', 'You can answer most marketing questions with these five.', [
        ('p', 'Dashboards often show fifty numbers. In our work with online stores, five of them are enough for most decisions.'),
        ('h2', 'The five numbers'), ('ul', ['Visitors who buy: how many out of a hundred visitors place an order', 'Average order: revenue divided by the number of orders', 'Cost per new customer: all marketing costs divided by new customers', 'Second orders: the share of customers who come back within 90 days', 'Margin after marketing: what is left after goods, shipping and advertising']),
        ('h2', 'How they work together'), ('p', 'A higher cost per customer is fine if many customers return. A large average order does not help if the margin is small. Always look at the five numbers together.'),
        ('h2', 'Where to find them'), ('p', 'Your store and your accounting software know four of the five. For the cost per new customer, you need the invoices of all channels.')]),
    ('When does it make sense to advertise on search?', ['Marketing', 'Growth'], amir, '1702301266409-ed1bfe210971', 'Search ads work best when people already know what they need.', [
        ('p', 'Search ads reach people at the moment they look for something. That makes them valuable, and often expensive.'),
        ('h2', 'Good reasons to begin'), ('ul', ['People search for your product or service by name.', 'A new customer is worth much more than a click.', 'You want to test a market before you invest in SEO.']),
        ('h2', 'Good reasons to wait'), ('ul', ['Few people know that your kind of product exists.', 'Your website does not yet turn visitors into customers.', 'You cannot measure sales correctly.']),
        ('h2', 'How to test it'), ('p', 'Choose one product, ten keywords and a fixed budget for four weeks. At the end, compare the cost per customer with your limit. You will have a clear answer.')]),
    ('What a good monthly report looks like', ['Analytics'], martin, '1758873272809-7947b9a73fe5', 'One page, three questions and a decision at the end.', [
        ('p', 'A report should save time. If people need an hour to understand it, it is too long.'),
        ('h2', 'Did we reach the target?'), ('p', 'Show the target, the result and the same month of last year. One chart is enough.'),
        ('h2', 'Why?'), ('p', 'Name the two or three things that had the largest effect. Write them as sentences, not as another table.'),
        ('h2', 'What happens next?'), ('p', 'End with the next steps, and give each of them a person and a date.')]),
    ('How to write an article that people finish', ['SEO', 'Marketing'], daniel, '1719937206140-c4b208c78aa7', 'Answer the question early, and leave out what you would skip yourself.', [
        ('p', 'Readers decide within seconds whether to stay. These habits help them, and they help search engines to understand your page.'),
        ('h2', 'Answer first'), ('p', 'Give the short answer in the first paragraph. Readers who want to know more will stay for the details.'),
        ('h2', 'Use headings that say something'), ('p', 'A reader should understand the article from its headings alone. \u201cHow much does it cost?\u201d is better than \u201cPricing\u201d.'),
        ('h2', 'Show an example'), ('p', 'Numbers, pictures and real cases are easier to remember than general advice. Use at least one in every article.')]),
]
for i, (title, tags, who, pic, ex, blocks) in enumerate(POSTS):
    e.post(title, blocks, tags=tags, authors=[who], image=img(pic), excerpt=ex, days_ago=4 + i * 13)
e.post('Articles', [('p', 'All articles.')], authors=[hanna], kind='page', slug='articles', excerpt='What we learn in our work, written for people who run a business.', days_ago=30)
e.post('How we work', [
    ('h2', 'One person is responsible'), ('p', 'Each client has one specialist as a contact, from the first call to the monthly report. Other colleagues join when their skills are needed, and you always know who does what.'),
    ('h2', 'You keep everything'), ('p', 'Advertising accounts, data and content belong to you. If we ever stop working together, you can continue without us.')],
    tags=['#approach'], authors=[hanna], kind='page', slug='approach', excerpt='Four steps, one contact person and a clear target for every project.', image=img('1681949287382-052ea3954a51'), days_ago=30)
e.posts[-1]['fields'] = {
    'approach_steps': ['Understand | We study your business, your customers and your numbers, and we speak with your team.',
                       'Plan | You receive a plan with targets, costs and dates. We agree on it before the work begins.',
                       'Do the work | We write, build, test and improve. You see what is happening at any time.',
                       'Measure | Once a month we compare the results with the target and decide what comes next.'],
    'approach_questions': ['How soon will we see results? | Paid media and email often show results within the first two months. SEO and content usually need four to six months. We tell you what to expect before you decide.',
                           'What does it cost? | Most clients spend between $3,000 and $9,000 a month for our work. You receive a fixed price before we begin.',
                           'How long is the contract? | We suggest at least six months for SEO and content. After the first three months, you can cancel at the end of any month.',
                           'Do you work with our own team? | Yes. Many clients have writers, designers or developers of their own. We agree at the beginning who does which part.',
                           'Do you work with every kind of business? | We know online stores, software companies and local businesses best. If another agency suits you better, we will tell you.'],
}
for k, v in (('title', 'Wexmoor'), ('description', 'An agency for SEO, growth and marketing in Minneapolis.')):
    e.setting(k, v)
kids = [('SEO', 'seo'), ('Content marketing', 'content-marketing'), ('Paid media', 'paid-media'), ('Email marketing', 'email-marketing'), ('Conversion optimization', 'conversion-optimization'), ('Analytics', 'analytics')]
e.setting('navigation', [{'label': 'Case studies', 'url': '/portfolio/'},
                         {'label': 'Services', 'url': '/portfolio/services/', 'children': [{'label': l, 'url': f'/portfolio/services/{s}/'} for l, s in kids]},
                         {'label': 'How we work', 'url': '/approach/'}, {'label': 'About', 'url': '/portfolio/about/'}, {'label': 'Articles', 'url': '/articles/'}], kind='array')
e.menu('secondary_navigation', [('Case studies', '/portfolio/'), ('How we work', '/approach/'), ('About', '/portfolio/about/'), ('Articles', '/articles/'), ('Contact', '/portfolio/contact/')])
e.vuuut = {
    'theme': 'inroads', 'title': 'SEO and marketing agency',
    'description': 'The portfolio of an agency: seven case studies with growth charts, six services, a team, client words and six articles.',
    'tools': ['growth-agency'], 'theme_settings': {'numbers': '12 | specialists; 9 | years in business; 140 | companies helped; 3.4 | years, the average client stays'},
}
e.write()
group = {'groups': [{'name': 'How we work', 'description': 'The steps and questions on the page How we work. Give the page the address approach, and the homepage shows the steps, too.',
                     'location': 'page', 'tag': 'hash-approach', 'themes': ['inroads'], 'fields': [
                         {'key': 'approach_steps', 'label': 'Steps', 'type': 'list', 'help': 'One per line, in order: “Plan | You receive a plan with targets and dates.”'},
                         {'key': 'approach_questions', 'label': 'Common questions', 'type': 'list', 'help': 'One per line: “What does it cost? | You receive a fixed price.”'}]}]}
with open(os.path.join(tdc.ROOT, 'inroads', 'demo', 'custom-fields.json'), 'w') as f:
    json.dump(group, f, ensure_ascii=False, indent=1)
