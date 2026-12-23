#!/usr/bin/env python3
"""Build content/themes/troth/demo/troth-demo.json.

    python3 tools/demos/troth-demo.py

Amelia & Theo, a made-up couple marrying near Asheville, North Carolina, for
the Troth theme: the day, their story, travel, gifts, photos, the RSVP form,
a guest book (the Reviews tool), a map and four news posts. Everything is
pages, custom fields (demo/custom-fields.json) and forms; no app sample is
needed. Photographs are Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=1600, more=''):
    return f'https://images.unsplash.com/photo-{pid}?{more}w={w}&q=80&auto=format&fit=crop'


LAKE = '1591604466107-ec97de577aff'
VEIL, BEACH, HILL, LIGHT = '1546032996-6dfacbacbf3f', '1537633552985-df8429e8048b', '1604017011826-d3b4c23f8914', '1537907690979-ee8e01276184'
CONFETTI, AISLE, BOUQUET, ROSES = '1583939003579-730e3918a45a', '1595407753234-0882f1e77954', '1550005809-91ad75fb315f', '1525258946800-98cfd641d0de'
GAZEBO, CHAIRS, TABLE, GREEN = '1523438885200-e635ba2c371e', '1522673607200-164d1b6ce486', '1519225421980-715cb0215aed', '1522413452208-996ff3f3e740'
CAKE, DANCE, BARN, RINGS = '1535254973040-607b474cb50d', '1482575832494-771f74bf6857', '1510076857177-7470076d4098', '1606800052052-a08af7148866'
SHOES, HANDS, ARCH, FIELD = '1509927083803-4bd519298ac4', '1465495976277-4387d4b0b4c6', '1529636798458-92182e662485', '1532712938310-34cb3982ef74'
KISS, STAIRS, BIKES, FLOWERS = '1621621667797-e06afc217fb0', '1549416878-b9ca95e26903', '1474552226712-ac0f0961a954', '1487070183336-b863922373d4'
CANDLES, AISLEWAY, SIGN, HOLD = '1525772764200-be829a350797', '1469371670807-013ccf25f16a', '1507504031003-b417219a0fde', '1520854221256-17451cc331bf'

PHOTOS = [(LAKE, 'A day by the lake'), (RINGS, 'Our wedding rings'), (KISS, 'Our engagement'), (ROSES, 'The bridal bouquet'), (HILL, 'Together in the hills'), (SHOES, 'Ready for the first dance'), (BEACH, 'A walk by the sea'), (LIGHT, 'At sunset'),
          (HOLD, 'Hand in hand'), (GAZEBO, 'The garden where we will marry'), (VEIL, 'A moment for the two of us'), (CHAIRS, 'Our seats at the ceremony'), (GREEN, 'The table decoration'), (FIELD, 'The beginning of our journey')]

REVIEWS = [
    ('Grandma June', 5, 'You two bring so much joy to our family. We wish you a lifetime of love, health and happiness together.', True),
    ('Priya and Sam', 5, 'We were there when you met, and we are so happy to celebrate this day with you. Congratulations to you both.', True),
    ('Uncle Walter', 5, 'May your home always be full of love and laughter. We are looking forward to the big day.', True),
    ('Nora', 5, 'To my wonderful sister and my new brother: I wish you all the happiness in the world. I love you both.', False),
    ('The Lindqvist family', 5, 'Thank you for inviting us to share this special day with you. We cannot wait to see you in June.', False),
]

POSTS = [
    ('Live music for our evening', DANCE, 'We are happy to announce the band that will play at our wedding.', [('p', 'We are delighted that our favorite band will play for us on our wedding day. The music begins at nine o’clock, right after the cake.'), ('p', 'We look forward to dancing with all of you.')]),
    ('How to get to Hollin Hall', AISLEWAY, 'Directions, parking and shuttle buses for our guests.', [('p', 'Hollin Hall is a twenty-minute drive from downtown Asheville. Free parking is available next to the hall.'), ('p', 'We have also arranged shuttle buses for our guests:'), ('ul', ['From downtown Asheville at 1:15pm and 1:45pm', 'Return to downtown at 11:00pm and 12:30am']), ('p', 'Please let us know in the RSVP form if you would like to reserve a seat.')]),
    ('Dress code: garden formal', FLOWERS, 'Some advice on what to wear for a summer wedding in the garden.', [('p', 'We kindly ask our guests to wear garden formal attire. Light summer dresses and suits are perfect.'), ('p', 'The ceremony takes place on grass, so we recommend comfortable shoes. The evening can be cool, so please bring a jacket or a shawl.')]),
    ('Sharing your photos with us', CANDLES, 'How to send us your favorite pictures of the day.', [('p', 'Our photographer will capture the ceremony, so you can relax and enjoy the moment. During the celebration, please take as many photos as you like.'), ('p', 'After the wedding we will share a link where everyone can upload and view the pictures.')]),
]


def main():
    e = tdc.Export('troth')
    amelia = e.user('Amelia Hart', 'One half of the couple.', 'Asheville', image=img(LAKE, 400, 'rect=1236,240,960,1236&'))
    e.tag('News', 'The latest information about our wedding.')
    fields = {}
    day = e.post('Our day', [], tags=['#wedding'], authors=[amelia], kind='page', slug='our-day', days_ago=30, excerpt='The schedule, the venues and the menu for our wedding day.')
    fields[day] = {
        'first_name': 'Amelia Hart', 'first_role': 'The bride', 'first_photo': img(LAKE, 900, 'rect=1236,240,960,1236&'),
        'first_text': 'Amelia grew up in Asheville and works as a music teacher. She loves long walks, fresh flowers and time with her family. She is overjoyed to marry the love of her life.',
        'second_name': 'Theo Marsh', 'second_role': 'The groom', 'second_photo': img(LAKE, 900, 'rect=2196,50,930,1197&'),
        'second_text': 'Theo is a furniture maker who enjoys cooking, hiking and good company. He is grateful to celebrate this special day with everyone who means the most to him and Amelia.',
        'couple_photo': img(HILL, 2200),
        'day_parts': ['Rings | 2:30pm | The ceremony | We will exchange our vows in the rose garden. Please arrive fifteen minutes early.', 'Glasses | 3:30pm | Reception | Join us on the lawn for sparkling wine, refreshments and photos.', 'Dinner | 5:30pm | Dinner | A four-course dinner with our families and friends in the long barn.', 'Cake | 8:00pm | Cutting the cake | We will share our wedding cake with all of you.', 'Music | 9:00pm | Music and dancing | Celebrate with us until midnight with live music.'],
        'venues': [f'The rose garden | Ceremony at 2:30pm | A beautiful historic garden in full bloom. In case of rain, the ceremony will take place in the glasshouse next to the garden. | {img(GAZEBO)} | Hollin Hall, Asheville, NC', f'The long barn | Dinner and dancing from 5:30pm | A romantic venue with candlelight, only a short walk from the garden. A quiet room is available for families with young children. | {img(BARN)} | Hollin Hall, Asheville, NC'],
        'menu': ['Starter | Chilled pea soup with fresh mint', 'Main course | Roasted trout with fennel, or mushroom and barley pie', 'Children’s menu | Homemade pasta with tomato sauce', 'Dessert | Lemon and elderflower cake with strawberries'],
        'photos': [f'{img(p, 1300)} | {c}' for p, c in PHOTOS],
        'friends_first_photo': img(CONFETTI, 1200), 'friends_first': ['Nora Hart | Maid of honor and sister of the bride', 'Priya Nair | Bridesmaid', 'Lucy Bell | Bridesmaid', 'Hanna Lind | Bridesmaid'],
        'friends_second_photo': img(AISLE, 1200), 'friends_second': ['Jonah Marsh | Best man and brother of the groom', 'Sam Ortega | Groomsman', 'Ravi Shah | Groomsman', 'Will Turner | Groomsman']}
    story = e.post('Our story', [], tags=['#story'], authors=[amelia], kind='page', slug='our-story', days_ago=30, excerpt='How we met, fell in love and decided to spend our lives together.')
    fields[story] = {'moments': [f'2019 | How we met | We met at a dinner with friends in Asheville. We talked all evening and knew that we wanted to see each other again. | {img(LIGHT, 1200)}', f'2020 | Our first trip | We traveled along the coast together and discovered how much we enjoy sharing every moment. | {img(HOLD, 1200)}', f'2022 | Our first home | We moved into our first home together, a small house surrounded by nature. | {img(FIELD, 1200)}', f'2026 | The proposal | Theo asked Amelia to marry him on a quiet beach at sunset. She said yes. | {img(BEACH, 1200)}']}
    travel = e.post('Travel', [('h2', 'Getting there'), ('ul', ['By plane: Asheville Regional Airport is 25 minutes away.', 'By car: free parking is available next to Hollin Hall.', 'By shuttle bus: buses leave downtown Asheville at 1:15pm and 1:45pm.']), ('p', 'The shuttle buses return to downtown at 11:00pm and 12:30am.')], tags=['#travel'], authors=[amelia], kind='page', slug='travel', days_ago=30, excerpt='Everything you need to plan your journey and your stay.')
    fields[travel] = {'stays': ['The Hollin Inn | From $180 a night | A charming inn next to the venue. We recommend booking early. | https://example.com/', 'Hotel Arden | From $140 a night | A comfortable hotel in the city center, close to the shuttle bus stop. | https://example.com/', 'Mill Creek Cabins | From $95 a night | Wooden cabins in the forest, ideal for families. | https://example.com/']}
    gifts = e.post('Gifts', [('p', 'Your presence at our wedding is the greatest gift of all. If you would like to give us something, we would be grateful for a contribution to one of these wishes.')], tags=['#gifts'], authors=[amelia], kind='page', slug='gifts', days_ago=30, excerpt='Thank you for your kindness and generosity.')
    fields[gifts] = {'gift_list': [f'Our honeymoon | $120 | A contribution to our honeymoon in Portugal. | {img(BEACH, 900)} | https://example.com/', f'Our garden | $60 | Flowers and trees for the garden of our new home. | {img(FLOWERS, 900)} | https://example.com/', f'Dinner for two | $85 | A romantic evening at our favorite restaurant. | {img(GREEN, 900)} | https://example.com/']}
    rsvp = e.post('RSVP', [], tags=['#rsvp'], authors=[amelia], kind='page', slug='rsvp', days_ago=30, excerpt='Please let us know if you can celebrate with us.')
    fields[rsvp] = {'questions': ['Are children welcome? | Yes, children are very welcome. We offer a children’s menu and a room with games.', 'Can I bring a guest? | Your invitation shows the number of seats reserved for you. Please contact us if you have any questions.', 'Is the venue accessible? | Yes, all areas have step-free access and there is accessible parking next to the entrance.', 'What happens if it rains? | The ceremony will move to the glasshouse, so we can celebrate in any weather.', 'What is the dress code? | The dress code is garden formal. We recommend comfortable shoes for the garden.']}
    e.post('Guest book', [], authors=[amelia], kind='page', slug='guest-book', days_ago=30, excerpt='Share your wishes with us. Your message will appear here after we have read it.')
    e.post('Gallery', [], authors=[amelia], kind='page', slug='gallery', days_ago=30, excerpt='Our favorite moments together.')
    e.post('Privacy policy', [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', 'What we collect'), ('p', 'Your name, your email address and what you tell us in the RSVP form. We only use it to plan our wedding.')], authors=[amelia], kind='page', slug='privacy', days_ago=30)
    for i, (title, pic, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=['News'], authors=[amelia], excerpt=ex, image=img(pic), days_ago=3 + i * 9)

    e.setting('title', 'Amelia & Theo')
    e.setting('description', 'The wedding of Amelia and Theo on June 19, 2027 at Hollin Hall, Asheville.')
    e.menu('navigation', [('Our day', '/our-day/'), ('Our story', '/our-story/'), ('Travel', '/travel/'), ('Gifts', '/gifts/'), ('Gallery', '/gallery/'), ('Guest book', '/guest-book/')])
    e.menu('secondary_navigation', [('Our day', '/our-day/'), ('RSVP', '/rsvp/'), ('Travel', '/travel/'), ('News', '/tag/news/'), ('Guest book', '/guest-book/'), ('Privacy', '/privacy/')])

    def field(kind, label, required=False, options=(), help=''):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': '', 'help': help}
    e.vuuut = {
        'title': 'Wedding',
        'description': 'A couple’s website with the plan for the day, venues, an RSVP form, travel, gifts, photos, a guest book and a map.',
        'tools': [],
        'theme_settings': {'hero_image': img(VEIL, 2200), 'rsvp_image': img(VEIL, 2200)},
        'maps': [{'name': 'Wedding', 'slug': 'wedding', 'height': 460, 'zoom': 11, 'pin': 'green', 'places': [{'title': 'Hollin Hall', 'latitude': 35.5409, 'longitude': -82.4712, 'address': 'Asheville, North Carolina', 'description': 'Ceremony, dinner and dancing.', 'url': '/our-day/', 'tint': 'green'}, {'title': 'Shuttle stop', 'latitude': 35.5951, 'longitude': -82.5515, 'address': 'Downtown Asheville', 'description': 'Buses leave at 1:15pm and 1:45pm.', 'url': '/travel/', 'tint': 'amber'}]}],
        'forms': [{'name': 'RSVP', 'submit_label': 'Send reply', 'success_message': 'Thank you for your reply. We look forward to celebrating with you.',
                   'fields': [field('text', 'Your names', True, help='Please list all guests'), field('email', 'Email', True), field('radio', 'Will you be there?', True, ['Yes, we will attend', 'No, we cannot attend']), field('select', 'Number of guests', False, ['1', '2', '3', '4', '5', '6']), field('text', 'Allergies or dietary needs', False),
                              field('checkboxes', 'Dinner', False, ['Roasted trout', 'Mushroom and barley pie', 'Children’s menu']), field('checkboxes', 'Shuttle bus', False, ['Please reserve seats for us']), field('textarea', 'Message', False)]}],
        'reviews': [{'author': a, 'role': '', 'rating': n, 'body': b, 'source': 'site', 'featured': f} for a, n, b, f in REVIEWS],
    }
    e.write()
    path = os.path.join(tdc.ROOT, 'troth', 'demo', 'troth-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
