#!/usr/bin/env python3
"""Build content/themes/cloche/demo/cloche-demo.json.

    python3 tools/demos/cloche-demo.py

Fennel & Fig, a made-up restaurant and cafe in Portland, Maine, for the Cloche
theme: six menus as pages tagged #menu (custom fields of demo/custom-fields.json
filled in), the story, gallery, private events and contact pages, a journal,
reviews, a map, two forms and menus. The meals people can book and the rooms
come from the Booking app's `booking-restaurant` sample (Rust:
crates/vuuut-admin-ui/src/booking/sample.rs). Photographs are Unsplash;
replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


PLATE, WOMAN, GARDEN, FISH = '1414235077428-338989a2e8c0', '1533777857889-4be7c70b33f7', '1537047902294-62a40c20a6ae', '1467003909585-2f8a72700288'
CHEF, CHOP, FIRE, DUO = '1577219491135-ce391730fb2c', '1551218808-94e220e084d2', '1600565193348-f74bd3c7ccdf', '1556910103-1c02745aae4d'
EGG, SALAD, BEEF, PORK = '1482049016688-2d3e1b311543', '1540189549336-e6e99c3679fe', '1504674900247-0877df9cc836', '1432139555190-58524dae6a55'
STEAK, SALMON, CAKE, SUNDAE = '1600891964092-4316c288032e', '1519708227418-c8fd9a32b7a2', '1565958011703-44f9829ba187', '1551024506-0bccd828d307'
GLASS, SMOKE, WINE, WHISKY = '1536935338788-846bb9981813', '1514362545857-3bc16c4c7d1b', '1510812431401-41d2bd2722f3', '1470337458703-46ad1756a187'
TOAST, AVO, COFFEE, CHEERS = '1484723091739-30a097e8f929', '1525351484163-7529414344d8', '1509042239860-f550ce710b93', '1495474472287-4d71bcdd2085'
DUSK, TERRACE, GLASSES, CAFE = '1578474846511-04ba529f0b88', '1559339352-11d035aa65de', '1587899897387-091ebd01a6b2', '1554118811-1e0d58224f24'
LAMPS, EATING, WINDOW, SOUP = '1590846406792-0adc7f938f1d', '1592861956120-e524fc739696', '1445116572660-236099ec97a0', '1547592180-85f173990554'
JARS, OPENKITCHEN = '1488477181946-6428a0291777', '1552566626-52f8b828add9'

V, G = 'vegetarian', 'gluten free'
# title, slug, photo, second photo, when, excerpt, note, featured, dishes
MENUS = [
    ('Starters', 'starters', EGG, SALAD, 'Lunch and dinner', 'Light dishes to begin your meal or to share.', '', False, [
        f'Garden egg on toast | Soft egg, avocado, spinach and sourdough | $13 | {V}',
        f'Roasted beet salad | Goat cheese, orange and hazelnuts | $14 | {V}, {G}',
        f'Smoked haddock chowder | Potatoes, leeks and brown bread | $15',
        f'Charred leeks | Romesco sauce and toasted almonds | $12 | vegan, {G}, house favorite',
        f'Scallops | Brown butter, cauliflower and capers | $19 | {G}',
        f'Bread from our oven | Cultured butter and sea salt | $6 | {V}']),
    ('Main courses', 'main-courses', STEAK, FISH, 'Dinner, from 5:30pm', 'Fresh fish, quality meat and seasonal vegetables from our open grill.', 'A 20% service charge is added for parties of six or more.', True, [
        f'Pan-roasted cod | White beans, fennel and salsa verde | $29 | {G}',
        f'Handmade ravioli | Ricotta, brown butter and sage | $24 | {V}',
        f'Hanger steak and fries | Grilled over oak, with green peppercorn sauce | $34 | house favorite',
        f'Roast chicken for two | Lemon, garlic and pan juices | $52 | {G}',
        f'Grilled cauliflower | Lentils, tahini and pomegranate | $22 | vegan, {G}']),
    ('Desserts', 'desserts', CAKE, SUNDAE, 'Lunch and dinner', 'Freshly made in our kitchen every day.', '', False, [
        f'Raspberry layer cake | Pistachio sponge and vanilla cream | $12 | {V}',
        f'Baked figs | Honey, thyme and mascarpone | $11 | {V}, {G}, house favorite',
        f'Warm chocolate brownie | Salted caramel and milk ice cream | $12 | {V}',
        f'Lemon sorbet | Three scoops | $8 | vegan, {G}',
        f'Cheese from Maine | Four kinds, with oat crackers | $18 | {V}']),
    ('Wine & cocktails', 'wine-and-cocktails', GLASS, SMOKE, 'All day', 'A selection of fine wines, classic cocktails and alcohol-free drinks.', 'All wines by the glass are also served by the bottle.', False, [
        'Garden negroni | Gin, vermouth, Campari and rosemary | $14 | house favorite',
        'Blackberry smash | Bourbon, blackberries, lemon and thyme | $15',
        'Smoked old fashioned | Rye, maple and orange | $16',
        'Harbor spritz | Elderflower, sparkling wine and grapefruit | $13',
        'Muscadet, 2023 | Loire, France. Dry, with salt and lemon | $12',
        'Barbera, 2022 | Piedmont, Italy. Cherries and soft spice | $13',
        'No-proof garden tonic | Cucumber, mint and tonic water | $8']),
    ('Brunch', 'brunch', TOAST, AVO, 'Saturday and Sunday, 10am to 2pm', 'A relaxed weekend brunch, served on our heated terrace.', 'Please ask us about vegetarian and gluten-free options.', False, [
        f'French toast | Blueberries, banana and maple syrup | $15 | {V}, house favorite',
        f'Fried egg on rye | Avocado, chili and lemon | $13 | {V}',
        'Full breakfast | Eggs, bacon, sausage, beans and toast | $18',
        f'Smoked salmon plate | Dill potatoes, capers and sour cream | $19 | {G}',
        f'Granola bowl | Oat yogurt, seeds and berries | $11 | vegan']),
    ('Coffee & cake', 'coffee-and-cake', COFFEE, CHEERS, 'Every day until 5pm', 'Specialty coffee, tea and homemade cakes, served all day.', 'Oat, almond and soy milk are available on request.', False, [
        f'Filter coffee | Roasted in Portland, one free refill | $4 | vegan, {G}',
        f'Flat white | Double shot | $5 | {V}, {G}',
        f'Pot of tea | Breakfast, mint or chamomile | $5 | vegan, {G}',
        f'Fig and walnut loaf | Served warm with butter | $6 | {V}, house favorite',
        f'Almond cake | Orange and olive oil | $7 | {V}, {G}']),
]

ROOMS = [(LAMPS, 'Our dining room'), (WOMAN, 'Lunch by the window'), (TERRACE, 'The terrace with a view of the harbor'), (GLASS, 'Blackberry cocktail'), (GARDEN, 'The garden room'), (SALMON, 'Grilled salmon'), (OPENKITCHEN, 'The open kitchen'), (WINE, 'An evening with friends'),
         (CAFE, 'The cafe'), (CHOP, 'Fresh herbs, prepared daily'), (GLASSES, 'Ready for our guests'), (BEEF, 'Beef salad'), (EATING, 'Weekend brunch'), (PORK, 'Pork chop with roasted potatoes'), (WINDOW, 'Morning coffee')]

REVIEWS = [
    ('Hannah Brooks', 'Portland', 5, 'A perfect evening', 'We celebrated our anniversary here and everything was wonderful, from the welcome to the dessert. We will be back soon.'),
    ('Marcus Lee', 'Boston', 5, 'Excellent food and service', 'Every dish was beautifully prepared and full of flavor. The team was attentive and friendly throughout the evening.'),
    ('Alicia Romero', 'South Portland', 5, 'Our favorite brunch', 'The terrace is lovely, the coffee is excellent and the French toast is the best in town. Highly recommended.'),
    ('Peter Nygaard', 'Falmouth', 5, 'Ideal for groups', 'We held a family dinner in the garden room. The menu was delicious and the service was perfect.'),
    ('Joan Whitfield', 'Portland', 5, 'A warm welcome', 'A beautiful restaurant with a relaxed atmosphere. The staff always make us feel at home.'),
]

POSTS = [
    ('Cooking over an oak fire', FIRE, 'How our open grill brings out the natural flavor of every dish.', [
        ('p', 'The open grill is the center of our kitchen. We cook with seasoned oak, which burns slowly and gives meat, fish and vegetables a gentle smoky flavor.'),
        ('h2', 'Why we use oak'), ('p', 'Oak burns evenly and holds its heat for a long time. This allows our chefs to control the temperature carefully and cook each ingredient to perfection.'),
        ('h2', 'Tips for your own grill'), ('ul', ['Use dry hardwood.', 'Wait until the flames have died down.', 'Keep one side of the grill cooler.', 'Let the meat rest before serving.'])]),
    ('Recipe: baked figs with honey and thyme', JARS, 'A simple dessert that you can prepare in fifteen minutes.', [
        ('p', 'Baked figs are one of our most popular desserts. The recipe is easy to prepare at home and works well for a dinner with friends.'), ('h2', 'Ingredients'), ('ul', ['Eight ripe figs', 'Three tablespoons of honey', 'Fresh thyme', 'Mascarpone, to serve']),
        ('h2', 'Preparation'), ('ul', ['Heat the oven to 400°F.', 'Cut a cross into each fig and open it gently.', 'Add the honey and thyme and bake for twelve minutes.', 'Serve warm with mascarpone.'])]),
    ('Fresh vegetables from Low Field Farm', SOUP, 'Meet the family farm that supplies our kitchen throughout the year.', [
        ('p', 'Low Field Farm delivers fresh vegetables and herbs to our kitchen every week. Everything is harvested the day before it arrives.'), ('p', 'We plan our menu around the harvest, so our dishes change with the seasons.')]),
    ('How to choose the right wine', WINE, 'Simple advice from our bar manager for pairing wine and food.', [
        ('p', 'A good wine should support the dish, not cover it. Light wines suit fish and vegetables, while fuller wines go well with grilled meat.'), ('p', 'Our team is happy to recommend a wine for your meal.')]),
    ('The garden room is open all year', GARDEN, 'Enjoy dinner under our glass roof in every season.', [('p', 'The garden room is now heated and open throughout the winter. It is available for dinner from Wednesday to Saturday and for private events.')]),
    ('A morning in our kitchen', CHOP, 'See how our team prepares for the day.', [('p', 'Our chefs start early to bake bread, prepare fresh stocks and select the best ingredients for the day.')]),
]


def main():
    e = tdc.Export('cloche')
    marco = e.user('Marco Aldana', 'Chef and owner of Fennel & Fig.', 'Portland, Maine', image=img(CHEF, 400))
    e.tag('Journal', 'Recipes, suppliers and news from our kitchen.', img(LAMPS))
    fields = {}
    for i, (title, slug, pic, second, when, ex, note, star, dishes) in enumerate(MENUS):
        pid = e.post(title, [], tags=['#menu'], authors=[marco], excerpt=ex, image=img(pic), featured=star, kind='page', slug=slug, days_ago=60 - i)
        fields[pid] = {'menu_dishes': dishes, 'menu_times': when, 'menu_photo': img(second, 1200)}
        if note:
            fields[pid]['menu_note'] = note
    e.post('Our menus', [], authors=[marco], kind='page', slug='menus', days_ago=40, excerpt='Seasonal dishes made with fresh local ingredients.')
    about = e.post('Our story', [
        ('h2', 'A family restaurant since 2011'),
        ('p', 'Fennel & Fig opened in 2011 on Exchange Street, in the heart of the Old Port. What started as a small bistro has become a favorite place for lunch, dinner and weekend brunch.'),
        ('p', 'Our kitchen is based on fresh, seasonal ingredients. We work closely with local farmers and fishermen, and our menu changes with the seasons.'),
        ('p', 'In 2018 we added the garden room, a bright space with a glass roof and plenty of greenery. It is perfect for a quiet dinner or a private celebration.'),
        ('p', 'Whether you join us for a coffee, a family meal or a special occasion, we look forward to welcoming you.')],
        tags=['#restaurant'], authors=[marco], kind='page', slug='about-us', days_ago=40, image=img(OPENKITCHEN), excerpt='Fresh food and warm hospitality in Portland’s Old Port.')
    fields[about] = {
        'arch_1': img(WOMAN, 1000), 'arch_2': img(FISH, 1000), 'arch_3': img(GARDEN, 1000), 'arch_4': img(CHOP, 1000),
        'chef_name': 'Marco Aldana', 'chef_role': 'Chef and owner', 'chef_photo': img(CHEF, 1200), 'chef_small': img(SALMON, 700),
        'chef_text': 'Chef Marco Aldana trained in Lisbon and Boston before he opened Fennel & Fig. His cooking is simple and seasonal, with fresh fish from the harbor and vegetables from local farms.',
        'room_heading': 'Inside our restaurant', 'room_text': 'Enjoy your meal in the elegant dining room, in the green garden room or on the heated terrace with a view of the harbor.',
        'room_photos': [f'{img(p, 1300)} | {c}' for p, c in ROOMS],
        'growers': ['Low Field Farm | Fresh vegetables and herbs | Scarborough', 'Blue Lantern Seafood | Cod, haddock and scallops | Portland', 'Hollow Road Pastures | Lamb and beef | Windham', 'Salt Lane Dairy | Milk, butter and cheese | Freeport', 'Corner Roasters | Freshly roasted coffee | Portland']}
    e.post('Gallery', [], authors=[marco], kind='page', slug='gallery', days_ago=40, excerpt='A look inside our restaurant and kitchen.')
    events = e.post('Private events', [
        ('h2', 'Celebrate with us'), ('p', 'We host birthdays, weddings, family celebrations and business dinners. Our events team will help you plan the menu, the wine and every detail of your event.'),
        ('ul', ['Set menus from $55 per guest', 'Wine recommendations', 'Flowers and table decoration', 'A personal contact for your event']), ('p', 'A deposit of 20% confirms your booking. It is refundable up to fourteen days before the event.')],
        tags=['#events'], authors=[marco], kind='page', slug='private-events', days_ago=40, image=img(GLASSES), excerpt='Beautiful rooms and personal service for groups of up to 80 guests.')
    fields[events] = {'event_spaces': [f'The garden room | Up to 24 guests | A bright room with a glass roof, ideal for birthdays and family dinners. | {img(GARDEN, 1300)}', f'The terrace | Up to 40 guests | A covered and heated terrace with its own bar and a view of the harbor. | {img(TERRACE, 1300)}', f'The whole restaurant | Up to 80 guests | Reserve all our rooms for weddings and large celebrations. | {img(DUSK, 1300)}']}
    contact = e.post('Contact', [('p', 'If you are running late for your reservation, please call us so we can hold your table.')], tags=['#visit'], authors=[marco], kind='page', slug='contact', days_ago=40, excerpt='We are in the heart of the Old Port and look forward to your visit.')
    fields[contact] = {'visit_notes': ['Parking | Public garage on Fore Street', 'Public transport | Two minutes from the ferry terminal', 'Accessibility | Step-free entrance and accessible restroom', 'Dogs | Welcome in the cafe and on the terrace']}
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, contact details and the reservations you make with us.'), ('Terms', 'terms', 'Late arrivals', 'Tables are held for fifteen minutes.')]:
        e.post(title, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)], authors=[marco], kind='page', slug=slug, days_ago=40)
    for i, (title, pic, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=['Journal'], authors=[marco], excerpt=ex, image=img(pic), days_ago=3 + i * 12)

    e.setting('title', 'Fennel & Fig')
    e.setting('description', 'A restaurant and cafe in Portland’s Old Port, open for lunch, dinner and weekend brunch.')
    e.menu('navigation', [('Home', '/'), ('Our menus', '/menus/'), ('Our story', '/about-us/'), ('Gallery', '/gallery/'), ('Private events', '/private-events/'), ('Contact', '/contact/')])
    e.menu('secondary_navigation', [('Our menus', '/menus/'), ('Book a table', '/book/'), ('Our story', '/about-us/'), ('Journal', '/tag/journal/'), ('Private events', '/private-events/'), ('Gallery', '/gallery/'), ('Privacy', '/privacy/'), ('Terms', '/terms/')])

    def field(kind, label, required=False, options=(), placeholder=''):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': placeholder, 'help': ''}
    e.vuuut = {
        'title': 'Restaurant and cafe',
        'description': 'A restaurant with six menus, live table booking in five rooms, a chef, a gallery, private events, reviews, a map and a journal.',
        'tools': ['booking-restaurant'],
        'theme_settings': {'address': '48 Exchange Street, Portland, ME 04101', 'email': 'hello@fennelandfig.example', 'instagram': 'https://www.instagram.com/', 'hero_image': img(PORK), 'reserve_image': img(PLATE), 'award': 'Best bistro | Portland Food Awards 2025'},
        'maps': [{'name': 'Restaurant', 'slug': 'restaurant', 'height': 460, 'zoom': 15, 'pin': 'amber', 'places': [{'title': 'Fennel & Fig', 'latitude': 43.6573, 'longitude': -70.2541, 'address': '48 Exchange Street, Portland, ME 04101', 'description': 'Restaurant and cafe in the Old Port.', 'url': '/book/', 'tint': 'amber'}]}],
        'forms': [
            {'name': 'Private event', 'submit_label': 'Send my request', 'success_message': 'Thank you for your request. Our events team will contact you within one business day.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone number'), field('select', 'Type of event', False, ['Birthday', 'Wedding', 'Business event', 'Something else']), field('number', 'Number of guests', True), field('date', 'Date', True), field('textarea', 'Tell us more')]},
            {'name': 'Message us', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply as soon as possible.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('textarea', 'Your message', True)]}],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'title': t, 'body': b, 'source': 'google', 'featured': True} for a, r, n, t, b in REVIEWS],
    }
    e.write()
    path = os.path.join(tdc.ROOT, 'cloche', 'demo', 'cloche-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
