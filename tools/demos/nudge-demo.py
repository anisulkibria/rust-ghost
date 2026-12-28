#!/usr/bin/env python3
"""Build content/themes/nudge/demo/: the articles of Mika Lorenz, a made-up
designer in Copenhagen. Projects, services, experience and client words
come from the portfolio sample `designer-developer`; the pictures of the
projects are drawn by `tools/demos/nudge-studio/pictures.sh`.

    python3 tools/demos/nudge-demo.py
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

work = lambda n: f'/assets/images/work/{n}.webp'
FACE = 'https://images.unsplash.com/photo-1614644147724-2d4785d69962?w=600&h=600&q=80&auto=format&fit=crop&crop=faces'
e = tdc.Export('nudge')
mika = e.user('Mika Lorenz', 'Web and brand designer in Copenhagen. Writes for people who run a small company.', 'Copenhagen, Denmark', image=FACE)
e.tag('Websites', 'How to plan, improve and look after a website.')
e.tag('Branding', 'Logos, colors and pictures.')
e.tag('Working together', 'How to prepare for a project and what to expect.')

POSTS = [
    ('How to make an app easier to use', ['Websites'], 'morgen-cover', 'You do not need a laboratory. Five people and an hour with each of them are enough.', [
        ('p', 'When customers struggle with an app, the team often starts by adding explanations. A better first step is to watch a few people use it.'),
        ('h2', 'Invite five people'), ('p', 'Ask customers, neighbors or colleagues from another department. They should not know the app well. Five is a good number, because most problems appear by then.'),
        ('h2', 'Give them one task'), ('p', 'Choose something your customers do every week, such as changing an alarm or finding an invoice. Read the task aloud, then stay quiet and take notes.'),
        ('quote', 'If three out of five people hesitate at the same place, you have found your next improvement.'),
        ('h2', 'Look for these signs'), ('ul', ['They read the same line twice', 'They tap something that is not a button', 'They go back to the start and try another way']),
        ('h2', 'Fix one thing, then repeat'), ('p', 'Change the biggest problem first and test again with new people. Small rounds are cheaper than a complete redesign, and you can see what each change did.')]),
    ('What to prepare before you hire a designer', ['Working together'], 'papirhus-cover', 'A little preparation saves money and makes the first meeting much more useful.', [
        ('p', 'Many clients apologize because they do not have a finished brief. You do not need one. It helps, however, to collect a few things in advance.'),
        ('h2', 'Your goal'), ('p', 'Write down what should be different a year from now. More orders, fewer phone calls and better job applications are all good answers.'),
        ('h2', 'Your customers'), ('p', 'List the questions people ask you most often. They are the best starting point for the texts on a new website.'),
        ('h2', 'Your limits'), ('p', 'Share your budget and any fixed dates from the beginning. A designer can then suggest something realistic instead of guessing.'),
        ('h2', 'Three examples'), ('p', 'Choose three websites or brands you like, and add one sentence about each. The reason is more helpful than the example itself.')]),
    ('How to choose colors for a small brand', ['Branding'], 'tumla-cover', 'Start with where people will see them, not with your favorite color.', [
        ('p', 'Colors are often chosen on a screen in the office. Customers meet them on a van, a paper bag or a phone in bright sunlight.'),
        ('h2', 'Make a list of places'), ('p', 'Write down every place where your brand appears. If most of them are printed, begin with inks. If most of them are digital, begin with the screen.'),
        ('h2', 'Choose one color to remember'), ('p', 'One strong color is easier to recognize than five. Add a dark color for text and a light one for backgrounds. That is enough for most companies.'),
        ('h2', 'Check that text is readable'), ('p', 'Print a page, step back and ask someone else to read it. On screens, a contrast checker gives you a clear answer in a few seconds.')]),
    ('Five signs that your online store needs work', ['Websites'], 'solmar-site', 'You can check all of them this afternoon, without special tools.', [
        ('p', 'An online store rarely stops working from one day to the next. It gets a little slower and a little more confusing every year.'),
        ('h2', 'What to look for'), ('ul', ['Customers call to ask something that is already on the website.', 'The first page takes longer than three seconds on your phone.', 'Many people fill a cart, and few of them pay.', 'You avoid adding products because it takes too long.', 'The search does not find a product when you spell it slightly wrong.']),
        ('h2', 'Where to begin'), ('p', 'Start with the checkout. An improvement there helps every product at once. Remove fields you do not need and show the shipping costs early.'),
        ('h2', 'When to start again'), ('p', 'If three or more points apply, a new store may cost less than many small repairs. Ask for both prices before you decide.')]),
    ('What a design system is, and when you need one', ['Websites', 'Branding'], 'loop-cover', 'A short explanation for people who run a product but do not design it.', [
        ('p', 'A design system is a collection of finished parts: buttons, forms, menus and the rules for using them. Teams build new pages from these parts instead of drawing everything again.'),
        ('h2', 'You probably need one if'), ('ul', ['more than one team works on your product', 'the same button looks different on different pages', 'small changes take weeks']),
        ('h2', 'You can probably wait if'), ('p', 'One person looks after the whole website. In that case, a page with your colors, fonts and most common parts does the same job.'),
        ('h2', 'How to begin'), ('p', 'Collect pictures of every form and button you have today. The meeting in which you look at them together is usually all the persuasion a team needs.')]),
    ('How to promote an event with a small budget', ['Branding'], 'havnebad-cover', 'Say one thing, say it often and make it easy to buy a ticket.', [
        ('p', 'A small event cannot be everywhere. It can be easy to understand and easy to find in the few places that matter.'),
        ('h2', 'Choose one message'), ('p', 'Put the reason to come in the largest letters. The date and the place come second. Everything else belongs on the website.'),
        ('h2', 'Use fewer places'), ('p', 'Twenty posters near the venue usually work better than a hundred across the city. Ask cafes and libraries, as many of them have a free wall.'),
        ('h2', 'Lead to one page'), ('p', 'Every poster and every post should lead to the same page, with a ticket button at the top. After the event, use the page to announce the next one.')]),
    ('Product photos or 3D pictures?', ['Branding', 'Working together'], 'tonik-cover', 'Both can look excellent. The better choice depends on your product and your plans.', [
        ('p', 'Clients often ask me whether 3D pictures are cheaper than photos. Sometimes they are, but the price should not be the only reason.'),
        ('h2', 'When photos are better'), ('p', 'Food, clothes and anything made by hand look best in a photo. Small differences between two pieces are part of their charm.'),
        ('h2', 'When 3D is better'), ('p', 'Choose 3D if the product does not exist yet, if it comes in many colors, or if you want to show the inside. New versions are quick to add later.'),
        ('h2', 'What to ask first'), ('p', 'Ask how many pictures you will need in the next two years. With a high number, a 3D model usually pays for itself.')]),
]
for i, (title, tags, pic, ex, blocks) in enumerate(POSTS):
    e.post(title, blocks, tags=tags, authors=[mika], excerpt=ex, image=work(pic), days_ago=4 + i * 15)
e.post('Notes', [('p', 'All articles.')], authors=[mika], kind='page', slug='notes', excerpt='Practical advice about brands, websites and working with a designer. Subscribe to receive new articles by email.', days_ago=40)
e.post('Ready in about six weeks', [('h2', 'A weekly update'), ('p', 'Every Friday I send you a short summary with links to the latest version. You reply when it suits you, and I collect all comments in one list.'),
    ('h2', 'Help after the launch'), ('p', 'New websites always raise a few questions. For the first three months, small changes and advice are included. After that you can book me by the hour.')],
    tags=['#process'], authors=[mika], kind='page', slug='process', excerpt='Most projects follow the same plan. You always know what happens next and when I need something from you.', days_ago=40)
e.posts[-1]['fields'] = {
    'process_steps': ['Shape the design | We talk about your goals, then I design the key pages and we adjust them together. | Weeks 1 and 2',
                      'Build the website | Your texts and pictures go in early, so you can see how everything fits. | Weeks 3 to 5',
                      'Go live | We test every page on real devices, publish the website and train your team. | Week 6',
                      'Follow up | One month later we review the results and improve what visitors found difficult. | Week 10'],
    'process_questions': ['How soon will I hear from you? | I answer every message within two working days, usually sooner. If I am away, an automatic reply tells you when I am back.',
                          'Do you work with small budgets? | Yes, for clearly defined tasks such as a logo or a single page. Tell me what you can spend, and I will say what is possible.',
                          'Can we meet in person? | Of course. If you are near Copenhagen, visit me in my office. Otherwise we can meet online.',
                          'Can we update the website ourselves? | Yes. You can change texts, pictures and products in the editor. I show your team how it works and stay available for questions.',
                          'When do I pay? | You pay one third at the start, one third when the design is approved and the rest after the launch.',
                          'Which languages do you speak? | I work in English, Danish and German. Your website can have as many languages as you need.'],
}
for k, v in (('title', 'Mika Lorenz'), ('description', 'Brands and websites for small companies.')):
    e.setting(k, v)
e.menu('navigation', [('Projects', '/portfolio/'), ('Services', '/portfolio/services/'), ('About', '/portfolio/about/'), ('Articles', '/notes/'), ('Contact', '/portfolio/contact/')])
e.menu('secondary_navigation', [('Process', '/process/'), ('Résumé', '/portfolio/resume/')])
e.vuuut = {
    'theme': 'nudge', 'title': 'Web and brand designer',
    'description': 'The portfolio of a freelance designer: seven projects, three services with prices, reviews, experience and seven articles.',
    'tools': ['designer-developer'],
    'builder_home': 'nudge-homepage.json',
    'theme_settings': {'numbers': '60+ | projects finished; 18 | years in design; 5 | countries', 'time_zone': 'Europe/Copenhagen', 'free_from': '2027-03',
                       'portrait_labels': '18 years in design; Lives in Copenhagen; Works worldwide',
                       'about_text': 'I am Mika, a designer with a background in print. I work with a handful of companies each year, and many of them have stayed with me since their first project.'},
}
e.write()
group = {'groups': [{'name': 'Process', 'description': 'The steps and questions on the page with the address process. The homepage, services and contact show them, too.',
                     'location': 'page', 'tag': 'hash-process', 'themes': ['nudge'], 'fields': [
                         {'key': 'process_steps', 'label': 'Steps', 'type': 'list', 'help': 'One per line: “Shape the design | We adjust the key pages together. | Weeks 1 and 2”. The homepage shows the first three.'},
                         {'key': 'process_questions', 'label': 'Questions', 'type': 'list', 'help': 'One per line: “Do you work with small budgets? | Yes, for clearly defined tasks.”'}]}]}
with open(os.path.join(tdc.ROOT, 'nudge', 'demo', 'custom-fields.json'), 'w') as f:
    json.dump(group, f, ensure_ascii=False, indent=1)
