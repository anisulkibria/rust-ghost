#!/usr/bin/env python3
"""Build content/themes/halogen/demo/ (the export, the products and the fields).

    python3 tools/demos/halogen-demo.py

Halogen, a made-up eyewear store: fourteen frames in forty-three colors and
five accessories (halogen_catalogue.py), collections for men, women, styles
and occasions, a slider, a mega menu, looks and films with the frame in the
picture, four service pages, materials, a comparison, numbers, offers,
questions, stores with a map, contact and journal pages, reviews, a contact form, discount codes and a newsletter popup.
The product pictures are our own, drawn by halogen-studio/. Photographs of
people are Unsplash; replace them, and all figures, with your own.
"""
import csv, importlib.util, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import halogen_catalogue as cat

spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
PICS = '/assets/images/frames/'


def img(pid, w=1600, more=''):
    return f'https://images.unsplash.com/photo-{pid}?{more}w={w}&q=80&auto=format&fit=crop'


REDCOAT, YELLOW, PINK, CURLS = '1483985988355-763728e1935b', '1469334031218-e382a71b716b', '1503342217505-b0a15ec3261c', '1517365830460-955ce3ccd263'
VEST, BLUEWALL, PEACE, FIELD = '1504593811423-6dd665756598', '1517841905240-472988babdf9', '1542596594-649edbc13630', '1581044777550-4cfa60707c03'
MONO, SUNSET, PLAIN = '1504257432389-52343af06ae3', '1534308143481-c55f00be8bd7', '1557862921-37829c790f19'
MAGENTA, JACKET, BEIGE, STRIPE = '1506634572416-48cdfe530110', '1487222477894-8943e31ef7b2', '1524255684952-d7185b509571', '1566492031773-4f4e44671857'
SHIRT, SEASIDE, LEATHER, HAT = '1568602471122-7832951cc4c5', '1485875437342-9b39470b3d95', '1520975954732-35dd22299614', '1501196354995-cbb51c65aaea'
NEON, BRAIDS, NIGHT, STUDIO = '1504933350103-e840ede978d4', '1512361436605-a484bdb34b5f', '1547624643-3bf761b09502', '1633332755192-727a05c4013d'
WINDY, SAND, DUNE = '1609902726285-00668009f004', '1577803645773-f96470509666', '1473496169904-658ba7c44d8a'
HIKE, MEADOW, CYCLE, DRIVE, SHOPPING, STILL = '1551632811-561732d1e306', '1501555088652-021faa106b9b', '1517649763962-0c623066013b', '1473042904451-00171c69419d', '1512436991641-6745cdb1723f', '1508296695146-257a814070b4'
CASE, POOL = '1509695507497-903c140c43b0', '1502767089025-6572583495f9'
FILMS = '/assets/images/films/'

# photo: width / height, and where the glasses are
SEE = {REDCOAT: (1.5, .57, .33), YELLOW: (1.5, .55, .29), PINK: (1.5, .507, .2), CURLS: (1, .458, .3), VEST: (1.5, .495, .35), BLUEWALL: (.667, .457, .36), PEACE: (.667, .61, .38), SUNSET: (1.774, .54, .335), PLAIN: (1.5, .52, .21),
       MAGENTA: (.662, .48, .28), JACKET: (.852, .435, .23), BEIGE: (.667, .55, .3), STRIPE: (.667, .66, .41), SHIRT: (1.498, .645, .36), SEASIDE: (1.504, .363, .31), LEATHER: (.667, .52, .3), HAT: (1.5, .49, .45), NEON: (.563, .54, .467),
       BRAIDS: (1.5, .565, .29), STUDIO: (1, .5, .3), WINDY: (1.5, .394, .456), MONO: (.667, .47, .36), NIGHT: (.667, .53, .263), FIELD: (.667, .28, .44), POOL: (1.5, .42, .68)}
TALL, SQUARE = 345 / 545, 1


def crop(pid, shape, w=1400, zoom=1, high=.32, side=.5):
    """The photo cut to `shape` (width / height), the glasses `side` across and `high` down: (url, pin)."""
    ratio, x, y = SEE[pid]
    cw, ch = (1, ratio / shape) if ratio < shape else (shape / ratio, 1)
    cw, ch = cw / zoom, ch / zoom
    left, top = min(max(x - cw * side, 0), 1 - cw), min(max(y - ch * high, 0), 1 - ch)
    px, py = (x - left) / cw * 100, (y - top) / ch * 100
    pin = f'{min(px + (16 if shape < 1.5 else 34), 90):.0f}% {max(py - 5, 8):.0f}%'
    return img(pid, w, f'rect={left:.3f},{top:.3f},{cw:.3f},{ch:.3f}&'), pin


# title, photo (or film), product, group, excerpt, what the photo shows
LOOKS = [
    ('Orbit in the old town', CURLS, 'orbit', '', 'A round frame for a sunny day in the city.', 'A woman with curly hair in round sunglasses'),
    ('Velo from every side', 'velo', 'velo', '', 'One wide lens and a secure fit, for running and cycling.', 'White wraparound glasses on a blue background'),
    ('Quill at the studio', BEIGE, 'quill', '', 'Thin, light and comfortable for a full working day.', 'A woman in thin round glasses'),
    ('Meridian downtown', LEATHER, 'meridian', '', 'Our best-selling frame in black.', 'A man in a leather jacket and black sunglasses'),
    ('Quill in gold', BRAIDS, 'quill', '', 'A gold frame with clear lenses.', 'A woman with braids in thin gold glasses'),
    ('Transit from every side', 'transit', 'transit', '', 'A light steel aviator with adjustable nose pads.', 'Gold aviator sunglasses on a dark background'),
    ('Draft for reading', SHIRT, 'draft', '', 'A square frame with blue light lenses.', 'A smiling man with curly hair in dark glasses'),
    ('Orbit by the coast', WINDY, 'orbit', '', 'Dark round lenses for a bright, windy day.', 'A smiling woman in round sunglasses'),
    ('Solstice from every side', 'solstice', 'solstice', '', 'A cat-eye frame in tortoise acetate.', 'Tortoise cat-eye sunglasses on a yellow background'),
    ('Facet after dark', NIGHT, 'facet', '', 'A thin metal frame that looks good in every light.', 'A man in profile with thin glasses in neon light'),
    ('Draft in crystal', MAGENTA, 'draft', '#strip', 'A transparent frame that goes with every color.', 'A man in a dark red sweater and clear glasses'),
    ('Orbit in the afternoon', PEACE, 'orbit', '#strip', 'Dark round lenses for a good mood.', 'A laughing woman in round sunglasses'),
    ('Quill in gunmetal', STRIPE, 'quill', '#strip', 'Round and light, for the office and the weekend.', 'A man in a striped shirt and thin glasses'),
    ('Quill by the water', SEASIDE, 'quill', '#grid', 'A silver frame that weighs only 17 grams.', 'A woman in thin silver glasses near the water'),
    ('Transit in gold', PINK, 'transit', '#grid', 'A classic aviator with a modern look.', 'A woman in front of a pink wall in amber glasses'),
    ('Draft in black', MONO, 'draft', '#grid', 'A strong square frame for every day.', 'A man with a gray beard in dark square glasses'),
    ('Mason by the pool', POOL, 'mason', '#grid', 'A browline frame with polarized lenses.', 'Browline sunglasses at the edge of a pool'),
    ('Draft on the way home', BLUEWALL, 'draft', '#grid', 'Light glasses for the city and the train.', 'A person in a denim jacket and glasses in front of a blue wall'),
]

SERVICES = [  # title, slug, photo, excerpt, blocks
    ('Prescription lenses', 'prescription-lenses', NEON, 'Every frame can be made with single vision or progressive lenses.',
     [('p', 'Choose your favorite frame and send us your prescription. Our opticians check every order before the lenses are made.'), ('h2', 'How it works'), ('ul', ['Order your frame.', 'Send us your prescription by email or upload it with the contact form.', 'We make your lenses and ship your glasses within seven business days.'])]),
    ('Try at home', 'try-at-home', STUDIO, 'Wear your new glasses at home for 60 days and return them for free.',
     [('p', 'It is important that your glasses fit well. That is why you can try every frame for 60 days.'), ('h2', 'Returning a frame'), ('p', 'Use the return label in the box and bring the parcel to any drop-off point. You will receive your refund within five business days.')]),
    ('Repairs and warranty', 'repairs-and-warranty', PLAIN, 'A two-year warranty on every frame and free adjustments for life.',
     [('p', 'All of our frames come with a two-year warranty on material and workmanship.'), ('h2', 'What is covered'), ('ul', ['Broken hinges and screws', 'Loose lenses', 'Damage to the finish or coating'])]),
    ('Lens guide', 'lens-guide', SUNSET, 'Find the right tint and category for the way you spend your day.',
     [('p', 'The color and category of a lens determine how much light reaches your eyes.'), ('h2', 'Lens categories'), ('ul', ['Category 1: cloudy weather and low light', 'Category 2: changing light in the city', 'Category 3: bright sun, driving and the beach']), ('h2', 'Polarized or not?'), ('p', 'Polarized lenses reduce reflections from water, snow and roads. They are recommended for driving and for water sports.')]),
]

POSTS = [
    ('How to choose glasses for your face shape', FIELD, 'Guides', 'Simple rules that help you find a frame that suits you.', [('p', 'A good frame balances the shape of your face. Start by looking at your forehead, cheekbones and jaw in the mirror.'), ('h2', 'Round faces'), ('p', 'Square and rectangular frames add definition. Meridian and Harbor are good choices.'), ('h2', 'Square faces'), ('p', 'Round frames soften strong features. Try Orbit or Quill.'), ('h2', 'Oval faces'), ('p', 'Almost every shape works well. Choose a frame that is as wide as your face.')]),
    ('Polarized lenses explained', POOL, 'Guides', 'What polarized lenses do and when they are worth it.', [('p', 'Light that reflects from water, snow or a wet road is very bright and causes glare. A polarized lens contains a filter that blocks this light.'), ('p', 'The result is a clearer view with less strain on the eyes, which is especially useful while driving.')]),
    ('How our acetate frames are made', STILL, 'Stories', 'From the first drawing to the final polish.', [('p', 'Every acetate frame begins as a solid sheet of material. The front is cut, shaped and polished by hand over several days.'), ('p', 'Because the color runs through the whole material, it does not fade or wear off.')]),
    ('Which frame width do you need?', PLAIN, 'Guides', 'How to measure a pair that fits you and read the numbers on the temple.', [('p', 'A frame that is too narrow presses on the temples, and one that is too wide slides down the nose. The numbers on the inside of the temple help you compare.'), ('h2', 'The three numbers'), ('ul', ['Lens width, usually 47 to 58 mm', 'Bridge, usually 15 to 21 mm', 'Temple length, usually 135 to 150 mm']), ('h2', 'Measure the total width'), ('p', 'Place a pair that fits you well on a ruler and measure from hinge to hinge. Then compare the result with the total width on our product pages.')]),
    ('A visit to our showroom', NEON, 'Stories', 'What to expect when you come to see us in Portland.', [('p', 'Our showroom has every frame in every color, good light and enough time for each visitor. An optician measures your current glasses and suggests frames that match your size.'), ('p', 'You do not need an appointment. Prescription checks take about 20 minutes and are free when you order a pair.')]),
    ('Five tips for cleaning your glasses', CASE, 'Guides', 'Keep your lenses clear and free of scratches.', [('ul', ['Rinse the lenses with lukewarm water first.', 'Use a mild cleaning spray without alcohol.', 'Dry the lenses with a microfiber cloth.', 'Never use paper towels or your shirt.', 'Keep your glasses in a case when you are not wearing them.'])]),
]

REVIEWS = [
    ('Lesley Morgan', 'Bought Orbit', 5, 'Excellent quality', 'The frame is light and very comfortable, and the lenses are perfectly clear. I wear them every day.', WINDY),
    ('James Porter', 'Bought Meridian', 5, 'A great pair of glasses', 'Good fit, elegant finish and fast delivery. The color looks exactly like the pictures on the website.', LEATHER),
    ('Amara Lewis', 'Bought Quill', 5, 'Light and comfortable', 'I work on a screen all day and these are the most comfortable glasses that I have owned.', BRAIDS),
    ('Daniel Reyes', 'Bought Draft', 5, 'Friendly service', 'The team answered my questions quickly and my prescription lenses arrived within a week.', STRIPE),
    ('Sophie Turner', 'Bought Solstice', 4, 'Beautiful design', 'A lovely shape and good sun protection. I ordered a second pair for my sister.', REDCOAT),
]

COMPARE = [('Lenses', 'Polarized as standard', 'Additional charge', 'Not available'), ('Frame', 'Plant-based acetate or steel', 'Acetate or steel', 'Injection-molded plastic'), ('Weight', '17 to 31 g', '25 to 40 g', '20 to 35 g'),
           ('Prescription', 'Available for every frame', 'Selected frames', 'Not available'), ('Warranty', '2 years', '1 year', 'None'), ('Returns', '60 days, free', '14 to 30 days', 'Store credit')]


def lexical_html(html):
    return json.dumps({'root': {'children': [{'type': 'html', 'version': 1, 'html': html, 'visibility': {'web': {'nonMember': True, 'memberSegment': 'status:free,status:-free'}, 'email': {'memberSegment': ''}}}], 'direction': 'ltr', 'format': '', 'indent': 0, 'type': 'root', 'version': 1}})


def styles_of(f):
    """The collections a frame belongs to, as plain tags."""
    h, shape, metal, who, use = f[0], f[3], 'thin' in f[6], f[14].split(), f[15].split()
    tags = ['women'] * ('women' in who) + ['men'] * ('men' in who) + ['optical' if 'optical' in f[17].split() else 'sunglasses']
    tags += {'transit': ['classic'], 'mason': ['classic'], 'meridian': ['classic'], 'compass': ['classic'], 'harbor': ['classic'], 'quill': ['minimal'], 'facet': ['minimal', 'designer'], 'draft': ['minimal'], 'ribbon': ['minimal', 'designer'], 'orbit': ['minimal', 'classic'],
             'solstice': ['designer'], 'crest': ['designer'], 'velo': ['performance'], 'summit': ['performance']}[h]
    tags += [t for t, u in (('daily-wear', 'everyday'), ('driving', 'driving'), ('travel', 'travel'), ('outdoor', 'sport')) if u in use]
    if f[5]:
        tags.append('sale')
    if h in ('meridian', 'orbit', 'solstice'):
        tags.append('bundle')
    if h in ('meridian', 'orbit', 'velo', 'compass'):
        tags.append('compare')
    return tags


HEAD = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value', 'Option2 Name', 'Option2 Value', 'Variant SKU', 'Variant Inventory Tracker', 'Variant Inventory Qty', 'Variant Inventory Policy', 'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Image Src', 'Image Position', 'Variant Image', 'Status']


def products(path):
    rows = []
    for n, f in enumerate(cat.FRAMES):
        handle, title, line, shape, price, before, look, colors, fit, lens, bridge, temple, width, weight, who, use, face, flags, glass, material, text = f
        names = list(colors)
        pics = [f'{PICS}{handle}-{cat.slug(c)}.webp' for c in names]
        photos = [pics[0]] + [f'{PICS}{handle}-{v}.webp' for v in ('front', 'side', 'detail')] + pics[1:]
        tags = styles_of(f) + flags.split() + [f'subtitle:{line}', f'shape:{shape}', f'fit:{fit}', f'who:{who}', f'use:{use}', f'face:{face}', f'weight:{weight}', f'width:{width} mm', f'lens-width:{lens} mm', f'temple:{temple} mm', f'material:{material}', 'lens:' + glass.replace(',', ' /')]
        tags.append(f'bridge:{bridge} mm' if bridge else 'bridge:One piece')
        if handle == 'velo':
            tags.append('spin:/assets/images/spin/velo')
        body = f'<p>{text}</p><ul><li>{material}</li><li>{glass}</li><li>100% UVA and UVB protection</li><li>Includes a soft pouch and a cleaning cloth</li></ul>'
        for i, c in enumerate(names):
            first = i == 0
            stock = '4' if (handle, c) == ('transit', 'Gold') else '0' if (handle, c) in (('crest', 'Tortoise'), ('ribbon', 'Rose')) else str(24 + (n * 7 + i * 5) % 40)
            rows.append([handle, title if first else '', body if first else '', 'Halogen' if first else '', 'Eyeglasses' if 'optical' in flags else ('Sunglasses' if first else '') if first else '', ', '.join(tags) if first else '', 'TRUE' if first else '', 'Color' if first else '', c, '', '',
                         f'HL-{n + 101}-{i + 1}', 'shopify', stock, 'deny', f'{price}.00', f'{before}.00' if before else '', 'TRUE', '', '', pics[i], 'active' if first else ''])
        views = [[handle] + [''] * (len(HEAD) - 1) for _ in photos[1:4]]
        for k, r in enumerate(views):
            r[18], r[19] = photos[k + 1], str(k + 2)
        mine = [r for r in rows if r[0] == handle]
        mine[0][18], mine[0][19] = photos[0], '1'
        rows = [r for r in rows if r[0] != handle] + mine[:1] + views + mine[1:]
    for n, (handle, title, line, price, before, look, view, flags, text) in enumerate(cat.EXTRAS):
        tags = ['accessories'] + (['bundle'] if handle in ('hard-case', 'care-kit', 'retainer-cord') else []) + flags.split() + [f'subtitle:{line}']
        pic = f'{PICS}{handle}.webp'
        rows.append([handle, title, f'<p>{text}</p>', 'Halogen', 'Accessories', ', '.join(tags), 'TRUE', 'Title', 'Default Title', '', '', f'HL-{n + 201}', 'shopify', str(60 + n * 8), 'deny', f'{price}.00', '', 'TRUE', pic, '1', pic, 'active'])
    with open(path, 'w', newline='') as f:
        csv.writer(f).writerows([HEAD] + rows)
    print(path, len(cat.FRAMES) + len(cat.EXTRAS), 'products,', len(rows), 'rows')


def main():
    e = tdc.Export('halogen')
    ana = e.user('Ana Keller', 'Optician at Halogen.', 'Portland, Oregon', image=img(SEASIDE, 400))
    e.tag('Looks', 'Our frames, worn by our customers. Select a point in a photo to see the product.')
    e.tag('Guides', 'Advice about frames, lenses and care.')
    e.tag('Stories', 'News and stories from our workshop.')
    fields, alts = {}, {}
    for i, (title, pid, handle, group, ex, alt) in enumerate(LOOKS):
        film = pid in ('velo', 'transit', 'solstice')
        if film:
            big, spot = f'{FILMS}{pid}.webp', '78% 34%'
        elif group and pid == POOL:
            big, spot = crop(pid, 2, 1600, 1, .6)
        else:
            big, spot = crop(pid, SQUARE if group else TALL)
        post = e.post(title, [('p', ex)], tags=['Looks'] + ([group] if group else []), authors=[ana], excerpt=ex, image=big, days_ago=30 + i)
        fields[post] = {'look_product': handle, 'look_spot': spot, **({'look_video': f'{FILMS}{pid}.mp4'} if film else {})}
        alts[post] = alt
    for i, (title, pid, tag, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=[tag], authors=[ana], excerpt=ex, image=crop(pid, SQUARE, 1600)[0] if pid in SEE else img(pid, 1600, 'rect=0.167,0,0.667,1&' if pid == CASE else ''), days_ago=3 + i * 6)

    page = lambda title, blocks, slug, ex, tags=(), image=None, ago=40: e.post(title, blocks, tags=tags, authors=[ana], kind='page', slug=slug, excerpt=ex, image=image, days_ago=ago)
    page('Find your frame', [], 'find-your-frame', 'Answer four short questions and see the frames that suit you best.')
    page('Good glasses, made simple', [('p', 'Halogen is an independent eyewear company from Portland, Oregon. We design our frames ourselves and work with a small number of experienced workshops.'), ('h2', 'Good glasses at a fair price'), ('p', 'We sell directly to you, without wholesalers or licensed brands. This allows us to use better materials and to offer our glasses at a fair price.'), ('h2', 'Our promise'), ('ul', ['Durable materials and careful workmanship', 'Personal advice from trained opticians', 'Free returns within 60 days', 'A two-year warranty on every frame'])],
         'about-us', 'From the morning commute to a weekend in the mountains, our glasses are designed to be light, comfortable and durable.')
    for i, (title, slug, pid, ex, blocks) in enumerate(SERVICES):
        page(title, blocks, slug, ex, tags=['#service'], image=crop(pid, SQUARE)[0], ago=20 + i)
    made = page('Well made, down to the hinge', [('p', 'We choose every part of our glasses for a reason. The result is a frame that is comfortable all day and lasts for years.'), ('h2', 'Acetate and steel'), ('p', 'Our acetate is made from plant fibers and is solid color throughout. Our metal frames are made of stainless steel and are free of nickel.')],
                'materials', 'What our glasses are made of.', tags=['#points'], image=img(STILL, 1600))
    fields[made] = {'point_list': ['Lenses | Polarized lenses | Less glare and natural colors in bright light.', 'Frame | Plant-based acetate | Light, durable and pleasant on the skin.', 'Fit | Comfortable bridge | Shaped to sit securely without pressure.', 'Hinges | Spring hinges | Flexible temples that adapt to your movements.']}
    why = page('Four reasons to choose Halogen', [('p', 'Our glasses combine good materials with a fair price and personal service.')], 'why-halogen', 'Clear vision, a comfortable fit and a fair price.', tags=['#points'], image=f'{PICS}draft-black.webp')
    fields[why] = {'point_list': ['Weight | Light to wear | Our frames weigh between 17 and 31 grams.', 'Price | A fair price | Designed by us and sold directly to you.', 'Return | Easy returns | Try your glasses for 60 days and return them for free.', 'Warranty | Made to last | Two years of warranty on every frame.']}
    num = page('Good glasses in numbers', [('p', 'The facts behind our glasses.')], 'numbers', 'The facts behind every pair that we make.', tags=['#numbers'])
    fields[num] = {'number_list': [f'27 g | Average weight | Light enough to forget that you are wearing them. | {crop(NIGHT, 2.6, 1400, 1, .36)[0]}', '4.8 | Average rating | From customers who bought a pair.', f'98% | Sent the same day | For orders placed before 2 p.m. | {crop(POOL, 2.2, 900)[0]}', '2 years | Warranty | On every frame and hinge.', f'60 days | To try at home | With free returns. | {img(STILL, 900)}']}
    faq = page('Frequently asked questions', [('p', 'Our opticians answer every message within one business day.')], 'faq', 'Answers about delivery, returns, lenses and sizes.', tags=['#questions'])
    fields[faq] = {'question_list': [
        'How long does delivery take? | Orders placed before 2 p.m. are sent the same day. Delivery takes two to four business days and is free for orders over $75.',
        'Can I return my glasses? | Yes. You can return your order within 60 days. A return label is included in every box, and you will receive your refund within five business days.',
        'Can I get my prescription in these frames? | All frames are available with single vision or progressive lenses. Order your frame and send us your prescription by email.',
        'Which size do I need? | The width of every frame is listed on the product page under Size and fit. You can also use our frame finder, which asks four short questions.',
        'Are the lenses polarized? | Most of our sunglasses have polarized lenses. The product page shows the type and category of every lens.',
        'How do I clean my glasses? | Rinse the lenses with lukewarm water, use a mild spray without alcohol and dry them with a microfiber cloth.',
        'What does the warranty cover? | The two-year warranty covers broken hinges, loose lenses and damage to the finish that is not caused by an accident.',
        'How can I pay? | You can see all available payment methods at checkout. Your payment details are encrypted.']}
    shops = page('Our stores', [('p', 'All stores offer free adjustments, small repairs and prescription checks. You do not need an appointment.')], 'stores', 'Try our frames in person and get advice from an optician.', tags=['#stores'])
    fields[shops] = {'store_list': ['Portland | 410 Northwest 11th Avenue, Portland, OR 97209 | Monday to Saturday, 10 a.m. to 7 p.m. | (503) 555-0142', 'Seattle | 1520 Melrose Avenue, Seattle, WA 98122 | Monday to Saturday, 10 a.m. to 7 p.m. | (206) 555-0118', 'San Francisco | 560 Hayes Street, San Francisco, CA 94102 | Every day, 11 a.m. to 7 p.m. | (415) 555-0164']}
    deals = page('Current offers', [('p', 'Enter the code in your bag or at checkout. Only one code can be used for each order.')], 'offers', 'Copy a code and enter it in your bag.', tags=['#offers'])
    fields[deals] = {'offer_list': ['15% off every frame | Our winter sale, renewed every week until Sunday. | BRIGHT15', '5% off your set | For orders of $200 or more. | KIT5', '10% off your set | For orders of $320 or more. | KIT10', 'Free delivery | For orders over $75, without a code.']}
    cmp = page('How our glasses compare', [('p', 'comparison')], 'compare', 'Halogen compared with other glasses.')
    page('Journal', [], 'journal', 'Advice, news and stories about eyewear.')
    page('Contact', [('p', 'Our opticians are happy to help you with questions about frames, lenses and orders. We reply within one business day.'), ('h2', 'Opening hours'), ('p', 'Monday to Friday, 9 a.m. to 6 p.m.'), ('h2', 'Showroom'), ('p', '410 Northwest 11th Avenue, Portland, Oregon')], 'contact', 'We are happy to help.')
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, your address and the details of your orders.'), ('Terms of service', 'terms', 'Orders', 'Your order is confirmed as soon as you receive our confirmation by email.')]:
        page(title, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)], slug, None)

    e.setting('title', 'Halogen')
    e.setting('description', 'Light, durable eyewear with polarized lenses, designed in Portland, Oregon.')
    c = '/shop/collections/'
    e.setting('navigation', [{'label': 'Sunglasses', 'url': c + 'sunglasses/', 'children': [{'label': t, 'url': c + h + '/'} for h, t in (('men', 'Men'), ('women', 'Women'), ('classic', 'Classic'), ('minimal', 'Minimal'))]},
                             {'label': 'Optical', 'url': c + 'optical/'}, {'label': 'Accessories', 'url': c + 'accessories/'}, {'label': 'Lookbook', 'url': '/tag/looks/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of service', '/terms/'), ('Shipping and returns', '/faq/')])

    def coll(handle, title, text, image='', parent='', tag=None, manual=None):
        d = {'handle': handle, 'title': title, 'description': text, 'image': image, 'sort': 'manual', 'match_all': True, 'parent': parent}
        if manual:
            d['products'] = manual
        else:
            d['rules'] = [{'field': 'tag', 'op': 'equals', 'value': tag or handle}]
        return d
    frame = lambda f: f'{PICS}{f}.webp'
    link = lambda label, handle, image='', desc='': {'label': label, 'url': f'{c}{handle}/', 'image': image, 'desc': desc}
    panel = lambda blocks, text, label, url: {'columns': 5, 'blocks': blocks, 'footer_text': text, 'footer_label': label, 'footer_url': url}
    links = lambda i, title, ls, span=1, style='list': {'id': i, 'kind': 'links', 'title': title, 'list_style': style, 'span': span, 'links': ls}
    photo = lambda i, pid, title, cap, url: {'id': i, 'kind': 'image', 'span': 1, 'image': crop(pid, .9, 900)[0], 'alt': '', 'title': title, 'caption': cap, 'url': url}
    e.vuuut = {
        'title': 'Eyewear store',
        'description': 'An eyewear store with 14 frames in 43 colors, 5 accessories, a slider, a mega menu, a lookbook, a frame finder, a bundle builder, discount codes, reviews and a newsletter popup.',
        'tools': [],
        'theme_settings': {'sale_image': img(SAND, 2400)},
        'collections': [
            coll('people', 'Made to be worn every day', 'Comfortable frames for work, travel and the weekend, in sizes for every face.', tag='sunglasses'),
            coll('men', 'Men’s styles', 'Sunglasses and glasses for men.', crop(JACKET, SQUARE)[0], 'people'), coll('women', 'Women’s styles', 'Sunglasses and glasses for women.', crop(REDCOAT, SQUARE)[0], 'people'),
            coll('styles', 'Styles', 'Find the design that suits you.', tag='classic'),
            coll('minimal', 'Minimal', 'Thin lines and light materials.', crop(BEIGE, 308 / 436, 1200, 1.1)[0], 'styles'), coll('designer', 'Designer', 'Frames with a strong character.', crop(HAT, 308 / 436, 1200, 1.1)[0], 'styles'),
            coll('classic', 'Classic', 'Timeless shapes in the best materials.', crop(LEATHER, 308 / 436, 1200, 1.1)[0], 'styles'), coll('performance', 'Performance', 'For sport and time outdoors.', img(CYCLE, 1200, 'rect=0.02,0,0.47,1&'), 'styles'),
            coll('occasions', 'Occasions', 'Glasses for every part of your day.', tag='daily-wear'),
            coll('daily-wear', 'Daily wear', 'Comfortable frames for every day.', crop(CURLS, SQUARE)[0], 'occasions'), coll('driving', 'Driving', 'Polarized lenses for less glare on the road.', crop(VEST, SQUARE)[0], 'occasions'), coll('travel', 'Travel', 'Reliable sun protection for your next trip.', crop(WINDY, SQUARE)[0], 'occasions'),
            coll('sunglasses', 'Sunglasses', 'All sunglasses, with 100% UVA and UVB protection.'), coll('optical', 'Glasses for screens and reading', 'Light optical frames with a blue light filter, also available with your prescription.', img(SUNSET, 2400, 'rect=0,0.06,0.82,0.505&')),
            coll('outdoor', 'Sunglasses for the outdoors', 'A secure fit, a wide view and lenses that handle strong light.', img(HIKE, 2400)),
            coll('accessories', 'Accessories', 'Cases, cloths, cords and spare lenses.'), coll('sale', 'Sale', 'Selected frames at a lower price.'), coll('new-arrivals', 'New arrivals', 'The latest additions to our collection.', tag='new'), coll('best-sellers', 'Bestsellers', 'The favorites of our customers.', tag='best-seller'),
            coll('bundle', 'Bundle', 'Combine frames and accessories.', manual=['meridian', 'orbit', 'hard-case', 'solstice', 'retainer-cord', 'care-kit']),
        ],
        'sliders': [{'name': 'Halogen hero', 'data': {
            'kind': 'slider', 'layout': {'width': 'full', 'height': 'fixed', 'height_px': 640, 'height_px_m': 500, 'radius': 0},
            'motion': {'effect': 'fade', 'speed': 900, 'autoplay': True, 'delay': 7000, 'pause_hover': False, 'loop': True},
            'nav': {'arrows': 'none', 'arrows_pos': 'inside', 'dots': 'lines', 'progress': False, 'pause': False, 'keyboard': True, 'drag': True},
            'style': {'tone': 'light', 'accent': '#5ad1ff', 'font': 'inherit', 'size': 'xl', 'overlay': 40, 'overlay_color': '#000000', 'overlay_kind': 'left', 'position': 'center-left', 'align': 'left', 'content_width': 720},
            'slides': [
                {'id': 's1', 'image': img(VEST, 2400, 'rect=0,0.11,0.74,0.493&h=1066&'), 'focus': 'right', 'alt': 'A man in a vest and black glasses in the street', 'heading': 'See every day |more clearly', 'text': 'Light frames and precise lenses, made to be worn from morning to evening.', 'button': 'Shop all frames', 'url': '/shop/'},
                {'id': 's2', 'image': img(HAT, 2400, 'rect=0,0.17,0.74,0.493&h=1066&'), 'focus': 'right', 'alt': 'A man in a hat and blue sunglasses', 'heading': 'Less glare, |more view', 'text': 'Polarized sunglasses for the road, the water and the mountains.', 'button': 'Shop sunglasses', 'url': c + 'sunglasses/'},
                {'id': 's3', 'image': img(YELLOW, 2400, 'rect=0,0.01,0.8,0.533&h=1066&'), 'focus': 'right', 'alt': 'A woman in front of a yellow wall holding round sunglasses', 'heading': 'Find a shape |that suits you', 'text': 'Answer four short questions and try any frame at home for 60 days.', 'button': 'Find your frame', 'url': '/find-your-frame/'},
            ]}}],
        'mega_menus': [{'name': 'Halogen menu', 'primary': True, 'data': {
            'settings': {'look': 'classic', 'width': 'full', 'max_width': 1290, 'radius': 0, 'shadow': 'soft', 'top_hover': 'none', 'animation': 'fade', 'breakpoint': 1180, 'gap': 8},
            'items': [
            {'id': 'shop', 'label': 'Shop', 'url': '/shop/', 'kind': 'mega', 'panel': panel([
                links('who', 'Eyewear', [link('Men', 'men'), link('Women', 'women'), link('Sunglasses', 'sunglasses'), link('Optical glasses', 'optical'), link('Accessories', 'accessories')]),
                links('styles', 'Styles', [link('Minimal', 'minimal'), link('Designer', 'designer'), link('Classic', 'classic'), link('Performance', 'performance')]),
                links('new', 'Featured', [link('New arrivals', 'new-arrivals'), link('Bestsellers', 'best-sellers'), link('Sale', 'sale'), link('Bundles', 'bundle')]),
                photo('p1', CURLS, 'Daily wear', 'Comfortable all day', c + 'daily-wear/'), photo('p2', WINDY, 'Travel', 'Ready for the sun', c + 'travel/')], 'Free shipping on orders over $75', 'Shop all products', '/shop/')},
            {'id': 'styles', 'label': 'Frames', 'url': '/shop/', 'kind': 'mega', 'panel': panel([
                links('byuse', 'Shop by occasion', [link('Daily wear', 'daily-wear'), link('Driving', 'driving'), link('Travel', 'travel'), link('Outdoor', 'outdoor'), link('Screens and reading', 'optical')]),
                links('shapes', 'Popular frames', [{'label': f[1], 'url': f'/shop/products/{f[0]}/', 'image': frame(f'{f[0]}-{cat.slug(list(f[7])[0])}'), 'desc': f[2]} for h in ('meridian', 'orbit', 'transit', 'solstice', 'velo', 'draft', 'facet', 'crest') for f in cat.FRAMES if f[0] == h], span=4, style='photos')], 'Not sure which frame suits you?', 'Find your frame', '/find-your-frame/')},
            {'id': 'services', 'label': 'Services', 'url': '/lens-guide/', 'kind': 'dropdown', 'children': [{'label': t, 'url': f'/{s}/'} for t, s, *_ in SERVICES]},
            {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'dropdown', 'children': [{'label': 'Our story', 'url': '/about-us/'}, {'label': 'Our stores', 'url': '/stores/'}, {'label': 'Materials', 'url': '/materials/'}, {'label': 'Lookbook', 'url': '/tag/looks/'}, {'label': 'Journal', 'url': '/journal/'}]},
        ]}}],
        'maps': [{'name': 'Stores', 'slug': 'stores', 'height': 460, 'zoom': 0, 'pin': 'blue', 'places': [
            {'title': 'Portland', 'latitude': 45.5254, 'longitude': -122.6819, 'address': '410 Northwest 11th Avenue, Portland, OR 97209', 'phone': '(503) 555-0142', 'url': '/stores/'},
            {'title': 'Seattle', 'latitude': 47.6146, 'longitude': -122.3281, 'address': '1520 Melrose Avenue, Seattle, WA 98122', 'phone': '(206) 555-0118', 'url': '/stores/'},
            {'title': 'San Francisco', 'latitude': 37.7766, 'longitude': -122.4259, 'address': '560 Hayes Street, San Francisco, CA 94102', 'phone': '(415) 555-0164', 'url': '/stores/'}]}],
        'menus': [
            {'name': 'Footer: shop', 'slug': 'footer-shop', 'items': [{'label': 'Men', 'url': c + 'men/'}, {'label': 'Women', 'url': c + 'women/'}, {'label': 'Optical glasses', 'url': c + 'optical/'}, {'label': 'Accessories', 'url': c + 'accessories/'}, {'label': 'Sale', 'url': c + 'sale/'}]},
            {'name': 'Footer: support', 'slug': 'footer-help', 'items': [{'label': 'Questions and answers', 'url': '/faq/'}, {'label': 'Our stores', 'url': '/stores/'}, {'label': 'Contact', 'url': '/contact/'}, {'label': 'Find your frame', 'url': '/find-your-frame/'}, {'label': 'Repairs and warranty', 'url': '/repairs-and-warranty/'}, {'label': 'Your orders', 'url': '/shop/dashboard/'}]},
            {'name': 'Footer: company', 'slug': 'footer-company', 'items': [{'label': 'Our story', 'url': '/about-us/'}, {'label': 'Materials', 'url': '/materials/'}, {'label': 'Lookbook', 'url': '/tag/looks/'}, {'label': 'Journal', 'url': '/journal/'}]}],
        'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [
            {'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'Subject', False, ['Order', 'Prescription lenses', 'Returns', 'Something else']), ('textarea', 'Message', True, []))]}],
        'discounts': [{'code': 'BRIGHT15', 'kind': 'percent', 'value': 15}, {'code': 'KIT5', 'kind': 'percent', 'value': 5, 'min_subtotal_cents': 20000}, {'code': 'KIT10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 32000}],
        'popups': [{'name': 'Newsletter', 'kind': 'slide_in', 'heading': 'Sign up for our newsletter', 'body': 'Be the first to hear about new frames and offers.', 'button_label': 'Subscribe', 'success_message': 'Thank you. Please check your inbox to confirm your address.', 'email': True, 'after_seconds': 20, 'every_days': 30}],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'title': t, 'body': b, 'photo': crop(p, SQUARE, 800, 1.15)[0], 'source': 'site', 'featured': True} for a, r, n, t, b, p in REVIEWS],
    }
    e.write()
    demo = os.path.join(tdc.ROOT, 'halogen', 'demo')
    products(os.path.join(demo, 'halogen-products.csv'))
    path = os.path.join(demo, 'halogen-demo.json')
    data = json.load(open(path))
    db = data['db'][0]['data']
    for p in db['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
        if p['id'] == cmp:
            pic = lambda n: f'<img src="{frame(n)}" alt="">'
            p['html'] = '<table><thead><tr><th></th>' + f'<th scope="col"><b>Our choice</b>{pic("meridian-black")}Halogen</th><th scope="col">{pic("harbor-black")}Designer brands</th><th scope="col">{pic("crest-black")}Low-cost glasses</th></tr></thead><tbody>' + ''.join(f'<tr><th scope="row">{r[0]}</th>' + ''.join(f'<td>{x}</td>' for x in r[1:]) + '</tr>' for r in COMPARE) + '</tbody></table>'
            p['lexical'] = lexical_html(p['html'])
    for pid, alt in alts.items():
        db['posts_meta'].append({'id': tdc.oid('halogen', 'alt', pid), 'post_id': pid, 'feature_image_alt': alt})
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)
    one_list = lambda name, tag, key, label, example, text: {'name': name, 'description': text, 'location': 'page', 'tag': tag, 'themes': ['halogen'], 'fields': [{'key': key, 'label': label, 'type': 'list', 'placeholder': example, 'help': 'One per line, the parts separated by |.'}]}
    json.dump({'groups': [
        one_list('Numbers', 'hash-numbers', 'number_list', 'Numbers', '27 g | Average weight | Light all day. | https://…/photo.jpg', 'Five tiles on the homepage: figure, name, line and an optional photo. For the page /numbers/, tagged #numbers.'),
        one_list('Questions', 'hash-questions', 'question_list', 'Questions', 'How long does delivery take? | Two to four business days.', 'Question and answer. For the page /faq/, tagged #questions.'),
        one_list('Stores', 'hash-stores', 'store_list', 'Stores', 'Portland | 410 Northwest 11th Avenue | 10 a.m. to 7 p.m. | (503) 555-0142', 'Name, address, opening times, phone and an optional photo. For the page /stores/, tagged #stores.'),
        one_list('Offers', 'hash-offers', 'offer_list', 'Offers', '15% off every frame | Until Sunday. | BRIGHT15', 'Title, text and an optional code. For the page /offers/, tagged #offers. Shown behind the gift button.'),
        {'name': 'Look', 'description': 'The frame in the photo. Shown on posts tagged Looks.', 'location': 'post', 'tag': 'looks', 'themes': ['halogen'], 'fields': [
            {'key': 'look_product', 'label': 'Product', 'type': 'text', 'placeholder': 'meridian', 'help': 'The last part of the product address, as in /shop/products/meridian/.'},
            {'key': 'look_spot', 'label': 'Point on the photo', 'type': 'text', 'placeholder': '50% 30%', 'help': 'From the left and from the top. The product opens at this point.'},
            {'key': 'look_video', 'label': 'Short film', 'type': 'text', 'placeholder': 'https://…/look.mp4', 'help': 'Optional. Plays without sound over the photo on the homepage.'}]},
        {'name': 'Four points', 'description': 'Points with an icon, for the Materials and Why pages (tagged #points).', 'location': 'page', 'tag': 'hash-points', 'themes': ['halogen'], 'fields': [
            {'key': 'point_list', 'label': 'Points', 'type': 'list', 'placeholder': 'Lenses | Polarized lenses | Less glare in bright light.', 'help': 'One per line: icon, heading and text. Icons: Lenses, Frame, Fit, Hinges, Price, Weight, Return, Warranty.'}]}]},
        open(os.path.join(demo, 'custom-fields.json'), 'w'), ensure_ascii=False, indent=2)


if __name__ == '__main__':
    main()
