#!/usr/bin/env python3
"""Build content/themes/tola/demo/ (the export, the products and the fields).

    python3 tools/demos/tola-demo.py

Tola, a made-up perfume house for attar (perfume oil): sixteen oils in four
sizes, incense, sets and care (tola_catalogue.py), collections, a mega menu,
the bottles of the homepage, how attar is made, oils to layer, a sample set, a
scent finder, a glossary of notes, a journal, questions, a contact form and a
discount code. The bottles are our own pictures (tola-studio/). The photographs
of flowers, woods and places are Unsplash; the house, its people and its
figures are samples to replace with your own.
"""
import csv, importlib.util, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tola_catalogue as cat

spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
A = '/assets/images/'
C = '/shop/collections/'
PHOTO = {
    'rose': '1762328832872-ae056d75ed75', 'picker': '1789044070213-10866321f52d', 'petals': '1541724673942-6b2993cf1c81', 'saffron': '1656569125771-f70104a363ac', 'jasmine': '1771370040156-2818cf6479b4',
    'vetiver': '1662545112071-8bb57931c20a', 'linen': '1734786165046-40caffb38a9a', 'berries': '1723580892175-2e267106c089', 'earth': '1606444695047-06a24fdb6f67', 'orange': '1651057280467-6fb1f9001c78',
    'orange2': '1765962740388-2e62760faac8', 'resin': '1636396279298-021f7ec515e3', 'resin2': '1681390366409-b9e688f3f07c', 'amber': '1631624406592-f599694e6b2c', 'sandal': '1615195695780-bb72bdeda718',
    'wood': '1702001145743-094b0b7ead51', 'spices': '1737315549269-7d70ea1ffbf9', 'cinnamon': '1652209828037-476c316dffe3', 'driedrose': '1603963397389-4b66038aea7c', 'cardamom': '1560766025-f523cb2a1316',
    'bowl': '1762328832872-ae056d75ed75', 'smokedark': '1627769916472-3e8e3efa6dfb',
    'hand': '1763558049571-a6d12a85472e', 'dates': '1648288718348-4b6d53755716', 'smoke': '1599285062038-950c5e0b672a', 'sylhet': '1706444326115-6a659b5cfda5', 'mount': '1705428193181-0cea0bf8e814',
    'jars': '1768139728511-c61d818d3b34', 'clay': '1662844681461-8c16d05b0582', 'rosefield': '1621151323006-8d1ac4591cce', 'rosepink': '1596172176144-bc5cc1aaf38c', 'buds': '1668424787526-ef58131a886d', 'bark': '1550086546-2f44adc87ecd',
}
SECOND = {'taif-rose': 'rose', 'sylhet-oud': 'bark', 'amber': 'amber', 'sandalwood': 'sandal', 'saffron': 'saffron', 'jasmine': 'jasmine', 'vetiver': 'vetiver', 'white-musk': 'linen', 'black-musk': 'berries', 'first-rain': 'earth', 'orange-blossom': 'orange', 'frankincense': 'resin2', 'shamama': 'spices', 'rose-and-oud': 'driedrose', 'cardamom': 'cardamom', 'date-and-honey': 'dates'}


def photo(name, w=1600, h=None, more=''):
    return f'https://images.unsplash.com/photo-{PHOTO[name]}?{more}w={w}{f"&h={h}" if h else ""}&q=80&auto=format&fit=crop'


P = lambda handle, part='': f'{A}products/{handle}{part}.webp'
S = lambda name: f'{A}scenes/{name}.webp'
HEAD = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value', 'Variant SKU', 'Variant Inventory Tracker', 'Variant Inventory Qty', 'Variant Inventory Policy', 'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Image Src', 'Image Position', 'Variant Image', 'Status', 'Short Description']
BEST = ['taif-rose', 'sylhet-oud', 'white-musk', 'amber', 'jasmine', 'saffron', 'vetiver', 'first-rain', 'rose-and-oud', 'frankincense', 'black-musk', 'cardamom']
NEW = ['first-rain', 'cardamom', 'date-and-honey']
FIRST = ['white-musk', 'sandalwood', 'orange-blossom', 'amber']  # easy to like, for a first bottle


def products(path):
    rows = []
    order = [cat.BY[h] for h in BEST] + [o for o in cat.OILS if o['handle'] not in BEST]

    def put(handle, title, body, kind, tags, option, variants, pics, line):
        first = True
        block = []
        for i, (value, price, stock, image) in enumerate(variants):
            block.append([handle, title if first else '', body if first else '', 'Tola' if first else '', kind if first else '', ', '.join(tags) if first else '', 'TRUE' if first else '', option if first else '', value, f'TO-{len(rows) + 101}-{i + 1}', 'shopify', str(stock), 'deny', f'{price}.00', '', 'TRUE', pics[0] if first else '', '1' if first else '', image, 'active' if first else '', line if first else ''])
            first = False
        views = []
        for k, p in enumerate(pics[1:]):
            r = [''] * len(HEAD)
            r[0], r[16], r[17] = handle, p, str(k + 2)
            views.append(r)
        rows.extend(block[:1] + views + block[1:])

    for n, o in enumerate(order):
        h, (a, b, c) = o['handle'], o['prices']
        body = f'<p>{o["text"]}</p><p>Perfume oil without alcohol. {"Distilled from one plant" if o["sort"] == "Single note" else "A blend of natural oils and resins"}, bottled by hand.</p>'
        tags = ['oil', o['family'].lower()] + (['bestseller'] if h in BEST else []) + (['new'] if h in NEW else []) + (['first-oils'] if h in FIRST else []) + [f'{k}:{o[v]}' for k, v in (('arabic', 'arabic'), ('family', 'family'), ('sort', 'sort'), ('oil', 'oil'), ('top', 'top'), ('heart', 'heart'), ('base', 'base'), ('lasts', 'lasts'), ('trail', 'trail'), ('when', 'when'), ('with', 'with'))]
        stock = lambda i: 0 if (h, i) == ('shamama', 2) else 4 if (h, i) == ('sylhet-oud', 2) else 24 + (n * 13 + i * 7) % 60
        sizes = [('3 ml', a, stock(0), P(h, '-roll')), ('6 ml', b, stock(1), P(h)), ('12 ml', c, stock(2), P(h)), ('1 ml', 9 if a > 40 else 6, stock(3), P(h))]
        put(h, o['title'], body, 'Perfume oil', tags, 'Size', sizes, [P(h), P(h, '-roll'), P(h, '-sizes'), photo(SECOND[h], 1000, 1250)], o['line'])
    for n, m in enumerate(cat.MORE):
        h = m['handle']
        body = f'<p>{m["text"]}</p><ul>{"".join(f"<li>{d}</li>" for d in m["details"])}</ul>'
        tags = [m['type'].lower()]
        name, values = m['option'] or ('Title', [('Default Title', 0)])
        put(h, m['title'], body, m['type'], tags, name, [(v, m['price'] + more, 18 + n * 7 + i * 5, P(h) if i == 0 or name != 'Color' else P(h, '-' + v.lower())) for i, (v, more) in enumerate(values)], [P(h)] + ([P(h, '-moss')] if h == 'incense-burner' else []), m['line'])
    with open(path, 'w', newline='') as f:
        csv.writer(f).writerows([HEAD] + rows)
    print(path, len(cat.OILS) + len(cat.MORE), 'products,', len(rows), 'rows')


POSTS = [
    ('The rose harvest in Taif', 'rosefield', 'Origins', 'For about six weeks in spring, everything in the valley starts before sunrise.', ['taif-rose', 'rose-and-oud', 'rose-water'], [
        ('p', 'Taif lies about 1,800 meters above the sea. The nights are cool, and the roses that grow on the terraces hold more oil than roses from the plain.'),
        ('h2', 'Before the sun is up'), ('p', 'The pickers start in the dark. As soon as the sun warms the petals, the scent begins to leave them, so the baskets have to reach the still by mid-morning.'),
        ('h2', 'Twelve thousand roses'), ('p', 'About twelve thousand roses are needed for one tola of oil. The petals are covered with water in a copper still and heated slowly. The steam carries the oil with it, cools in a pipe and separates into rose water and a thin layer of oil.'),
        ('p', 'We buy the oil in May, when it has rested for a few weeks, and bottle it in the same year.')]),
    ('How agarwood becomes oud', 'sylhet', 'Origins', 'A healthy tree has almost no scent. The oil begins with an injury.', ['sylhet-oud', 'oud-chips', 'incense-burner'], [
        ('p', 'The wood of a healthy agarwood tree is pale and light. When the bark is injured and a certain mold enters, the tree protects itself with a dark resin. This resin is what we call oud.'),
        ('h2', 'Farmed, not wild'), ('p', 'Wild agarwood is protected. The trees for our oil grow on small farms in the hills around Sylhet, often between tea bushes, and are felled after ten to fifteen years.'),
        ('h2', 'Ten days in water'), ('p', 'The chipped wood is soaked for about ten days. It ferments slightly, and this gives the oil its deep, leathery side. Then it is distilled for several days over a low fire.')]),
    ('Five ways to make a scent last', 'linen', 'Wearing', 'Perfume oil lasts long by nature. These habits help it along.', ['sandalwood', 'white-musk', 'amber'], [
        ('ol', ['Apply the oil after a shower, when the skin is still slightly damp.', 'Use an unscented cream first. Oil stays longer on soft skin than on dry skin.', 'Choose warm places: the wrists, the inside of the elbows and behind the ears.', 'Do not rub your wrists together. Press them lightly instead.', 'Put a small drop on a scarf or a collar. Test it on the inside first, because dark oils can leave a mark.']),
        ('h2', 'Less is enough'), ('p', 'Start with one drop. After a few minutes your nose gets used to the scent, but the people around you still notice it.')]),
    ('The scent of the first rain', 'earth', 'Origins', 'Why dry earth smells so good, and how that scent gets into a bottle.', ['first-rain', 'vetiver'], [
        ('p', 'When rain falls on dry ground, it releases oils that plants have left in the soil. In Kannauj in northern India, distillers have captured this scent for generations.'),
        ('h2', 'Clay in the still'), ('p', 'Discs of clay from the river are dried in the sun, baked and placed in a copper still with water. The steam passes through a bamboo pipe into a vessel with sandalwood oil, which takes on the scent of the earth.'),
        ('p', 'The result is quiet and dry. It is lovely on its own and gives floral oils a natural, slightly dusty ground.')]),
    ('How to store perfume oil', 'jars', 'Care', 'Kept well, an oil is good for years. Some even become better.', ['empty-roll-ons', 'sylhet-oud'], [
        ('ul', ['Keep the bottle away from the sun and from heat. A drawer is better than a windowsill.', 'Close it well. Air changes light, fresh oils first.', 'Do not keep it in the bathroom, where the temperature changes several times a day.']),
        ('h2', 'Which oils improve'), ('p', 'Oud, sandalwood, amber and musk become rounder over the years. Citrus and white flowers are at their best in the first two years.')]),
]
STEPS = [
    ('Pick', 'step-pick', 'The flowers are picked by hand before sunrise and reach the still on the same morning. Wood, roots and resins are cleaned and cut.', photo('rose', 1400, 1250), 'A hand holding a bowl of rose petals'),
    ('Distill', 'step-distill', 'Water and petals are heated slowly in a copper still. The steam takes the scent with it and gives it to a base of sandalwood oil.', photo('picker', 1400, 1250), 'A worker sorting rose petals beside the still'),
    ('Rest', 'step-rest', 'The young oil rests in the dark for at least thirty days. During this time it loses its sharpness and becomes round.', photo('jars', 1400, 1250), 'Two old clay jars in a quiet room'),
    ('Fill', 'step-fill', 'We filter the oil, fill the bottles by hand and close them with a glass stopper. Nothing is added, and no alcohol is used.', S('fill'), 'Glass bottles filled with perfume oil'),
]
PAIRS = [
    ('taif-rose', 'sandalwood', 'The wood holds the rose, so that it stays for the whole day. This is the oldest pair of all.'),
    ('sylhet-oud', 'date-and-honey', 'A little sweetness takes the sharp edge off the oud. Good for a first try with dark oils.'),
    ('jasmine', 'vetiver', 'The cool roots keep the jasmine fresh. We like this pair on warm evenings.'),
    ('saffron', 'amber', 'Dry spice over warm resin. It lasts until the next morning.'),
    ('white-musk', 'orange-blossom', 'Light, clean and bright, and quiet enough for the office.'),
]
NOTES = [
    ('Agarwood', 'The dark, resinous wood of the agarwood tree, also called oud. It smells of leather, smoke and dried fruit.', photo('bark', 400, 300), 'sylhet-oud'),
    ('Benzoin', 'A resin from Southeast Asia with a soft scent of vanilla. It makes a blend warmer and helps it to last.', photo('amber', 400, 300), 'amber'),
    ('Cardamom', 'Green seed pods, fresh and slightly like lemon. One of the lightest spices.', photo('cardamom', 400, 300), 'cardamom'),
    ('Clay', 'Baked river clay, distilled into sandalwood. It smells of the first rain on dry ground.', photo('earth', 400, 300), 'first-rain'),
    ('Frankincense', 'The dried sap of the Boswellia tree. Clear and lemony as an oil, sweet and smoky when it burns.', photo('resin', 400, 300), 'frankincense'),
    ('Jasmine sambac', 'A small white flower that opens at night. Full, sweet and a little green.', photo('jasmine', 400, 300), 'jasmine'),
    ('Orange blossom', 'The flower of the bitter orange tree. Fresh and bitter at first, then like honey.', photo('orange2', 400, 300), 'orange-blossom'),
    ('Rose', 'Damask rose from Taif. Fresh and peppery at first, soft and sweet later.', photo('petals', 400, 300), 'taif-rose'),
    ('Saffron', 'The threads of the crocus flower. A dry, warm scent between hay and leather.', photo('saffron', 400, 300), 'saffron'),
    ('Sandalwood', 'Creamy, quiet wood. It is the traditional base of attar, because it carries other scents.', photo('sandal', 400, 300), 'sandalwood'),
    ('Vetiver', 'The root of a tall grass. Cool, dry and a little smoky.', photo('vetiver', 400, 300), 'vetiver'),
    ('White musk', 'A plant-based musk that smells of clean skin and fresh linen.', photo('linen', 400, 300), 'white-musk'),
]
SLIDES = [
    ('Roses from Taif,', 'picked before sunrise', 'A fresh, slightly peppery rose from the mountains above Taif.', photo('bowl', 1400, 1400), 'A hand holding a bowl of rose petals', 'taif-rose'),
    ('Oud from Sylhet,', 'distilled for days', 'Deep and warm, with leather and a little smoke. It lasts for twelve hours.', photo('smokedark', 1400, 1400), 'Smoke rising in a dark room', 'sylhet-oud'),
    ('Jasmine flowers', 'that open at night', 'Full and sweet, with a little green at the start.', photo('jasmine', 1400, 1400), 'White jasmine flowers', 'jasmine'),
]
FAQ = [
    ('What is the difference between attar and perfume?', 'Most perfumes are scent dissolved in alcohol. Attar is pure perfume oil without alcohol. It is applied as a drop, stays closer to the skin and usually lasts longer.'),
    ('Which size should I choose?', 'One drop a day is enough. A bottle of 3 ml lasts about two months, 6 ml about four months and 12 ml, which is one tola, about eight months.'),
    ('Can I try an oil before I buy a bottle?', 'Yes. Every oil is available in a vial of 1 ml, and you can choose five vials as a discovery set.'),
    ('Are the oils suitable for vegans?', 'Yes. We use no animal ingredients. Our musk and amber are made from plants and resins.'),
    ('Can I use the oils on sensitive skin?', 'Test a small drop on the inside of your elbow and wait for a day. Do not use perfume oil on broken skin or near the eyes.'),
    ('How long does shipping take?', 'Orders placed before 2 p.m. are sent on the same day. Delivery takes two to four business days and is free for orders over $60.'),
    ('Can I return a bottle?', 'You can return unopened bottles within 30 days. Opened bottles cannot be returned, so please try a vial first.'),
]


def main():
    e = tdc.Export('tola')
    nadia = e.user('Nadia Rahman', 'Founder and perfumer of Tola.', 'New York', image=photo('rosepink', 400, 400))
    for t, d in (('Origins', 'Where our flowers, woods and resins come from.'), ('Wearing', 'How to apply perfume oil and make it last.'), ('Care', 'How to keep your oils in good condition.')):
        e.tag(t, d)
    fields, alts = {}, {}
    for i, (title, pic, tag, ex, goods, blocks) in enumerate(POSTS):
        pid = e.post(title, blocks, tags=[tag], authors=[nadia], excerpt=ex, image=photo(pic, 1800), days_ago=4 + i * 11)
        fields[pid] = {'story_products': goods}

    def page(title, slug, ex=None, blocks=(), tags=(), image=None, alt=None, ago=60, **more):
        pid = e.post(title, list(blocks) or [('p', ex or title)], tags=tags, authors=[nadia], kind='page', slug=slug, excerpt=ex, image=image, days_ago=ago)
        if more:
            fields[pid] = more
        if alt:
            alts[pid] = alt
        return pid

    # the homepage
    page('Perfume oils by the tola', 'bottles', 'Perfume oils without alcohol, made from flowers, woods and resins.', tags=['#hero'], bottle_rows=[f'{h} | {A}hero/{h}.webp' for h in cat.HERO])
    say = 'A tola is the traditional measure for attar, a little less than twelve milliliters. We fill our oils by the tola, by the half and by the quarter. They contain no alcohol, so the scent stays close to the skin and lasts for most of the day.'
    page('What is a tola?', 'what-is-a-tola', say, [('p', say), ('p', 'One drop on each wrist is enough. If attar is new to you, begin with a soft oil and a bottle of 3 ml, which lasts for about two months.')], tags=['#statement'], image=S('open'), alt='An open glass bottle with its stopper beside it', say_line='Perfume oil without alcohol, worn close to the skin and measured by the tola.', say_link='/how-to-wear/', say_label='How to wear attar', say_collection='first-oils')
    for i, (title, second, ex, pic, alt, h) in enumerate(SLIDES):
        page(title, 'slide-' + h, ex, tags=['#slide'], image=pic, alt=alt, ago=90 - i, slide_second=second, slide_photo=f'{A}duo/{h}.webp', slide_link=f'/shop/products/{h}/', slide_label='Shop ' + cat.BY[h]['title'])
    page('Nadia Rahman', 'from-the-founder', 'In the morning you smell the flower. In the evening you smell the wood it was distilled into.', tags=['#quote'], image=photo('smoke', 1600, 1230), alt='Resin burning in a bowl', quote_role='founder and perfumer', quote_photo=photo('sandal', 1000, 625))
    page('The roses are picked before sunrise', 'before-sunrise', 'A morning in the hills above Taif.', tags=['#wide'], image=photo('mount', 2400, 1500), alt='Mountains in the first light of the day', wide_link='/our-craft/', wide_label='How we make our oils')
    for i, (title, slug, ex, pic, alt) in enumerate(STEPS):
        page(title, slug, ex, tags=['#step'], image=pic, alt=alt, ago=80 - i)
    page('Discovery set', 'discovery-set', 'Choose five oils in vials of 1 ml and wear each of them for a day or two before you decide on a bottle.', [('p', 'Each vial holds about twenty drops. The set is sent in a small box with a card for your notes.')], tags=['#samples'], image=S('vials'), alt='Five glass vials with perfume oil', set_headline=['Try five oils', 'at home first'])
    page('Two oils, one scent', 'layering', 'Wear two oils together and you have a scent that nobody else has. These pairs work well.', [('h2', 'How to layer'), ('ol', ['Start with the heavier oil, such as sandalwood, amber or oud.', 'Wait a minute until it has warmed on the skin.', 'Put a drop of the lighter oil on the same place.']), ('p', 'If one of the two becomes too strong, use it on the wrists only and the other one behind the ears.')], tags=['#layering'], pair_rows=[' | '.join(p) for p in PAIRS])
    # the other pages
    page('Our craft', 'our-craft', 'We make perfume oils in small batches, the way attar has been made for centuries.', [('p', 'Tola was founded in 2014 by Nadia Rahman. She grew up in Sylhet, where her grandfather sold agarwood, and studied perfumery in Grasse.'), ('p', 'We work with nine distillers in Bangladesh, India, Oman and Saudi Arabia. We visit each of them once a year and buy directly from them. In New York we blend, rest and bottle the oils.'), ('p', 'All of our oils are free from alcohol and from animal ingredients.')], image=photo('jars', 1200, 1600), alt='Two old clay jars in a quiet room', fact_rows=['16 | oils in our collection', '9 | distillers we buy from directly', '30 | days of rest before an oil is bottled', '0% | alcohol'])
    page('Find your oil', 'find-your-oil', 'Three short questions, and we will suggest three oils.', [('p', 'If you would rather try before you decide, the discovery set contains five oils of your choice in small vials.')])
    page('Notes and ingredients', 'notes', 'The flowers, woods, resins and spices in our oils, and what they smell like.', [('p', 'Our musk is made from plants. None of our oils contains alcohol or animal ingredients. If you have an allergy, write to us and we will send you the full list of ingredients of an oil.')], image=photo('spices', 900, 1125), note_rows=[' | '.join(n) for n in NOTES])
    page('How to wear attar', 'how-to-wear', 'Put one drop on each wrist and press the wrists together lightly. Do not rub. The scent develops for about ten minutes and lasts for most of the day.', [('h2', 'Where to put it'), ('p', 'Choose places where the skin is warm: the wrists, the inside of the elbows, behind the ears and at the base of the throat.'), ('h2', 'How much to use'), ('p', 'One or two drops are enough. The glass stopper has a short rod. Touch the rod to your skin, close the bottle and spread the oil with a fingertip.'), ('h2', 'On clothes'), ('p', 'A small drop on a wool scarf lasts for days. Dark oils such as oud can leave a mark on light fabric, so test them on the inside first.')], image=S('open'), alt='An open glass bottle with its stopper beside it')
    page('Questions and answers', 'faq', 'We ship within one business day. Delivery is free for orders over $60, and unopened bottles can be returned within 30 days.', [('h2', 'Do you need help?'), ('p', 'Write to us and we will answer within one business day. We are happy to suggest an oil.')], faq_rows=[' | '.join(q) for q in FAQ])
    page('Journal', 'journal', 'Where our oils come from, how to wear them and how to look after them.')
    page('Contact', 'contact', 'We are happy to help you choose an oil.', [('p', 'Do you have a question about an oil or an order? We reply within one business day.'), ('h2', 'Our shop'), ('p', 'Tuesday to Saturday, 11 a.m. to 7 p.m. You can try every oil on your skin.')], image=S('bottles'), alt='A row of glass bottles with perfume oils')
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, your address and the details of your orders.'), ('Terms of service', 'terms', 'Orders', 'Your order is confirmed as soon as you receive our confirmation by email.')]:
        page(title, slug, None, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)])

    e.setting('title', 'Tola')
    e.setting('description', 'Perfume oils without alcohol, made in small batches from flowers, woods and resins.')
    e.setting('navigation', [{'label': 'Shop', 'url': '/shop/'}, {'label': 'Discovery set', 'url': '/discovery-set/'}, {'label': 'Our craft', 'url': '/our-craft/'}, {'label': 'Journal', 'url': '/journal/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of service', '/terms/')])

    def coll(handle, title, text, image='', parent='', tag=None):
        return {'handle': handle, 'title': title, 'description': text, 'image': image, 'sort': 'manual', 'match_all': True, 'parent': parent, 'rules': [{'field': 'tag', 'op': 'equals', 'value': tag or handle}]}
    fam = [('floral', 'Floral', 'Rose, jasmine and orange blossom', 'rosepink'), ('wood', 'Wood', 'Oud and sandalwood', 'wood'), ('resin', 'Resin', 'Amber, frankincense and honey', 'resin'), ('musk', 'Musk', 'White and black musk', 'linen'), ('spice', 'Spice', 'Saffron, cardamom and herbs', 'cinnamon'), ('green', 'Green', 'Vetiver and the first rain', 'vetiver')]
    link = lambda label, url: {'label': label, 'url': url, 'image': '', 'desc': ''}
    tile = lambda label, desc, url, image: {'label': label, 'url': url, 'image': image, 'desc': desc}
    shot = lambda h: tile(cat.BY[h]['title'], cat.BY[h]['family'], f'/shop/products/{h}/', P(h))
    links = lambda i, title, ls, span=1, style='list': {'id': i, 'kind': 'links', 'title': title, 'list_style': style, 'span': span, 'links': ls}
    e.vuuut = {
        'title': 'Perfume and attar store',
        'accent_color': '#6b6e23',
        'description': 'A perfume store with 16 oils in four sizes, incense and sets, a homepage whose bottle changes, a scent finder, a sample set, oils to layer, a glossary of notes, a journal and a discount code.',
        'tools': [], 'theme_settings': {},
        'collections': [coll('scents', 'All perfume oils', 'Sixteen perfume oils without alcohol, in 3, 6 and 12 ml.', S('bottles'), tag='oil')]
        + [coll(h, t, d + '.', photo(p, 1000, 704), 'scents') for h, t, d, p in fam]
        + [coll('bestsellers', 'Bestsellers', 'The oils that our customers order most often.', P('taif-rose', '-sizes'), tag='bestseller'), coll('new', 'New oils', 'Our latest oils.', P('first-rain', '-sizes')), coll('first-oils', 'Oils to begin with', 'Soft oils that are easy to like.', P('sandalwood', '-sizes')), coll('sets', 'Sets and gifts', 'Oils that belong together.', P('gift-box')), coll('incense', 'Incense', 'Oud chips, bakhoor and burners.', photo('smoke', 1000, 704)), coll('care', 'Care and accessories', 'Rose water and empty vials.', P('rose-water'))],
        'mega_menus': [{'name': 'Tola menu', 'primary': True, 'data': {
            'settings': {'look': 'classic', 'width': 'full', 'max_width': 1600, 'radius': 0, 'shadow': 'none', 'top_hover': 'none', 'animation': 'fade', 'breakpoint': 1080, 'gap': 32},
            'items': [
                {'id': 'shop', 'label': 'Shop', 'url': '/shop/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('all', 'Shop', [link('All products', '/shop/'), link('Bestsellers', C + 'bestsellers/'), link('New oils', C + 'new/'), link('Sets and gifts', C + 'sets/'), link('Incense', C + 'incense/'), link('Care', C + 'care/')], span=2),
                    links('pop', 'Popular oils', [shot('taif-rose'), shot('sylhet-oud'), shot('white-musk'), shot('amber')], span=4, style='photos')]}},
                {'id': 'scents', 'label': 'Scents', 'url': C + 'scents/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('fam', '', [tile(t, d, f'{C}{h}/', photo(p, 600, 750)) for h, t, d, p in fam], span=6, style='photos')]}},
                {'id': 'set', 'label': 'Discovery set', 'url': '/discovery-set/', 'kind': 'link'},
                {'id': 'about', 'label': 'About', 'url': '/our-craft/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('us', 'About Tola', [link('Our craft', '/our-craft/'), link('How to wear attar', '/how-to-wear/'), link('Layering', '/layering/'), link('Questions', '/faq/'), link('Contact', '/contact/')], span=2),
                    links('see', '', [tile('Notes', 'Our ingredients from A to Z', '/notes/', photo('spices', 600, 750)), tile('Journal', 'Origins, wearing and care', '/journal/', photo('rosefield', 600, 750)), tile('Find your oil', 'Three short questions', '/find-your-oil/', S('open'))], span=4, style='photos')]}},
                {'id': 'journal', 'label': 'Journal', 'url': '/journal/', 'kind': 'link'}]}}],
        'menus': [
            {'name': 'Footer: shop', 'slug': 'footer-shop', 'items': [{'label': 'All products', 'url': '/shop/'}, {'label': 'Perfume oils', 'url': C + 'scents/'}, {'label': 'Discovery set', 'url': '/discovery-set/'}, {'label': 'Sets and gifts', 'url': C + 'sets/'}, {'label': 'Incense', 'url': C + 'incense/'}]},
            {'name': 'Footer: customer care', 'slug': 'footer-care', 'items': [{'label': 'Your orders', 'url': '/shop/dashboard/'}, {'label': 'Questions and answers', 'url': '/faq/'}, {'label': 'How to wear attar', 'url': '/how-to-wear/'}, {'label': 'Notes and ingredients', 'url': '/notes/'}, {'label': 'Contact', 'url': '/contact/'}]}],
        'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'Subject', False, ['Choosing an oil', 'My order', 'Returns', 'Wholesale', 'Something else']), ('textarea', 'Message', True, []))]}],
        'discounts': [{'code': 'FIRST10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 4000}],
    }
    e.write()
    demo = os.path.join(tdc.ROOT, 'tola', 'demo')
    products(os.path.join(demo, 'tola-products.csv'))
    path = os.path.join(demo, 'tola-demo.json')
    data = json.load(open(path))
    db = data['db'][0]['data']
    for p in db['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    for pid, alt in alts.items():
        db['posts_meta'].append({'id': tdc.oid('tola', 'alt', pid), 'post_id': pid, 'feature_image_alt': alt})
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)

    def field(key, label, kind='text', example='', help=''):
        return {'key': key, 'label': label, 'type': kind, 'placeholder': example, **({'help': help} if help else {})}

    def group(name, text, tag, fs, where='page'):
        return {'name': name, 'description': text, 'location': where, 'tag': tag, 'themes': ['tola'], 'fields': fs}
    line = 'One per line, the parts separated by |.'
    groups = [
        group('Bottles (Tola)', 'The bottles in the name on the homepage. For the page /bottles/, tagged #hero. The excerpt is the sentence below.', 'hash-hero', [field('bottle_rows', 'Bottles', 'list', 'taif-rose | https://…/picture.jpg', 'The handle of a product, then its picture (4:5).')]),
        group('Photos (Tola)', 'One slide of the hero with photos. For pages tagged #slide. The title is the first line and the feature image the picture on the left.', 'hash-slide', [field('slide_second', 'Second line, in italics', example='picked before sunrise'), field('slide_photo', 'Picture on the right', 'image'), field('slide_link', 'Link', example='/shop/products/taif-rose/'), field('slide_label', 'Words of the button', example='Shop Taif Rose')]),
        group('Statement (Tola)', 'For the page tagged #statement, when the theme setting shows products below the hero.', 'hash-statement', [field('say_line', 'Large sentence', example='Perfume oil without alcohol, worn close to the skin.', help='Empty shows the title.'), field('say_link', 'Link', example='/how-to-wear/'), field('say_label', 'Words of the link', example='How to wear attar'), field('say_collection', 'Collection', example='bestsellers', help='The handle of the collection whose first four products are shown.')]),
        group('Quote (Tola)', 'For the page tagged #quote. The title is the name, the excerpt the quote and the feature image the large picture.', 'hash-quote', [field('quote_role', 'Role', example='founder and perfumer'), field('quote_photo', 'Second picture', 'image')]),
        group('Wide photo (Tola)', 'For the page tagged #wide. The title is the large text on the feature image.', 'hash-wide', [field('wide_link', 'Link', example='/our-craft/'), field('wide_label', 'Words of the link', example='How we make our oils')]),
        group('Discovery set (Tola)', 'For the page /discovery-set/, tagged #samples.', 'hash-samples', [field('set_headline', 'Headline on the homepage', 'list', 'Try five oils', 'Two lines. The feature image stands between them.')]),
        group('Layering (Tola)', 'For the page /layering/, tagged #layering.', 'hash-layering', [field('pair_rows', 'Pairs', 'list', 'taif-rose | sandalwood | The wood holds the rose.', 'Two product handles, then why they belong together.')]),
        group('Facts (Tola)', 'For the page /our-craft/.', '', [field('fact_rows', 'Facts', 'list', '16 | oils in our collection', line)]),
        group('Notes (Tola)', 'For the page /notes/.', '', [field('note_rows', 'Notes', 'list', 'Rose | Fresh, then soft. | https://…/picture.jpg | taif-rose', 'Name, explanation, picture and product handle, separated by |.')]),
        group('Questions (Tola)', 'For the page /faq/.', '', [field('faq_rows', 'Questions', 'list', 'Are the oils vegan? | Yes, all of them.', line)]),
        group('Products in the story (Tola)', 'Shown under an article.', '', [field('story_products', 'Products', 'list', 'taif-rose', 'One product handle per line.')], 'post'),
    ]
    json.dump({'groups': [{k: v for k, v in g.items() if v != ''} for g in groups]}, open(os.path.join(demo, 'custom-fields.json'), 'w'), ensure_ascii=False, indent=2)


if __name__ == '__main__':
    main()
