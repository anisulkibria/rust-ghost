#!/usr/bin/env python3
"""Build content/themes/placket/demo/ (the export, the products and the fields).

    python3 tools/demos/placket-demo.py

Placket, a made-up womenswear store: thirty-six pieces, departments and
edits, two sliders with products marked in the photos, mega menus, looks,
sizes, a journal, stores with a map, a contact form, two discount codes and a
newsletter popup. The models are photographs from Unsplash, cut out and set in
one studio by placket-studio/; replace them with your own.
"""
import csv, importlib.util, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
A = '/assets/images/'
c, sp = '/shop/collections/', '/shop/products/'
SOFA, GRASS, TWINS, WINDOW, RACK, HANGERS, STACK, PALETTE, FOLDED, SWIRL, FOLDS, DARKLINEN, FLATLAY, HANGSHIRTS = '1752074212249-d1c5e28d1efb', '1722235570835-3fe19d6bf056', '1573545289441-827c028f7a3b', '1759229874709-a8d0de083b91', '1490481651871-ab68de25d43d', '1687226426216-82ada1a5568a', '1524404794194-16bae22718c0', '1622532470022-24107cac5ef3', '1523212727988-82c430c79c8e', '1757382603782-839864de55d7', '1599753931952-654e960af582', '1705290304455-35ffb433f560', '1691053318576-4bf08315e877', '1788500304966-2c60274a5de7'


def img(pid, w=1600, h=0):
    return f'https://images.unsplash.com/photo-{pid}?w={w}' + (f'&h={h}' if h else '') + '&q=80&auto=format&fit=crop'


P = lambda n: f'{A}products/{n}.webp'
S = lambda n: f'{A}scenes/{n}.webp'
COATS, KNITS, SHIRTS, DRESSES, TROUSERS, SKIRTS = 'Coats and blazers', 'Knitwear', 'Shirts', 'Dresses', 'Trousers', 'Skirts'
T, B, D = 'top', 'bottom', 'dress'
# handle, name, type, price, before, colors {name: picture} or None, pictures, fabric, fit, tags, words, made of, care, cut
ITEMS = [
    ('camel-coat', 'Wool Coat in Camel', COATS, 340, 0, None, ['camel-coat', 'camel-coat-2', 'camel-coat-3'], 'Wool', T, 'essentials outer', 'A straight coat that falls to the knee, with two buttons and deep pockets. The one you reach for from October to March.', '80% wool, 20% recycled polyamide. Lining: cupro', 'Brush it after wearing. Dry clean once a season.', ['Falls to the knee', 'Two buttons', 'Welt pockets', 'Fully lined']),
    ('linen-tunic-dress', 'Linen Tunic Dress', DRESSES, 185, 0, None, ['linen-kaftan', 'linen-kaftan-2'], 'Linen', D, 'essentials linen', 'A long linen dress with a row of covered buttons and wide sleeves. Cool in the heat and easy over trousers.', '100% European linen', 'Wash at 30 °C and iron while damp.', ['Ankle length', 'Covered buttons', 'Side slits', 'Relaxed fit']),
    ('poplin-shirt', 'Poplin Shirt', SHIRTS, 98, 0, {'White': 'poplin-shirt', 'Sky': 'poplin-shirt-sky', 'Rose': 'poplin-shirt-rose'}, [], 'Cotton', T, 'essentials workwear', 'A crisp shirt with a hidden button front. Cut a little longer, so that it stays tucked in.', '100% organic cotton', 'Wash at 40 °C.', ['Hidden buttons', 'Longer at the back', 'Regular fit']),
    ('striped-wrap-skirt', 'Striped Wrap Skirt', SKIRTS, 128, 160, None, ['striped-skirt', 'striped-skirt-2'], 'Viscose', B, 'sale essentials', 'Diagonal stripes in seven colors and an uneven hem that moves when you walk.', '100% viscose', 'Wash at 30 °C on a gentle cycle.', ['Wrap front', 'High waist', 'Falls below the knee']),
    ('swing-dress', 'Sleeveless Swing Dress', DRESSES, 148, 0, {'Emerald': 'swing-dress', 'Cobalt': 'swing-dress-cobalt', 'Wine': 'swing-dress-wine'}, ['swing-dress-2'], 'Cotton', D, 'essentials event', 'Fitted at the waist and wide at the hem. The heavy cotton holds its shape all evening.', '97% cotton, 3% elastane', 'Wash at 30 °C and iron inside out.', ['Fitted waist', 'Full skirt', 'Hidden zip', 'Side pockets']),
    ('wide-trousers', 'Wide-Leg Trousers', TROUSERS, 145, 0, None, ['wide-trousers', 'wide-trousers-2'], 'Wool', B, 'essentials workwear', 'High waist, deep pleats and a leg that falls straight to the floor.', '98% wool, 2% elastane', 'Hang them after wearing. Dry clean.', ['High waist', 'Two pleats', 'Full length', 'Belt loops']),
    ('cable-knit', 'Cable Knit Sweater', KNITS, 165, 0, None, ['cable-knit'], 'Wool', T, 'new', 'A thick sweater with cables on the front and sleeves. Knitted in one piece from soft merino.', '100% merino wool', 'Wash by hand in cold water and dry it flat.', ['Round neck', 'Cropped at the hip', 'Relaxed fit']),
    ('velvet-blazer', 'Velvet Blazer', COATS, 220, 0, None, ['velvet-blazer'], 'Velvet', T, 'new event', 'Deep green velvet with one button. Wear it as a jacket or as a short dress.', '96% cotton, 4% elastane. Lining: viscose', 'Dry clean.', ['One button', 'Longer cut', 'Shoulder pads', 'Fully lined']),
    ('satin-tie-shirt', 'Tie-Front Satin Shirt', SHIRTS, 118, 0, None, ['satin-shirt', 'satin-shirt-2'], 'Satin', T, 'new event', 'A satin shirt that ties at the waist. The matte side is on the inside, so it feels soft.', '100% recycled satin', 'Wash at 30 °C and iron inside out.', ['Ties at the front', 'Wide cuffs', 'Cropped']),
    ('wrap-coat', 'Shawl Collar Wrap Coat', COATS, 380, 0, None, ['wrap-coat'], 'Wool', T, 'new outer', 'A large collar, a belt and no buttons. The double-faced wool needs no lining.', '70% wool, 30% recycled polyester', 'Brush it after wearing. Dry clean.', ['Shawl collar', 'Belt at the waist', 'Double-faced wool']),
    ('olive-knit-dress', 'Ribbed Knit Dress in Olive', DRESSES, 172, 0, None, ['olive-knit-dress'], 'Wool', D, 'new', 'A fine ribbed dress with a high neck. It follows the body and stretches with every step.', '60% merino wool, 40% cotton', 'Wash by hand and dry it flat.', ['High neck', 'Midi length', 'Close fit']),
    ('ivory-blazer', 'Ivory Belted Blazer', COATS, 245, 0, None, ['ivory-suit'], 'Linen', T, 'new event linen', 'A long blazer in heavy linen with a belt of the same fabric.', '100% European linen', 'Dry clean or steam.', ['Belt at the waist', 'Longer cut', 'Unlined']),
    ('soft-blazer', 'Soft Blazer in Sand', COATS, 235, 0, None, ['soft-blazer', 'soft-blazer-2'], 'Wool', T, 'workwear', 'Light tailoring without stiff shoulders. It goes with the matching trousers and with jeans.', '55% wool, 45% viscose', 'Dry clean.', ['Single-breasted', 'Soft shoulder', 'Relaxed fit']),
    ('boxy-blazer', 'Boxy Blazer in Navy', COATS, 210, 260, None, ['boxy-blazer', 'boxy-blazer-2'], 'Wool', T, 'sale workwear', 'A wide blazer with a straight hem and strong shoulders.', '100% wool', 'Dry clean.', ['Double-breasted', 'Boxy fit', 'Fully lined']),
    ('belted-trench', 'Long Trench Coat', COATS, 290, 0, None, ['belted-trench'], 'Cotton', T, 'outer', 'A light trench in dense cotton that keeps out wind and a short shower.', '100% cotton with a water-repellent finish', 'Wash at 30 °C and iron it to renew the finish.', ['Falls below the knee', 'Storm flap', 'Belt']),
    ('cape-coat', 'Cape Coat', COATS, 360, 0, None, ['long-coat'], 'Wool', T, 'outer', 'A coat without sleeves that closes with one large button.', '80% wool, 20% recycled polyamide', 'Brush it after wearing. Dry clean.', ['Open sides', 'One button', 'Unlined']),
    ('wool-suit-jacket', 'Wool Suit Jacket in Slate', COATS, 260, 0, None, ['wool-suit'], 'Wool', T, 'workwear', 'A loose jacket in slate gray, made to wear with the wide trousers.', '100% virgin wool', 'Dry clean.', ['Single-breasted', 'Loose fit', 'Half lined']),
    ('mohair-tee', 'Mohair Knit Tee', KNITS, 112, 140, None, ['mohair-tee', 'mohair-tee-2'], 'Wool', T, 'sale', 'A light knit with half sleeves in a warm rosewood color.', '45% mohair, 35% wool, 20% polyamide', 'Wash by hand in cold water.', ['Half sleeves', 'Loose fit', 'Falls to the hip']),
    ('knit-polo', 'Knitted Polo in Pistachio', KNITS, 138, 0, None, ['knit-polo'], 'Cotton', T, 'new weekend', 'A soft polo sweater with an open collar.', '70% cotton, 30% wool', 'Wash at 30 °C and dry it flat.', ['Open collar', 'Relaxed fit', 'Side slits']),
    ('fine-knit', 'Fine Knit Top in Mustard', KNITS, 84, 0, None, ['fine-knit', 'fine-knit-2'], 'Cotton', T, 'weekend', 'A thin knit with three-quarter sleeves. It fits under a blazer.', '95% cotton, 5% elastane', 'Wash at 30 °C.', ['Boat neck', 'Three-quarter sleeves', 'Close fit']),
    ('weekend-shirt', 'Striped Weekend Shirt', SHIRTS, 92, 0, None, ['weekend-shirt'], 'Cotton', T, 'weekend linen', 'A wide shirt with fine blue stripes. Wear it open over a top or buttoned up.', '55% linen, 45% cotton', 'Wash at 40 °C.', ['Oversized', 'Chest pocket', 'Longer cut']),
    ('denim-shirt', 'Denim Shirt', SHIRTS, 110, 0, None, ['denim-shirt'], 'Denim', T, 'weekend', 'Soft washed denim with two chest pockets.', '100% organic cotton', 'Wash inside out at 30 °C.', ['Two pockets', 'Metal buttons', 'Regular fit']),
    ('shirt-dress', 'Belted Shirt Dress', DRESSES, 132, 165, None, ['shirt-dress'], 'Linen', D, 'sale linen weekend', 'A linen dress with wooden buttons, two pockets and a belt.', '100% European linen', 'Wash at 30 °C and iron while damp.', ['Above the knee', 'Two pockets', 'Belt at the waist']),
    ('smock-dress', 'Linen Smock Dress', DRESSES, 124, 0, {'Natural': 'smock-dress', 'Clay': 'smock-dress-clay', 'Sage': 'smock-dress-sage'}, [], 'Linen', D, 'linen weekend', 'Pull it on and tie the cord. The linen gets softer with every wash.', '100% European linen', 'Wash at 30 °C and iron while damp.', ['Above the knee', 'Cotton cord', 'Rounded hem']),
    ('rib-dress', 'Long-Sleeved Jersey Dress', DRESSES, 142, 0, None, ['rib-dress'], 'Jersey', D, 'event', 'A close-fitting dress in bottle green with wide cuffs.', '92% viscose, 8% elastane', 'Wash at 30 °C on a gentle cycle.', ['Round neck', 'Flared cuffs', 'Midi length']),
    ('slip-dress', 'Slip Dress in Plum', DRESSES, 128, 0, None, ['slip-dress'], 'Jersey', D, 'event weekend', 'Thin straps and a straight cut. It works alone or over a fine knit.', '94% modal, 6% elastane', 'Wash at 30 °C on a gentle cycle.', ['Thin straps', 'Ankle length', 'Close fit']),
    ('satin-column', 'High-Neck Satin Dress', DRESSES, 210, 0, None, ['satin-column', 'satin-column-2'], 'Satin', D, 'new event', 'A black satin dress with a high collar and an open back.', '100% recycled satin', 'Dry clean.', ['High collar', 'Open back', 'Side slit']),
    ('draped-dress', 'Draped Satin Dress', DRESSES, 198, 0, None, ['draped-dress'], 'Satin', D, 'event', 'Rose satin, gathered at the waist so that it falls in soft folds.', '100% recycled satin', 'Dry clean.', ['High collar', 'Gathered waist', 'Knee length']),
    ('tee-dress', 'T-Shirt Dress', DRESSES, 78, 0, {'White': 'tee-dress', 'Sand': 'tee-dress-sand', 'Sky': 'tee-dress-sky'}, [], 'Cotton', D, 'weekend', 'Heavy cotton jersey and a loose cut. The easiest dress in the wardrobe.', '100% organic cotton', 'Wash at 40 °C.', ['Loose fit', 'Above the knee', 'Dropped shoulder']),
    ('pleated-trousers', 'Pleated Trousers in Taupe', TROUSERS, 138, 0, None, ['pleated-trousers'], 'Wool', B, 'workwear', 'Soft pleats and an elastic waist at the back. Tailored in front, comfortable behind.', '60% wool, 40% viscose', 'Hang them after wearing. Dry clean.', ['High waist', 'Elastic back', 'Wide leg']),
    ('flared-trousers', 'Flared Trousers in Navy', TROUSERS, 135, 0, None, ['flared-trousers'], 'Jersey', B, 'workwear', 'Narrow to the knee and wide at the hem. The firm jersey keeps its shape.', '65% viscose, 30% polyamide, 5% elastane', 'Wash at 30 °C.', ['High waist', 'Flared leg', 'Extra long']),
    ('kick-flares', 'Kick Flare Trousers', TROUSERS, 126, 0, None, ['kick-flares', 'kick-flares-2'], 'Cotton', B, 'event', 'Black trousers with a front seam that makes the leg look longer.', '97% cotton, 3% elastane', 'Wash at 30 °C.', ['High waist', 'Front seam', 'Full length']),
    ('tailored-trousers', 'Tailored Trousers in Peach', TROUSERS, 148, 0, None, ['peach-suit'], 'Linen', B, 'event linen', 'A bright pair with a pressed crease. The matching jacket is on its way.', '55% linen, 45% viscose', 'Dry clean.', ['High waist', 'Pressed crease', 'Straight leg']),
    ('knit-skirt', 'Knit Skirt in Rosewood', SKIRTS, 108, 0, None, ['knit-skirt'], 'Wool', B, 'workwear', 'A ribbed midi skirt with a small slit at the side.', '60% merino wool, 40% cotton', 'Wash by hand and dry it flat.', ['Elastic waist', 'Midi length', 'Side slit']),
    ('straight-jeans', 'Straight Jeans, Light Wash', TROUSERS, 118, 0, None, ['straight-jeans'], 'Denim', B, 'weekend', 'High at the waist and straight from the hip. Washed until soft.', '100% organic cotton', 'Wash inside out at 30 °C, and not too often.', ['High waist', 'Straight leg', 'Rigid denim']),
    ('relaxed-jeans', 'Relaxed Jeans, Mid Blue', TROUSERS, 124, 0, None, ['relaxed-jeans'], 'Denim', B, 'weekend', 'A loose leg and a low rise, held by a belt or not.', '100% organic cotton', 'Wash inside out at 30 °C, and not too often.', ['Mid rise', 'Loose leg', 'Rigid denim']),
]
BY = {i[0]: i for i in ITEMS}
SIZES = ['XS', 'S', 'M', 'L', 'XL']
SOLD = {('velvet-blazer', 0), ('satin-tie-shirt', 4), ('boxy-blazer', 1), ('boxy-blazer', 2), ('cable-knit', 4), ('slip-dress', 0), ('draped-dress', 3), ('mohair-tee', 4), ('kick-flares', 0)}
HEAD = ['Handle', 'Title', 'Body (HTML)', 'Vendor', 'Type', 'Tags', 'Published', 'Option1 Name', 'Option1 Value', 'Option2 Name', 'Option2 Value', 'Variant SKU', 'Variant Inventory Tracker', 'Variant Inventory Qty', 'Variant Inventory Policy', 'Variant Price', 'Variant Compare At Price', 'Variant Requires Shipping', 'Image Src', 'Image Position', 'Variant Image', 'Status']


def products(path):
    rows = []
    for n, (h, title, kind, price, was, colors, pics, fabric, fit, tags, words, made, care, cut) in enumerate(ITEMS):
        photos = [P(x) for x in (list(colors.values()) if colors else [])]
        photos = photos[:1] + [P(x) for x in pics] + photos[1:]
        body = f'<p>{words}</p><ul>' + ''.join(f'<li>{x}</li>' for x in cut) + f'</ul><h3>Fabric and care</h3><p>{made}.</p><p>{care}</p>'
        t = [tdc.slugify(kind)] + tags.split() + [f'fit:{fit}', f'fabric:{fabric}', 'model:The model is 5’10” and wears size S.']
        mine = []
        for i, (color, pic) in enumerate((colors or {'': None}).items()):
            for k, size in enumerate(SIZES):
                first = not mine
                stock = '0' if (h, k) in SOLD else '3' if (n * 3 + k + i) % 11 == 0 else str(8 + (n * 7 + k * 5 + i * 3) % 40)
                o = ['Color', color, 'Size', size] if colors else ['Size', size, '', '']
                if not first:
                    o[0] = o[2] = ''
                mine.append([h, title if first else '', body if first else '', 'Placket' if first else '', kind if first else '', ', '.join(t) if first else '', 'TRUE' if first else '', *o, f'PK-{n + 101}-{i + 1}{size}', 'shopify', stock, 'deny', f'{price}.00', f'{was}.00' if was else '', 'TRUE', photos[0] if first else '', '1' if first else '', P(pic) if pic else photos[0], 'active' if first else ''])
        views = []
        for k, u in enumerate(photos[1:]):
            r = [h] + [''] * (len(HEAD) - 1)
            r[18], r[19] = u, str(k + 2)
            views.append(r)
        rows += mine[:1] + views + mine[1:]
    with open(path, 'w', newline='') as f:
        csv.writer(f).writerows([HEAD] + rows)
    print(path, len(ITEMS), 'products,', len(rows), 'rows')


LOOKS = [  # title, picture, what it shows, words, products with their points
    ('A coat for every day', S('layer-tall'), 'A woman in a camel coat over an olive knit dress', 'Camel over olive. The dress is thin enough to wear under the coat all winter.', ['camel-coat | 66% 58%', 'olive-knit-dress | 47% 52%'], True),
    ('Mustard and stripes', S('mustard'), 'A woman in a mustard knit and a striped skirt', 'One quiet piece and one loud one.', ['fine-knit | 55% 46%', 'striped-wrap-skirt | 47% 78%'], False),
    ('Satin after six', S('satin'), 'A woman in a white satin shirt and taupe trousers', 'The shirt ties at the waist, so the trousers can sit high.', ['satin-tie-shirt | 52% 36%', 'pleated-trousers | 52% 66%'], False),
    ('White shirt, black trousers', S('monochrome'), 'A woman in a white shirt and black wide-leg trousers', 'Two pieces, any occasion.', ['poplin-shirt | 50% 27%', 'wide-trousers | 47% 62%'], False),
    ('Three for tailoring', S('trio'), 'Three women in a wrap coat, an ivory blazer and a green dress', 'Coat, blazer and dress from the winter collection.', ['wrap-coat | 20% 51%', 'ivory-blazer | 60% 63%', 'rib-dress | 82% 55%'], False),
    ('Denim on denim', S('denim'), 'A woman in a denim shirt and straight jeans', 'Two shades, a white shoe and nothing else.', ['denim-shirt | 50% 32%', 'relaxed-jeans | 52% 66%'], False),
]
POSTS = [
    ('Why linen gets better with age', FOLDS, 'Materials', 'It creases, it softens and it lasts for decades.', [('p', 'Linen comes from flax, a plant that needs little water and no irrigation in Northern Europe. The fibers are long and strong, and every wash makes them softer.'), ('h2', 'How to care for it'), ('ul', ['Wash it at 30 °C with a mild soap.', 'Hang it up wet and let the weight pull out the creases.', 'Iron it while it is damp, or do not iron it at all.'])]),
    ('Ten pieces for a whole winter', RACK, 'Wardrobe', 'A small wardrobe that covers work, weekends and one good party.', [('p', 'We asked our studio team to pack for three months with ten pieces. These are the ones that came up on every list.'), ('ul', ['A wool coat that falls to the knee', 'One blazer and two pairs of trousers', 'A white shirt and a satin shirt', 'A thick sweater and a fine knit', 'A knit dress and a satin dress'])]),
    ('A visit to our knitting mill', STACK, 'Makers', 'Thirty people, eleven machines and one very careful finisher.', [('p', 'Our sweaters are made in a family mill in the north of Portugal. Each piece is knitted in shape, so almost no yarn is wasted.'), ('quote', 'You can hear when a machine is unhappy. Then we stop and look.'), ('p', 'After knitting, every sweater is washed, dried flat and checked by hand under a lamp.')]),
    ('How to measure yourself', PALETTE, 'Wardrobe', 'A tape measure, two minutes and no guessing.', [('h2', 'Bust'), ('p', 'Measure around the fullest part and keep the tape level at the back.'), ('h2', 'Waist'), ('p', 'Measure the narrowest part, usually just above the navel.'), ('h2', 'Hip'), ('p', 'Stand with your feet together and measure the widest part.')]),
]
STORES = [('Brooklyn', '118 North 6th Street, Brooklyn, NY 11249', 'Monday to Saturday, 11 a.m. to 7 p.m.', '(718) 555-0164', RACK, 40.7193, -73.9601), ('Los Angeles', '1230 Abbot Kinney Boulevard, Venice, CA 90291', 'Every day, 11 a.m. to 7 p.m.', '(310) 555-0138', HANGERS, 33.9907, -118.4663), ('Portland', '1033 SW Stark Street, Portland, OR 97205', 'Monday to Saturday, 11 a.m. to 6 p.m.', '(503) 555-0175', HANGSHIRTS, 45.5222, -122.6822)]


def main():
    e = tdc.Export('placket')
    nora = e.user('Nora Lindqvist', 'Designer and founder of Placket.', 'Brooklyn, New York')
    e.tag('Lookbook', 'Whole outfits from the studio. Choose the + on a piece to see it.')
    for t, d in (('Materials', 'What our clothes are made of.'), ('Wardrobe', 'Ideas for wearing and combining.'), ('Makers', 'The people who make our clothes.')):
        e.tag(t, d)
    fields, alts = {}, {}
    for i, (title, pic, alt, words, items, first) in enumerate(LOOKS):
        post = e.post(title, [('p', words)], tags=['Lookbook'], authors=[nora], excerpt=words, image=pic, featured=first, days_ago=i * 4)
        fields[post] = {'look_items': items}
        alts[post] = alt
    for i, (title, pid, tag, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=[tag], authors=[nora], excerpt=ex, image=img(pid, 1900), days_ago=6 + i * 8)

    def page(title, slug, ex=None, blocks=(), tags=(), image=None, ago=40, **more):
        pid = e.post(title, list(blocks) or [('p', ex or title)], tags=tags, authors=[nora], kind='page', slug=slug, excerpt=ex, image=image, days_ago=ago)
        if more:
            fields[pid] = more
        return pid
    alts[page('Dresses for every day', 'split-dresses', 'Linen, jersey and satin, from breakfast to the last train.', tags=['#split'], image=S('dress-tall'), ago=20, split_link=c + 'dresses/', split_label='Shop dresses')] = 'A woman in a long orange linen dress'
    alts[page('Knits to live in', 'split-knits', 'Merino, mohair and soft cotton for the colder months.', tags=['#split'], image=S('knit'), ago=21, split_link=c + 'knitwear/', split_label='Shop knitwear')] = 'A woman in a pistachio polo sweater'
    page('Made to move with you', 'in-motion', 'Soft fabrics and room where you need it.', tags=['#motion'], image=img(GRASS, 2400), motion_link='/tag/lookbook/', motion_label='See the lookbook')
    page('Your size, on every product', 'size-guide', 'Tell us three measurements. We choose your size, mark it on every piece and show only what is in stock for you.', [('h2', 'How to measure'), ('ul', ['Bust: around the fullest part, with the tape level at the back.', 'Waist: the narrowest part, just above the navel.', 'Hip: the widest part, with your feet together.']), ('h2', 'Between two sizes?'), ('p', 'Choose the smaller size for a close fit and the larger one for coats and blazers. Returns are free of charge within 30 days.')], tags=['#sizes'], size_rows=['XS | 31-32 | 24-25 | 34-35', 'S | 33-34 | 26-27 | 36-37', 'M | 35-36 | 28-29 | 38-39', 'L | 37-39 | 30-32 | 40-42', 'XL | 40-42 | 33-35 | 43-45'])
    page('From the journal', 'journal', 'Notes on fabric, the people who make our clothes and how to wear them for longer.', tags=['#journal'], image=img(FOLDED, 900, 900), journal_photo=img(SWIRL, 900, 1000))
    for i, (title, ex, icon, blocks) in enumerate([
            ('Natural fabrics', 'Wool, linen and organic cotton. They breathe, they last and they can be repaired.', 'leaf', [('p', 'Nine out of ten pieces are made of natural or recycled fibers. The product page always shows the exact mix.'), ('p', 'We buy linen from flax grown in France and Belgium, and wool from farms that are certified for animal welfare.')]),
            ('Free repairs', 'A lost button or an open seam? Send it in and we fix it, for as long as you own it.', 'needle', [('p', 'Write to us and we send you a prepaid label. Most repairs take two weeks.'), ('p', 'Moth holes and tears cost a small fee that we agree with you before we start.')]),
            ('Small runs', 'We make each piece in small numbers and only sew it again when it is gone.', 'heart', [('p', 'That way we do not burn or throw away unsold clothes. If your size is sold out, ask us when the next run is planned.')])]):
        page(title, tdc.slugify(title), ex, blocks, tags=['#value'], ago=20 + i, value_icon=icon)
    page('Saved products', 'saved', 'Everything you marked with a heart, kept in this browser.')
    page('Shipping and returns', 'shipping', 'Orders over $100 ship free of charge and arrive within two to four business days. You can return everything within 30 days.', [('h2', 'Shipping'), ('p', 'We ship from New York every weekday. Standard shipping costs $6 below $100.'), ('h2', 'Returns'), ('p', 'Print the label from your account, put it on the box and drop it off. We refund the price within three days after the parcel arrives.')])
    page('Questions and answers', 'help', 'Our team replies every weekday from 9 a.m. to 6 p.m.', [('p', 'Send us a message and we will reply within one business day.')], tags=['#help'], answer_rows=['How do I find my size? | Choose "Find your size" at the top of the page and enter your measurements. We mark your size on every product.', 'When will my order arrive? | Within two to four business days. You receive a link to follow the parcel.', 'How do I return a piece? | Print the label from your account and drop the parcel off within 30 days. Returns are free of charge.', 'Do you repair clothes? | Yes. We sew on buttons and close seams for free, for as long as you own the piece.', 'My size is sold out. Will it come back? | Often it does. Write to us and we tell you when the next run is planned.'])
    page('Our stores', 'stores', 'Three stores with everything from the website to try on.', [('p', 'All stores offer free alterations of hems and sleeves.')], tags=['#stores'], boutique_rows=[f'{n} | {a} | {t} | {ph} | {img(pid, 900, 720)}' for n, a, t, ph, pid, *_ in STORES])
    page('Contact', 'contact', 'We reply within one business day.', [('p', 'For questions about an order, please have your order number ready. We are happy to measure a piece for you or to help you combine an outfit.')])
    page('About Placket', 'about-us', 'Clothes for women who own fewer of them.', [('p', 'A placket is the strip of fabric that holds the buttons of a shirt. Nobody notices it until it is badly made.'), ('p', 'Nora Lindqvist founded Placket in 2017 with four shirts. Today we make about forty pieces a year, still with the same rule: every detail that you do not see has to be as good as the ones you do.'), ('h2', 'Where our clothes are made'), ('ul', ['Shirts and dresses in Portugal', 'Knitwear in the north of Portugal', 'Coats and blazers in Romania'])], image=img(TWINS, 2200))
    page('Privacy policy', 'privacy', None, [('p', 'This is sample text. Replace it with your own privacy policy before you open the store.')])
    page('Terms of service', 'terms', None, [('p', 'This is sample text. Replace it with your own terms before you open the store.')])

    for k, v in (('title', 'Placket'), ('description', 'Womenswear in natural fabrics, made in small runs and repaired for free.'), ('facebook', 'placket'), ('instagram', 'placket'), ('twitter', '@placket')):
        e.setting(k, v)
    e.setting('navigation', [{'label': 'New', 'url': c + 'new-in/'}, {'label': 'Clothing', 'url': '/shop/'}, {'label': 'Lookbook', 'url': '/tag/lookbook/'}, {'label': 'About', 'url': '/about-us/'}, {'label': 'Sale', 'url': c + 'sale/'}], kind='array')
    e.menu('secondary_navigation', [('Privacy policy', '/privacy/'), ('Terms of service', '/terms/')])

    def coll(handle, title, text, image='', parent='', tag=None):
        return {'handle': handle, 'title': title, 'description': text, 'image': image, 'sort': 'manual', 'match_all': True, 'parent': parent, 'rules': [{'field': 'tag', 'op': 'equals', 'value': tag or handle}]}
    link = lambda label, url, image='', desc='': {'label': label, 'url': url if url.startswith('/') else f'{c}{url}/', 'image': image, 'desc': desc}
    links = lambda i, title, ls, span=1, style='list': {'id': i, 'kind': 'links', 'title': title, 'list_style': style, 'span': span, 'links': ls}
    shot = lambda h, pic: link(BY[h][1], f'{sp}{h}/', pic if '/' in pic else P(pic), f'${BY[h][3]}')
    pin = lambda x, y, h: f'{x}% {y}% | {BY[h][1]} | {sp}{h}/'
    common = {'motion': {'effect': 'fade', 'speed': 900, 'autoplay': True, 'delay': 8000, 'pause_hover': True, 'loop': True}, 'nav': {'arrows': 'none', 'dots': 'dots', 'progress': False, 'pause': False, 'keyboard': True, 'drag': True}}
    e.vuuut = {
        'title': 'Fashion store',
        'description': 'A womenswear store with 36 pieces in five sizes, two sliders with products marked in the photos, mega menus, a size finder, six looks to shop, a journal, stores with a map and two discount codes.',
        'tools': [], 'theme_settings': {},
        'collections': [
            coll('wardrobe', 'The wardrobe', 'Everything we make.', tag='essentials'),
            coll('coats-and-blazers', 'Coats and blazers', 'Wool, velvet and linen, cut with room for a sweater.', P('camel-coat'), 'wardrobe'), coll('dresses', 'Dresses', 'From a T-shirt dress to black satin.', P('swing-dress-cobalt'), 'wardrobe'), coll('trousers', 'Trousers', 'Wide, flared and straight.', P('wide-trousers'), 'wardrobe'), coll('knitwear', 'Knitwear', 'Merino, mohair and cotton.', P('fine-knit-2'), 'wardrobe'), coll('shirts', 'Shirts', 'Poplin, satin and denim.', P('satin-shirt'), 'wardrobe'), coll('skirts', 'Skirts', 'Two lengths, many ways to wear them.', P('striped-skirt'), 'wardrobe'),
            coll('essentials', 'Everyday essentials', 'The pieces that our customers wear most.'), coll('new-in', 'New this month', 'Fresh from the studio.', P('wrap-coat'), tag='new'), coll('sale', 'Sale', 'The last pieces of the season at a lower price.', P('boxy-blazer')),
            coll('edits', 'Edits', 'Small collections for one occasion.', tag='linen'), coll('linen', 'The linen edit', 'Cool in summer, a warm layer in winter.', P('smock-dress-sage'), 'edits'), coll('workwear', 'For work', 'Tailoring that does not feel like it.', P('soft-blazer-2'), 'edits'), coll('weekend', 'For the weekend', 'Denim, jersey and soft knits.', S('mustard'), 'edits'), coll('event', 'For the evening', 'Satin, velvet and a little drama.', P('draped-dress'), 'edits'), coll('winter-coats', 'Winter coats', 'Four coats, four ways to stay warm.', S('camel'), 'edits', 'outer'), coll('new-colors', 'Color, please', 'Dresses and skirts that nobody overlooks.', S('dresses'), 'edits', 'essentials')],
        'sliders': [
            {'name': 'Placket hero', 'data': {'kind': 'slider', 'layout': {'width': 'full', 'height': 'fixed', 'height_px': 860, 'height_px_m': 640, 'radius': 0, 'per_view': 1, 'per_view_t': 1, 'per_view_m': 1, 'gap': 0}, **common,
                'style': {'tone': 'light', 'accent': '#a63d22', 'font': 'inherit', 'size': 'xl', 'overlay': 20, 'overlay_color': '#241f1c', 'overlay_kind': 'bottom', 'position': 'bottom-left', 'align': 'left', 'content_width': 640, 'card': 'overlay'},
                'slides': [
                    {'id': 'h1', 'image': S('trio'), 'focus': 'top', 'alt': LOOKS[4][2], 'heading': 'Cut for real days', 'text': 'Coats, blazers and dresses in wool and linen, made in small runs.', 'button': 'Shop new pieces', 'url': c + 'new-in/', 'pins': '\n'.join([pin(27, 50, 'wrap-coat'), pin(61, 62, 'ivory-blazer'), pin(82, 54, 'rib-dress')])},
                    {'id': 'h2', 'image': S('camel'), 'focus': 'top', 'alt': 'A woman walks past in a camel coat and an olive knit dress, seen three times', 'heading': 'One coat, all winter', 'text': 'Heavy wool that falls to the knee, with pockets for cold hands.', 'button': 'Shop coats', 'url': c + 'winter-coats/', 'pins': '\n'.join([pin(27, 40, 'camel-coat'), pin(49, 62, 'olive-knit-dress')])},
                    {'id': 'h3', 'image': S('dresses'), 'focus': 'top', 'alt': 'Three women in a green dress, an orange dress and a striped skirt', 'heading': 'Color for gray months', 'text': 'Linen and cotton in shades that do the talking.', 'button': 'Shop dresses', 'url': c + 'dresses/', 'pins': '\n'.join([pin(23, 40, 'swing-dress'), pin(50, 48, 'linen-tunic-dress'), pin(77, 32, 'fine-knit'), pin(81, 52, 'striped-wrap-skirt')])},
                ]}},
            {'name': 'Placket stories', 'data': {'kind': 'slider', 'layout': {'width': 'full', 'height': 'fixed', 'height_px': 650, 'height_px_m': 520, 'radius': 0, 'per_view': 1, 'per_view_t': 1, 'per_view_m': 1, 'gap': 0}, **common,
                'style': {'tone': 'light', 'accent': '#a63d22', 'font': 'inherit', 'size': 'lg', 'overlay': 34, 'overlay_color': '#241f1c', 'overlay_kind': 'full', 'position': 'center', 'align': 'center', 'content_width': 760, 'card': 'overlay'},
                'slides': [
                    {'id': 's1', 'image': img(WINDOW, 2200), 'focus': 'top', 'alt': 'A woman in a pale knit set looks out of a window', 'heading': 'Easy to wear, hard to take off', 'text': 'Soft knits in cotton and merino for slow mornings.', 'button': 'Shop knitwear', 'url': c + 'knitwear/'},
                    {'id': 's2', 'image': img(SOFA, 2200), 'focus': 'top', 'alt': 'A woman in a linen dress sits on a white sofa', 'heading': 'Linen all year', 'text': 'Cool in July, a light layer in January.', 'button': 'Shop linen', 'url': c + 'linen/'},
                ]}}],
        'mega_menus': [{'name': 'Placket menu', 'primary': True, 'data': {
            'settings': {'look': 'classic', 'width': 'full', 'max_width': 1600, 'radius': 0, 'shadow': 'soft', 'top_hover': 'none', 'animation': 'fade', 'breakpoint': 1000, 'gap': 26},
            'items': [
                {'id': 'new', 'label': 'New', 'url': c + 'new-in/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('n', 'New', [link('All new pieces', 'new-in'), link('Coats and blazers', 'coats-and-blazers'), link('Knitwear', 'knitwear'), link('Dresses', 'dresses')]),
                    links('np', '', [shot('wrap-coat', 'wrap-coat'), shot('velvet-blazer', 'velvet-blazer'), shot('cable-knit', 'cable-knit'), shot('satin-tie-shirt', 'satin-shirt')], span=4, style='photos')]}},
                {'id': 'clothing', 'label': 'Clothing', 'url': '/shop/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('c1', 'Shop by type', [link('Coats and blazers', 'coats-and-blazers'), link('Dresses', 'dresses'), link('Trousers', 'trousers'), link('Skirts', 'skirts'), link('Knitwear', 'knitwear'), link('Shirts', 'shirts'), link('Everything', '/shop/')]),
                    links('c2', 'Shop by occasion', [link('For work', 'workwear'), link('For the weekend', 'weekend'), link('For the evening', 'event'), link('The linen edit', 'linen'), link('Everyday essentials', 'essentials')]),
                    links('c3', '', [link('Dresses', 'dresses', P('swing-dress-wine'), 'Linen, jersey and satin'), link('Trousers', 'trousers', P('kick-flares'), 'Wide, flared and straight'), link('Winter coats', 'winter-coats', P('camel-coat-2'), 'Heavy wool, deep pockets')], span=3, style='photos')]}},
                {'id': 'lookbook', 'label': 'Lookbook', 'url': '/tag/lookbook/', 'kind': 'mega', 'panel': {'columns': 1, 'blocks': [links('l', '', [link(t, f'/{tdc.slugify(t)}/', pic, f'{len(items)} pieces') for t, pic, _, _, items, _ in (LOOKS[0], LOOKS[1], LOOKS[2], LOOKS[3], LOOKS[5])], style='photos')]}},
                {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'mega', 'panel': {'columns': 5, 'blocks': [
                    links('a', 'Placket', [link('Our story', '/about-us/'), link('Natural fabrics', '/natural-fabrics/'), link('Free repairs', '/free-repairs/'), link('Small runs', '/small-runs/')]),
                    links('ap', '', [link('Journal', '/journal/', img(FOLDED, 800, 600), 'Notes on fabric and makers'), link('Stores', '/stores/', img(RACK, 800, 600), 'Brooklyn, Los Angeles and Portland'), link('Size guide', '/size-guide/', img(PALETTE, 800, 600), 'Find your size in a minute')], span=4, style='photos')]}},
                {'id': 'sale', 'label': 'Sale', 'url': c + 'sale/', 'kind': 'link'}]}}],
        'maps': [{'name': 'Stores', 'slug': 'stores', 'height': 460, 'zoom': 0, 'pin': 'dark', 'places': [{'title': n, 'latitude': la, 'longitude': lo, 'address': a, 'phone': ph, 'url': '/stores/'} for n, a, t, ph, _, la, lo in STORES]}],
        'menus': [
            {'name': 'Toolbar', 'slug': 'toolbar', 'items': [{'label': 'Free repairs', 'url': '/free-repairs/'}, {'label': 'Stores', 'url': '/stores/'}, {'label': 'Shipping and returns', 'url': '/shipping/'}, {'label': 'Contact', 'url': '/contact/'}]},
            {'name': 'Footer: shop', 'slug': 'footer-shop', 'items': [{'label': 'New this month', 'url': c + 'new-in/'}, {'label': 'Coats and blazers', 'url': c + 'coats-and-blazers/'}, {'label': 'Dresses', 'url': c + 'dresses/'}, {'label': 'Trousers', 'url': c + 'trousers/'}, {'label': 'Knitwear', 'url': c + 'knitwear/'}, {'label': 'Sale', 'url': c + 'sale/'}]},
            {'name': 'Footer: company', 'slug': 'footer-company', 'items': [{'label': 'Our story', 'url': '/about-us/'}, {'label': 'Lookbook', 'url': '/tag/lookbook/'}, {'label': 'Journal', 'url': '/journal/'}, {'label': 'Stores', 'url': '/stores/'}]},
            {'name': 'Footer: help', 'slug': 'footer-help', 'items': [{'label': 'Your orders', 'url': '/shop/dashboard/'}, {'label': 'Questions and answers', 'url': '/help/'}, {'label': 'Shipping and returns', 'url': '/shipping/'}, {'label': 'Size guide', 'url': '/size-guide/'}, {'label': 'Contact', 'url': '/contact/'}]}],
        'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'Subject', False, ['Sizes and fit', 'My order', 'A repair', 'Something else']), ('textarea', 'Message', True, []))]}],
        'discounts': [{'code': 'HELLO10', 'kind': 'percent', 'value': 10, 'min_subtotal_cents': 0, 'once': True}, {'code': 'LAYERS15', 'kind': 'percent', 'value': 15, 'min_subtotal_cents': 30000}],
        'popups': [{'name': 'Newsletter', 'kind': 'slide_in', 'heading': 'Letters from the studio', 'body': 'New pieces, how they are made and early access to the sale. Twice a month.', 'button_label': 'Subscribe', 'success_message': 'Thank you. Please check your inbox to confirm your address.', 'email': True, 'after_seconds': 30, 'every_days': 30}],
    }
    e.write()
    demo = os.path.join(tdc.ROOT, 'placket', 'demo')
    products(os.path.join(demo, 'placket-products.csv'))
    path = os.path.join(demo, 'placket-demo.json')
    data = json.load(open(path))
    db = data['db'][0]['data']
    for p in db['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    for pid, alt in alts.items():
        db['posts_meta'].append({'id': tdc.oid('placket', 'alt', pid), 'post_id': pid, 'feature_image_alt': alt})
    json.dump(data, open(path, 'w'), ensure_ascii=False, indent=1)

    def field(key, label, kind='text', example='', help=''):
        return {'key': key, 'label': label, 'type': kind, 'placeholder': example, **({'help': help} if help else {})}

    def group(name, text, tag, fs, where='page'):
        return {'name': name, 'description': text, 'location': where, 'tag': tag, 'themes': ['placket'], 'fields': fs}
    line = 'One per line, the parts separated by |.'
    groups = [
        group('Look (Placket)', 'The products in the photo. For posts tagged Lookbook; the featured one is on the homepage.', 'lookbook', [field('look_items', 'Products', 'list', 'camel-coat | 66% 58%', 'The last part of the product address, then its point on the photo from the left and from the top.')], 'post'),
        group('Two photos', 'Two large photos on the homepage. For pages tagged #split.', 'hash-split', [field('split_link', 'Address', example='/shop/collections/dresses/'), field('split_label', 'Button', example='Shop dresses')]),
        group('Wide photo', 'For the page /in-motion/, tagged #motion. The feature image is the photo.', 'hash-motion', [field('motion_film', 'Film', example='https://…/film.mp4', help='Optional. Plays without sound in place of the photo.'), field('motion_link', 'Button address', example='/tag/lookbook/'), field('motion_label', 'Button', example='See the lookbook')]),
        group('Sizes', 'For the page /size-guide/, tagged #sizes. The size finder reads the same list.', 'hash-sizes', [field('size_rows', 'Sizes', 'list', 'S | 33-34 | 26-27 | 36-37', 'Size, bust, waist and hip in inches, separated by |.')]),
        group('Journal', 'For the page /journal/, tagged #journal.', 'hash-journal', [field('journal_photo', 'Second photo on the homepage', 'image')]),
        group('Value', 'Three short texts at the end of the homepage. For pages tagged #value.', 'hash-value', [field('value_icon', 'Icon', example='leaf', help='leaf, needle, heart, truck, recycle, shield, star or people')]),
        group('Questions (Placket)', 'For the page /help/, tagged #help.', 'hash-help', [field('answer_rows', 'Questions', 'list', 'How do I find my size? | Enter your measurements once.', line)]),
        group('Stores (Placket)', 'For the page /stores/, tagged #stores.', 'hash-stores', [field('boutique_rows', 'Stores', 'list', 'Brooklyn | 118 North 6th Street | 11 a.m. to 7 p.m. | (718) 555-0164 | https://…/photo.jpg', line)]),
    ]
    json.dump({'groups': groups}, open(os.path.join(demo, 'custom-fields.json'), 'w'), ensure_ascii=False, indent=2)


if __name__ == '__main__':
    main()
