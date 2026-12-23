"""The products of the Halogen demo store: what they are, what they cost and
how each color is drawn. Read by halogen-demo.py (the CSV and the export) and
by halogen-studio/render.py (the pictures)."""

THIN = {'rim': 1, 'top': 0, 'end': 0, 'depth': 2.2, 'thin': True, 'pads': True}

# color name: (frame, lens) of the studio
C = {
    'Black': ('black', 'grey'), 'Matte Black': ('matte', 'ice'), 'Tortoise': ('tortoise', 'brown'), 'Forest Green': ('green', 'green'),
    'Crystal': ('crystal', 'blue'), 'Sand': ('sand', 'amber'), 'Rose': ('rose', 'rose'), 'Navy': ('navy', 'grey'), 'Smoke': ('smoke', 'dark'),
    'White': ('white', 'fire'), 'Gold': ('gold', 'green'), 'Silver': ('silver', 'blue'), 'Gunmetal': ('gun', 'grey'),
}

# handle, title, line, shape of the filter, price, before, look (studio options), colors {name: (frame, lens) or None},
# fit, lens width, bridge, temple, total width, weight, who, uses, faces, tags, lens, material, text
FRAMES = [
    ('meridian', 'Meridian', 'Classic square sunglasses', 'Square', 139, 0, {'shape': 'wayfarer', 'accent': True}, {'Black': None, 'Tortoise': None, 'Forest Green': None, 'Crystal': None},
     'Standard', 52, 18, 145, 142, '27 g', 'men women', 'everyday driving travel', 'round oval heart', 'featured best-seller', 'Polarized gradient, category 3', 'Plant-based acetate',
     'Meridian is our best-selling frame. The classic square shape suits most faces, and the polarized lenses reduce glare on the road and by the water.'),
    ('orbit', 'Orbit', 'Round acetate sunglasses', 'Round', 129, 0, {'shape': 'round', 'rim': 3.4}, {'Tortoise': None, 'Black': None, 'Sand': None},
     'Standard', 47, 20, 145, 138, '25 g', 'men women', 'everyday travel', 'square oval heart', 'new', 'Polarized gradient, category 3', 'Plant-based acetate',
     'A round frame with slim temples and a comfortable keyhole bridge. Orbit softens strong features and looks good with everything.'),
    ('transit', 'Transit', 'Metal aviator sunglasses', 'Aviator', 159, 195, dict(THIN, shape='aviator', double=True, dbl=15, tip='tortoise'), {'Gold': None, 'Silver': None, 'Gunmetal': None},
     'Wide', 57, 15, 140, 145, '22 g', 'men women', 'driving travel', 'square heart oval', 'featured', 'Polarized, category 3', 'Stainless steel',
     'A light steel aviator with adjustable nose pads. The large lenses protect your eyes from every angle and make Transit an excellent choice for driving.'),
    ('solstice', 'Solstice', 'Cat-eye sunglasses', 'Cat-eye', 149, 0, {'shape': 'cat', 'rim': 3.4, 'bridge': 4, 'lift': .6, 'bh': 6}, {'Rose': None, 'Black': ('black', 'dark'), 'Tortoise': None},
     'Standard', 54, 17, 140, 143, '26 g', 'women', 'everyday travel', 'round square oval', 'new best-seller', 'Gradient, category 2', 'Plant-based acetate',
     'An elegant cat-eye shape with softly raised corners. Solstice is light on the nose and comfortable from morning to evening.'),
    ('velo', 'Velo', 'Wraparound sports glasses', 'Shield', 179, 210, {'shape': 'shield', 'rim': 2.4, 'wrap': .0036}, {'White': None, 'Matte Black': None, 'Smoke': ('smoke', 'lime')},
     'Wide', 132, 0, 130, 148, '29 g', 'men women', 'sport', 'round square oval heart', 'featured best-seller', 'Mirrored, category 3', 'Flexible nylon',
     'One wide lens for a clear view in every direction. Rubber on the nose and temples keeps Velo in place while you run or ride.'),
    ('draft', 'Draft', 'Square optical glasses', 'Square', 119, 0, {'shape': 'square', 'rim': 3.6}, {'Crystal': ('crystal', 'clear'), 'Black': ('black', 'clear'), 'Navy': ('navy', 'clear')},
     'Standard', 51, 18, 145, 140, '21 g', 'men women', 'screens everyday', 'round oval', 'optical', 'Clear with blue light filter', 'Plant-based acetate',
     'A clean square frame for work and reading. The clear lenses filter blue light from screens and can be made with your prescription.'),
    ('facet', 'Facet', 'Hexagonal metal sunglasses', 'Geometric', 145, 0, dict(THIN, shape='hex', sharp=True), {'Silver': None, 'Gold': ('gold', 'brown'), 'Gunmetal': ('gun', 'green')},
     'Narrow', 50, 20, 145, 135, '19 g', 'men women', 'everyday travel', 'round oval', '', 'Polarized gradient, category 3', 'Stainless steel',
     'Six soft corners in a thin steel frame. Facet weighs only 19 grams, so you will quickly forget that you are wearing it.'),
    ('mason', 'Mason', 'Browline sunglasses', 'Browline', 155, 189, dict(THIN, shape='wayfarer', brow='black'), {'Gunmetal': ('gun', 'dark'), 'Gold': ('gold', 'brown')},
     'Standard', 52, 19, 145, 142, '24 g', 'men', 'driving everyday', 'round oval heart', '', 'Polarized, category 3', 'Acetate and stainless steel',
     'A strong acetate brow over a light steel rim. Mason is a modern version of a timeless design.'),
    ('ribbon', 'Ribbon', 'Slim rectangular sunglasses', 'Rectangular', 119, 145, {'shape': 'slim', 'rim': 3.2}, {'Forest Green': ('green', 'amber'), 'Black': ('black', 'dark'), 'Rose': None},
     'Narrow', 53, 18, 140, 136, '23 g', 'women men', 'everyday', 'round oval', 'new', 'Tinted, category 2', 'Plant-based acetate',
     'A slim frame with a low profile. Ribbon is available in three colors with matching tinted lenses.'),
    ('harbor', 'Harbor', 'Square sunglasses', 'Square', 135, 0, {'shape': 'square', 'rim': 4}, {'Navy': None, 'Smoke': ('smoke', 'blue'), 'Black': ('black', 'green')},
     'Wide', 54, 18, 145, 147, '29 g', 'men', 'driving travel everyday', 'round oval', '', 'Polarized gradient, category 3', 'Plant-based acetate',
     'A generous square frame made for wider faces. The deep color of the acetate comes from the material itself and will not wear off.'),
    ('crest', 'Crest', 'Oversized sunglasses', 'Square', 149, 0, {'shape': 'wayfarer', 'size': 1.12, 'rim': 4.2}, {'Sand': ('sand', 'brown'), 'Black': ('black', 'dark'), 'Tortoise': None},
     'Wide', 58, 17, 145, 149, '31 g', 'women', 'travel everyday', 'square oval heart', 'best-seller', 'Gradient, category 3', 'Plant-based acetate',
     'Large lenses with excellent coverage and a soft, rounded outline. Crest is perfect for long days in the sun.'),
    ('compass', 'Compass', 'Acetate aviator sunglasses', 'Aviator', 145, 0, {'shape': 'aviator', 'rim': 3, 'dbl': 17, 'bridge': 10}, {'Black': None, 'Tortoise': ('tortoise', 'green'), 'Crystal': None},
     'Standard', 56, 17, 145, 144, '28 g', 'men women', 'driving travel', 'square heart oval', '', 'Polarized gradient, category 3', 'Plant-based acetate',
     'The well-known aviator shape in warm acetate instead of metal. Compass sits securely and combines well with casual and formal clothes.'),
    ('quill', 'Quill', 'Round optical glasses', 'Round', 125, 0, dict(THIN, shape='round'), {'Gold': ('gold', 'clear'), 'Silver': ('silver', 'clear'), 'Gunmetal': ('gun', 'clear')},
     'Narrow', 47, 20, 145, 134, '17 g', 'women men', 'screens everyday', 'square heart oval', 'optical new', 'Clear with blue light filter', 'Stainless steel',
     'A very light round frame with adjustable nose pads. Quill is available with blue light lenses or with your prescription.'),
    ('summit', 'Summit', 'Low-light sports glasses', 'Shield', 169, 0, {'shape': 'shield', 'rim': 2.8, 'wrap': .0032, 'size': .96}, {'Matte Black': ('matte', 'amber'), 'White': ('white', 'ice')},
     'Standard', 128, 0, 130, 143, '30 g', 'men women', 'sport', 'round square oval heart', '', 'High contrast, category 1', 'Flexible nylon',
     'A bright lens that improves contrast on cloudy days, in the forest and at dusk. The frame is flexible and fits under a helmet.'),
]

# handle, title, line, price, before, studio thing, view, tags, text
EXTRAS = [
    ('hard-case', 'Hard Case', 'Protective travel case', 24, 0, {'thing': 'case'}, {'at': [0, 22, 0]}, 'best-seller', 'A firm case with a soft lining. It protects your glasses in a bag or suitcase and fits every Halogen frame.'),
    ('care-kit', 'Care Kit', 'Lens spray and cloths', 18, 0, {'thing': 'spray'}, {'at': [26, 46, 0]}, '', 'An alcohol-free cleaning spray with four microfiber cloths. Safe for polarized, mirrored and coated lenses.'),
    ('microfiber-cloths', 'Microfiber Cloths', 'Set of three', 12, 0, {'thing': 'cloth'}, {'at': [0, 12, 0], 'dist': 520}, '', 'Three soft cloths that remove dust and fingerprints without scratches. Machine washable.'),
    ('retainer-cord', 'Retainer Cord', 'Adjustable sports cord', 16, 0, {'thing': 'cord'}, {'at': [0, 4, 0], 'dist': 430, 'el': .55}, 'new', 'A light cord that keeps your glasses close when you are on the water or on the trail.'),
    ('spare-lenses', 'Spare Lenses', 'Set of three tints', 39, 0, {'thing': 'lenses'}, {'at': [5, 6, 0], 'dist': 480, 'el': .5}, '', 'Gray for bright sun, brown for more contrast and yellow for low light. The lenses fit Velo and Summit and can be changed in seconds.'),
]


def slug(name):
    return name.lower().replace(' ', '-')


def looks(f):
    """[(color, frame, lens)] of one frame."""
    return [(c, *(v or C[c])) for c, v in f[7].items()]
