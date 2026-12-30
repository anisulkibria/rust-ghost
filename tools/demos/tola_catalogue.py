"""The products of the Tola demo: sixteen perfume oils, incense and sets.

Read by tola-demo.py (the shop) and tola-studio/render.py (the pictures), so a
bottle is always filled with the color that its product page uses.
"""

# handle: name, Arabic name, family, kind, oil color, density in mm (lower is darker), wall color, price of 3, 6 and 12 ml,
#         top, heart, base, hours on the skin, trail (1 to 3), when, goes with, line, text
OILS = [
    ('taif-rose', 'Taif Rose', 'ورد الطائف', 'Floral', 'Single note', 'c4452a', 16, 'b08479', (28, 49, 88), 'Pink pepper', 'Taif rose', 'White musk', '6 to 8 hours', 2, 'Day and evening', 'sandalwood',
     'A fresh, slightly peppery rose from the mountains above Taif.',
     'The roses are picked before sunrise, when the petals hold the most oil, and distilled on the same morning. The scent opens green and peppery and becomes softer and sweeter on the skin.'),
    ('sylhet-oud', 'Sylhet Oud', 'دهن العود', 'Wood', 'Single note', '7a3413', 11, '8d7565', (48, 86, 158), 'Dried fruit', 'Agarwood', 'Leather', '12 hours or longer', 3, 'Evening', 'taif-rose',
     'Deep, warm agarwood with a trace of leather and smoke.',
     'Distilled from farmed agarwood in the north-east of Bangladesh. The wood is soaked for ten days before it goes into the still, which gives the oil its depth. One small drop is enough.'),
    ('amber', 'Amber', 'عنبر', 'Resin', 'Blend', 'd9830f', 13, 'bb9a63', (18, 32, 56), 'Bergamot', 'Labdanum', 'Vanilla and benzoin', '8 to 10 hours', 2, 'Evening', 'white-musk',
     'Warm resins with vanilla, soft and a little sweet.',
     'A classic amber accord of labdanum, benzoin and vanilla. It stays close to the skin and becomes warmer over the day. It contains no animal ingredients.'),
    ('sandalwood', 'Sandalwood', 'صندل', 'Wood', 'Single note', 'dfae4c', 20, 'aea08a', (26, 46, 82), 'Fresh wood', 'Sandalwood', 'Warm milk', '8 to 10 hours', 1, 'Day and evening', 'jasmine',
     'Creamy, quiet wood. The base of most traditional attars.',
     'Steam distilled from the heartwood of trees that are at least fifteen years old. It is soft enough to wear alone and gives lighter oils a longer life when you wear it underneath.'),
    ('saffron', 'Saffron', 'زعفران', 'Spice', 'Blend', 'd4420d', 11, 'b3714c', (24, 42, 76), 'Saffron', 'Rose', 'Suede and cedar', '8 to 10 hours', 2, 'Evening', 'sylhet-oud',
     'Dry, warm spice over rose and soft leather.',
     'Saffron gives a dry warmth that is neither sweet nor heavy. We blend it with a little rose and cedar, so that it stays bright for several hours.'),
    ('jasmine', 'Jasmine', 'ياسمين', 'Floral', 'Single note', 'e2c238', 24, 'a5a67e', (24, 42, 76), 'Green leaves', 'Jasmine sambac', 'Sandalwood', '6 to 8 hours', 2, 'Evening', 'sandalwood',
     'Jasmine sambac as it smells in the evening, full and slightly green.',
     'The flowers open at night and are laid on sandalwood oil until it has taken on their scent. The result is rounder and longer lasting than a pure jasmine extract.'),
    ('vetiver', 'Vetiver', 'فيتيفر', 'Green', 'Single note', '77831f', 15, '868b68', (18, 32, 56), 'Citrus peel', 'Vetiver root', 'Damp earth', '8 to 10 hours', 2, 'Day', 'cardamom',
     'Cool, dry roots with the scent of a garden after watering.',
     'In northern India, mats of vetiver root are hung in windows in summer and kept wet to cool the air. This oil is distilled from the same roots in copper, which gives it a green color.'),
    ('white-musk', 'White Musk', 'مسك أبيض', 'Musk', 'Blend', 'd9dcc0', 46, '9da39f', (16, 28, 49), 'Pear', 'White flowers', 'Clean musk', '8 to 10 hours', 1, 'Day', 'taif-rose',
     'Clean and soft, like fresh linen.',
     'A plant-based musk with a trace of pear and white flowers. It is our lightest oil and a good choice for the office or for a first attar.'),
    ('black-musk', 'Black Musk', 'مسك أسود', 'Musk', 'Blend', '5b2136', 11, '7f7077', (16, 28, 49), 'Blackberry', 'Patchouli', 'Dark musk', '10 to 12 hours', 3, 'Evening', 'amber',
     'Dark, earthy musk with patchouli and a little fruit.',
     'The deeper relative of our White Musk. Patchouli and a dark, plant-based musk make it warm and long lasting.'),
    ('first-rain', 'First Rain', 'أول المطر', 'Green', 'Single note', 'b98a55', 21, '95826e', (18, 32, 56), 'Wet clay', 'Baked earth', 'Sandalwood', '6 to 8 hours', 1, 'Day', 'vetiver',
     'The scent of dry earth when the first rain falls.',
     'Known as mitti attar. Discs of dried river clay are distilled into sandalwood oil, and the scent is that of the first rain after a dry season.'),
    ('orange-blossom', 'Orange Blossom', 'زهر البرتقال', 'Floral', 'Single note', 'eda62c', 24, 'b79a6c', (22, 38, 68), 'Neroli', 'Orange blossom', 'Honey', '5 to 7 hours', 2, 'Day', 'white-musk',
     'Bright white blossom with a little honey.',
     'Distilled in spring from bitter orange flowers. The first hour is fresh and slightly bitter, then the honeyed side of the blossom appears.'),
    ('frankincense', 'Frankincense', 'لبان', 'Resin', 'Single note', 'ccd07a', 32, '8f9484', (18, 32, 56), 'Lemon', 'Frankincense', 'Dry wood', '6 to 8 hours', 2, 'Day and evening', 'amber',
     'Clear, lemony resin with a dry finish.',
     'Distilled from the pale tears of the Boswellia tree in the south of Oman. The oil is lighter and fresher than the smoke of the burning resin.'),
    ('shamama', 'Shamama', 'شمامة', 'Spice', 'Blend', '96301a', 11, '8f6c5c', (26, 46, 82), 'Clove and mace', 'Dried herbs', 'Sandalwood and oakmoss', '10 to 12 hours', 3, 'Evening', 'black-musk',
     'More than thirty herbs and spices, distilled together over weeks.',
     'A winter attar with a long history. Herbs, spices and lichens are distilled one after the other into the same sandalwood oil. It is warm, dry and complex.'),
    ('rose-and-oud', 'Rose and Oud', 'ورد وعود', 'Wood', 'Blend', 'a8332a', 12, '93655d', (34, 60, 108), 'Saffron', 'Rose', 'Oud', '10 to 12 hours', 3, 'Evening', 'sandalwood',
     'Our two favorite oils in one bottle.',
     'Rose makes the oud lighter, and the oud keeps the rose on the skin until the next morning. A good way to get to know oud.'),
    ('cardamom', 'Cardamom', 'هيل', 'Spice', 'Blend', '93a43f', 23, '8c9474', (16, 28, 49), 'Cardamom', 'Black tea', 'Cedar', '5 to 7 hours', 1, 'Day', 'vetiver',
     'Green cardamom and black tea, light and fresh.',
     'Fresh cardamom over black tea and dry cedar. It is a light oil for the morning and for warm days.'),
    ('date-and-honey', 'Date and Honey', 'تمر وعسل', 'Resin', 'Blend', 'b35a12', 13, 'a3835e', (18, 32, 56), 'Dates', 'Honey', 'Vanilla and tonka bean', '8 to 10 hours', 2, 'Evening', 'sylhet-oud',
     'Sweet and warm, with a dry, woody finish.',
     'Dates, honey and tonka bean over a little cedar, which keeps the blend from becoming too sweet.'),
]
KEYS = ('handle', 'title', 'arabic', 'family', 'sort', 'oil', 'dens', 'wall', 'prices', 'top', 'heart', 'base', 'lasts', 'trail', 'when', 'with', 'line', 'text')
OILS = [dict(zip(KEYS, o)) for o in OILS]
BY = {o['handle']: o for o in OILS}

# handle, title, type, price, option, line, text, details
MORE = [
    ('layering-pair', 'Layering Pair: Rose and Sandalwood', 'Sets', 86, None, 'Two 6 ml bottles that are made to be worn together.', 'Apply the sandalwood first and the rose on top. The wood holds the rose, which then lasts about twice as long.', ['Taif Rose, 6 ml', 'Sandalwood, 6 ml', 'A short guide to layering']),
    ('gift-box', 'Gift Box with Three Oils', 'Sets', 118, None, 'White Musk, Amber and Taif Rose in 6 ml bottles.', 'Three oils that almost everyone likes, in a green box with a linen lining. We are happy to add a handwritten card.', ['White Musk, 6 ml', 'Amber, 6 ml', 'Taif Rose, 6 ml', 'Gift box with a linen lining']),
    ('oud-chips', 'Oud Chips', 'Incense', 38, ('Weight', [('10 g', 0), ('25 g', 46)]), 'Agarwood chips for the incense burner.', 'Small chips of farmed agarwood from Sylhet. Lay one or two on a hot coal and let them warm slowly.', ['Agarwood, nothing added', 'One chip scents a room for about an hour']),
    ('amber-bakhoor', 'Amber Bakhoor', 'Incense', 22, None, 'Wood chips soaked in amber oil, 40 g.', 'Wood chips soaked in our Amber oil and rested for a month. The smoke is soft and slightly sweet.', ['Wood chips, amber oil, sugar', 'Enough for about thirty evenings']),
    ('incense-burner', 'Incense Burner', 'Incense', 46, ('Color', [('Sand', 0), ('Moss', 0)]), 'Stoneware with a brass bowl.', 'Thrown by hand in a small pottery. The brass bowl can be lifted out and washed.', ['Stoneware and brass', '9 cm wide, 11 cm tall', 'For charcoal or an electric plate']),
    ('rose-water', 'Rose Water', 'Care', 19, None, 'What remains in the still after the rose oil, 100 ml.', 'The water that condenses together with our rose oil. Use it on the face, on pillows or in the kitchen.', ['Distilled water of Rosa damascena', 'Nothing added', 'Best within twelve months after opening']),
    ('empty-roll-ons', 'Empty Roll-ons, Set of Three', 'Care', 12, None, 'Three glass vials for travel.', 'Fill them from a larger bottle or mix your own blend. A small funnel is included.', ['Three glass vials of 3 ml each', 'Steel ball and screw cap', 'Can be washed and used again']),
]
MORE = [dict(zip(('handle', 'title', 'type', 'price', 'option', 'line', 'text', 'details'), m)) for m in MORE]

HERO = ['taif-rose', 'sylhet-oud', 'vetiver', 'saffron', 'amber', 'white-musk']  # the bottles on the homepage
