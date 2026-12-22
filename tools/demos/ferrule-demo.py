#!/usr/bin/env python3
"""Build content/themes/ferrule/demo/ferrule-demo.json.

    python3 tools/demos/ferrule-demo.py

Marlow Plumbing, a made-up plumber in Raleigh, North Carolina, for the
Ferrule theme: eight services as pages tagged #plumbing (custom fields of
demo/custom-fields.json filled in), the about, team, FAQ and contact pages,
six advice articles, reviews, three forms, menus and a mega menu. The visits
people can book and the team come from the Booking app's `booking-plumber`
sample (Rust: crates/vuuut-admin-ui/src/booking/sample.rs). Photographs are
Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


SPLASH, MIXER, TAP, PIPES = '1542013936693-884638332954', '1585704032915-c3400ca199e7', '1521207418485-99c705420785', '1607472586893-edb57bdc0e39'
BATH, SHOWER, BATH2, BASIN = '1584622650111-993a426fbf0a', '1629079447777-1e605162dc8d', '1620626011761-996317b8d101', '1552321554-5fefe8c9ef14'
KITCHEN, KITCHEN2, TOOLS, BITS = '1541123437800-1bb1317badc2', '1556911220-bff31c812dba', '1530124566582-a618bc2615dc', '1581244277943-fe4a9c777189'
SINK, SINK2, FAMILY, COUPLE = '1676210133055-eab6ef033ce3', '1676210134190-3f2c0d5cf58d', '1609220136736-443140cffec6', '1556909114-f6e7ad7d3136'
PLUMBER, HEATER, IRON = '1676210134188-4c05dd172f89', '1620653713380-7a34b773fef8', '1538474705339-e87de81450e8'
OWEN, GRACE, TUB = '1607990281513-2c110a25bd8c', '1508214751196-bcfd4ca60f91', '1507652313519-d4e9174996dd'

# title, slug, photo, drawing, price, note, visit, excerpt, body, included, questions
SERVICES = [
    ('Leak repair', 'leak-repair', SINK2, 'Faucet', 'From $79', 'including the visit', 'leak-repair', 'Dripping faucets, leaking pipes and running toilets repaired quickly and for good.',
     [('h2', 'Small leaks become expensive'), ('p', 'A slow leak can waste thousands of gallons a year and damage floors, walls and cabinets. We find the source, show you the problem and give you a fixed price before we begin.'),
      ('h2', 'Most repairs are done in one visit'), ('p', 'Our vans carry cartridges, valves and fittings for all common brands. If a special part is needed, we make the area safe and return as soon as it arrives.')],
     ['Leak detection', 'Fixed price before work starts', 'Parts for all common brands', '12-month guarantee'],
     ['How do you find a hidden leak? | We use pressure tests, moisture meters and thermal cameras, so we rarely need to open a wall to find it.', 'Should I turn off the water? | Yes, if water is running. The main valve is usually near the water meter or where the pipe enters the house.']),
    ('Drain cleaning', 'drain-cleaning', TAP, 'Drain', 'From $129', 'per drain', 'drain-cleaning', 'Blocked sinks, showers, toilets and main lines cleared and checked by camera.',
     [('h2', 'Clear drains without harsh chemicals'), ('p', 'Drain chemicals can damage pipes and often only move the blockage. We remove it with professional equipment and then check the line with a camera.'),
      ('h2', 'Know the cause'), ('p', 'You will see the camera images yourself. If roots or a damaged pipe caused the blockage, we explain your options and the cost of each.')],
     ['Professional drain machine', 'Camera inspection', 'Clean work area', 'Advice to prevent new blockages'],
     ['How long does it take? | Most drains are clear within one hour.', 'What if it blocks again? | If the same drain blocks within 30 days, we return free of charge.']),
    ('Water heaters', 'water-heaters', HEATER, 'Water heater', 'From $1,450', 'installed', 'water-heater-estimate', 'Repair, maintenance and replacement of tank and tankless water heaters.',
     [('h2', 'Repair or replace?'), ('p', 'We test your heater and tell you honestly whether a repair makes sense. Heaters older than ten years often cost more to keep than to replace.'),
      ('h2', 'Installed in one day'), ('p', 'Most replacements are completed the same day. We remove the old heater, handle the permit and register the warranty for you.')],
     ['Free estimate at your home', 'Tank and tankless models', 'Permit and inspection', 'Old heater removed'],
     ['How long does a water heater last? | A tank usually lasts 8 to 12 years and a tankless heater up to 20 years.', 'Can you replace it today? | In most cases yes, if you call before noon.']),
    ('Bathroom plumbing', 'bathroom-plumbing', BATH, 'Shower', 'Free estimate', 'fixed price in writing', 'bathroom-or-kitchen-estimate', 'Showers, baths, toilets and complete bathroom installations.',
     [('h2', 'From a new shower to a full bathroom'), ('p', 'Grace plans every bathroom with you, including the layout, the fixtures and the schedule. You have one contact from the first visit to the final check.'),
      ('h2', 'A schedule you can rely on'), ('p', 'You receive a day-by-day plan before we start. A typical bathroom takes eight to ten working days.')],
     ['Free visit and measurement', 'Detailed schedule', 'Coordination of tilers and electricians', 'Five-year guarantee on installation'],
     ['Can I buy my own fixtures? | Yes. Please show us your choice before you order so we can check that it fits.', 'Will I have water during the work? | Yes. We only turn it off for short periods and always tell you in advance.']),
    ('Kitchen plumbing', 'kitchen-plumbing', KITCHEN, 'Pipe', 'From $189', 'for a sink or dishwasher', 'bathroom-or-kitchen-estimate', 'Sinks, faucets, dishwashers, disposals and water filters.',
     [('h2', 'Everything connected correctly'), ('p', 'We install and connect sinks, faucets, dishwashers, ice makers and filters, and check every joint under pressure before we leave.'), ('p', 'If you are renovating, we work with your kitchen fitter so the pipes are ready when the cabinets arrive.')],
     ['Installation and connection', 'Pressure test', 'Old appliance disconnected', 'Work area left clean'],
     ['Do you install appliances I bought myself? | Yes, as long as they are approved for use in the United States.']),
    ('Toilet repair', 'toilet-repair', BATH2, 'Toilet', 'From $99', 'including the visit', 'leak-repair', 'Running, leaking or blocked toilets repaired or replaced.',
     [('h2', 'Stop wasting water'), ('p', 'A running toilet can waste up to 200 gallons a day. In most cases a new valve or seal solves the problem in less than an hour.'), ('p', 'If your toilet is old, a modern model uses less than half the water. We can supply and install one during the same week.')],
     ['Valves, seals and handles', 'Blockages removed', 'Water-saving models available', '12-month guarantee'],
     ['Do you supply the toilet? | Yes. We can also install one that you have already bought.']),
    ('Pipe replacement', 'pipe-replacement', IRON, 'Valve', 'Free estimate', 'fixed price in writing', 'annual-plumbing-check', 'Old, corroded or frozen pipes replaced with modern materials.',
     [('h2', 'When repairs are no longer enough'), ('p', 'Low pressure, brown water and repeated leaks are signs of old pipes. We inspect the system and tell you which sections need to be replaced now and which can wait.'), ('p', 'Most homes are completed in three to five days, and the water is back on every evening.')],
     ['Full system inspection', 'Copper or PEX pipe', 'Walls protected and repaired', '10-year guarantee'],
     ['Do you repair the walls afterwards? | Yes. We close and finish every opening so it is ready to paint.']),
    ('Emergency plumber', 'emergency-plumber', SPLASH, 'Shield', '$99', 'visit fee, day or night', 'emergency-repair', 'Burst pipes and major leaks, seven days a week.',
     [('h2', 'What to do first'), ('ul', ['Turn off the main water valve.', 'Switch off electricity near the water if it is safe.', 'Open a low faucet to empty the pipes.', 'Call us.']), ('p', 'We usually arrive within 90 minutes in Raleigh and within two hours in the surrounding towns.')],
     ['Available 24 hours a day', 'Arrival within 90 minutes', 'Fee deducted from the repair', 'Help with insurance documents'],
     ['Is there an extra charge at night? | No. The visit fee is the same at any time.']),
]

POSTS = [
    ('How to find and turn off your main water valve', PIPES, 'Every member of the household should know where it is.',
     [('p', 'In an emergency, the most useful thing you can do is stop the water. It takes less than a minute if you know where the valve is.'), ('h2', 'Where to look'), ('ul', ['Near the water meter', 'Where the pipe enters the house', 'In the basement, garage or crawl space']), ('p', 'Turn a round handle clockwise until it stops. Turn a lever a quarter turn until it is across the pipe. Test the valve once a year so it does not seize.')]),
    ('Five signs your water heater needs attention', HEATER, 'Noises, rusty water and other early warnings.',
     [('p', 'Water heaters rarely fail without warning. Contact a plumber if you notice any of these signs.'), ('ul', ['Rumbling or popping noises', 'Rusty or cloudy hot water', 'Water around the base', 'Hot water that runs out quickly', 'A heater older than ten years']), ('p', 'An annual service removes sediment and can add several years to the life of the heater.')]),
    ('What you should never put down the kitchen drain', KITCHEN2, 'Most blocked kitchen drains have the same few causes.',
     [('p', 'Hot fat looks harmless, but it becomes solid as soon as it cools inside the pipe.'), ('ul', ['Fat, oil and grease', 'Coffee grounds', 'Rice and pasta', 'Flour', 'Egg shells']), ('p', 'Let fat cool in a container and put it in the trash. Rinse the sink with hot water after each use.')]),
    ('How to prevent frozen pipes this winter', BASIN, 'Four simple steps before the first cold night.',
     [('p', 'Frozen pipes can burst and cause serious damage. A short check in the fall helps you avoid it.'), ('ul', ['Disconnect garden hoses', 'Insulate pipes in garages and crawl spaces', 'Keep the heating on at 55°F or above', 'Let faucets drip on very cold nights']), ('p', 'If a pipe is already frozen, turn off the main valve and call us before you heat it.')]),
    ('Tank or tankless: which water heater is right for you?', BATH, 'A comparison of price, space and running costs.',
     [('p', 'A tank heater costs less to buy and is simple to replace. A tankless heater costs more, but it saves space and energy and lasts longer.'), ('h2', 'A quick guide'), ('ul', ['One or two people: a tank is usually the better value', 'Three or more people: tankless often pays for itself', 'Limited space: choose tankless'])]),
    ('Planning a new bathroom: a checklist', SHOWER, 'Decisions to make before the work begins.',
     [('p', 'Good planning saves time and money. Discuss these points with your plumber before you order anything.'), ('ul', ['Will the toilet or shower move?', 'Shower, bath or both?', 'Which fixtures need to be ordered early?', 'Which bathroom will you use during the work?'])]),
]

FAQ = [
    'Do you give prices before you start? | Yes. You receive a fixed price in writing before any work begins, and it does not change.',
    'How quickly can you come? | For emergencies we usually arrive within 90 minutes. Other visits are often available the same or the next day.',
    'Is there a visit fee? | Yes, from $79. We deduct it from the bill if you go ahead with the repair.',
    'Are you licensed and insured? | Yes. All our plumbers are licensed in North Carolina and we carry full liability insurance.',
    'Do you guarantee your work? | Repairs are guaranteed for 12 months and installations for five years.',
    'Which areas do you serve? | Raleigh, Cary, Durham, Apex, Wake Forest, Garner and Morrisville.',
    'How can I pay? | By card, bank transfer or check. We offer monthly payments for projects over $1,500.',
    'Can I change my appointment? | Yes. Use the link in your confirmation email to choose a new time or cancel the visit.',
]

REVIEWS = [
    ('Karen Mitchell', 'Raleigh', 5, 'A pipe burst on a Sunday evening and they arrived within an hour. The plumber was calm, professional and left the kitchen spotless.'),
    ('David Alvarez', 'Cary', 5, 'The price was agreed in writing before the work started and the bill was exactly the same. I would recommend them to anyone.'),
    ('Nicole Barnes', 'Durham', 5, 'Grace planned our new bathroom and it was finished on the promised date. The quality of the work is excellent.'),
    ('Thomas Reid', 'Apex', 5, 'Our water heater was replaced the same day we called. Friendly service and clear explanations.'),
    ('Priya Shah', 'Morrisville', 4, 'Good work on two leaking faucets. I had to wait a day for a part, but they kept me informed.'),
]


def main():
    e = tdc.Export('ferrule')
    owen = e.user('Owen Marlow', 'Master plumber and founder of Marlow Plumbing.', 'Raleigh', image=img(OWEN, 400))
    grace = e.user('Grace Whitman', 'Bathroom and kitchen specialist.', 'Raleigh', image=img(GRACE, 400))
    e.tag('Advice', 'Practical tips to look after the plumbing in your home.', img(TOOLS))
    fields = {}

    for i, (title, slug, pic, draw, price, note, visit, ex, blocks, inc, qs) in enumerate(SERVICES):
        pid = e.post(title, blocks, tags=['#plumbing'], authors=[owen], excerpt=ex, image=img(pic), kind='page', slug=slug, days_ago=58 - i)
        fields[pid] = {'svc_icon': draw, 'svc_price': price, 'svc_price_note': note, 'svc_visit': visit, 'svc_included': inc, 'svc_questions': qs}
    e.post('Our services', [], authors=[owen], kind='page', slug='services', days_ago=40, image=img(PLUMBER), excerpt='Leaks, drains, water heaters, bathrooms and kitchens. One team of plumbers for all of it.')
    about = e.post('A family plumbing company you can trust', [
        ('h2', 'Honest work since 2004'),
        ('p', 'Owen Marlow started the company with one van and a simple promise: explain the problem, agree the price and do the job properly.'),
        ('p', 'Today our team of eighteen looks after homes and small businesses across the Raleigh area. Many of our customers have been with us since the first year.')],
        tags=['#company'], authors=[owen], kind='page', slug='about-us', days_ago=40, image=img(PLUMBER), excerpt='Licensed plumbers serving Raleigh and the surrounding area for more than twenty years.')
    fields[about] = {
        'about_heading': 'Plumbing done properly, at a price you know.', 'about_intro': 'We find the leak, clear the drain or fit the new bathroom. You see the price in writing before we pick up a wrench.',
        'about_photo_a': img(SINK2, 1200), 'about_label_a': 'Leaks and blocked drains', 'about_photo_b': img(BATH2, 1200), 'about_label_b': 'New bathrooms and kitchens',
        'about_photo': img(COUPLE, 1400), 'about_review_photo': img(FAMILY, 1400),
        'about_figures': ['20+ | Years of experience', '18 | Licensed plumbers', '9,500 | Leaks and drains fixed', '4.8 | Average review'],
        'about_steps': [f'Tell us what is wrong | A leak, a slow drain or no hot water? Call us or book a plumber online. | {img(TAP, 1200)}',
                        f'We find the cause | Your plumber checks the pipes and gives you a fixed price in writing. | {img(SINK, 1200)}',
                        f'We fix it for good | Most jobs are finished in one visit and guaranteed for 12 months. | {img(HEATER, 1200)}']}
    e.post('Our team', [], authors=[owen], kind='page', slug='team', days_ago=40, image=img(SINK2), excerpt='Four of the plumbers you may meet. You will always know who is coming to your home.')
    faq = e.post('Frequently asked questions', [], tags=['#questions'], authors=[owen], kind='page', slug='faq', days_ago=40, excerpt='Clear answers about prices, appointments and our guarantee.')
    fields[faq] = {'faq_items': FAQ, 'faq_photo': img(SPLASH, 1200)}
    e.post('Contact us', [('p', 'We only use your details to answer your message.')], authors=[owen], kind='page', slug='contact', days_ago=40, image=img(MIXER, 1400), excerpt='We reply within one hour during opening times. For emergencies, please call us.')
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, contact details, address and the history of our visits.'), ('Terms of service', 'terms', 'Prices', 'Written prices are valid for thirty days.')]:
        e.post(title, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)], authors=[owen], kind='page', slug=slug, days_ago=40)
    for i, (title, pic, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=['Advice'], authors=[[owen, grace][i % 2]], excerpt=ex, image=img(pic), days_ago=2 + i * 11)

    e.setting('title', 'Marlow Plumbing')
    e.setting('description', 'Local plumbers in Raleigh for leaks, blocked drains, water heaters, bathrooms and kitchens.')
    kids = [{'label': s[0], 'url': f'/{s[1]}/'} for s in SERVICES]
    e.setting('navigation', [{'label': 'Home', 'url': '/'}, {'label': 'Services', 'url': '/services/', 'children': kids},
                             {'label': 'About', 'url': '/about-us/', 'children': [{'label': 'Our company', 'url': '/about-us/'}, {'label': 'Our team', 'url': '/team/'}, {'label': 'Advice', 'url': '/tag/advice/'}, {'label': 'FAQ', 'url': '/faq/'}]},
                             {'label': 'Contact', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('Services', '/services/'), ('Our team', '/team/'), ('FAQ', '/faq/'), ('Contact', '/contact/'), ('Privacy', '/privacy/'), ('Terms', '/terms/')])

    def field(kind, label, required=False, options=(), placeholder=''):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': placeholder, 'help': ''}

    def link(label, url, pic='', desc=''):
        return {'label': label, 'url': url, 'image': img(pic, 700) if pic else '', 'desc': desc}
    s = {x[1]: x for x in SERVICES}
    mega = {'settings': {'look': 'classic', 'trigger': 'hover', 'delay': 100, 'animation': 'slide', 'width': 'container', 'max_width': 1180, 'align_to': 'header', 'breakpoint': 1141, 'mobile': 'accordion',
                         'colors': 'custom', 'bg': '#ffffff', 'fg': '#14181f', 'accent': '#006b87', 'radius': 10, 'shadow': 'strong', 'top_hover': 'none', 'indicator': True, 'overlay': False, 'gap': 6},
            'items': [
        {'id': 'home', 'label': 'Home', 'url': '/', 'kind': 'link'},
        {'id': 'services', 'label': 'Services', 'url': '/services/', 'kind': 'mega', 'panel': {'columns': 4, 'footer_text': 'Water leak right now? Our emergency plumbers are available 24 hours a day.', 'footer_label': 'Emergency plumber', 'footer_url': '/emergency-plumber/', 'blocks': [
            {'id': 'all', 'kind': 'links', 'title': 'All services', 'list_style': 'list', 'span': 1, 'links': [link(x[0], f'/{x[1]}/') for x in SERVICES[:7]]},
            {'id': 'popular', 'kind': 'links', 'title': 'Most requested', 'list_style': 'photos', 'span': 3, 'links': [link(s[k][0], f'/{k}/', s[k][2], f'{s[k][4]}') for k in ('leak-repair', 'water-heaters', 'bathroom-plumbing')]}]}},
        {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'dropdown', 'children': [link('Our company', '/about-us/'), link('Our team', '/team/'), link('Advice', '/tag/advice/'), link('FAQ', '/faq/')]},
        {'id': 'contact', 'label': 'Contact', 'url': '/contact/', 'kind': 'link'}]}
    e.vuuut = {
        'title': 'Plumber',
        'description': 'A plumbing company with eight services, online booking, a team, reviews, advice articles and estimate forms.',
        'tools': ['booking-plumber'],
        'theme_settings': {'address': '218 Glenwood Avenue, Raleigh, NC 27603', 'email': 'hello@marlow.example', 'area': 'Raleigh, Cary, Durham and Apex', 'brands': 'Brasswick, Corrigan, Tidewell, Halden, Aquafell',
                           'band_image': img(TAP)},
        'mega_menus': [{'name': 'Ferrule menu', 'primary': True, 'data': mega}],
        'forms': [
            {'name': 'Request a call', 'submit_label': 'Call me back', 'success_message': 'Thank you. We will call you within 15 minutes during opening times.', 'fields': [field('phone', 'Phone number', True), field('email', 'Email')]},
            {'name': 'Free estimate', 'submit_label': 'Get my estimate', 'success_message': 'Thank you. We will contact you within one hour to arrange a visit.',
             'fields': [field('text', 'Your name', True), field('phone', 'Phone number', True), field('select', 'Service', False, [x[0] for x in SERVICES[:7]] + ['Something else'])]},
            {'name': 'Message us', 'submit_label': 'Send message', 'success_message': 'Thank you. We will reply within one hour during opening times.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone number'), field('textarea', 'How can we help?', True)]}],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'body': b, 'source': 'google', 'featured': i < 3} for i, (a, r, n, b) in enumerate(REVIEWS)],
    }
    e.write()
    path = os.path.join(tdc.ROOT, 'ferrule', 'demo', 'ferrule-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
