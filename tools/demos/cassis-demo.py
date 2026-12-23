#!/usr/bin/env python3
"""Build content/themes/cassis/demo/ (the export, the products and the fields).

    python3 tools/demos/cassis-demo.py

Cassis, a made-up beauty store: twenty-five products (cassis_catalogue.py),
collections, a slider, a mega menu, highlights, a set in a photo, press
quotes, results by skin concern, a four-step routine, ingredients, figures,
looks with films, questions, stores with a map, journal,
a contact form, two discount codes and a newsletter
popup. The product pictures, scenes and films are our own, drawn by
cassis-studio/. Photographs of people are Unsplash; replace them, the
quotes, the results and the figures with your own.
"""
import csv, importlib.util, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cassis_catalogue as cat

spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
A = '/assets/images/'
CURLY, REDHAIR, ARTIST, PINKHAIR, BOB = '1519699047748-de8e457a634e', '1616683693504-3ea7e9ad6fec', '1487412947147-5cebf100ffc2', '1500917293891-ef795e70e1f6', '1509967419530-da38b4704bc6'
DENIM, SOFT, AVOCADO, SHORT, SPA = '1488426862026-3ee34a7d66df', '1531746020798-e6953c6e8e04', '1596755389378-c31d21fd1273', '1531123897727-8f129e1688ce', '1570172619644-dfd03ed5d881'
JAR, DROP, JADE, LAUGH, GREEN = '1601049541289-9b1b7bbbfe19', '1573461160327-b450ce3d8e7f', '1586220742613-b731f66f7743', '1494790108377-be9c29b29330', '1521146764736-56c929d59c83'
BLOSSOM, BATH, SHOP, BRUSHES, CITRUS, TORN = '1464863979621-258859e62245', '1507652313519-d4e9174996dd', '1556740738-b6a63e27c4df', '1526045478516-99145907023c', '1505944270255-72b8c68c6a70', '1498842812179-c81beecf902c'
# photo: width / height, and where the face (or the thing) is
SEE = {CURLY: (1, .6, .42), REDHAIR: (.667, .47, .33), ARTIST: (1.5, .45, .42), PINKHAIR: (1.5, .47, .32), BOB: (1.54, .55, .42), DENIM: (.667, .52, .42), SOFT: (.8, .5, .45), AVOCADO: (1.51, .52, .42), SHORT: (.667, .62, .3), SPA: (1.5, .55, .35),
       JAR: (.667, .5, .55), DROP: (.8, .45, .55), JADE: (1.5, .55, .5), LAUGH: (.667, .47, .3), GREEN: (.667, .5, .42), BLOSSOM: (.667, .58, .33), CITRUS: (1.5, .5, .45), TORN: (.667, .5, .5), BRUSHES: (1.5, .65, .5)}


def img(pid, w=1600, more=''):
    return f'https://images.unsplash.com/photo-{pid}?{more}w={w}&q=80&auto=format&fit=crop'


def crop(pid, shape, w=1200, zoom=1, high=.42, side=.5, more=''):
    """The photo cut to `shape` (width / height), the face `side` across and `high` down."""
    ratio, x, y = SEE[pid]
    cw, ch = (1, ratio / shape) if ratio < shape else (shape / ratio, 1)
    cw, ch = cw / zoom, ch / zoom
    left, top = min(max(x - cw * side, 0), 1 - cw), min(max(y - ch * high, 0), 1 - ch)
    return img(pid, w, f'rect={left:.3f},{top:.3f},{cw:.3f},{ch:.3f}&{more}')


P = lambda handle, value=None: f'{A}products/{cat.picture(handle, value)}.webp'
SKIN = {'Toner', 'Serum', 'Cleanser', 'Moisturizer', 'Sunscreen', 'Mask'}
TEXTURE = {'Toner': 'milk', 'Serum': 'gold', 'Cleanser': 'gel', 'Moisturizer': 'cream', 'Sunscreen': 'clay', 'Mask': 'clay', 'Lip': 'berry', 'Body': 'milk'}

LOOKS = [  # title, photo or film, product, also in the footer, excerpt, what the photo shows
    ('Milk Toner in the morning', SOFT, 'milk-toner', True, 'One layer after cleansing is enough.', 'A woman with a bun in front of a pink wall'),
    ('Soft Blush in Dusty Rose', CURLY, 'soft-blush', True, 'A light layer on the cheeks.', 'A woman with curly hair on a pink background'),
    ('Dew Serum up close', 'dew-serum', 'dew-serum', False, 'Vitamin C in an amber bottle.', 'An amber serum bottle on an orange background'),
    ('Skin Tint for every day', DENIM, 'skin-tint', True, 'Even skin that still looks like skin.', 'A woman in a denim jacket in front of a pink wall'),
    ('Velvet Lipstick in Cassis', 'velvet-lipstick', 'velvet-lipstick', False, 'Our deepest shade.', 'A dark red lipstick on a pink background'),
    ('Velvet Lipstick in Cherry', REDHAIR, 'velvet-lipstick', True, 'A classic red with a soft, matte finish.', 'A woman with red hair and red lipstick'),
    ('Cloud Cream up close', 'cloud-cream', 'cloud-cream', False, 'A light cream with 24-hour moisture.', 'A jar of face cream on a beige background'),
    ('Lift Mascara after a long day', GREEN, 'lift-mascara', True, 'Still in place in the evening.', 'A woman with green eyes and dark lashes'),
    ('Lip Butter on the go', LAUGH, 'lip-butter', True, 'Soft lips with a hint of color.', 'A laughing woman in a red sweater'),
]
RESULTS = [  # name, photo, concern, time, product, quote
    ('Elena', SOFT, 'Dryness', '4 weeks', 'cloud-cream', 'My skin no longer feels tight after washing. The cream is light and I only need a small amount.'),
    ('Maya', SHORT, 'Dullness', '6 weeks', 'dew-serum', 'My skin looks fresher in the morning. The serum absorbs quickly and works well under sunscreen.'),
    ('Hannah', GREEN, 'Redness', '8 weeks', 'green-tea-serum', 'The redness on my cheeks has become much lighter. This is the first serum that does not sting.'),
    ('Claire', BLOSSOM, 'Fine lines', '3 months', 'night-retinol', 'I started slowly, every other evening. The lines around my eyes look softer and my skin is smoother.'),
    ('Nadia', CURLY, 'Dullness', '4 weeks', 'milk-toner', 'I use the toner every morning. My complexion looks even and my makeup lasts longer.'),
    ('Julia', BOB, 'Dryness', '2 weeks', 'cleansing-oil', 'It removes all of my makeup and my skin stays soft. I do not need a second cleanser.'),
    ('Rosa', DENIM, 'Redness', '6 weeks', 'mineral-sun-veil', 'A sunscreen that I can wear every day. It calms my skin and leaves no white film.'),
    ('Amelie', LAUGH, 'Fine lines', '8 weeks', 'eye-cream', 'The cream feels cool and light. The area around my eyes looks rested, even after short nights.'),
]
POSTS = [
    ('A simple routine for dry skin', SPA, 'Routines', 'Four steps that take less than five minutes.', [('p', 'Dry skin needs gentle cleansing and more than one layer of moisture. This routine takes less than five minutes.'), ('h2', 'Morning'), ('ul', ['Rinse with lukewarm water only.', 'Press a milky toner into damp skin.', 'Apply a light cream and finish with sunscreen.']), ('h2', 'Evening'), ('ul', ['Remove makeup and sunscreen with a cleansing oil.', 'Repeat the toner.', 'Apply a generous layer of cream.'])]),
    ('How to find your foundation shade', CURLY, 'Makeup', 'Three quick checks in daylight.', [('p', 'The right shade disappears on the skin. Test it on the jaw and not on the hand, and always look at it in daylight.'), ('h2', 'Three quick checks'), ('ul', ['Compare the shade with your neck.', 'Wait ten minutes, because many formulas become slightly darker.', 'Choose the lighter shade if you are between two.'])]),
    ('What vitamin C does for your skin', DROP, 'Ingredients', 'Why it belongs in the morning and how to store it.', [('p', 'Vitamin C protects the skin from daily stress and makes it look more even. It works best in the morning, under sunscreen.'), ('p', 'Keep the bottle closed and away from the sun. If the serum turns dark brown, it is time for a new one.')]),
    ('How to clean your makeup brushes', BRUSHES, 'Makeup', 'Clean brushes last longer and are better for the skin.', [('ul', ['Wash the brushes once a week.', 'Use lukewarm water and mild soap.', 'Keep the water away from the handle.', 'Dry the brushes flat on a towel.'])]),
    ('Sunscreen questions, answered', CITRUS, 'Ingredients', 'How much, how often and in which order.', [('h2', 'How much do I need?'), ('p', 'Two finger lengths for the face and neck.'), ('h2', 'How often should I renew it?'), ('p', 'Every two hours when you are outside, and after swimming.'), ('h2', 'Before or after moisturizer?'), ('p', 'After. Sunscreen is always the last step of your skincare.')]),
]
STORES = [('Brooklyn', '214 Atlantic Avenue, Brooklyn, NY 11201', 'Monday to Saturday, 10 a.m. to 7 p.m.', '(718) 555-0126', 40.6899, -73.9936), ('Chicago', '1540 North Damen Avenue, Chicago, IL 60622', 'Monday to Saturday, 10 a.m. to 7 p.m.', '(312) 555-0181', 41.9104, -87.6777), ('Austin', '1200 South Congress Avenue, Austin, TX 78704', 'Every day, 11 a.m. to 7 p.m.', '(512) 555-0153', 30.2511, -97.7494)]

HEAD = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value', 'Option2 Name', 'Option2 Value', 'Variant SKU', 'Variant Inventory Tracker', 'Variant Inventory Qty', 'Variant Inventory Policy', 'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Image Src', 'Image Position', 'Variant Image', 'Status']


def tags_of(p):
    k, t = p['kind'], p['tags'].split()
    out = [{'Lip': 'makeup', 'Face': 'makeup', 'Eyes': 'makeup', 'Body': 'body-care', 'Tools': 'tools', 'Sets': 'sets'}.get(k, 'skincare')] + ([k.lower() + 's' if k in ('Serum', 'Cleanser', 'Toner', 'Moisturizer') else k.lower().replace(' ', '-')] if k != 'Sets' else [])
    if p['price'] < 30 and k != 'Sets':
        out.append('under-30')
    if p['handle'] in ('milk-toner', 'velvet-lipstick', 'soft-gel-cleanser', 'cloud-cream', 'lip-gloss-oil', 'soft-blush', 'dew-serum', 'lip-butter', 'mineral-sun-veil'):
        out.append('build-a-set')
    if p['handle'] in ('velvet-lipstick', 'lip-gloss-oil', 'soft-blush', 'lift-mascara', 'lip-trio', 'setting-powder', 'brow-pencil'):
        out.append('evening')
    return out + t + [f'subtitle:{p["line"]}', f'step:{p["step"]}'] + ([f'skin:{p["skin"]}'] if p['skin'] else [])


def products(path):
    rows = []
    for n, p in enumerate(cat.PRODUCTS):
        h, (oname, values) = p['handle'], p['option'] or ('Title', {'Default Title': 0})
        color = oname == 'Color'
        pics = [P(h, v) for v in values] if color else [P(h)]
        kind = p['draw'](next(iter(values)) if p['option'] else None)['kind']
        extra = [f'{A}products/{h}-{"open" if kind == "jar" else "side"}.webp'] if kind != 'group' else []
        if p['kind'] in TEXTURE:
            extra.append(f'{A}textures/{TEXTURE[p["kind"]]}.webp')
        photos = pics[:1] + extra + pics[1:]
        body = f'<p>{p["text"]}</p><h3>How to use</h3><p>{p["how"]}</p><h3>Ingredients</h3><p>{p["inside"]}.</p>'
        mine = []
        for i, (v, more) in enumerate(values.items()):
            stock = {('dew-serum', 1): '5', ('soft-blush', 2): '0', ('lip-butter', 1): '4'}.get((h, i), str(30 + (n * 11 + i * 7) % 60))
            price = p['price'] + (more if oname == 'Size' else 0)
            first = i == 0
            mine.append([h, p['title'] if first else '', body if first else '', 'Cassis' if first else '', p['kind'] if first else '', ', '.join(tags_of(p)) if first else '', 'TRUE' if first else '', oname if first else '', v, '', '', f'CS-{n + 101}-{i + 1}', 'shopify', stock, 'deny', f'{price}.00', f'{p["before"]}.00' if p['before'] else '', 'TRUE', photos[0] if first else '', '1' if first else '', pics[i] if color else pics[0], 'active' if first else ''])
        views = [[h] + [''] * (len(HEAD) - 1) for _ in extra]
        for k, r in enumerate(views):
            r[18], r[19] = extra[k], str(k + 2)
        rows += mine[:1] + views + mine[1:]
    with open(path, 'w', newline='') as f:
        csv.writer(f).writerows([HEAD] + rows)
    print(path, len(cat.PRODUCTS), 'products,', len(rows), 'rows')


def main():
    e = tdc.Export('cassis')
    iris = e.user('Iris Laurent', 'Founder of Cassis.', 'Brooklyn, New York', image=crop(BLOSSOM, 1, 400))
    e.tag('Looks', 'Our products on our customers. Open a photo to see the product.')
    for t, d in (('Routines', 'Simple routines for every skin type.'), ('Makeup', 'Tips for color, brushes and shades.'), ('Ingredients', 'What is inside and what it does.')):
        e.tag(t, d)
    fields, alts = {}, {}
    for i, (title, pid, handle, gallery, ex, alt) in enumerate(LOOKS):
        film = pid in cat.FILMS
        post = e.post(title, [('p', ex)], tags=['Looks'] + (['#gallery'] if gallery else []), authors=[iris], excerpt=ex, image=f'{A}films/{pid}.webp' if film else crop(pid, 330 / 587, 1100, 1.05), days_ago=30 + i)
        fields[post] = {'worn_product': handle, **({'worn_video': f'{A}films/{pid}.mp4'} if film else {})}
        alts[post] = alt
    for i, (name, pid, concern, time, handle, words) in enumerate(RESULTS):
        post = e.post(name, [('p', words)], tags=['#result'], authors=[iris], excerpt=words, image=crop(pid, 348 / 250, 900, 1.5), days_ago=60 + i, slug=f'result-{name.lower()}')
        # placeholder for a real photo from before: the same one, duller
        fields[post] = {'result_concern': concern, 'result_time': time, 'result_product': handle, 'result_before': crop(pid, 348 / 250, 900, 1.5, more='sat=-38&bri=-7&con=-9&')}
    for i, (title, pid, tag, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=[tag], authors=[iris], excerpt=ex, image=crop(pid, 1.4, 1600), days_ago=3 + i * 6)

    def page(title, slug, ex=None, blocks=(), tags=(), image=None, ago=40, **more):
        pid = e.post(title, list(blocks) or [('p', ex or title)], tags=tags, authors=[iris], kind='page', slug=slug, excerpt=ex, image=image, days_ago=ago)
        if more:
            fields[pid] = more
        return pid
    c = '/shop/collections/'
    page('Color for the cheeks', 'highlight-cheeks', 'A silky blush that is easy to build up. One layer looks fresh, two are right for the evening.', tags=['#highlight'], image=crop(SOFT, .75, 1200, 1.05), ago=20, highlight_title='Soft Blush', highlight_product='soft-blush', highlight_link='/shop/products/soft-blush/', highlight_label='Shop blush')
    page('Moisture all day', 'highlight-moisture', 'A whipped cream that absorbs quickly and keeps the skin supple for 24 hours.', tags=['#highlight'], image=f'{A}scenes/cream.webp', ago=21, highlight_title='Cloud Cream', highlight_product='cloud-cream', highlight_link=c + 'moisturizers/', highlight_label='Shop moisturizers')
    page('A gentle cleanse', 'highlight-cleanse', 'A soft gel that removes sunscreen and makeup without drying the skin.', tags=['#highlight'], image=crop(GREEN, .75, 1200, 1.1), ago=22, highlight_title='Soft Gel Cleanser', highlight_product='soft-gel-cleanser', highlight_link=c + 'cleansers/', highlight_label='Shop cleansers')
    page('Three products for a fresh, natural look', 'the-set', 'Choose your shades and add everything at once.', tags=['#the-set'], image=f'{A}scenes/set.webp', set_items=['mineral-sun-veil | 44% 24%', 'lip-butter | 79% 24%', 'velvet-lipstick | 90% 62%'])
    page('In the press', 'press', tags=['#press'], press_rows=['A serum that feels light, absorbs quickly and leaves the skin looking fresh. | Morning Edit', 'The best everyday blush of the season. Soft color, a large mirror and four flattering shades. | Vanity Room', 'A short routine that works. The toner alone is worth the visit. | Atelier', 'Good formulas in packaging that you want to keep on the shelf. | The Bathroom Shelf'])
    page('Which routine suits you best?', 'find-your-routine', 'Tell us about your skin and we will put together a routine for you.', tags=['#finder'], image=crop(CURLY, .72, 900, 1.15), finder_photo=f'{A}scenes/peach.webp', finder_photo_2=f'{A}scenes/pinks.webp')
    page('Results for your skin concern', 'results', 'What our customers say after a few weeks.', tags=['#results'], concern_rows=[f'Dryness | {A}textures/cream.webp', f'Dullness | {A}textures/gold.webp', f'Redness | {A}textures/rose.webp', f'Fine lines | {A}textures/clay.webp'], results_note='Sample photos and quotes. Replace them with those of your own customers.')
    page('Good ingredients, clearly explained', 'ingredients', 'What is inside our products and what it does.', [('h2', 'What we leave out'), ('p', 'Our products contain no perfume, no mineral oil and no microplastics. They are vegan and are not tested on animals.')], tags=['#ingredients'], ingredient_rows=[
        f'Vitamin C | Protects the skin and makes it look even. | {A}textures/gold.webp', f'Niacinamide | Calms the skin and reduces shine. | {A}textures/gel.webp', f'Ceramides | Strengthen the skin barrier and keep moisture in. | {A}textures/cream.webp', f'Green tea | Soothes stressed and reddened skin. | {A}textures/green.webp', f'Rosehip oil | Softens the skin and the lips. | {A}textures/rose.webp',
        f'Hyaluronic acid | Binds water and smooths fine lines. | {A}textures/milk.webp', f'Pink clay | Clears the pores without drying the skin. | {A}textures/clay.webp', f'Mineral pigments | Give our makeup its long-lasting color. | {A}textures/berry.webp'])
    for i, (title, slug, ex, pic, items) in enumerate([
        ('Remove your makeup', 'step-cleanse', 'Dissolve makeup and sunscreen, then rinse with lukewarm water.', crop(GREEN, 1.1, 1400), ['cleansing-oil', 'soft-gel-cleanser']),
        ('Prepare your skin', 'step-tone', 'Press a milky toner into damp skin with your hands.', crop(SOFT, 1.1, 1400), ['milk-toner', 'rose-clay-mask']),
        ('Apply a serum', 'step-serum', 'Choose the serum for your concern and use two or three drops.', crop(DROP, 1.1, 1400), ['dew-serum', 'green-tea-serum']),
        ('Finish with a cream', 'step-cream', 'Lock in the moisture. In the morning, add sunscreen.', crop(BOB, 1.1, 1400), ['cloud-cream', 'night-retinol', 'eye-cream', 'mineral-sun-veil'])]):
        page(title, slug, ex, tags=['#step'], image=pic, ago=25 + i, step_items=items)
    page('Simple formulas, visible care', 'in-numbers', 'Sample figures. Replace them with the results of your own survey.', tags=['#figures'], figure_rows=[f'94% | Of our testers had softer skin after four weeks. | {A}textures/rose.webp', f'90% | Would use the products every day. | {A}textures/cream.webp', f'98% | Would recommend them to a friend. | {A}textures/berry.webp'])
    page('Frequently asked questions', 'faq', 'Answers about delivery, returns and our products.', [('p', 'Write to us and we will answer within one business day.')], tags=['#faq'], faq_rows=[
        'How long does delivery take? | Orders placed before 2 p.m. are sent the same day. Delivery takes two to four business days and is free for orders over $50.', 'Can I return a product? | Yes. You can return products within 30 days, even if you have tried them. A return label is included in every box.', 'Which products suit my skin? | Our routine finder asks four short questions and suggests a product for each step. You can also write to us.', 'Are your products vegan? | Yes. All of our products are vegan and are not tested on animals.',
        'How do I find my shade? | Compare the shade with your neck in daylight. If you order the wrong shade, we will exchange it for free.', 'How long can I use a product? | Most products keep for 12 months after opening. The exact time is printed on the package.', 'Do you ship to other countries? | We currently ship within the United States and to Canada.', 'How can I pay? | You can see all available payment methods at checkout.'])
    page('Our story', 'about-us', 'Beauty products that are easy to understand and a pleasure to use.', [('p', 'Cassis was founded in Brooklyn in 2016 by Iris Laurent, a pharmacist who wanted skincare with short ingredient lists and honest descriptions.'), ('p', 'Today we develop skincare and makeup with a small laboratory in New Jersey. Every formula is tested by volunteers of different ages and skin types before we sell it.'), ('h2', 'What matters to us'), ('ul', ['Short, clear ingredient lists', 'Vegan formulas without perfume', 'Packaging that can be recycled', 'Personal advice, in our stores and by email'])],
         tags=['#founder'], founder_quote='Good skincare should be simple, honest and a pleasure to use.', founder_name='Iris Laurent', founder_role='Founder of Cassis', founder_photo=f'{A}scenes/velvet.webp')
    page('Packaging and the environment', 'packaging', 'Glass, aluminum and cardboard that can be recycled. We take back empty containers in our stores.', [('p', 'We use glass and aluminum wherever possible. Boxes are made of recycled cardboard, and we ship without plastic.'), ('h2', 'Bring back your empties'), ('p', 'Return five empty containers to one of our stores and receive a free Lip Butter.')], tags=['#story'], image=f'{A}scenes/body.webp', ago=30)
    page('Visit our stores', 'stores', 'Try our products in person and get advice about your skin.', [('p', 'All stores offer free skin consultations and shade matching. You do not need an appointment.')], tags=['#story', '#stores'], image=img(SHOP, 1400), ago=31, shop_rows=[' | '.join(s[:4]) for s in STORES])
    page('Journal', 'journal', 'Routines, tips and answers to common questions.', tags=['#story'], image=crop(ARTIST, 1.65, 1400), ago=32)
    page('Contact', 'contact', 'We are happy to help.', [('p', 'Do you have a question about a product, a shade or an order? We reply within one business day.'), ('h2', 'Customer care'), ('p', 'Monday to Friday, 9 a.m. to 6 p.m. Eastern Time')])
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, your address and the details of your orders.'), ('Terms of service', 'terms', 'Orders', 'Your order is confirmed as soon as you receive our confirmation by email.')]:
        page(title, slug, None, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)])

    e.setting('title', 'Cassis')
    e.setting('description', 'Skincare and makeup with short ingredient lists, made in small batches in New Jersey.')
    e.setting('navigation', [{'label': 'Shop', 'url': '/shop/'}, {'label': 'Skincare', 'url': c + 'skincare/'}, {'label': 'Makeup', 'url': c + 'makeup/'}, {'label': 'Lookbook', 'url': '/tag/looks/'}, {'label': 'Contact', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of service', '/terms/')])

    def coll(handle, title, text, image='', parent='', tag=None):
        return {'handle': handle, 'title': title, 'description': text, 'image': image, 'sort': 'manual', 'match_all': True, 'parent': parent, 'rules': [{'field': 'tag', 'op': 'equals', 'value': tag or handle}]}
    s = lambda n: f'{A}scenes/{n}.webp'
    link = lambda label, handle: {'label': label, 'url': f'{c}{handle}/', 'image': '', 'desc': ''}
    links = lambda i, title, ls, span=1, style='list': {'id': i, 'kind': 'links', 'title': title, 'list_style': style, 'span': span, 'links': ls}
    picture = {'skincare': s('peach'), 'makeup': crop(ARTIST, 1, 900, 1.2), 'lips': s('pinks'), 'body-care': s('body'), 'tools': crop(BRUSHES, 1, 900, 1.2)}
    tile = lambda label, desc, url, image='': {'label': label, 'url': url, 'image': image, 'desc': desc}
    shot = lambda h: {'label': cat.BY[h]['title'], 'url': f'/shop/products/{h}/', 'image': P(h), 'desc': cat.BY[h]['kind']}
    slide = lambda i, image, alt, tag, head, button, url, item, **m: {'id': i, 'image': image, 'alt': alt, 'eyebrow': tag, 'heading': head, 'button': button, 'url': url, 'button2': cat.BY[item]['title'], 'url2': f'/shop/products/{item}/', 'picture2': P(item), **m}
    e.vuuut = {
        'title': 'Beauty store',
        'description': 'A beauty store with 25 products, a slider, a mega menu, a routine finder, a set builder, results by skin concern, a step-by-step routine, a lookbook, stores with a map and two discount codes.',
        'tools': [], 'theme_settings': {},
        'collections': [
            coll('care', 'Everything your skin needs', 'Skincare, makeup and body care that work together.', tag='skincare'),
            coll('skincare', 'Skincare', 'Cleansers, toners, serums and creams.', s('peach'), 'care'), coll('makeup', 'Makeup', 'Soft color for the face, eyes and lips.', crop(ARTIST, 1.16, 1100, 1.2), 'care'), coll('lips', 'Lips', 'Lipstick, gloss and balm.', s('pinks'), 'care', 'lip'), coll('body-care', 'Body care', 'Oils and creams from head to toe.', s('body'), 'care'), coll('sets', 'Sets', 'Ready-made sets at a lower price.', s('routine'), 'care'), coll('tools', 'Tools', 'Brushes and massage stones.', crop(BRUSHES, 1.16, 1100, 1.2), 'care'),
            coll('shelves', 'Our selection', 'Offers, small prices and sets.', tag='sale'), coll('on-sale', 'On sale', 'Selected products at a lower price.', s('blush'), 'shelves', 'sale'), coll('under-30', 'Under $30', 'Favorites at a small price.', s('mascara'), 'shelves'), coll('evening-basics', 'For the evening', 'Color for lips, eyes and cheeks.', s('retinol'), 'shelves', 'evening'),
            coll('evening-makeup', 'Evening makeup', 'New color', s('party'), tag='evening'), coll('build-a-set', 'Build a set', 'Combine products and save.', s('routine')),
            coll('new-in', 'New in', 'Our latest products.', s('blush'), tag='new'), coll('best-sellers', 'Bestsellers', 'The favorites of our customers.', s('routine'), tag='best-seller'),
            coll('cleansers', 'Cleansers', 'Gentle cleansers for every skin type.'), coll('serums', 'Serums', 'Concentrated care for your concern.'), coll('moisturizers', 'Moisturizers', 'Creams for day and night.'), coll('sunscreen', 'Sunscreen', 'Daily protection for the face.'), coll('face', 'Face', 'Foundation, blush and powder.'), coll('eyes', 'Eyes', 'Mascara and brow products.')],
        'sliders': [{'name': 'Cassis hero', 'data': {
            'kind': 'carousel', 'layout': {'width': 'full', 'height': 'fixed', 'height_px': 579, 'height_px_m': 520, 'radius': 20, 'per_view': 1, 'per_view_t': 1, 'per_view_m': 1, 'gap': 10, 'peek': 202, 'center': True},
            'motion': {'effect': 'slide', 'speed': 700, 'autoplay': True, 'delay': 6500, 'pause_hover': False, 'loop': True},
            'nav': {'arrows': 'none', 'dots': 'dots', 'progress': False, 'pause': False, 'keyboard': True, 'drag': True},
            'style': {'tone': 'light', 'accent': '#8b1e45', 'font': 'inherit', 'size': 'xl', 'overlay': 24, 'overlay_color': '#1f0d15', 'overlay_kind': 'left', 'position': 'center-left', 'align': 'left', 'content_width': 560, 'card': 'overlay'},
            'slides': [
                slide('h3', s('hero'), 'Four skincare products on a rose background', 'Sets', 'Your daily routine |in one box', 'Shop sets', c + 'sets/', 'daily-routine-set', focus='right'),
                slide('h2', crop(PINKHAIR, 2.14, 2400, high=.4), 'A woman with long wavy hair in front of a pink wall', 'New in', 'Soft color |for every day', 'Shop makeup', c + 'makeup/', 'lip-butter'),
                slide('h4', crop(BOB, 2.14, 2400, high=.42), 'A woman touching her cheek', 'Routine finder', 'Four questions |for better skin', 'Find your routine', '/find-your-routine/', 'cloud-cream'),
            ]}}],
        'mega_menus': [{'name': 'Cassis menu', 'primary': True, 'data': {
            'settings': {'look': 'classic', 'width': 'full', 'max_width': 1440, 'radius': 0, 'shadow': 'soft', 'top_hover': 'none', 'animation': 'fade', 'breakpoint': 1180, 'gap': 40},
            'items': [
                {'id': 'shop', 'label': 'Shop', 'url': '/shop/', 'kind': 'mega', 'panel': {'columns': 6, 'blocks': [
                    links('big', '', [link('New in', 'new-in'), link('Bestsellers', 'best-sellers'), link('On sale', 'on-sale'), link('Sets', 'sets')]),
                    links('skin', 'Skincare', [link('Cleansers', 'cleansers'), link('Serums', 'serums'), link('Moisturizers', 'moisturizers'), link('Sunscreen', 'sunscreen'), link('All skincare', 'skincare')]),
                    links('make', 'Makeup', [link('Face', 'face'), link('Eyes', 'eyes'), link('Lips', 'lips'), link('Tools', 'tools'), link('All makeup', 'makeup')]),
                    links('pop', 'Popular this week', [shot('dew-serum'), shot('skin-tint'), shot('milk-toner')], span=3, style='photos')]}},
                {'id': 'care', 'label': 'Collections', 'url': '/shop/collections/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('tiles', '', [tile(t, d, f'{c}{h}/', picture[h]) for t, d, h in (('Skincare', 'Cleanse, treat, protect', 'skincare'), ('Makeup', 'Face, eyes and lips', 'makeup'), ('Lips', 'Lipstick, gloss and balm', 'lips'), ('Body care', 'Hands and body', 'body-care'), ('Tools', 'Brushes and gua sha', 'tools'))], span=5, style='photos')]}},
                {'id': 'finder', 'label': 'Find your routine', 'url': '/find-your-routine/', 'kind': 'link'},
                {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('us', '', [tile('Our story', '', '/about-us/'), tile('Ingredients', '', '/ingredients/'), tile('Packaging', '', '/packaging/'), tile('Questions', '', '/faq/')]),
                    links('see', '', [tile('Lookbook', 'Our products on our customers', '/tag/looks/', crop(SOFT, 1.25, 900)), tile('Journal', 'Routines, tips and ingredients', '/journal/', crop(CITRUS, 1.25, 900)), tile('Stores', 'Brooklyn, Chicago and Austin', '/stores/', img(SHOP, 900))], span=4, style='photos')]}},
                {'id': 'contact', 'label': 'Contact', 'url': '/contact/', 'kind': 'link'}]}}],
        'maps': [{'name': 'Stores', 'slug': 'stores', 'height': 460, 'zoom': 0, 'pin': 'rose', 'places': [{'title': n, 'latitude': la, 'longitude': lo, 'address': a, 'phone': ph, 'url': '/stores/'} for n, a, t, ph, la, lo in STORES]}],
        'menus': [
            {'name': 'Footer: shop', 'slug': 'footer-shop', 'items': [{'label': 'All products', 'url': '/shop/'}, {'label': 'Skincare', 'url': c + 'skincare/'}, {'label': 'Makeup', 'url': c + 'makeup/'}, {'label': 'Sets', 'url': c + 'sets/'}, {'label': 'On sale', 'url': c + 'on-sale/'}]},
            {'name': 'Footer: customer care', 'slug': 'footer-care', 'items': [{'label': 'Your orders', 'url': '/shop/dashboard/'}, {'label': 'Questions and answers', 'url': '/faq/'}, {'label': 'Find your routine', 'url': '/find-your-routine/'}, {'label': 'Stores', 'url': '/stores/'}, {'label': 'Contact', 'url': '/contact/'}]}],
        'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'Subject', False, ['A product or shade', 'My order', 'Returns', 'Something else']), ('textarea', 'Message', True, []))]}],
        'discounts': [{'code': 'SET10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 8000}, {'code': 'SET15', 'kind': 'percent', 'value': 15, 'min_subtotal_cents': 14000}],
        'popups': [{'name': 'Newsletter', 'kind': 'slide_in', 'heading': 'Join our newsletter', 'body': 'News about products, routines and offers, about twice a month.', 'button_label': 'Subscribe', 'success_message': 'Thank you. Please check your inbox to confirm your address.', 'email': True, 'after_seconds': 25, 'every_days': 30}],
    }
    e.write()
    demo = os.path.join(tdc.ROOT, 'cassis', 'demo')
    products(os.path.join(demo, 'cassis-products.csv'))
    path = os.path.join(demo, 'cassis-demo.json')
    data = json.load(open(path))
    db = data['db'][0]['data']
    for p in db['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    for pid, alt in alts.items():
        db['posts_meta'].append({'id': tdc.oid('cassis', 'alt', pid), 'post_id': pid, 'feature_image_alt': alt})
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)

    def field(key, label, kind='text', example='', help=''):
        return {'key': key, 'label': label, 'type': kind, 'placeholder': example, **({'help': help} if help else {})}

    def group(name, text, tag, fs, where='page'):
        return {'name': name, 'description': text, 'location': where, 'tag': tag, 'themes': ['cassis'], 'fields': fs}
    line = 'One per line, the parts separated by |.'
    groups = [
        group('Look (Cassis)', 'The product in the photo. For posts tagged Looks.', 'looks', [field('worn_product', 'Product', example='soft-blush', help='The last part of the product address, as in /shop/products/soft-blush/.'), field('worn_video', 'Short film', example='https://…/look.mp4', help='Optional. Plays without sound over the photo.')], 'post'),
        group('Result', 'A customer and a skin concern. For posts tagged #result; the title is the name and the excerpt the quote.', 'hash-result', [field('result_concern', 'Skin concern', example='Dryness'), field('result_time', 'After', example='4 weeks'), field('result_product', 'Product', example='cloud-cream'), field('result_before', 'Photo from before', 'image', help='The feature image is the photo from after.')], 'post'),
        group('Highlight', 'Three large photos on the homepage. For pages tagged #highlight.', 'hash-highlight', [field('highlight_title', 'Heading', example='Cloud Cream'), field('highlight_product', 'Product on the photo', example='cloud-cream'), field('highlight_link', 'Button address', example='/shop/collections/moisturizers/'), field('highlight_label', 'Button', example='Shop moisturizers')]),
        group('Set in a photo', 'For the page /the-set/, tagged #the-set. The feature image is the photo.', 'hash-the-set', [field('set_items', 'Products', 'list', 'velvet-lipstick | 70% 66%', 'Product, then its point on the photo from the left and from the top.')]),
        group('Press', 'For the page /press/, tagged #press.', 'hash-press', [field('press_rows', 'Quotes', 'list', 'The best everyday blush of the season. | Vanity Room', line)]),
        group('Routine finder', 'Two more photos for the homepage. For the page /find-your-routine/, tagged #finder.', 'hash-finder', [field('finder_photo', 'Second photo', 'image'), field('finder_photo_2', 'Third photo', 'image')]),
        group('Results section', 'For the page /results/, tagged #results.', 'hash-results', [field('concern_rows', 'Skin concerns', 'list', 'Dryness | https://…/picture.jpg', line), field('results_note', 'Small print', example='Results may vary.')]),
        group('Ingredients', 'For the page /ingredients/, tagged #ingredients.', 'hash-ingredients', [field('ingredient_rows', 'Ingredients', 'list', 'Vitamin C | Makes the skin look even. | https://…/picture.png', line)]),
        group('Step', 'One step of the routine on the homepage. For pages tagged #step.', 'hash-step', [field('step_items', 'Products', 'list', 'milk-toner', 'Up to four products, one per line.')]),
        group('Figures', 'Three figures on the homepage. For the page /in-numbers/, tagged #figures.', 'hash-figures', [field('figure_rows', 'Figures', 'list', '94% | Had softer skin after four weeks. | https://…/picture.jpg', line)]),
        group('Questions (Cassis)', 'For the page /faq/, tagged #faq.', 'hash-faq', [field('faq_rows', 'Questions', 'list', 'Are your products vegan? | Yes, all of them.', line)]),
        group('Founder', 'The quote on the homepage. For the page /about-us/, tagged #founder.', 'hash-founder', [field('founder_quote', 'Quote'), field('founder_name', 'Name'), field('founder_role', 'Role'), field('founder_photo', 'Photo behind the quote', 'image')]),
        group('Stores (Cassis)', 'For the page /stores/, tagged #stores.', 'hash-stores', [field('shop_rows', 'Stores', 'list', 'Brooklyn | 214 Atlantic Avenue | 10 a.m. to 7 p.m. | (718) 555-0126', line)]),
    ]
    json.dump({'groups': groups}, open(os.path.join(demo, 'custom-fields.json'), 'w'), ensure_ascii=False, indent=2)


if __name__ == '__main__':
    main()
