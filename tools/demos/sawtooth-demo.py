#!/usr/bin/env python3
"""Build content/themes/sawtooth/demo/sawtooth-demo.json.

    python3 tools/demos/sawtooth-demo.py

Calder Works, a made-up contract manufacturer in Pittsburgh and Rotterdam,
for the Sawtooth theme. Its services, projects, clients, team and customer
quotes are not here: they come from the Portfolio app's `factory` sample,
named in the demo header (Rust: crates/vuuut-admin-ui/src/portfolio/factory.rs).
This export holds the pages, nine news articles, two forms, a map with both
offices, settings, menus
and a mega menu. Photographs are Unsplash; replace them with
your own.
"""
import html, importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


SPARKS, HELMET, PIPES = '1564182842519-8a3b2af3e228', '1567954970774-58d6aa6c50dc', '1513828583688-c52646db42da'
WELD, GRIND, LATHE = '1504328345606-18bbc8c9d7d1', '1504917595217-d4dc5ebe6122', '1558618666-fcd25c85cd64'

NEWS = [
    ('New five-axis machine increases our capacity', 'Technology', '1537462715879-360eeb61a0ad', True, 'The new machining center produces larger and more complex parts in a single setup.',
     [('p', 'We have installed a new five-axis machining center at our Pittsburgh factory. It is the largest machine we have ever bought and adds around twenty percent to our milling capacity.'),
      ('h2', 'What it means for customers'), ('ul', ['Parts up to 1.4 m across', 'Fewer setups and better accuracy', 'Shorter lead times on complex housings']),
      ('p', 'The machine runs on two shifts and can operate overnight without supervision. Capacity is available from January.')]),
    ('How to prepare a drawing for a faster quote', 'Guides', '1503387762-592deb58ef4e', True, 'Six details that help our estimators send you a price sooner.',
     [('p', 'Most quotes are delayed by missing information. Including these details in your request usually saves one or two days.'),
      ('ul', ['Material and grade', 'Quantity now and per year', 'Critical dimensions and tolerances', 'Surface finish', 'Required certificates', 'Target delivery date']),
      ('p', 'A STEP file and a PDF drawing together give the best result. If a detail is not decided yet, mark it as open and we will suggest an option.')]),
    ('Nine new apprentices join our workshop', 'Company', '1581092446327-9b52bd1570c2', False, 'Our 2026 apprentices begin three years of training in machining, welding and automation.',
     [('p', 'Nine apprentices started at our Pittsburgh factory this September. They spend the first six months learning the basics of measurement, hand tools and safety.'),
      ('p', 'After that, each apprentice specializes in machining, welding or automation. More than half of our current supervisors started the same way. Applications for next year open in March.')]),
    ('What a weld map tells you', 'Guides', '1504328345606-18bbc8c9d7d1', False, 'Good weld records make inspections and future repairs much easier.',
     [('p', 'A weld map is a drawing that gives every weld a number. A record for each number shows the welder, the date, the material and the inspection result.'),
      ('p', 'It helps you pass audits, plan maintenance and find the cause of a problem quickly. We supply a complete weld map with every piping project.')]),
    ('Solar roof now supplies half of our electricity', 'Sustainability', '1509391366360-2e959784a276', False, 'More than eleven hundred panels are now in operation in Pittsburgh.',
     [('p', 'The panels on our Pittsburgh roof produced almost half of the electricity we used in their first full year.'),
      ('p', 'The next step is recovering heat from our compressors to warm the workshop in winter. We expect to finish this work next year.')]),
    ('Rotterdam factory doubles in size', 'Company', '1494412574643-ff11b0a5c1c3', False, 'A second hall gives our offshore customers more assembly space next to the port.',
     [('p', 'Our Rotterdam factory has expanded into the building next door. The new hall has a forty-ton crane and direct access to the quay.'),
      ('p', 'Large assemblies can now be loaded directly onto ships, which saves customers the cost of road transport.')]),
    ('Smarter alerts for our robot cells', 'Technology', '1563968743333-044cef800494', False, 'New software sends photos of a problem to the operator within seconds.',
     [('p', 'When a robot cell stops, the operator now receives a photo and a short description on a phone or tablet.'),
      ('p', 'In our own factory this has reduced the average stop from eleven minutes to three. The software is included with every new cell.')]),
    ('How we protect parts during shipping', 'Guides', '1605745341112-85968b19335b', False, 'The right packaging keeps precision parts accurate all the way to your door.',
     [('p', 'Precision parts can be damaged by moisture, vibration or poor support. We plan the packaging at the same time as the part.'),
      ('ul', ['Supports placed every 40 cm on long shafts', 'Corrosion protection for sea freight', 'Shock indicators on sensitive equipment'])]),
    ('Thank you for visiting our open day', 'Company', '1581091226825-a6a2a5aee158', False, 'More than six hundred visitors toured the Pittsburgh factory.',
     [('p', 'Customers, neighbors, students and families joined us for live demonstrations of laser cutting, welding and robotics.'),
      ('p', 'The next open day takes place in June. Schools can contact us to arrange a guided tour at any time of year.')]),
]

FAQ = [
    ('What is your minimum order?', 'We accept orders for a single part. The minimum order value is $450 for machining and $900 for fabrication.'),
    ('How quickly will I receive a quote?', 'Within two working days when you send a drawing. Larger projects may need a site visit first.'),
    ('Which file formats do you accept?', 'We prefer STEP and DWG files with a PDF drawing. We can also work from a sketch or a sample part.'),
    ('What are your typical lead times?', 'Two to four weeks for machined parts and four to eight weeks for fabricated assemblies. Urgent orders are possible.'),
    ('Do you sign confidentiality agreements?', 'Yes. Your drawings are only shared with the people working on your order.'),
    ('Can you store parts for us?', 'Yes. We can hold up to three months of stock and deliver when you need it.'),
    ('Which certifications do you have?', 'ISO 9001, ISO 14001, AWS D1.1 and AWS D1.6. Copies are available on request.'),
    ('Can we visit the factory?', 'Yes. Contact us to arrange a tour of our Pittsburgh or Rotterdam factory.'),
]

MACHINES = [('Machine', 'Used for', 'Capacity'), ('Five-axis milling, 4 machines', 'Housings and complex parts', '1,400 mm across'), ('CNC turning, 5 machines', 'Shafts, flanges and rings', '600 mm diameter'),
            ('Long-bed lathe', 'Rolls and spindles', '6,500 mm long'), ('Cylindrical grinding', 'Bearing seats', '2,000 mm long'), ('Fiber laser, 12 kW', 'Sheet and plate', '4 x 2 m, 25 mm thick'),
            ('Press brake, 400 t', 'Bending', '4,000 mm wide'), ('Welding bays, 9', 'Steel, stainless steel and aluminum', '20 t crane'), ('Coordinate measuring machine', 'Inspection', '1,200 x 2,000 mm')]


def main():
    e = tdc.Export('sawtooth')
    jo = e.user('Joanna Calder', 'Managing Director of Calder Works.', 'Pittsburgh', image=img('1508214751196-bcfd4ca60f91', 400))
    peter = e.user('Peter Lindqvist', 'Estimating Manager at Calder Works.', 'Pittsburgh', image=img('1566753323558-f4e0952af115', 400))
    e.tag('News', 'Company updates, technology and practical guides.', img(GRIND))
    fields = {}

    about = e.post('About us', [
        ('p', 'We plan every order against real machine hours, so the delivery date we give you is a date we can keep.'),
        ('p', 'The chart shows how much of each department is booked this month. Contact us early if your project is urgent.')],
        tags=['#factory'], authors=[jo], kind='page', slug='about-us', days_ago=60, image=img('1496247749665-49cf5b1022e9'),
        excerpt='A contract manufacturer supplying parts and assemblies to industry since 1995.')
    fields[about] = {
        'heading': 'Your manufacturing partner', 'heading_light': 'From first sample to full production',
        'intro': 'Calder Works machines, fabricates and assembles metal parts for companies in rail, energy, food, water and construction. We handle single prototypes and orders of twenty thousand with the same attention to quality.',
        'statement': 'Our engineers review every drawing before production starts and suggest changes that reduce your cost without affecting how the part works.',
        'number': '30+', 'number_label': 'years of manufacturing experience',
        'photo_1': img(PIPES, 1200), 'photo_2': img('1558618666-fcd25c85cd64', 1200),
        'strengths': ['Fast quotes | A price within two working days', 'Everything in-house | Cutting, machining, welding and paint', 'Certified quality | ISO 9001 and full inspection reports', 'On-time delivery | 98.6% of orders last year'],
        'figures': ['Nut | 3,500 | Parts shipped every day', 'Gear | 98.6% | Orders delivered on time', 'Bearing | 11 | CNC machines', 'Spring | 140 | Skilled employees'],
        'feature_label': 'Start a project', 'feature_heading': 'Get a quote within two working days',
        'feature_text': 'Send us a drawing or a short description of what you need. An engineer will review it and reply with a price, a lead time and any questions.',
        'feature_photo': img(HELMET, 1400),
        'values': ['People | Experienced team | Skilled machinists, welders and engineers, supported by our own apprenticeship program.',
                   'Drawing | Engineering support | Practical advice on materials, tolerances and design before production begins.',
                   'Gauge | Reliable quality | Every order is inspected, documented and traceable to its material certificate.'],
        'capacity_heading': 'Production capacity', 'capacity_light': 'Booked for this month',
        'capacity': ['Five-axis machining | 82', 'CNC turning | 64', 'Metal fabrication | 71', 'Robotic assembly | 90', 'Process piping | 55']}
    e.post('Our team', [('p', 'Meet the people who will manage your project from the first quote to final delivery.')], authors=[jo], kind='page', slug='team', days_ago=60, image=img('1531834685032-c34bf0d84c77'))
    faq = e.post('Frequently asked questions', [], authors=[jo], kind='page', slug='faq', days_ago=60, image=img(WELD))
    e.post('Contact us', [('p', 'We only use your details to answer your request.')], authors=[jo], kind='page', slug='contact', days_ago=60, excerpt='Tell us about your project', image=img(GRIND))
    machines = e.post('Machine list', [('p', 'The main equipment at our Pittsburgh factory. Contact us for the Rotterdam list.')], authors=[peter], kind='page', slug='machines', days_ago=60, image=img('1537462715879-360eeb61a0ad'))
    e.post('Certificates', [('p', 'Our quality and welding certificates are audited every year. Contact us if you need a copy.'), ('ul', ['ISO 9001:2015, quality management', 'ISO 14001:2015, environmental management', 'AWS D1.1, structural steel welding', 'AWS D1.6, stainless steel welding', 'EN 1090 execution class 3, Rotterdam']),
                            ('h2', 'Material certificates'), ('p', 'We keep material certificates for ten years and can send them by order number.')], authors=[jo], kind='page', slug='certificates', days_ago=60, image=img('1581093588401-fbb62a02f120'))
    e.post('Drawing checklist', [('p', 'Include these details with your request and we can usually quote on the same day.'), ('ul', ['Material and grade', 'Quantity now and per year', 'Critical dimensions and tolerances', 'Surface finish', 'Required certificates', 'Target delivery date'])],
           authors=[peter], kind='page', slug='drawings', days_ago=60, image=img('1503387762-592deb58ef4e'))
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, company, contact details and order history.'), ('Terms of sale', 'terms', 'Quotes', 'Written quotes are valid for thirty days.')]:
        e.post(title, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)], authors=[jo], kind='page', slug=slug, days_ago=60)

    for i, (title, tag, pic, top, ex, blocks) in enumerate(NEWS):
        e.post(title, blocks, tags=[tag, 'News'], authors=[[jo, peter][i % 2]], excerpt=ex, image=img(pic), featured=top, days_ago=2 + i * 10)

    e.setting('title', 'Calder Works')
    e.setting('description', 'Contract manufacturing in Pittsburgh and Rotterdam: machining, fabrication, robotic assembly and process piping.')
    base = '/portfolio/services/'
    e.setting('navigation', [
        {'label': 'Home', 'url': '/'}, {'label': 'About', 'url': '/about-us/', 'children': [{'label': 'Our company', 'url': '/about-us/'}, {'label': 'Our team', 'url': '/team/'}, {'label': 'Machine list', 'url': '/machines/'}, {'label': 'Certificates', 'url': '/certificates/'}, {'label': 'FAQ', 'url': '/faq/'}]},
        {'label': 'Services', 'url': base, 'children': [{'label': 'CNC machining', 'url': base + 'cnc-machining/'}, {'label': 'Metal fabrication', 'url': base + 'metal-fabrication/'}, {'label': 'Robotic assembly', 'url': base + 'robotic-assembly/'}, {'label': 'Process piping', 'url': base + 'process-piping/'}]},
        {'label': 'Projects', 'url': '/portfolio/'}, {'label': 'News', 'url': '/tag/news/'}, {'label': 'Contact', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of sale', '/terms/')])

    def field(kind, label, required=False, options=()):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': '', 'help': ''}
    def link(label, url, pic='', desc=''):
        return {'label': label, 'url': url, 'image': img(pic, 700) if pic else '', 'desc': desc}
    mega = {'settings': {'look': 'classic', 'trigger': 'hover', 'delay': 100, 'animation': 'slide', 'width': 'container', 'max_width': 1280, 'align_to': 'header', 'breakpoint': 1101, 'mobile': 'accordion',
                         'colors': 'custom', 'bg': '#ffffff', 'fg': '#17181a', 'accent': '#8a5a00', 'radius': 0, 'shadow': 'strong', 'top_hover': 'underline', 'indicator': True, 'overlay': True, 'gap': 2},
            'items': [
        {'id': 'home', 'label': 'Home', 'url': '/', 'kind': 'link'},
        {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'mega', 'panel': {'columns': 4, 'blocks': [
            {'id': 'company', 'kind': 'links', 'title': 'Company', 'list_style': 'rich', 'span': 1, 'links': [link('About us', '/about-us/', desc='Who we are and how we work'), link('Our team', '/team/', desc='The people behind your order'), link('Projects', '/portfolio/', desc='What we have built')]},
            {'id': 'resources', 'kind': 'links', 'title': 'Resources', 'list_style': 'rich', 'span': 1, 'links': [link('Machine list', '/machines/', desc='Equipment and capacity'), link('Certificates', '/certificates/', desc='ISO 9001, ISO 14001 and AWS'), link('Drawing checklist', '/drawings/', desc='What to send for a quote'), link('FAQ', '/faq/', desc='Orders, lead times and delivery')]},
            {'id': 'photo', 'kind': 'image', 'span': 2, 'image': img('1581092446327-9b52bd1570c2', 1000), 'title': 'Visit our factory', 'caption': 'Tours are available in Pittsburgh and Rotterdam', 'url': '/about-us/'}]}},
        {'id': 'services', 'label': 'Services', 'url': base, 'kind': 'mega', 'panel': {'columns': 4, 'footer_text': 'Not sure which service you need? Send us a drawing and an engineer will help.', 'footer_label': 'Request a quote', 'footer_url': '/contact/', 'blocks': [
            {'id': 'list', 'kind': 'links', 'title': 'Manufacturing services', 'list_style': 'photos', 'span': 4, 'links': [
                link('CNC machining', base + 'cnc-machining/', '1581092335397-9583eb92d232', 'Turned and milled parts'), link('Metal fabrication', base + 'metal-fabrication/', GRIND, 'Cutting, bending and welding'),
                link('Robotic assembly', base + 'robotic-assembly/', '1567789884554-0b844b597180', 'Automated cells'), link('Process piping', base + 'process-piping/', '1513828742140-ccaa28f3eda0', 'Stainless pipework and skids')]}]}},
        {'id': 'projects', 'label': 'Projects', 'url': '/portfolio/', 'kind': 'mega', 'panel': {'columns': 4, 'footer_text': 'Machining, fabrication, automation and process plant.', 'footer_label': 'View all projects', 'footer_url': '/portfolio/', 'blocks': [
            {'id': 'kinds', 'kind': 'links', 'title': 'By service', 'list_style': 'list', 'span': 1, 'links': [link('All projects', '/portfolio/'), link('Machining', '/portfolio/category/machining/'), link('Fabrication', '/portfolio/category/fabrication/'), link('Automation', '/portfolio/category/automation/'), link('Process plant', '/portfolio/category/process-plant/')]},
            {'id': 'recent', 'kind': 'links', 'title': 'Recent projects', 'list_style': 'photos', 'span': 3, 'links': [
                link('Robotic door line', '/portfolio/robotic-door-line-for-ardent-rail/', '1563968743333-044cef800494', 'Ardent Rail'), link('Stainless pipework', '/portfolio/stainless-pipework-for-norra-dairy/', PIPES, 'Norra Dairy'), link('Turbine brackets', '/portfolio/turbine-brackets-for-kestrel-offshore/', '1548337138-e87d889cc369', 'Kestrel Offshore')]}]}},
        {'id': 'news', 'label': 'News', 'url': '/tag/news/', 'kind': 'mega', 'panel': {'columns': 4, 'blocks': [
            {'id': 'latest', 'kind': 'posts', 'title': 'Latest articles', 'span': 3, 'tag': 'news', 'limit': 3, 'layout': 'cards', 'show_image': True, 'show_date': True},
            {'id': 'topics', 'kind': 'links', 'title': 'Topics', 'list_style': 'list', 'span': 1, 'links': [link('All news', '/tag/news/'), link('Company', '/tag/company/'), link('Technology', '/tag/technology/'), link('Guides', '/tag/guides/'), link('Sustainability', '/tag/sustainability/')]}]}},
        {'id': 'contact', 'label': 'Contact', 'url': '/contact/', 'kind': 'link'}]}
    e.vuuut = {
        'title': 'Factory',
        'description': 'A contract manufacturer with services, six projects, clients, a team, news, two offices on a map and quote forms.',
        'tools': ['factory'],
        'theme_settings': {
            'hero_image': img(WELD, 2400), 'page_image': img('1496247749665-49cf5b1022e9'), 'band_image': img('1531834685032-c34bf0d84c77'), 'email': 'hello@calder.example',
            'office_1': 'Pittsburgh | 2100 Smallman Street, Pittsburgh, PA 15222 | (412) 555-0176', 'office_2': 'Rotterdam | Waalhaven Zuidzijde 14, 3089 JH Rotterdam | +31 10 555 0176'},
        'mega_menus': [{'name': 'Sawtooth menu', 'primary': True, 'data': mega}],
        'menus': [{'name': 'Papers', 'slug': 'papers', 'items': [{'label': 'Machine list', 'url': '/machines/'}, {'label': 'Certificates', 'url': '/certificates/'}, {'label': 'Drawing checklist', 'url': '/drawings/'}, {'label': 'FAQ', 'url': '/faq/'}, {'label': 'News', 'url': '/tag/news/'}]}],
        'maps': [{'name': 'Offices', 'slug': 'offices', 'height': 460, 'zoom': 0, 'pin': 'red', 'places': [
            {'title': 'Calder Works, Pittsburgh', 'latitude': 40.4525, 'longitude': -79.9826, 'address': '2100 Smallman Street, Pittsburgh, PA 15222', 'description': 'Machining, fabrication and automation.', 'tint': 'red'},
            {'title': 'Calder Works, Rotterdam', 'latitude': 51.8903, 'longitude': 4.4437, 'address': 'Waalhaven Zuidzijde 14, 3089 JH Rotterdam', 'description': 'Offshore parts and assembly, next to the port.', 'tint': 'red'}]}],
        'forms': [
            {'name': 'Get a quote', 'submit_label': 'Request a quote', 'success_message': 'Thank you. We will reply within two working days.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('select', 'What do you need?', False, ['CNC machining', 'Metal fabrication', 'Robotic assembly', 'Process piping', 'Something else']), field('textarea', 'Project details', True)]},
            {'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you. We will reply within one working day.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone'), field('textarea', 'Message', True)]}],
    }
    e.write()

    path = os.path.join(tdc.ROOT, 'sawtooth', 'demo', 'sawtooth-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
        doc = json.loads(p['lexical'])
        if p['id'] == faq:
            for q, a in FAQ:
                doc['root']['children'].append({'type': 'toggle', 'version': 1, 'heading': q, 'content': f'<p>{a}</p>'})
                p['html'] += f'<h4>{q}</h4><p>{a}</p>'
        if p['id'] == machines:
            rows = ''.join('<tr>' + ''.join(f'<{"th" if i == 0 else "td"}>{html.escape(c)}</{"th" if i == 0 else "td"}>' for c in r) + '</tr>' for i, r in enumerate(MACHINES))
            table = f'<div class="st-tablewrap"><table>{rows}</table></div>'
            doc['root']['children'].append({'type': 'html', 'version': 1, 'html': table})
            p['html'] += table
        p['lexical'] = json.dumps(doc)
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
