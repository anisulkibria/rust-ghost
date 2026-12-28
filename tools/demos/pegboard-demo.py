#!/usr/bin/env python3
"""Build content/themes/pegboard/demo/: the journal, menus and theme settings
of Malcolm Avery, a made-up product designer in Toronto. Projects, services,
experience and client quotes come from the portfolio sample `product-designer`;
the pictures of the projects are drawn by `tools/demos/pegboard-studio`.

    python3 tools/demos/pegboard-demo.py
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

photo = lambda i, w=1800: f'https://images.unsplash.com/photo-{i}?w={w}&q=80&auto=format&fit=crop'
FACE = 'https://images.unsplash.com/photo-1748572593891-049121e2e1ee?w=600&h=600&q=80&auto=format&fit=crop&crop=faces'
e = tdc.Export('pegboard')
malcolm = e.user('Malcolm Avery', 'Freelance product designer in Toronto.', 'Toronto, Canada', image=FACE)
e.tag('Research', 'How to learn from the people who use your product.')
e.tag('Design', 'Screens, type and components.')
e.tag('Freelancing', 'Proposals, prices and working together.')

POSTS = [
    ('Five interviews are enough to begin', ['Research'], '1517245386807-bb43f82c33c4', 'You do not need a large study to find the biggest problems. Five conversations in one week will show you where to start.', [
        ('p', 'Many teams skip interviews because they imagine a large project with a report at the end. A small round is enough to begin, and you can do it next week.'),
        ('h2', 'Whom to invite'), ('p', 'Look for people who recently did what your product helps with. If you sell furniture, talk to people who bought a sofa this year. Their memory is fresh, and they can show you the websites they used.'),
        ('h2', 'What to ask'), ('p', 'Ask about the past, not about the future. People are good at describing what they did and less good at predicting what they will do.'),
        ('ul', ['When did you last do this?', 'What did you try first?', 'What was difficult?', 'What did you do in the end?']),
        ('quote', 'After the fifth conversation, you will hear the same answers again. That is the moment to start designing.'),
        ('h2', 'What to do with the answers'), ('p', 'Write each problem on its own card and count how many people mentioned it. Begin with the one at the top. You can repeat the interviews when the first version is ready.')]),
    ('What belongs in a design proposal', ['Freelancing'], '1600132806608-231446b2e7af', 'A good proposal answers four questions. It rarely needs more than two pages.', [
        ('p', 'I used to send proposals with twelve pages. Clients read the first page and the price. Today I write two pages and use the time for a better conversation.'),
        ('h2', 'The problem'), ('p', 'Describe the problem in the words of your client. If they recognize themselves in the first paragraph, the rest is easier.'),
        ('h2', 'The steps'), ('p', 'List what you will do each week and what you need from the client. This also shows how much work is involved.'),
        ('h2', 'The price'), ('p', 'Give one price for the whole project and say what it includes. Add one or two options if the budget is still open.'),
        ('h2', 'The next step'), ('p', 'End with a date. A proposal without a date is easily forgotten.')]),
    ('How to start a component library', ['Design'], '1541462608143-67571c6738dd', 'Collect what you already have before you draw anything new.', [
        ('p', 'A component library saves time only if people use it. The best way to achieve that is to start with the parts your team already knows.'),
        ('h2', 'Take screenshots'), ('p', 'Go through your product and collect every button, field and message. Most teams are surprised by the number of versions they find.'),
        ('h2', 'Choose one of each'), ('p', 'Decide which version works best and give it a clear name. Use the same name in design and in code.'),
        ('h2', 'Replace step by step'), ('p', 'Do not stop everything for a redesign. Use the new parts whenever you change a screen, and the old ones will disappear within a few months.')]),
    ('Designing for the first minute', ['Design', 'Research'], '1561123760-0b8467594a63', 'Most people decide within a minute whether an app is worth their time.', [
        ('p', 'When someone opens your app for the first time, they have a task in mind. Every screen between them and that task is a reason to leave.'),
        ('h2', 'Ask for less'), ('p', 'Check each field in your setup. If you do not need the answer today, ask for it later. In one project we went from eleven steps to four, and nobody missed the others.'),
        ('h2', 'Show a result early'), ('p', 'Let people see something useful before they create an account. A weather app can show the weather. A shop can show its products.'),
        ('h2', 'Watch it happen'), ('p', 'Ask three people to install your app while you watch. Say nothing and take notes. You will learn more in twenty minutes than from a month of statistics.')]),
    ('How to give feedback on a design', ['Freelancing'], '1581291518633-83b4ebd1d83e', 'Three habits that make meetings shorter and results better.', [
        ('p', 'Good feedback helps a designer make the next decision. It does not have to contain the solution.'),
        ('h2', 'Name the problem'), ('p', '“I could not find the price” is more helpful than “Make the price red.” The first sentence allows several answers, and one of them may be better than red.'),
        ('h2', 'Speak for your customers'), ('p', 'Say what a customer would think or do. This keeps personal taste out of the discussion.'),
        ('h2', 'Collect everything first'), ('p', 'Send one list from the whole team instead of ten separate messages. Contradictions are easier to solve before the list is sent.')]),
    ('Readable type on small screens', ['Design'], '1634245482486-01004231a957', 'Size, line length and contrast matter more than the typeface.', [
        ('p', 'I am often asked which typeface is best for phones. Almost any well-made one will do. What matters is how you use it.'),
        ('h2', 'Size'), ('p', 'Start with 16 pixels for text and go up from there. Older customers will thank you, and nobody has ever complained that a text was too easy to read.'),
        ('h2', 'Line length'), ('p', 'On a phone, 35 to 45 characters per line are comfortable. On a computer, stay below 75.'),
        ('h2', 'Contrast'), ('p', 'Test your design outside on a sunny day. Light gray text that looks elegant in the office may be invisible at the bus stop.')]),
]
for i, (title, tags, pic, ex, blocks) in enumerate(POSTS):
    e.post(title, blocks, tags=tags, authors=[malcolm], excerpt=ex, image=photo(pic), days_ago=5 + i * 19)
e.post('Journal', [('p', 'All articles.')], authors=[malcolm], kind='page', slug='journal', excerpt='Notes about research, design and working with clients.', days_ago=40)
e.post('About me', [('p', 'I studied interaction design in Montreal and spent my first years in a small studio, where we made websites for museums and local shops. I learned to work with modest budgets and to talk to the people who would use the result.'),
    ('p', 'Later I joined a software company in Toronto. For four years I worked on a scheduling tool for clinics. If a screen was confusing, a waiting room filled up, so we tested everything with doctors and receptionists before it was released.'),
    ('p', 'I have worked for myself since 2018. Most of my clients have between five and two hundred employees and no design team of their own. I help them decide what to build, design it and stay with them until it is finished.'),
    ('p', 'I take on two projects at a time, so you always work with me directly. When I am not working, I ride my bike along the lake.')],
    authors=[malcolm], kind='page', slug='about', image=photo('1581291518633-83b4ebd1d83e', 1600), excerpt='Freelance product designer in Toronto.', days_ago=40)
for k, v in (('title', 'Malcolm Avery'), ('description', 'Freelance product designer in Toronto.')):
    e.setting(k, v)
e.menu('navigation', [('Home', '/'), ('About', '/about/'), ('Projects', '/portfolio/'), ('Services', '/portfolio/services/'), ('Journal', '/journal/'), ('Contact', '/portfolio/contact/')])
e.menu('secondary_navigation', [('Résumé', '/portfolio/resume/'), ('Journal', '/journal/'), ('Contact', '/portfolio/contact/')])
e.vuuut = {
    'theme': 'pegboard', 'title': 'Product designer',
    'description': 'The portfolio of a freelance product designer: nine projects, client quotes, services, experience and six articles.',
    'tools': ['product-designer'],
    'builder_home': 'pegboard-homepage.json',
    'theme_settings': {'numbers': '86 | Projects finished; 15 | Years of experience; 41 | Clients; 6 | Design awards',
                       'about_image': photo('1581291518633-83b4ebd1d83e', 1600)},
}
e.write()
