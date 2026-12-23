#!/usr/bin/env python3
"""Build content/themes/trug/demo/ (the export, the products and the fields).

    python3 tools/demos/trug-demo.py

Trug, a made-up grocery store in Portland: sixty products
(trug_catalogue.py), departments, weekly offers, a slider, mega menus,
promotions, a box builder, recipes that fill the basket, customer quotes,
growers, delivery areas, stores with a map, a journal, a contact form and
four discount codes. The product pictures are cut from Unsplash photographs
and the packs drawn by trug-studio/; replace them, and the quotes, with your
own.
"""
import csv, importlib.util, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import trug_catalogue as cat

spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
A = '/assets/images/'
FIELD, FARMVEG, VINES, COWS, MARKET, AISLE, SHELVES, SEEDLINGS = '1605000797499-95a51c5269ae', '1464226184884-fa280b87c399', '1523741543316-beb7fc7023d8', '1500595046743-cd271d694d30', '1488459716781-31db52582fe9', '1580913428735-bd3c269d6a82', '1607349913338-fca6f7fc42d0', '1530836369250-ef72a3f5cda8'
KITCHEN, CHOP, BOARD, SOUP, BOWL, SALMON, TOAST, EGG, PENNE, PUMPKIN, SALAD = '1556910103-1c02745aae4d', '1507048331197-7d4ac70811cf', '1466637574441-749b8f19452f', '1547592166-23ac45744acd', '1490645935967-10de6ba17061', '1519708227418-c8fd9a32b7a2', '1540914124281-342587941389', '1525351484163-7529414344d8', '1621996346565-e3dbc646d9a9', '1476718406336-bb5a9690ee2a', '1512621776951-a57141f2eefd'
VINE, BREADS, CITRUS, MELON, GREENS, BERRIES, PANCAKES = '1592924357228-91a4daadcfea', '1509440159596-0249088772ff', '1577234286642-fc512a5f8f11', '1571575173700-afb9492e6a50', '1516594798947-e65505dbb29d', '1464965911861-746a04b4bca6', '1504754524776-8f4f37790ca0'


def img(pid, w=1600, h=0):
    return f'https://images.unsplash.com/photo-{pid}?w={w}' + (f'&h={h}' if h else '') + '&q=80&auto=format&fit=crop'


P = lambda handle, color=None: f'{A}products/{cat.picture(handle, color)}.webp'
c, sp = '/shop/collections/', '/shop/products/'

RECIPES = [  # title, photo, minutes, serves, excerpt, what the photo shows, ingredients, steps
    ('Salmon with lemon greens', SALMON, '20 minutes', 'for 2', 'A quick dinner from one pan. The greens cook in the time that the salmon rests.', 'A salmon fillet on a bed of greens on a black plate',
     ['salmon-fillet | 2 fillets, 4 oz each', 'spinach | 1 bunch', 'lemons | 1', 'olive-oil | 2 tablespoons', 'basmati-rice | 1 cup'],
     ['Cook the rice in plenty of salted water for 12 minutes and drain it.', 'Dry the salmon and season it with salt. Heat one tablespoon of oil in a pan and fry the fish on the skin for five minutes.', 'Turn the salmon, cook it for one more minute and let it rest on a plate.', 'Add the rest of the oil and the washed spinach to the same pan. Stir for one minute until the leaves are soft.', 'Grate the lemon peel over the greens, add a little juice and serve with the rice.']),
    ('Weeknight tomato penne', PENNE, '25 minutes', 'for 4', 'Pasta that the whole family likes, with vegetables hidden in the sauce.', 'A plate of penne in tomato sauce',
     ['rigatoni | 1 lb, or another short pasta', 'tomato-sauce | 1 jar', 'onions | 1', 'carrots | 2', 'farmhouse-cheese | 2 oz, grated', 'olive-oil | 2 tablespoons'],
     ['Chop the onion and grate the carrots. Cook both in the oil for eight minutes over medium heat.', 'Add the sauce and let it simmer while the pasta cooks.', 'Drain the pasta and keep half a cup of the water.', 'Mix the pasta with the sauce and a little of the water. Serve with cheese.']),
    ('Roasted tomato soup', SOUP, '50 minutes', 'for 4', 'The oven does the work. It tastes even better on the second day.', 'A bowl of tomato soup with herbs',
     ['tomatoes | 2 lb', 'onions | 2', 'sweet-peppers | 1, red', 'olive-oil | 3 tablespoons', 'country-loaf | 4 slices'],
     ['Heat the oven to 400 °F. Cut the tomatoes, onions and pepper into large pieces and mix them with oil and salt.', 'Roast the vegetables for 35 minutes, until the edges are dark.', 'Blend them with two cups of hot water until smooth, and season to taste.', 'Toast the bread and serve it with the soup.']),
    ('Toast, three ways', TOAST, '10 minutes', 'for 3', 'One loaf and three toppings: avocado, banana and tomato.', 'Three toasts with avocado, banana and tomato on a wooden board',
     ['sliced-rye | 3 slices', 'avocados | 1', 'tomatoes | 2', 'bananas | 1', 'blueberries | a handful', 'wildflower-honey | 1 teaspoon'],
     ['Toast the bread until it is crisp.', 'Slice the avocado, the tomatoes and the banana.', 'Top the first slice with avocado and salt, the second with banana, blueberries and honey, and the third with tomato and a little oil.']),
    ('Green breakfast bowl', BOWL, '15 minutes', 'for 1', 'Eggs, avocado and crisp vegetables for a slow morning.', 'A bowl with egg, avocado and greens on a wooden table',
     ['free-range-eggs | 2', 'avocados | half', 'butterhead-lettuce | 4 leaves', 'cucumbers | half', 'olive-oil | 1 tablespoon', 'lemons | half'],
     ['Boil the eggs for seven minutes, then cool them in cold water.', 'Slice the cucumber and the avocado.', 'Put the lettuce in a bowl, add everything else and finish with oil and lemon juice.']),
    ('Fried egg on rye', EGG, '8 minutes', 'for 1', 'Butter, a good egg and bread that can carry it.', 'A fried egg on toast',
     ['sliced-rye | 1 slice', 'free-range-eggs | 1', 'butter | 1 tablespoon', 'spinach | a handful'],
     ['Toast the bread.', 'Melt the butter over medium heat, add the egg and cover the pan for two minutes.', 'Put the spinach on the toast and the egg on top.']),
]
JOURNAL = [
    ('How to keep vegetables fresh for longer', GREENS, 'Kitchen tips', 'Most vegetables last twice as long in the right place.', [('p', 'A fridge has warm and cold places, and every vegetable has its favorite. A few minutes after shopping save food and money.'), ('h2', 'In the fridge'), ('ul', ['Leafy greens: washed, dried and wrapped in a cloth.', 'Carrots and beets: without their leaves, in a closed box.', 'Broccoli and cauliflower: open, in the drawer.']), ('h2', 'On the counter'), ('ul', ['Tomatoes, because the cold takes away their flavor.', 'Onions, dark and away from potatoes.', 'Avocados, until they are ripe.'])]),
    ('A morning at Fernhill Farm', FIELD, 'Growers', 'The harvest starts at five, and the first van leaves at eight.', [('p', 'Fernhill Farm grows forty kinds of vegetables on sixty acres near Hillsboro. The team starts picking at first light, when the leaves are still cool.'), ('p', 'We visit every grower twice a year. We look at the soil, the water and the working conditions, and we agree on prices for the whole season.'), ('quote', 'A fixed price means that we can plan, hire people for the year and care for the soil.')]),
    ('What is in season in December', CITRUS, 'Kitchen tips', 'Citrus fruit, winter greens and everything that grows under the ground.', [('p', 'December is the best month for oranges and lemons from California. They are sweet, heavy and full of juice.'), ('h2', 'Look for'), ('ul', ['Navel oranges and lemons', 'Beets, carrots and onions', 'Spinach and cauliflower', 'Apples and pears from the fall harvest'])]),
    ('How we bake our sourdough', BREADS, 'Growers', 'Flour, water, salt and thirty hours.', [('p', 'Millrace Bakery feeds its starter twice a day. The dough rests for thirty hours before it goes into the oven, which gives the bread its flavor and makes it easier to digest.'), ('p', 'The bread that is not sold in the evening goes to the Portland food bank.')]),
]
STORES = [('Alberta Street', '1420 NE Alberta Street, Portland, OR 97211', 'Every day, 8 a.m. to 9 p.m.', '(503) 555-0142', AISLE, 45.5590, -122.6517), ('Division Street', '3310 SE Division Street, Portland, OR 97202', 'Every day, 8 a.m. to 9 p.m.', '(503) 555-0187', MARKET, 45.5048, -122.6304), ('Pearl District', '905 NW Hoyt Street, Portland, OR 97209', 'Every day, 7 a.m. to 10 p.m.', '(503) 555-0119', SHELVES, 45.5272, -122.6804)]
GROWERS = [('Fernhill Farm', 'fernhill-farm', 'Vegetables, Hillsboro', FIELD, cat.FERN), ('Long Row Orchard', 'long-row-orchard', 'Fruit, Hood River', VINES, cat.ROW), ('Alder Creek Dairy', 'alder-creek-dairy', 'Milk and eggs, Tillamook', COWS, cat.ALDER), ('Millrace Bakery', 'millrace-bakery', 'Bread, Portland', BREADS, cat.MILL), ('Trug Kitchen', 'trug-kitchen', 'Meals, Portland', KITCHEN, cat.KITCHEN)]
HEAD = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value', 'Option2 Name', 'Option2 Value', 'Variant SKU', 'Variant Inventory Tracker', 'Variant Inventory Qty', 'Variant Inventory Policy', 'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Image Src', 'Image Position', 'Variant Image', 'Status']


def products(path):
    rows = []
    for n, p in enumerate(cat.PRODUCTS):
        h, o = p['handle'], p['options']
        name, values = ('Title', {'Default Title': p['price']}) if not o else ('Size', o) if isinstance(o, dict) else (o[0], dict.fromkeys(o[1], p['price']) if isinstance(o[1], list) else o[1])
        color = name == 'Color'
        pics = [P(h, v) for v in values] if color else [P(h)]
        photos = pics[:1] + [img(p['photo'], 1000, 1000)] + pics[1:]
        kcal, fat, carb, prot = p['food']
        body = f'<p>{p["text"]}</p><h3>Storage</h3><p>{p["care"]}</p><h3>Nutrition per 100 g</h3><table><tbody><tr><td>Energy</td><td>{kcal} kcal</td></tr><tr><td>Fat</td><td>{fat} g</td></tr><tr><td>Carbohydrate</td><td>{carb} g</td></tr><tr><td>Protein</td><td>{prot} g</td></tr></tbody></table>'
        grower = next((g[1] for g in GROWERS if g[4] == p['vendor']), None)
        tags = [p['dept']] + p['tags'].split() + ([grower] if grower else []) + (['organic'] if 'organic' in p['diet'] else []) + (['vegan'] if 'vegan' in p['diet'].split() else [])
        tags += [f'unit:{p["unit"]}', f'origin:{p["origin"]}', f'keeps:{p["keeps"]}', f'diet:{p["diet"]}']
        if h in ('croissants', 'free-range-eggs', 'granola', 'house-coffee', 'greek-yogurt', 'strawberry-jam', 'orange-juice', 'butter', 'bananas', 'blueberries', 'oat-drink', 'wildflower-honey'):
            tags.append('breakfast')
        if h in ('chocolate-cake', 'glazed-donuts', 'chocolate-cookies', 'dark-chocolate', 'blueberry-muffins', 'strawberry-jam'):
            tags.append('sweet')
        mine = []
        for i, (v, price) in enumerate(values.items()):
            stock = {('ribeye-steaks', 0): '4', ('chocolate-cake', 0): '3', ('sweet-peppers', 2): '0'}.get((h, i), str(24 + (n * 13 + i * 7) % 70))
            was = p['was'] / p['price'] * price if p['was'] else 0
            first = i == 0
            mine.append([h, p['title'] if first else '', body if first else '', p['vendor'] if first else '', p['kind'] if first else '', ', '.join(tags) if first else '', 'TRUE' if first else '', name if first else '', v, '', '', f'TG-{n + 101}-{i + 1}', 'shopify', stock, 'deny', f'{price:.2f}', f'{was:.2f}' if was else '', 'TRUE', photos[0] if first else '', '1' if first else '', pics[i] if color else pics[0], 'active' if first else ''])
        view = [h] + [''] * (len(HEAD) - 1)
        view[18], view[19] = photos[1], '2'
        rows += mine[:1] + [view] + mine[1:]
    with open(path, 'w', newline='') as f:
        csv.writer(f).writerows([HEAD] + rows)
    print(path, len(cat.PRODUCTS), 'products,', len(rows), 'rows')


def main():
    e = tdc.Export('trug')
    june = e.user('June Alvarez', 'Buyer at Trug.', 'Portland, Oregon')
    e.tag('Recipes', 'Tick what you need and the ingredients go straight into your basket.')
    e.tag('Kitchen tips', 'Storage, seasons and small tricks.')
    e.tag('Growers', 'The people behind our food.')
    fields, alts = {}, {}
    for i, (title, pid, time, serves, ex, alt, items, steps) in enumerate(RECIPES):
        post = e.post(title, [('h2', 'Method'), ('ol', steps)], tags=['Recipes'], authors=[june], excerpt=ex, image=img(pid, 1800), days_ago=i * 3)
        fields[post] = {'recipe_items': items, 'recipe_time': time, 'recipe_serves': serves}
        alts[post] = alt
    for i, (title, pid, tag, ex, blocks) in enumerate(JOURNAL):
        e.post(title, blocks, tags=[tag], authors=[june], excerpt=ex, image=img(pid, 1800), days_ago=20 + i * 6)

    def page(title, slug, ex=None, blocks=(), tags=(), image=None, ago=40, **more):
        pid = e.post(title, list(blocks) or [('p', ex or title)], tags=tags, authors=[june], kind='page', slug=slug, excerpt=ex, image=image, days_ago=ago)
        if more:
            fields[pid] = more
        return pid
    page('Farmhouse cheese, aged nine months', 'promo-cheese', tags=['#promo'], ago=20, promo_image=P('farmhouse-cheese'), promo_link=sp + 'farmhouse-cheese/', promo_label='Shop')
    page('Ripe avocados, 4 for $5.29', 'promo-avocados', tags=['#promo'], ago=21, promo_image=P('avocados'), promo_link=sp + 'avocados/', promo_label='Shop')
    page('Tomatoes, 20% off', 'promo-tomatoes', tags=['#promo'], ago=22, promo_image=P('tomatoes'), promo_link=sp + 'tomatoes/', promo_label='Shop')
    page('Fresh bread, baked this morning', 'banner-bread', 'Millrace Bakery', tags=['#promo', '#wide'], ago=20, promo_image=P('country-loaf'), promo_link=c + 'bakery/', promo_label='Shop bread')
    page('Berries for the freezer', 'banner-berries', 'Long Row Orchard', tags=['#promo', '#wide'], ago=21, promo_image=P('strawberries'), promo_link=c + 'fruit/', promo_label='Shop fruit', promo_badge='20%')
    page('10% off everything', 'first-order', 'Enter the code in the basket. It works once and has no minimum.', tags=['#first-order'], strip_kicker='For your first order', strip_code='FIRST10')
    page('Dinner tonight in 20 minutes', 'recipe-band', 'Choose a recipe, tick what you need and add every ingredient at once.', tags=['#promo', '#band'], band_photos=[img(SOUP, 400, 460), img(TOAST, 400, 460), img(BOWL, 420, 480), img(PENNE, 360, 380)], promo_link='/tag/recipes/', promo_label='See the recipes')
    for i, (name, place, words, product, pid, alt) in enumerate([
            ('Jenny Wilson', 'Northeast Portland', 'I had forgotten that tomatoes can taste like this. They arrive firm, last all week and my children eat them like fruit.', 'tomatoes', VINE, 'Three red tomatoes on the vine'),
            ('Marcus Bell', 'Sellwood', 'The bread is still warm when it arrives on Saturday. We have stopped buying it anywhere else.', 'country-loaf', BREADS, 'Three loaves of dark bread'),
            ('Priya Nair', 'Beaverton', 'I order on the train in the morning and the box is at my door in the evening. Everything is fresh and nothing is wrapped in plastic.', 'oranges', '1547514701-42782101795e', 'Oranges with leaves')]):
        alts[page(name, f'quote-{i + 1}', words, tags=['#quote'], image=img(pid, 1400, 1300), ago=20 + i, quote_place=place, quote_product=product)] = alt
    for i, (title, ex, picture, blocks) in enumerate([
            ('Organic first', 'Two out of three vegetables come from certified organic farms.', P('broccoli'), [('p', 'We buy organic food wherever a good farm grows it nearby. The product page always shows the certificate and the origin.'), ('p', 'Where the organic harvest is too small, we choose growers who work without synthetic pesticides during the harvest season.')]),
            ('Fair prices for growers', 'We agree on prices for a whole season, so growers can plan.', P('carrots'), [('p', 'Prices for vegetables change every week, but the costs of a farm do not. We agree on a price in winter and keep it until the harvest is over.')]),
            ('No food waste', 'What we cannot sell goes to the food bank on the same day.', P('bananas'), [('p', 'We order in small amounts and pick each order from the shelf. Food that is still good in the evening goes to the Portland food bank.')]),
            ('Real ingredients', 'Our own products contain nothing that you would not use at home.', P('eggplant'), [('p', 'Our kitchen works without artificial colors, flavors and preservatives. The full list of ingredients is on every pack.')])]):
        page(title, tdc.slugify(title), ex, blocks, tags=['#standard'], ago=20 + i, standard_image=picture)
    page('Boxes that we take back', 'packaging', 'Your order arrives in a wooden crate with cooling packs. Put it outside your door and we collect it with the next delivery.', [('h2', 'How it works'), ('ul', ['We pack fresh food in crates and frozen food in insulated bags.', 'Put both outside your door on the day of your next delivery.', 'We clean them and use them again, about eighty times.']), ('h2', 'What we still have to solve'), ('p', 'Meat and fish are packed in recyclable film. We are testing a compostable film and will report on the results in the journal.')], tags=['#packaging'], image=img(SHELVES, 2000))
    page('Get 10% off your first order', 'newsletter', 'Recipes and offers for the week, every Friday morning.', tags=['#newsletter'], image=img(CHOP, 1400))
    page('Your questions, answered', 'help', 'Our team is here every day from 8 a.m. to 8 p.m.', [('p', 'Send us a message and we will reply within one business day.')], tags=['#help'], help_rows=['When will my order arrive? | Order by 2 p.m. and we deliver on the same day between 5 and 8 p.m. Later orders arrive the next morning.', 'What happens if a product is out of stock? | We send you a message before we pack your order. You choose a replacement or we refund the product.', 'What makes a product organic? | It comes from a farm that is certified by the USDA. Organic farms use no synthetic pesticides or fertilizers.', 'Can I change my order? | Yes, until we start packing. You find the time in your confirmation email.', 'How do I return a product? | Send us a photo of the product within two days. We refund the price and you do not need to send anything back.', 'Can I collect my order in a store? | Yes. Choose collection at checkout and pick up your order after two hours.'])
    page('Delivery areas and times', 'delivery', 'We deliver every day. Orders over $35 are delivered free of charge.', [('h2', 'How we deliver'), ('p', 'Our drivers use electric vans. You receive a message when the van is ten minutes away.'), ('h2', 'Returns'), ('p', 'If something is not right, send us a photo within two days and we refund the product.')], tags=['#delivery'], zone_rows=['97201-97210 | Central Portland | today, 5 to 8 p.m. | Free over $35', '97211-97220 | North and East Portland | today, 5 to 8 p.m. | Free over $35', '97221-97239 | West and South Portland | tomorrow, 8 to 11 a.m. | $4.90', '97005-97008 | Beaverton | tomorrow, 8 to 11 a.m. | $4.90', '97123-97124 | Hillsboro | tomorrow, 2 to 5 p.m. | $6.90', '98660-98668 | Vancouver, WA | tomorrow, 2 to 5 p.m. | $6.90'])
    page('Our stores', 'stores', 'Three stores in Portland, open every day.', [('p', 'All stores accept returnable boxes and offer collection within two hours.')], tags=['#stores'], market_rows=[f'{n} | {a} | {t} | {ph} | {img(pid, 900, 600)}' for n, a, t, ph, pid, *_ in STORES])
    page('Contact', 'contact', 'We reply within one business day.', [('p', 'For questions about an order, please have your order number ready. If a product was not fresh, a photo helps us to refund it quickly.')], tags=['#contact'], reach_rows=['chat | Customer service | Every day, 8 a.m. to 8 p.m. | /contact/', 'phone | (503) 555-0100 | Free of charge | tel:+15035550100', 'mail | hello@trug.example | Reply within one day | mailto:hello@trug.example', 'pin | Three stores in Portland | See addresses and times | /stores/'])
    page('About us', 'about-us', 'Trug started in 2016 with one stall at the Saturday market.', [('p', 'A trug is a shallow wooden basket that gardeners use for the harvest. Ours stood on a market stall in Portland and was empty every Saturday by noon.'), ('p', 'Today we run three stores and deliver to six areas, but the idea is the same: buy from people we know, sell the food while it is fresh and pay a fair price for it.'), ('h2', 'What we promise'), ('ul', ['The origin of every product, on its page and on the shelf.', 'Orders packed by hand on the day of delivery.', 'A refund without questions if something is not right.'])], image=img(MARKET, 2000))
    page('Journal', 'journal', 'News from our growers and tips for the kitchen.')
    page('Privacy policy', 'privacy', None, [('p', 'This is sample text. Replace it with your own privacy policy before you open the store.')])
    page('Terms of service', 'terms', None, [('p', 'This is sample text. Replace it with your own terms before you open the store.')])

    for k, v in (('title', 'Trug'), ('description', 'Good food from growers we know. Order by 2 p.m. and we deliver it to your door in Portland on the same day.'), ('facebook', 'trug'), ('instagram', 'trug'), ('twitter', '@trug')):
        e.setting(k, v)
    e.setting('navigation', [{'label': 'Departments', 'url': c}, {'label': 'Fruit and vegetables', 'url': c + 'vegetables/'}, {'label': 'Bakery and pantry', 'url': c + 'bakery/'}, {'label': 'Recipes', 'url': '/tag/recipes/'}, {'label': 'About', 'url': '/about-us/'}, {'label': 'Weekly offers', 'url': c + 'offers/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of service', '/terms/')])

    def coll(handle, title, text, image='', parent='', tag=None):
        return {'handle': handle, 'title': title, 'description': text, 'image': image, 'sort': 'manual', 'match_all': True, 'parent': parent, 'rules': [{'field': 'tag', 'op': 'equals', 'value': tag or handle}]}
    link = lambda label, url, image='', desc='': {'label': label, 'url': url if url.startswith('/') else f'{c}{url}/', 'image': image, 'desc': desc}
    links = lambda i, title, ls, span=1, style='list': {'id': i, 'kind': 'links', 'title': title, 'list_style': style, 'span': span, 'links': ls}
    shot = lambda h: link(cat.BY[h]['title'], f'{sp}{h}/', P(h), cat.BY[h]['unit'])
    DEPTS = [('vegetables', 'Vegetables', 'Fresh from the field, most of it organic.', 'broccoli'), ('fruit', 'Fruit', 'Ripe, sweet and in season.', 'strawberries'), ('bakery', 'Bakery', 'Baked by Millrace Bakery every morning.', 'country-loaf'), ('dairy-and-eggs', 'Dairy and eggs', 'From cows and hens that go outside.', 'whole-milk'), ('meat-and-fish', 'Meat and fish', 'Cut to order on the day of delivery.', 'salmon-fillet'), ('pantry', 'Pantry', 'Good basics for every day.', 'tomato-sauce'), ('drinks', 'Drinks', 'Juice, coffee and sparkling water.', 'sparkling-lemon'), ('ready-meals', 'Ready meals', 'Cooked in our kitchen, ready to eat.', 'garden-bowl'), ('breakfast', 'Breakfast', 'Everything for a slow morning.', 'granola'), ('sweet', 'Sweet things', 'Cake, cookies and chocolate.', 'chocolate-cake')]
    slide = lambda i, scene, bg, alt, tag, head, text, button, url: {'id': i, 'image': f'{A}scenes/{scene}.webp', 'alt': alt, 'focus': 'right', 'bg': bg, 'eyebrow': tag, 'heading': head, 'text': text, 'button': button, 'url': url}
    e.vuuut = {
        'title': 'Grocery store',
        'description': 'A grocery store with 60 products, ten departments, weekly offers, a slider, mega menus, a box builder, recipes that fill the basket, growers, delivery areas, stores with a map and four discount codes.',
        'tools': [], 'theme_settings': {},
        'collections': [
            coll('departments', 'Departments', 'Everything we sell.', tag='vegetables')] + [coll(h, t, d, P(p), 'departments') for h, t, d, p in DEPTS] + [
            coll('offers', 'This week’s offers', 'Ten products at a lower price, while the harvest is good.', img(MELON, 900, 1360), tag='offer'),
            coll('new-in', 'New this week', 'Our latest products.', tag='new'), coll('organic', 'Organic', 'Certified organic food.', P('spinach')), coll('vegan', 'Vegan', 'Without animal products.', P('avocados')),
            coll('fresh-today', 'We buy from growers nearby and sell it while it is fresh', 'Picked, baked or caught within the last two days.', tag='box-vegetables'),
            coll('fresh-bread', 'Fresh bread', 'Baked this morning', P('country-loaf'), 'fresh-today', 'bakery'), coll('fresh-fish', 'Fish and meat', 'Cut to order', P('salmon-fillet'), 'fresh-today', 'meat-and-fish'), coll('fresh-greens', 'Vegetables', 'Hand-picked', P('butterhead-lettuce'), 'fresh-today', 'vegetables'), coll('fresh-fruit', 'Ripe fruit', 'In season', P('peaches'), 'fresh-today', 'fruit'), coll('fresh-meals', 'Ready to eat', 'Cooked today', P('salmon-bowl'), 'fresh-today', 'ready-meals'),
            coll('build-a-box', 'Build your own box', 'Choose at least three products. The more you add, the more you save.', tag='box-vegetables'), coll('box-vegetables', 'Vegetables', 'For your box.', '', 'build-a-box'), coll('box-fruit', 'Fruit', 'For your box.', '', 'build-a-box'), coll('box-bakery', 'Bread and cake', 'For your box.', '', 'build-a-box'),
            coll('growers', 'The people behind our food', 'We know every farm and visit it twice a year.', tag='fernhill-farm')] + [coll(h, t, d, img(pid, 700, 540), 'growers') for t, h, d, pid, _ in GROWERS],
        'sliders': [{'name': 'Trug hero', 'data': {
            'kind': 'hero', 'layout': {'width': 'content', 'height': 'fixed', 'height_px': 418, 'height_px_m': 500, 'radius': 12, 'per_view': 1, 'per_view_t': 1, 'per_view_m': 1, 'gap': 0},
            'motion': {'effect': 'fade', 'speed': 600, 'autoplay': True, 'delay': 7000, 'pause_hover': True, 'loop': True},
            'nav': {'arrows': 'none', 'dots': 'dots', 'progress': False, 'pause': False, 'keyboard': True, 'drag': True},
            'style': {'tone': 'dark', 'accent': '#17261d', 'font': 'inherit', 'size': 'xl', 'overlay': 0, 'position': 'center-left', 'align': 'left', 'content_width': 520, 'card': 'overlay'},
            'slides': [
                slide('s1', 'salads', '#d9e6d2', 'Three bowls with salad, salmon and vegetables', 'Ready meals', 'Lunch is already made', 'Cooked in our kitchen this morning and ready to eat.', 'Shop ready meals', c + 'ready-meals/'),
                slide('s2', 'fruit', '#f6dcd2', 'A pineapple, a watermelon, peaches, berries and citrus fruit', 'Fruit', 'Ripe today, not next week', 'Sweet fruit that you can eat as soon as it arrives.', 'Shop fruit', c + 'fruit/'),
                slide('s3', 'pantry', '#f8e6b0', 'Coffee, granola, rice, drinks, jam and sauce by Trug', 'Trug Kitchen', 'Better basics for every day', 'Our own pantry range, made with ingredients you know.', 'Shop the pantry', c + 'pantry/'),
            ]}}],
        'mega_menus': [{'name': 'Trug menu', 'primary': True, 'data': {
            'settings': {'look': 'classic', 'width': 'full', 'max_width': 1440, 'radius': 0, 'shadow': 'soft', 'top_hover': 'none', 'animation': 'fade', 'breakpoint': 1100, 'gap': 32},
            'items': [
                {'id': 'departments', 'label': 'Departments', 'url': c, 'kind': 'mega', 'panel': {'columns': 1, 'blocks': [links('all', '', [link(t, h, P(p)) for h, t, d, p in DEPTS], style='photos')]}},
                {'id': 'fresh', 'label': 'Fruit and vegetables', 'url': c + 'vegetables/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('veg', 'Vegetables', [link('Tomatoes', sp + 'tomatoes/'), link('Peppers', sp + 'sweet-peppers/'), link('Carrots', sp + 'carrots/'), link('Spinach', sp + 'spinach/'), link('Onions', sp + 'onions/'), link('All vegetables', 'vegetables')]),
                    links('frt', 'Fruit', [link('Bananas', sp + 'bananas/'), link('Strawberries', sp + 'strawberries/'), link('Oranges', sp + 'oranges/'), link('Avocados', sp + 'avocados/'), link('Apples', sp + 'pink-apples/'), link('All fruit', 'fruit')]),
                    links('pick', 'In season now', [shot('oranges'), shot('beets'), shot('pink-apples'), shot('lemons')], span=4, style='photos')]}},
                {'id': 'pantry', 'label': 'Bakery and pantry', 'url': c + 'bakery/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('bak', 'Bakery', [link('Bread', 'bakery'), link('Croissants', sp + 'croissants/'), link('Muffins', sp + 'blueberry-muffins/'), link('Cookies', sp + 'chocolate-cookies/'), link('Sweet things', 'sweet')]),
                    links('pan', 'Pantry', [link('Coffee', sp + 'house-coffee/'), link('Pasta and sauce', sp + 'rigatoni/'), link('Oil and honey', sp + 'olive-oil/'), link('Breakfast', 'breakfast'), link('All pantry', 'pantry')]),
                    links('own', 'From Trug Kitchen', [shot('house-coffee'), shot('granola'), shot('tomato-sauce'), shot('strawberry-jam')], span=4, style='photos')]}},
                {'id': 'recipes', 'label': 'Recipes', 'url': '/tag/recipes/', 'kind': 'mega', 'panel': {'columns': 1, 'blocks': [links('rec', '', [link(t, f'/{tdc.slugify(t)}/', img(pid, 700, 460), f'{m}, {s}') for t, pid, m, s, *_ in RECIPES[:5]], style='photos')]}},
                {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('us', 'Trug', [link('Our story', '/about-us/'), link('Our growers', 'growers'), link('Packaging', '/packaging/'), link('Delivery', '/delivery/'), link('Questions', '/help/')]),
                    links('see', '', [link('Stores', '/stores/', img(AISLE, 700, 460), 'Three stores in Portland'), link('Growers', '/a-morning-at-fernhill-farm/', img(FIELD, 700, 460), 'A morning at Fernhill Farm'), link('Journal', '/journal/', img(GREENS, 700, 460), 'Tips for the kitchen')], span=4, style='photos')]}},
                {'id': 'offers', 'label': 'Weekly offers', 'url': c + 'offers/', 'kind': 'link'}]}}],
        'maps': [{'name': 'Stores', 'slug': 'stores', 'height': 460, 'zoom': 0, 'pin': 'green', 'places': [{'title': n, 'latitude': la, 'longitude': lo, 'address': a, 'phone': ph, 'url': '/stores/'} for n, a, t, ph, _, la, lo in STORES]}],
        'menus': [
            {'name': 'Footer: shop', 'slug': 'footer-shop', 'items': [{'label': t, 'url': f'{c}{h}/'} for h, t, *_ in DEPTS[:5]] + [{'label': 'Weekly offers', 'url': c + 'offers/'}]},
            {'name': 'Footer: help', 'slug': 'footer-help', 'items': [{'label': 'Your orders', 'url': '/shop/dashboard/'}, {'label': 'Delivery', 'url': '/delivery/'}, {'label': 'Questions and answers', 'url': '/help/'}, {'label': 'Stores', 'url': '/stores/'}, {'label': 'Contact', 'url': '/contact/'}]},
            {'name': 'Footer: about', 'slug': 'footer-about', 'items': [{'label': 'Our story', 'url': '/about-us/'}, {'label': 'Packaging', 'url': '/packaging/'}, {'label': 'Recipes', 'url': '/tag/recipes/'}, {'label': 'Journal', 'url': '/journal/'}]}],
        'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'Subject', False, ['My order', 'A product', 'Delivery', 'Something else']), ('textarea', 'Message', True, []))]}],
        'discounts': [{'code': 'FIRST10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 0, 'once': True}, {'code': 'BOX10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 0}, {'code': 'BOX15', 'kind': 'percent', 'value': 15, 'min_subtotal_cents': 0}, {'code': 'BOX20', 'kind': 'percent', 'value': 20, 'min_subtotal_cents': 0}],
    }
    e.write()
    demo = os.path.join(tdc.ROOT, 'trug', 'demo')
    products(os.path.join(demo, 'trug-products.csv'))
    path = os.path.join(demo, 'trug-demo.json')
    data = json.load(open(path))
    db = data['db'][0]['data']
    for p in db['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    for pid, alt in alts.items():
        db['posts_meta'].append({'id': tdc.oid('trug', 'alt', pid), 'post_id': pid, 'feature_image_alt': alt})
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)

    def field(key, label, kind='text', example='', help=''):
        return {'key': key, 'label': label, 'type': kind, 'placeholder': example, **({'help': help} if help else {})}

    def group(name, text, tag, fs, where='page'):
        return {'name': name, 'description': text, 'location': where, 'tag': tag, 'themes': ['trug'], 'fields': fs}
    line = 'One per line, the parts separated by |.'
    promo = [field('promo_image', 'Picture', 'image', help='A product on a transparent background looks best.'), field('promo_link', 'Button address', example='/shop/collections/fruit/'), field('promo_label', 'Button', example='Shop now'), field('promo_badge', 'Round badge', example='20%', help='Optional. Written after the word Save.')]
    groups = [
        group('Recipe (Trug)', 'For posts tagged Recipes.', 'recipes', [field('recipe_items', 'Ingredients', 'list', 'tomatoes | 2 lb', 'The last part of the product address, then the amount.'), field('recipe_time', 'Time', example='20 minutes'), field('recipe_serves', 'Servings', example='for 4')], 'post'),
        group('Promotion', 'For pages tagged #promo: small cards under the slider, two large banners with #wide, and the green band with #band.', 'hash-promo', promo),
        group('First order', 'The dark band on the homepage. For the page /first-order/, tagged #first-order.', 'hash-first-order', [field('strip_kicker', 'Small line', example='For your first order'), field('strip_code', 'Discount code', example='FIRST10', help='Create it in Discounts. Empty shows a link to the store.')]),
        group('Recipe band', 'The green band on the homepage. For the page /recipe-band/, tagged #band.', 'hash-band', [field('band_photos', 'Photos', 'list', 'https://…/photo.jpg', 'Four photos, one address per line.')]),
        group('Customer quote', 'For pages tagged #quote. The title is the name, the excerpt the quote.', 'hash-quote', [field('quote_place', 'Place', example='Beaverton'), field('quote_product', 'Product', example='country-loaf')]),
        group('Standard', 'Four cards on the homepage. For pages tagged #standard.', 'hash-standard', [field('standard_image', 'Picture', 'image')]),
        group('Delivery areas', 'For the page /delivery/, tagged #delivery. The ZIP code check reads them too.', 'hash-delivery', [field('zone_rows', 'Areas', 'list', '97201-97210 | Central Portland | today, 5 to 8 p.m. | Free over $35', line)]),
        group('Questions (Trug)', 'For the page /help/, tagged #help.', 'hash-help', [field('help_rows', 'Questions', 'list', 'When will my order arrive? | The same day if you order by 2 p.m.', line)]),
        group('Stores (Trug)', 'For the page /stores/, tagged #stores.', 'hash-stores', [field('market_rows', 'Stores', 'list', 'Alberta Street | 1420 NE Alberta Street | 8 a.m. to 9 p.m. | (503) 555-0142 | https://…/photo.jpg', line)]),
        group('Ways to reach you', 'Four cards in the footer. For the page /contact/, tagged #contact.', 'hash-contact', [field('reach_rows', 'Ways', 'list', 'phone | (503) 555-0100 | Free of charge | tel:+15035550100', 'Icon (chat, phone, mail, pin or clock), title, text and address, separated by |.')]),
    ]
    json.dump({'groups': groups}, open(os.path.join(demo, 'custom-fields.json'), 'w'), ensure_ascii=False, indent=2)


if __name__ == '__main__':
    main()
