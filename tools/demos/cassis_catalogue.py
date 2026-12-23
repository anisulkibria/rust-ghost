"""The products of the Cassis demo store: what they are, what they cost and how
each one is drawn. Read by cassis-demo.py (the CSV and the export) and by
cassis-studio/render.py (the pictures)."""

GOLD, ROSE, SILVER, INK = 0xd9b98a, 0xd8a48f, 0xd4d6d9, 0x1c1417
BERRY = '#8b1e45'
WHITE = '#ffffff'

LIP = {'Cassis': '#6f1531', 'Cherry': '#b3202f', 'Dusty Rose': '#bb6a6c', 'Cinnamon': '#96503c', 'Apricot': '#dd7f63'}
SHEER = {'Cherry': '#cf3b46', 'Dusty Rose': '#cf7f82', 'Apricot': '#ea8f70', 'Cassis': '#8b2346'}
CHEEK = {'Dusty Rose': '#cf6a72', 'Apricot': '#e2866a', 'Cinnamon': '#a95a47', 'Cassis': '#93304f'}
SKIN = {'Ivory': '#efcdb0', 'Sand': '#dfae88', 'Honey': '#c68c61', 'Mocha': '#8a5539', 'Espresso': '#573324'}


def label(name, size, ink=WHITE, **more):
    return {'ink': ink, 'name': name, 'size': size, **more}


# handle, title, type, line, price, before, {option: {value: price change or color}}, drawing(value), tags, use, texture, text, how to use, ingredients
def P(handle, title, kind, line, price, before, option, draw, tags, skin, step, text, how, inside, view=None):
    return dict(handle=handle, title=title, kind=kind, line=line, price=price, before=before, option=option, draw=draw, tags=tags, skin=skin, step=step, text=text, how=how, inside=inside, view=view or {})


SIZES = lambda **k: ('Size', {n.replace('_', ' '): v for n, v in k.items()})
PRODUCTS = [
    P('milk-toner', 'Milk Toner', 'Toner', 'Softening toner with oat milk', 28, 0, ('Size', {'120 ml': 0, '200 ml': 12}),
      lambda v: {'kind': 'bottle', 'body': '#ecdfd2', 'see': 1, 'label': label('Milk Toner', v, '#5a3a30')}, 'new best-seller', 'dry sensitive redness', 2,
      'A milky toner that softens the skin after cleansing and prepares it for serum. It contains no alcohol and no perfume.', 'Pour a small amount into your hands and press it into clean skin, morning and evening.', 'Oat milk, glycerin, panthenol, allantoin'),
    P('lip-gloss-oil', 'Lip Gloss Oil', 'Lip', 'Shiny lip oil that is not sticky', 24, 30, ('Color', SHEER),
      lambda v: {'kind': 'gloss', 'shade': SHEER[v]}, 'sale best-seller', 'dry', 5, 'A light oil with the shine of a gloss. It cares for the lips and leaves a sheer color.', 'Apply one layer for a soft shine or two for more color.', 'Rosehip oil, jojoba oil, vitamin E'),
    P('body-oil', 'The Body Oil', 'Body', 'Dry oil for the whole body', 39, 0, ('Size', {'50 ml': 0, '100 ml': 21}),
      lambda v: {'kind': 'dropper', 'r': 21, 'h': 66, 'glass': '#33401f', 'liquid': '#4a5a26', 'see': .8, 'cap': INK, 'bulb': 0x1c1417, 'label': label('The Body Oil', v)}, 'best-seller', 'dry', 6, 'A dry oil that absorbs quickly and leaves the skin smooth. The scent is light and slightly herbal.', 'Massage a few drops into damp skin after the shower.', 'Olive squalane, sunflower oil, rosemary extract'),
    P('lift-mascara', 'Lift Mascara', 'Eyes', 'Lengthening mascara', 27, 34, ('Color', {'Black': '#1a1416', 'Brown': '#4a2f24'}),
      lambda v: {'kind': 'mascara', 'body': SILVER if v == 'Black' else 0xc9a48c}, 'sale new', 'sensitive', 5, 'A fine brush separates and lifts each lash. The mascara lasts all day and comes off with warm water.', 'Move the brush from the roots to the tips. Repeat while the first layer is still soft.', 'Rice bran wax, panthenol, mineral pigments'),
    P('soft-gel-cleanser', 'Soft Gel Cleanser', 'Cleanser', 'Daily cleanser for every skin type', 24, 0, ('Size', {'150 ml': 0, '300 ml': 14}),
      lambda v: {'kind': 'pump', 'body': '#5a2413', 'label': label('Soft Gel|Cleanser', v)}, 'best-seller', 'oily sensitive redness', 1, 'A gentle gel that removes sunscreen and makeup without drying the skin.', 'Massage onto damp skin for one minute and rinse with lukewarm water.', 'Coconut glucoside, aloe vera, chamomile extract'),
    P('hand-cream', 'The Hand Cream', 'Body', 'Rich hand cream in a metal tube', 18, 22, None,
      lambda v: {'kind': 'tube', 'body': '#d8d9dc', 'foil': True, 'cap': INK, 'label': label('Hand Cream', '75 ml', '#1c1417')}, 'sale', 'dry', 6, 'A rich cream for dry hands. It absorbs within a minute and does not leave a greasy film.', 'Apply after washing your hands and as often as you like.', 'Shea butter, glycerin, almond oil'),
    P('lip-butter', 'Lip Butter', 'Lip', 'Caring balm with a hint of color', 19, 0, ('Color', {'Apricot': '#ee8a66', 'Dusty Rose': '#d98287', 'Cherry': '#c33a48'}),
      lambda v: {'kind': 'tube', 'w': 24, 'h': 74, 'c': 26, 'body': {'Apricot': '#ee8a66', 'Dusty Rose': '#d98287', 'Cherry': '#c33a48'}[v], 'cap': {'Apricot': 0xf3a98d, 'Dusty Rose': 0xe6a5a8, 'Cherry': 0xd4606b}[v], 'label': label('Lip Butter', '10 ml', big=1.2)}, 'new', 'dry sensitive', 5, 'A soft balm that melts on the lips and keeps them supple for hours. Three sheer colors.', 'Apply directly from the tube whenever your lips feel dry.', 'Shea butter, mango butter, vitamin E'),
    P('soft-blush', 'Soft Blush', 'Face', 'Powder blush with a natural finish', 32, 0, ('Color', CHEEK),
      lambda v: {'kind': 'compact', 'shade': CHEEK[v]}, 'best-seller', '', 5, 'A silky powder blush that is easy to build up. The compact has a large mirror.', 'Smile and sweep the color from the cheeks towards the temples.', 'Mica, squalane, mineral pigments', {'el': .42}),
    P('dew-serum', 'Dew Serum', 'Serum', 'Vitamin C serum for a fresh complexion', 38, 0, ('Size', {'30 ml': 0, '50 ml': 18}),
      lambda v: {'kind': 'dropper', 'glass': '#8a3c12', 'liquid': '#a34a18', 'see': .55, 'cap': GOLD, 'label': label('Dew Serum', v)}, 'best-seller featured', 'dull lines', 3, 'A light serum with a stable form of vitamin C. The skin looks fresh and even.', 'Press three drops into clean skin in the morning. Follow with sunscreen.', 'Vitamin C, hyaluronic acid, ferulic acid'),
    P('cloud-cream', 'Cloud Cream', 'Moisturizer', 'Light cream with 24-hour moisture', 42, 0, ('Size', {'50 ml': 0, '100 ml': 24}),
      lambda v: {'kind': 'jar', 'body': '#f3d3cd', 'label': label('Cloud Cream', v, BERRY)}, 'new best-seller', 'dry sensitive', 4, 'A whipped cream that absorbs quickly and keeps the skin supple all day.', 'Apply to the face and neck as the last step of your evening routine.', 'Ceramides, squalane, hyaluronic acid'),
    P('mineral-sun-veil', 'Mineral Sun Veil', 'Sunscreen', 'Tinted mineral sunscreen, SPF 50', 32, 0, ('Color', {k: SKIN[k] for k in ('Ivory', 'Sand', 'Honey', 'Mocha')}),
      lambda v: {'kind': 'tube', 'body': {'Ivory': '#e2b695', 'Sand': '#cf9770', 'Honey': '#b0714c', 'Mocha': '#7b4a34'}[v], 'label': label('Mineral|Sun Veil', 'SPF 50, 50 ml', '#6b4630' if v == 'Ivory' else WHITE)}, 'new', 'sensitive redness', 4, 'A mineral sunscreen with a light tint. It feels like a day cream and leaves no white film.', 'Apply generously 15 minutes before you go out and renew every two hours.', 'Zinc oxide, niacinamide, green tea extract'),
    P('velvet-lipstick', 'Velvet Lipstick', 'Lip', 'Matte lipstick that feels soft', 26, 0, ('Color', LIP),
      lambda v: {'kind': 'lipstick', 'shade': LIP[v]}, 'best-seller featured', '', 5, 'Strong color with a soft, matte finish. The lipstick does not dry out the lips.', 'Start in the middle of the lips and follow the outline to the corners.', 'Castor oil, candelilla wax, mineral pigments'),
    P('skin-tint', 'Skin Tint', 'Face', 'Light foundation in five shades', 39, 0, ('Color', SKIN),
      lambda v: {'kind': 'square', 'liquid': SKIN[v], 'label': label('Skin Tint', '30 ml', '#6b4630' if v == 'Ivory' else WHITE)}, 'new', 'dull', 5, 'A light foundation that evens the skin and still lets it look like skin.', 'Blend a small amount with your fingers or a brush, starting in the middle of the face.', 'Squalane, glycerin, mineral pigments'),
    P('night-retinol', 'Night Retinol', 'Moisturizer', 'Night cream with gentle retinol', 48, 60, None,
      lambda v: {'kind': 'jar', 'r': 32, 'h': 36, 'body': '#e8b69c', 'lid': ROSE, 'label': label('Night Retinol', '50 ml', '#6d3526')}, 'sale', 'lines dull', 4, 'A night cream with a slow-release retinol. Suitable for people who are new to retinol.', 'Use it every other evening at first. Always wear sunscreen the next day.', 'Retinol, ceramides, bisabolol'),
    P('green-tea-serum', 'Green Tea Serum', 'Serum', 'Calming serum in two phases', 34, 0, ('Size', {'30 ml': 0, '50 ml': 16}),
      lambda v: {'kind': 'bottle', 'r': 15, 'h': 88, 'ch': 32, 'cr': 14.2, 'mat': None, 'body': '#b4c1a3', 'see': 1, 'label': label('Green Tea|Serum', v, '#33401f')}, 'new', 'redness sensitive oily', 3, 'Green tea water and a light oil, mixed fresh each time. It calms the skin and reduces shine.', 'Shake well and apply two pumps before your moisturizer.', 'Green tea water, niacinamide, squalane'),
    P('cleansing-oil', 'Cleansing Oil', 'Cleanser', 'Removes makeup and sunscreen', 32, 40, None,
      lambda v: {'kind': 'pump', 'r': 23, 'h': 104, 'body': '#d99a2b', 'cap': 0xf4efec, 'label': label('Cleansing Oil', '150 ml')}, 'sale best-seller', 'dry dull', 1, 'A light oil that dissolves makeup and sunscreen and rinses off with water.', 'Massage onto dry skin, add a little water and rinse.', 'Sunflower oil, rice bran oil, vitamin E'),
    P('rose-clay-mask', 'Rose Clay Mask', 'Mask', 'Clarifying mask, once a week', 26, 0, None,
      lambda v: {'kind': 'tube', 'body': '#dba0a0', 'cap': 0xf4efec, 'label': label('Rose Clay|Mask', '75 ml', '#7a2f3f')}, '', 'oily', 3, 'A soft clay mask that clears the pores without drying the skin.', 'Leave on for ten minutes and rinse with lukewarm water.', 'Pink clay, rose water, glycerin'),
    P('eye-cream', 'Eye Cream', 'Moisturizer', 'Cooling cream for the eye area', 36, 0, None,
      lambda v: {'kind': 'jar', 'r': 24, 'h': 26, 'body': '#cfdcdf', 'lid': SILVER, 'label': label('Eye Cream', '15 ml', '#2e3f45', big=1.3)}, '', 'lines dry', 4, 'A light cream that cools and smooths the skin around the eyes.', 'Tap a small amount around the eyes with your ring finger.', 'Caffeine, peptides, cucumber extract'),
    P('setting-powder', 'Setting Powder', 'Face', 'Loose powder for a soft finish', 34, 0, None,
      lambda v: {'kind': 'powder', 'shade': '#f3d9c8'}, '', 'oily', 5, 'A fine loose powder that sets makeup and reduces shine without looking heavy.', 'Sweep over the face with a large brush after your foundation.', 'Rice starch, silica, vitamin E', {'el': .34}),
    P('brow-pencil', 'Brow Pencil', 'Eyes', 'Fine pencil for natural brows', 18, 0, ('Color', {'Mocha': '#6d4632', 'Espresso': '#3d261c', 'Sand': '#a98260'}),
      lambda v: {'kind': 'pencil', 'shade': {'Mocha': '#6d4632', 'Espresso': '#3d261c', 'Sand': '#a98260'}[v]}, '', '', 5, 'A fine, firm pencil for single hairs. The color stays in place all day.', 'Draw short strokes in the direction of the hair and brush through.', 'Candelilla wax, jojoba oil, mineral pigments'),
    P('powder-brush', 'Powder Brush', 'Tools', 'Large, soft brush', 36, 0, None, lambda v: {'kind': 'brush'}, '', '', 5, 'A full brush with soft vegan fibers for powder, blush and bronzer.', 'Wash once a week with mild soap and dry flat.', 'Vegan fibers, birch wood, aluminum'),
    P('gua-sha', 'Gua Sha', 'Tools', 'Massage stone for the face', 22, 0, ('Color', {'Rose': '#eab6b8', 'Jade': '#a9c9ae'}),
      lambda v: {'kind': 'stone', 'body': {'Rose': '#eab6b8', 'Jade': '#a9c9ae'}[v]}, 'new', 'dull lines', 6, 'A smooth, cool stone for a relaxing face massage.', 'Apply a few drops of oil and move the stone gently from the middle of the face outwards.', 'Natural stone'),
    P('daily-routine-set', 'Daily Routine Set', 'Sets', 'Cleanser, toner and cream', 79, 94, None,
      lambda v: {'kind': 'group', 'items': [['pump', {'body': '#5a2413', 'label': label('Soft Gel|Cleanser', '150 ml')}, -54, -12], ['bottle', {'body': '#ecdfd2', 'see': 1, 'label': label('Milk Toner', '120 ml', '#5a3a30')}, -2, 2], ['jar', {'body': '#f3d3cd', 'label': label('Cloud Cream', '50 ml', BERRY)}, 58, 16]]}, 'sale best-seller', 'dry sensitive', 6, 'Three products for a complete routine: Soft Gel Cleanser, Milk Toner and Cloud Cream.', 'Cleanse, apply the toner and finish with the cream, morning and evening.', 'See the individual products', {'fitx': 1.18}),
    P('lip-trio', 'Lip Trio', 'Sets', 'Three lip products in one box', 58, 69, None,
      lambda v: {'kind': 'group', 'items': [['tube', {'w': 24, 'h': 74, 'c': 26, 'body': '#ee8a66', 'cap': 0xf3a98d, 'label': label('Lip Butter', '10 ml', big=1.2)}, -46, -4], ['gloss', {'shade': '#cf3b46'}, 0, 4], ['lipstick', {'shade': '#6f1531'}, 54, 10]]}, 'sale', '', 6, 'Lip Butter in Apricot, Lip Gloss Oil in Cherry and Velvet Lipstick in Cassis.', 'Wear each one alone or the gloss over the lipstick.', 'See the individual products', {'fitx': 1.18}),
    P('travel-minis', 'Travel Minis', 'Sets', 'Four small sizes for the road', 45, 0, None,
      lambda v: {'kind': 'group', 'items': [['pump', {'r': 17, 'h': 70, 'body': '#5a2413', 'label': label('Soft Gel|Cleanser', '30 ml')}, -58, -4], ['bottle', {'r': 14, 'h': 62, 'ch': 24, 'body': '#ecdfd2', 'see': 1, 'label': label('Milk Toner', '30 ml', '#5a3a30')}, -18, 4], ['dropper', {'r': 13, 'h': 44, 'glass': '#8a3c12', 'liquid': '#a34a18', 'see': .55, 'label': label('Dew Serum', '10 ml')}, 18, 10], ['jar', {'r': 20, 'h': 22, 'body': '#f3d3cd', 'label': label('Cloud Cream', '15 ml', BERRY)}, 58, 16]]}, 'new', 'dry sensitive', 6, 'Cleanser, toner, serum and cream in sizes that fit in your hand luggage.', 'Use them like the large sizes.', 'See the individual products', {'fitx': 1.18}),
]
BY = {p['handle']: p for p in PRODUCTS}


def slug(v):
    return v.lower().replace(' ', '-')


def draw(handle, value=None):
    p = BY[handle]
    v = value or (next(iter(p['option'][1])) if p['option'] else None)
    return {k: x for k, x in p['draw'](v).items() if x is not None}


def picture(handle, value=None):
    """The file of a product, or of one of its colors."""
    p = BY[handle]
    if p['option'] and p['option'][0] == 'Color':
        return f'{handle}-{slug(value or next(iter(p["option"][1])))}'
    return handle


def item(handle, x, z, value=None, ry=0, y=0, s=1):
    d = draw(handle, value)
    return [d.pop('kind'), d, x, z, ry, y, s]


def scene(items, floor, wall, blocks, **v):
    return {'kind': 'group', 'items': items}, {'floor': floor, 'wall': wall, 'blocks': blocks, 'el': .07, **v}


SCENES = {  # name: (group, view, width, height)
    'hero': (*scene([item('soft-gel-cleanser', 22, -16, y=0), item('milk-toner', 76, 6, y=22), item('dew-serum', 122, 26), item('cloud-cream', 176, -2, y=14)], '#d99aa2', '#dfa6ad', [['cyl', 76, 0, 6, 27, 22, 0, '#cc858f'], ['cyl', 176, 0, -2, 46, 14, 0, '#e6b5ba'], ['ball', -8, 12, 44, 12, 0, 0, '#a2203f'], ['ball', 222, 8, 52, 8, 0, 0, '#a2203f']], fit=1, span=206, at=[34, 74, 0]), 2476, 1158),
    'set': (*scene([item('mineral-sun-veil', -44, 0, 'Honey', y=40, ry=.15), item('velvet-lipstick', 40, 34, 'Dusty Rose', y=0), item('lip-butter', 34, -30, 'Dusty Rose', y=72)], '#e3a0a4', '#e9b0b3', [['cyl', -44, 0, 0, 40, 40, 0, '#d98a90'], ['cyl', 34, 0, -30, 44, 72, 0, '#efc4c4'], ['ball', -86, 17, 52, 17, 0, 0, '#a2203f'], ['ball', 88, 11, 60, 11, 0, 0, '#a2203f'], ['arch', 0, 0, -130, 210, 270, 20, '#dc9197']], fit=1.42, span=250), 1240, 1500),
    'party': (*scene([item('velvet-lipstick', -44, 10, 'Cherry', y=36), item('soft-blush', 44, 30, 'Cassis', ry=-.3), item('lip-gloss-oil', 8, -44, 'Cassis', y=64)], '#7c1a35', '#8d2340', [['cyl', -44, 0, 10, 42, 36, 0, '#9c2c4a'], ['cyl', 8, 0, -44, 40, 64, 0, '#6b1329'], ['ball', -92, 13, 60, 13, 0, 0, '#d9b98a'], ['ball', 96, 9, 76, 9, 0, 0, '#d9b98a'], ['ball', -14, 7, 74, 7, 0, 0, '#d9b98a']], fit=1.45, drop=-.17, span=212, env=.8), 1240, 1500),
    'cream': (*scene([['jar', {'body': '#f3d3cd', 'open': True, 'cream': '#fbf1ea', 'label': label('Cloud Cream', '50 ml', BERRY)}, -14, 0, 0, 34, 1]], '#e6bfb2', '#ebcabd', [['cyl', 0, 0, -4, 82, 34, 0, '#dcaea0'], ['arch', 0, 0, -120, 190, 250, 20, '#e0b4a6'], ['ball', -92, 13, 60, 13, 0, 0, '#a2203f']], fit=1.4, el=.2, span=235, drop=.08), 1200, 1600),
    'peach': (*scene([item('dew-serum', 0, 0, y=26)], '#f0a583', '#f3b497', [['cyl', 0, 0, 0, 46, 26, 0, '#e98f68'], ['ball', -60, 25, 26, 25, 0, 0, '#ee8450'], ['ball', 58, 16, 44, 16, 0, 0, '#ee8450']], fit=1.5), 1200, 1040),
    'blush': (*scene([item('soft-blush', -40, 0, 'Dusty Rose', ry=.35), item('soft-blush', 42, 26, 'Apricot', ry=-.3)], '#e8b5b3', '#ecc3c0', [], fit=1.5, el=.24), 1200, 1040),
    'body': (*scene([item('body-oil', -30, 0, y=20), item('hand-cream', 34, 10)], '#b9bea0', '#c6cab0', [['box', -30, 0, 0, 70, 20, 60, '#a5ab8a']], fit=1.4), 1200, 1040),
    'routine': (*scene([item('soft-gel-cleanser', -72, -14), item('milk-toner', -22, 4), item('dew-serum', 24, 16), item('cloud-cream', 82, 8)], '#ead3c8', '#efdcd2', [['arch', 0, 0, -120, 250, 250, 20, '#e2c1b3']], fit=1.4), 1400, 1040),
    'pinks': (*scene([item('lip-butter', -30, 0, 'Cherry', y=22), item('lip-butter', 6, 20, 'Apricot'), item('lip-butter', 40, -4, 'Dusty Rose', y=12)], '#b4524f', '#bd605c', [['cyl', -30, 0, 0, 24, 22, 0, '#a24340'], ['cyl', 40, 0, -4, 24, 12, 0, '#a24340']], fit=1.5), 1000, 1000),
    'mascara': (*scene([item('lift-mascara', 0, 0, 'Black')], '#e9bfc4', '#eecbcf', [['ball', 46, 18, -20, 18, 0, 0, '#e2a9b0']], fit=1.55), 1000, 1000),
    'retinol': (*scene([item('night-retinol', 0, 0, y=30)], '#e7cbb9', '#ecd5c6', [['cyl', 0, 0, 0, 50, 30, 0, '#dcb79f']], fit=1.9), 1000, 1000),
}
SWIPES = {'clay': '#c98a80', 'cream': '#eec3a9', 'gel': '#e59a9b', 'berry': '#8b1e45', 'green': '#a9b98f', 'gold': '#d99a3a', 'rose': '#cf6a72', 'milk': '#e4d3bd'}
FILMS = {'dew-serum': (None, ['#f3b497', '#c96a44']), 'velvet-lipstick': ('Cassis', ['#e6a7ae', '#a94b5d']), 'cloud-cream': (None, ['#f3dcd3', '#c99c8c'])}
