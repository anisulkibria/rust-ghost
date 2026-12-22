#!/usr/bin/env python3
"""Build content/themes/milepost/demo/milepost-demo.json.

    python3 tools/demos/milepost-demo.py

Fernway Tours, a made-up small-group tour operator in Boulder, Colorado, for
the Milepost theme: nine tours as posts tagged Tours, eight destinations as
pages tagged #destination, eight guides as authors, six travel guides, reviews,
a map, two forms, menus and a mega menu. The departures with prices and places
come from the Events app's `events-tours` sample (Rust:
crates/vuuut-admin-ui/src/events/sample.rs). Photographs are Unsplash;
replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


MACHU, MACHU2, EVEREST, STUPA = '1526392060635-9d6019884377', '1587595431973-160d0d94add1', '1526772662000-3f88f10405ff', '1544735716-392fe2489ffa'
JEEP, ACACIA, KILI, GIRAFFE = '1516426122078-c23e76319801', '1547471080-7cc2caa01a7e', '1489392191049-fc10c97e64b6', '1523805009345-7448845a9e53'
KYOTO, FUJI, PAGODA, NEON = '1493976040374-85c8e12f0c0e', '1490806843957-31f4c9a91c65', '1545569341-9eb8b30979d9', '1528360983277-13d401cdc186'
MARRAKECH, KASBAH, TILES = '1597212618440-806262de4f6b', '1489749798305-4fea3ae63d43', '1539020140153-e479b8c22e70'
FALLS, BLACKSAND, AURORA = '1476610182048-b716b8518aae', '1504829857797-ddff29c27927', '1483347756197-71ef80e95f73'
BOAT, LAKE, CABIN = '1476514525535-07fb3b4ae5f1', '1501785888041-af3ef285b470', '1482192505345-5655af888cc4'
JAIPUR, TAJ, TAJ2 = '1477587458883-47145ed94245', '1524492412937-b28074a5d7da', '1548013146-72479768bada'
CINQUE, VENICE = '1516483638261-f4dbaf036963', '1523906834658-6e24ef2386f9'
FRIENDS, TRAIL, BRIDGE, TENT, FIRE, MAPS, PACK, HIKER, LAKEPACK = '1539635278303-d4002c07eae3', '1551632811-561732d1e306', '1528543606781-2f6e6857f318', '1504280390367-361c6d9f38f4', '1478131143081-80f7f84ca84d', '1488646953014-85cb44e25828', '1522199710521-72d69614c702', '1501555088652-021faa106b9b', '1503220317375-aaad61436b1b'

GUIDES = [
    ('Lucía Quispe', 'Peru', '1580489944761-15a19d654956', 'Lucía grew up in the Sacred Valley and has walked the Inca Trail more than two hundred times.'),
    ('Joseph Mollel', 'Tanzania', '1522529599102-193c0d76b5b6', 'Joseph has guided in the Serengeti for fifteen years and can name most birds by their call.'),
    ('Haruka Mori', 'Japan', '1534528741775-53994a69daeb', 'Haruka lives in Kyoto, studied garden history and knows where to eat in every town on the route.'),
    ('Marco Bellini', 'Italy', '1507003211169-0a1dd7228f2d', 'Marco is a certified mountain leader from Cortina and the son of a hut keeper.'),
    ('Sigrún Jónsdóttir', 'Iceland', '1508214751196-bcfd4ca60f91', 'Sigrún is a geologist who prefers to teach on top of a volcano.'),
    ('Youssef Amrani', 'Morocco', '1506794778202-cad84cf45f1d', 'Youssef was born in Imlil and leads all our trips in the Atlas Mountains.'),
    ('Pemba Sherpa', 'Nepal', '1566753323558-f4e0952af115', 'Pemba has been to Base Camp ninety-one times and still stops to look.'),
    ('Arjun Rathore', 'India', '1595152772835-219674b2a8a6', 'Arjun is a historian from Jodhpur with a gift for finding the best breakfast.'),
]
L, J, H, M, S, Y, P, A = [g[0] for g in GUIDES]

# title, slug, destination tag, style tags, guide, photo, extra photos, days, price, route, group, level, season, excerpt, story, highlights, plan, included, extra
TOURS = [
    ('Inca Trail and Machu Picchu', 'Peru', ['Walking', 'Culture'], L, MACHU, [MACHU2, EVEREST, TENT], 8, '$1,490', 'Cusco to Machu Picchu', 'Up to 12 people', 'Challenging', 'April to October',
     'Four days on foot to the Sun Gate, with a day in Cusco before and after.',
     ['This is the classic way to reach Machu Picchu: over three mountain passes, past ruins that no road has ever reached, and through the Sun Gate at first light.', 'We spend two days in the Sacred Valley first, so you are used to the altitude before the walking starts. Porters carry the camp and the food. You carry a day pack.'],
     ['Walk the full 26-mile Inca Trail', 'Arrive at Machu Picchu before the day visitors', 'Eat lunch with a weaving family in Chinchero', 'Certified local guides and fairly paid porters'],
     ['Day 1 | Arrive in Cusco | We meet you at the airport and walk to dinner in the old town.', 'Day 2 | The Sacred Valley | Markets, terraces and a slow day to get used to the height.', 'Day 3 | The trail begins | An easy first day along the Urubamba river to camp at Wayllabamba.', 'Day 4 | Dead Woman’s Pass | The hardest climb and the best view, at 13,800 feet.', 'Day 5 | Ruins and cloud forest | Two more passes, with orchids and hummingbirds on the way down.', 'Day 6 | Machu Picchu | Through the Sun Gate at dawn, then a tour of the city.', 'Day 7 | Back to Cusco | A free day, and a last dinner together.', 'Day 8 | Fly home | We take you to the airport.'],
     ['Trail permit and all entrance fees', 'Seven nights in hotels and camp', 'All meals on the trail', 'Porters and camping equipment'], ['Flights to Cusco', 'Travel insurance', 'Sleeping bag, $30 to rent']),
    ('Serengeti and Ngorongoro safari', 'Tanzania', ['Wildlife'], J, JEEP, [ACACIA, KILI, GIRAFFE], 7, '$2,650', 'Arusha to the Serengeti', 'Up to 6 people', 'Easy', 'June to February',
     'Six guests, one open vehicle and a week in the best of northern Tanzania.',
     ['Most safaris rush between parks. We visit two and stay long enough to see what the animals do when nothing much is happening.', 'You sleep in small tented camps inside the parks, so you are already there at sunrise when the gates open for everyone else.'],
     ['A window seat for every guest', 'Two full days with the great migration', 'The floor of the Ngorongoro crater at dawn', 'A walk with Maasai guides'],
     ['Day 1 | Arusha | Arrive, rest and meet Joseph over dinner.', 'Day 2 | Tarangire | Elephants and baobab trees, and your first night under canvas.', 'Day 3 | Into the Serengeti | A long and beautiful drive, with lunch on the plains.', 'Day 4 | The central Serengeti | Lions, cheetahs and leopards around the Seronera river.', 'Day 5 | Following the herds | A full day with the migration, wherever it is that week.', 'Day 6 | Ngorongoro | Down into the crater at first light.', 'Day 7 | Home | Back to Arusha for your flight.'],
     ['Park fees', 'Private 4x4 with an open roof', 'Tented camps and all meals', 'Drinking water'], ['Flights to Kilimanjaro', 'Visa', 'Tips']),
    ('Kyoto, Nara and Mount Fuji', 'Japan', ['Culture', 'Food'], H, KYOTO, [FUJI, PAGODA, NEON], 10, '$2,980', 'Tokyo to Kyoto', 'Up to 12 people', 'Easy', 'March to November',
     'Temples, tea and quiet mountain towns, traveling by train with a local guide.',
     ['We leave the busy sights to the middle of the day and visit them early, when the gravel has just been raked and the only sound is a broom.', 'Between the cities we stay in a traditional inn below Mount Fuji, with a hot spring and a dinner you will talk about for years.'],
     ['The Fushimi Inari gates before breakfast', 'A night in a traditional inn', 'A tea lesson with a third-generation master', 'All trains, including the bullet train'],
     ['Days 1 and 2 | Tokyo | Old neighborhoods, a fish market breakfast and a first evening out.', 'Days 3 and 4 | Mount Fuji | Lakes, short walks and a night in a ryokan.', 'Day 5 | Takayama | A wooden mountain town and its morning market.', 'Days 6 to 8 | Kyoto | Temples, gardens and a free afternoon.', 'Day 9 | Nara | Deer, giant Buddhas and a farewell dinner.', 'Day 10 | Home | The airport is a direct train away.'],
     ['Nine nights in small hotels', 'All trains', 'Breakfasts and four dinners', 'Entrance fees'], ['Flights to Tokyo', 'Lunches']),
    ('Marrakech and the Atlas Mountains', 'Morocco', ['Walking', 'Culture'], Y, MARRAKECH, [KASBAH, TILES, HIKER], 6, '$890', 'Marrakech to Imlil and back', 'Up to 12 people', 'Moderate', 'All year',
     'Two days in the old city, then three walking between Berber villages.',
     ['The mountains begin an hour from the airport. In one short week you can get lost in the markets, walk between walnut groves and drink mint tea in a house with a view of North Africa’s highest peak.', 'Mules carry the bags. The walking is four to five hours a day on good paths.'],
     ['A cooking lesson in a riad', 'Three days of village-to-village walking', 'Lunch with Youssef’s family in Imlil', 'A hammam to finish'],
     ['Day 1 | Marrakech | Arrive and explore the square after dark.', 'Day 2 | Markets and gardens | A morning with a craftsman, an afternoon in the kitchen.', 'Day 3 | To Imlil | Into the mountains and a first short walk.', 'Day 4 | Over the pass | The Tizi n’Tamatert and the villages behind it.', 'Day 5 | The Azzaden valley | A quiet valley and the last night in the hills.', 'Day 6 | Home | Back to Marrakech for a hammam and your flight.'],
     ['Riads and guesthouses', 'All meals in the mountains', 'Mules and muleteers', 'Transport'], ['Flights to Marrakech', 'Two lunches']),
    ('Iceland, the complete ring road', 'Iceland', ['Wildlife', 'Walking'], S, FALLS, [BLACKSAND, AURORA, LAKEPACK], 8, '$2,390', 'Reykjavík, all the way around', 'Up to 12 people', 'Easy', 'May to October',
     'Waterfalls, glaciers and black beaches, once around the whole island.',
     ['Most visitors see the south coast in a day and turn around. We keep going, because the best of Iceland starts where the buses stop.', 'Sigrún explains how the island was made while you stand on the evidence. In September and October there is a good chance of northern lights.'],
     ['A guided walk on a glacier', 'Whale watching in Húsavík', 'Hot springs that are not in the guidebooks', 'Northern lights from September'],
     ['Day 1 | Reykjavík | Meet the group and walk the harbor.', 'Day 2 | The south coast | Waterfalls and a black sand beach.', 'Day 3 | On the ice | A glacier walk and a lagoon full of icebergs.', 'Day 4 | The east fjords | Fishing villages and reindeer.', 'Day 5 | Mývatn | Craters, steam and a natural bath.', 'Day 6 | Húsavík | Whales in the morning, Akureyri at night.', 'Day 7 | Snæfellsnes | A whole country in one peninsula.', 'Day 8 | Home | Back to the airport by noon.'],
     ['Seven nights in country hotels', 'Minibus and driver', 'Breakfasts', 'Glacier walk with equipment'], ['Flights to Reykjavík', 'Dinners']),
    ('Dolomites, hut to hut', 'Italy', ['Walking', 'Food'], M, BOAT, [LAKE, CABIN, TRAIL], 7, '$1,380', 'Lago di Braies to Cortina', 'Up to 10 people', 'Moderate', 'June to September',
     'Six days of high paths and mountain huts, with your bag carried for you.',
     ['Pale towers of rock, green meadows and a hut at the end of each day with a hot shower and a very good cook.', 'You walk five to six hours a day with a light pack. Your main bag travels ahead by road or cable car.'],
     ['The best stages of the Alta Via 1', 'Dumplings, strudel and local wine', 'Sunset from the Rifugio Lagazuoi', 'A swim in a mountain lake'],
     ['Day 1 | Lago di Braies | Meet at the lake, with time to row across it.', 'Day 2 | Up to Fanes | The first climb, through larch forest to high meadows.', 'Day 3 | Lagazuoi | Tunnels, history and a terrace at 9,000 feet.', 'Day 4 | Cinque Torri | Five towers and the climbers on them.', 'Day 5 | Nuvolau | The oldest hut in the Dolomites.', 'Day 6 | Down to Cortina | A last long lunch and a farewell dinner.', 'Day 7 | Home | Transfer to Venice airport.'],
     ['Huts and hotels', 'Breakfasts and dinners', 'Luggage transfers', 'Transfer to Venice'], ['Flights to Venice', 'Lunches']),
    ('Everest Base Camp trek', 'Nepal', ['Walking'], P, STUPA, [EVEREST, BRIDGE, HIKER], 14, '$1,850', 'Lukla to Base Camp', 'Up to 12 people', 'Challenging', 'March to May, October to November',
     'Two weeks through Sherpa country at a pace that lets you enjoy it.',
     ['You do not need to be a climber to stand at the foot of Everest. You need time, a steady pace and a guide who knows when to stop for tea.', 'We take two extra days to get used to the altitude, which is why almost everyone who starts this trek with us finishes it.'],
     ['Sunrise over Everest from Kala Patthar', 'Two extra rest days', 'Tengboche monastery at prayer time', 'One porter for every two guests'],
     ['Days 1 and 2 | Kathmandu | Temples, a gear check and a good dinner.', 'Days 3 to 5 | Lukla to Namche | A short flight, high bridges and the first rest day.', 'Days 6 to 8 | Tengboche and Dingboche | The monastery, then a second rest day.', 'Days 9 and 10 | Base Camp | The foot of the Khumbu icefall, and Kala Patthar at dawn.', 'Days 11 to 13 | The way down | Quicker, warmer and with more cake.', 'Day 14 | Home | From Kathmandu.'],
     ['Lodges and all meals on the trek', 'Permits and porters', 'Flights to and from Lukla', 'First-aid trained guides'], ['Flights to Kathmandu', 'Travel insurance', 'Hot showers']),
    ('Rajasthan and the Taj Mahal', 'India', ['Culture', 'Food'], A, JAIPUR, [TAJ, TAJ2, NEON], 12, '$1,690', 'Delhi to Udaipur', 'Up to 12 people', 'Easy', 'October to March',
     'Forts, markets and desert towns from Delhi to Udaipur.',
     ['A route through northern India that leaves time for the things between the monuments: a tea seller, a block printer, a wedding you are invited to join.', 'We travel by train where the train is the best part, and by private bus where it is not.'],
     ['The Taj Mahal at sunrise', 'Two nights in a restored fort', 'A street food evening in Jaipur', 'A boat on Lake Pichola'],
     ['Days 1 and 2 | Delhi | Old Delhi by rickshaw and a first thali.', 'Day 3 | Agra | The Taj Mahal, first late, then early.', 'Days 4 to 6 | Jaipur | The pink city, block printing and street food.', 'Days 7 and 8 | The desert | A fort hotel and a night under the stars.', 'Days 9 to 11 | Jodhpur and Udaipur | Blue walls, white palaces and a lake.', 'Day 12 | Home | From Udaipur.'],
     ['Heritage hotels', 'Trains and private bus', 'Breakfasts and five dinners', 'Entrance fees'], ['Flights', 'Visa', 'Lunches']),
    ('Venice and the Cinque Terre', 'Italy', ['Food', 'Culture'], M, CINQUE, [VENICE, LAKE, MAPS], 6, '$1,290', 'Venice to La Spezia', 'Up to 12 people', 'Easy', 'April to October',
     'Canals, cliff paths and long lunches by the sea.',
     ['Two very different corners of Italy joined by a beautiful train ride. We stay in Venice after the day visitors leave and in the Cinque Terre before they arrive.', 'The walking is optional, and there is always a train back to the beach.'],
     ['Venice early and late', 'A pasta lesson with a view', 'The cliff path from Vernazza', 'Wine from the terraces above the sea'],
     ['Day 1 | Venice | Meet by the canal and get lost on purpose.', 'Day 2 | The islands | Burano, Torcello and lunch by the lagoon.', 'Day 3 | Across Italy | A train to the coast and a swim.', 'Day 4 | The cliff path | Vernazza to Monterosso, with stops.', 'Day 5 | Pasta and pesto | A lesson, then dinner on the terrace.', 'Day 6 | Home | From Pisa.'],
     ['Five nights in small hotels', 'All trains', 'Breakfasts and two dinners', 'Cooking lesson'], ['Flights to Venice', 'Lunches']),
]

# name, code, coords, months, language, money, visa, photo, excerpt, body, reasons, sights
PLACES = [
    ('Peru', 'Peru', '13.2° S 72.5° W', 'April to October', 'Spanish and Quechua', 'Sol', 'Not needed for US citizens', MACHU2, 'Mountains, markets and a city in the clouds.', 'Cusco was the center of an empire, and it still feels like the center of something. Give yourself two slow days there before you do anything energetic.', ['The Inca Trail with a guide who grew up beside it', 'Markets where people still trade potatoes for wool', 'Some of the best food in South America'], [('Machu Picchu', 'Best at first light, before the buses arrive.', MACHU), ('The high passes', 'Three of them on the Inca Trail, each with a different view.', EVEREST)]),
    ('Tanzania', 'Tanzania', '2.3° S 34.8° E', 'June to February', 'Swahili and English', 'Shilling', 'Online, before you travel', ACACIA, 'Two parks, one crater and more lions than people.', 'The migration never really stops; it only moves. Joseph follows it all year, so ask him where the herds will be when you want to travel.', ['Never more than six guests in a vehicle', 'Camps inside the parks', 'Guides who were born here'], [('The Serengeti', 'Grass to the horizon in every direction.', JEEP), ('Kilimanjaro', 'On a clear morning you can see it from breakfast.', KILI)]),
    ('Japan', 'Japan', '35.0° N 135.8° E', 'March to November', 'Japanese', 'Yen', 'Not needed for US citizens', FUJI, 'Quiet temples, fast trains and dinner at the counter.', 'Japan is easy to travel in and hard to understand, which is why a guide makes such a difference here.', ['Temples before the crowds', 'A night in a traditional inn', 'Meals you would never find on your own'], [('Old Kyoto', 'Wooden streets that are best after dark.', KYOTO), ('Kiyomizu-dera', 'A temple above a sea of maples.', PAGODA)]),
    ('Morocco', 'Morocco', '31.6° N 8.0° W', 'September to May', 'Arabic, Berber and French', 'Dirham', 'Not needed for US citizens', KASBAH, 'Old cities, high villages and a lot of mint tea.', 'You can have breakfast in a palace courtyard and lunch in a mountain village on the same day.', ['Mountains one hour from the airport', 'Riads owned by the families who run them', 'The warmest welcome of any trip we run'], [('Marrakech', 'The square at sunset, from a roof.', MARRAKECH), ('Tilework', 'Look down, look up, look behind the door.', TILES)]),
    ('Iceland', 'Iceland', '64.1° N 21.9° W', 'May to October', 'Icelandic and English', 'Króna', 'Not needed for US citizens', BLACKSAND, 'Fire, ice and very good swimming pools.', 'The weather changes every ten minutes, so we plan each day the evening before. It works better than any fixed program.', ['A geologist as your guide', 'All the way around, not only the south', 'Northern lights from September'], [('Seljalandsfoss', 'You can walk behind the water.', FALLS), ('Northern lights', 'Never promised, often seen.', AURORA)]),
    ('Italy', 'Italy', '46.5° N 12.1° E', 'April to October', 'Italian', 'Euro', 'Not needed for US citizens', VENICE, 'High paths, small towns and long lunches.', 'We run two trips here: one with boots and one with sandals. Both of them are built around dinner.', ['Huts with excellent cooks', 'Small hotels, never chains', 'Trains instead of coaches'], [('The Dolomites', 'Pale rock that turns pink in the evening.', CABIN), ('Cinque Terre', 'Five villages and one path between them.', CINQUE)]),
    ('Nepal', 'Nepal', '28.0° N 86.9° E', 'March to May, October to November', 'Nepali', 'Rupee', 'On arrival', EVEREST, 'The highest mountains and the kindest hosts.', 'Trekking here is village life with a view. You walk from one kitchen to the next, and the mountains come along.', ['Two extra days for the altitude', 'Sherpa guides and fair wages', 'Lodges we have known for years'], [('Base Camp', 'A tent city at the foot of the icefall.', STUPA), ('High bridges', 'You get used to them. Almost.', BRIDGE)]),
    ('India', 'India', '27.2° N 78.0° E', 'October to March', 'Hindi and English', 'Rupee', 'Online, before you travel', TAJ2, 'Color, noise, kindness and breakfast at six.', 'Your first day in India will be loud and your last will be too short. In between, let somebody else handle the timetable.', ['Forts you can sleep in', 'Street food with a cook who knows the vendors', 'Private bus and the best trains'], [('The Taj Mahal', 'Twice: once late, once early.', TAJ), ('Jaipur', 'A pink city with a palace made of windows.', JAIPUR)]),
]

ARTICLES = [
    ('What to pack for two weeks in one bag', PACK, M, 'A packing list that has survived forty trips.', [('p', 'You will wear your three favorite things and carry everything else for no reason. Start with those three.'), ('h2', 'The list'), ('ul', ['Three shirts, two pairs of trousers, one warm layer', 'A rain jacket that really is waterproof', 'Shoes you have already walked fifty miles in', 'A small towel and a long charging cable', 'Earplugs']), ('p', 'Put it all on the bed, then put a third of it back in the closet.')]),
    ('How to prepare for a week of walking', TRAIL, L, 'Eight weeks, three walks a week and no gym.', [('p', 'The best training for walking is walking. Hills help. So does wearing the pack you will use.'), ('h2', 'A simple plan'), ('ul', ['Weeks 1 to 3: three walks of one hour', 'Weeks 4 to 6: add a longer walk on Saturday', 'Weeks 7 and 8: two long walks in a row']), ('p', 'If you can walk for four hours on Saturday and still want to go out on Sunday, you are ready.')]),
    ('When to see the northern lights', AURORA, S, 'Dark skies, clear nights and a little patience.', [('p', 'The lights are there all year. You need darkness to see them, so the season in Iceland runs from September to April.'), ('p', 'Go for at least a week, stay outside the city and sleep in your socks. Somebody will knock on your door at two in the morning, and you will be glad they did.')]),
    ('Five dishes to try in Morocco', TILES, Y, 'Start with breakfast.', [('p', 'Everybody knows couscous. On Fridays you should eat it. On the other days, try these.'), ('ul', ['Msemen, a square flatbread with honey', 'Bissara, a thick bean soup for cold mornings', 'Tanjia, slow-cooked in the ashes of the bath house', 'Zaalouk, smoky eggplant salad', 'Orange with cinnamon'])]),
    ('Traveling with a group when you came alone', FRIENDS, H, 'More than half of our guests do.', [('p', 'By the second dinner nobody remembers who arrived with whom. If you like your own company, take a morning off; the guide will tell you where the others are having lunch.'), ('p', 'You can book a single room on every trip, or share with somebody of your own gender and pay no supplement.')]),
    ('How to behave around wild animals', GIRAFFE, J, 'Quietly, mostly.', [('p', 'A good sighting is one where the animal does not notice you. We keep our distance, turn off the engine and wait.'), ('ul', ['Speak softly and stay seated', 'Leave the flash at home', 'Never ask your guide to get closer'])]),
]

REVIEWS = [
    ('Hannah and Tom', 'Inca Trail, May', 5, 'Lucía knew every stone, every bird and every person we met. We cried a little at the Sun Gate and we are not sorry.'),
    ('Miriam K.', 'Serengeti safari, July', 5, 'Six of us, one vehicle and a guide who could read the grass. We watched a cheetah teach her cubs for an entire morning.'),
    ('Andre L.', 'Dolomites, September', 5, 'I came alone and left with nine friends and a dumpling recipe. The huts are wonderful and the bags arrived every time.'),
    ('Sophie B.', 'Iceland, October', 5, 'Sigrún woke us at two for the lights. The whole group stood in a field in pajamas. Best night of the year.'),
    ('Paul R.', 'Kyoto and Mount Fuji, April', 4, 'A thoughtful trip with excellent food. I would have liked one more free day in Kyoto.'),
]


def main():
    e = tdc.Export('milepost')
    who = {n: e.user(n, bio, where, image=img(p, 600)) for n, where, p, bio in GUIDES}
    e.tag('Tours', 'Every trip we run, all with a local guide and a small group.', img(FRIENDS))
    e.tag('Guides', 'Packing, preparing and what to eat when you get there. Written by the people who guide.', img(MAPS))
    fields = {}

    # The first tour in the list is the newest, so it leads the homepage.
    for i, (title, dest, styles, guide, pic, more, days, price, route, group, level, season, ex, story, high, plan, inc, extra) in enumerate(TOURS):
        pid = e.post(title, [('p', p) for p in story], tags=['Tours', dest] + styles, authors=[who[guide]], excerpt=ex, image=img(pic), days_ago=20 + i * 3)
        fields[pid] = {'tour_days': str(days), 'tour_price': price, 'tour_route': route, 'tour_group': group, 'tour_level': level, 'tour_event': tdc.slugify(title),
                       'tour_photos': [img(p, 1400) for p in more], 'tour_highlights': high, 'tour_plan': plan, 'tour_included': inc, 'tour_extra': extra}
    for i, (title, pic, guide, ex, blocks) in enumerate(ARTICLES):
        e.post(title, blocks, tags=['Guides'], authors=[who[guide]], excerpt=ex, image=img(pic), days_ago=2 + i * 2)
    for i, (name, code, coords, months, lang, money, visa, pic, ex, text, reasons, sights) in enumerate(PLACES):
        pid = e.post(name, [('p', text)], tags=['#destination'], authors=[who[L]], excerpt=ex, image=img(pic), kind='page', slug=tdc.slugify(name) + '-tours', days_ago=80 - i)
        fields[pid] = {'dest_tag': tdc.slugify(name), 'dest_code': code, 'dest_coords': coords, 'dest_months': months, 'dest_language': lang, 'dest_currency': money, 'dest_visa': visa,
                       'dest_reasons': reasons, 'dest_sights': [f'{a} | {b} | {img(c, 700)}' for a, b, c in sights]}

    page = lambda *a, **k: e.post(*a, authors=[who[M]], kind='page', days_ago=60, **k)
    page('All tours', [], slug='tours', excerpt='Nine trips, never more than twelve people, always with a guide who lives there.')
    page('Destinations', [], slug='destinations', excerpt='Eight countries we know well enough to call home.')
    about = page('About us', [('h2', 'We started with one trip and one guide'), ('p', 'In 2009 Lucía took eleven strangers over the Inca Trail. By the third day they were a group, and by the last they had planned the next trip. Fernway grew from there.'),
                              ('p', 'We are still small. Every guide lives in the country they show you, sets their own pace and is paid well for it. We run nine tours because those are the ones we would take our own families on.')],
                 tags=['#tour-company'], slug='about-us', image=img(FRIENDS, 1400))
    fields[about] = {
        'trip_reasons': ['Backpack | Small groups | Never more than twelve people, and only six on safari. You will know every name by dinner.', 'Guide | Local guides | Every guide lives in the country they show you. They know the paths, the cooks and the shortcuts.', 'Price | One clear price | Rooms, transport, guides and most meals are included. We tell you exactly what is not.'],
        'trip_figures_heading': 'On the road since 2009', 'trip_figures': ['Suitcase | 640 | Trips completed', 'People | 7,200 | Happy travelers', 'Signpost | 8 | Countries', 'Tent | 31 | Local guides'],
        'trip_ways_heading': 'Three ways to travel with us',
        'trip_ways': [f'Join a group | Pick a date and come along. Most guests travel alone or in pairs. | {img(TRAIL, 900)}', f'Bring your own group | Any tour can be private for families, friends or a company, from six people. | {img(FIRE, 900)}', f'Have one made for you | Tell us what you like and we will plan a trip from the first day to the last. | {img(MAPS, 900)}']}
    page('Plan my trip', [('h2', 'What happens next'), ('p', 'A guide reads your message, usually the same day. You get a first idea by email, with a price, and we change it until it is right.'), ('p', 'There is no charge for planning, and you decide only when you are happy with it.')], slug='plan-my-trip', image=img(MAPS, 1200), excerpt='Tell us where, when and with whom. We will do the rest.')
    page('Contact us', [('p', 'We answer within one working day, usually sooner.')], slug='contact', image=img(BRIDGE, 1200), excerpt='Questions about a tour, a date or your boots? Ask away.')
    page('Booking conditions', [('p', 'This is sample text. Replace it with your own conditions before you publish your site.'), ('h2', 'Changing or canceling'), ('p', 'You can change your dates free of charge until sixty days before departure.')], slug='booking-conditions')
    page('Privacy policy', [('p', 'This is sample text. Replace it with your own policy before you publish your site.'), ('h2', 'What we keep'), ('p', 'Your name, contact details and what we need to arrange your trip.')], slug='privacy')

    e.setting('title', 'Fernway Tours')
    e.setting('description', 'Small group tours in eight countries, led by guides who live there.')
    places = [{'label': p[0], 'url': f'/{tdc.slugify(p[0])}-tours/'} for p in sorted(PLACES)]
    e.setting('navigation', [{'label': 'Home', 'url': '/'}, {'label': 'Tours', 'url': '/tours/'}, {'label': 'Destinations', 'url': '/destinations/', 'children': places}, {'label': 'Dates', 'url': '/events/'},
                             {'label': 'About', 'url': '/about-us/'}, {'label': 'Travel guides', 'url': '/tag/guides/'}, {'label': 'Contact', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('Booking conditions', '/booking-conditions/'), ('Privacy policy', '/privacy/'), ('Contact', '/contact/')])

    def field(kind, label, required=False, options=()):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': '', 'help': ''}

    def link(label, url, pic='', desc=''):
        return {'label': label, 'url': url, 'image': img(pic, 700) if pic else '', 'desc': desc}
    t = {x[0]: x for x in TOURS}
    pick = ['Inca Trail and Machu Picchu', 'Serengeti and Ngorongoro safari', 'Dolomites, hut to hut', 'Iceland, the complete ring road']
    mega = {'settings': {'look': 'classic', 'trigger': 'hover', 'delay': 100, 'animation': 'slide', 'width': 'container', 'max_width': 1240, 'align_to': 'header', 'breakpoint': 1161, 'mobile': 'accordion',
                         'colors': 'custom', 'bg': '#ffffff', 'fg': '#15241f', 'accent': '#16714a', 'radius': 14, 'shadow': 'strong', 'top_hover': 'underline', 'indicator': True, 'overlay': False, 'gap': 4},
            'items': [
        {'id': 'tours', 'label': 'Tours', 'url': '/tours/', 'kind': 'mega', 'panel': {'columns': 4, 'footer_text': 'Nine tours, with new dates every month.', 'footer_label': 'See all dates and prices', 'footer_url': '/events/', 'blocks': [
            {'id': 'top', 'kind': 'links', 'title': 'Most popular tours', 'list_style': 'photos', 'span': 4, 'links': [link(n, f'/{tdc.slugify(n)}/', t[n][4], f'{t[n][6]} days from {t[n][7]}') for n in pick]}]}},
        {'id': 'places', 'label': 'Destinations', 'url': '/destinations/', 'kind': 'mega', 'panel': {'columns': 4, 'blocks': [
            {'id': 'all', 'kind': 'links', 'title': 'Where we go', 'list_style': 'columns', 'span': 2, 'links': [link(p['label'], p['url']) for p in places]},
            {'id': 'pic', 'kind': 'image', 'span': 2, 'image': img(LAKE, 1000), 'title': 'All destinations', 'caption': 'See them on the map', 'url': '/destinations/'}]}},
        {'id': 'dates', 'label': 'Dates', 'url': '/events/', 'kind': 'link'},
        {'id': 'about', 'label': 'About', 'url': '/about-us/', 'kind': 'link'},
        {'id': 'guides', 'label': 'Travel guides', 'url': '/tag/guides/', 'kind': 'link'},
        {'id': 'contact', 'label': 'Contact', 'url': '/contact/', 'kind': 'link'}]}
    coords = {'Peru': (-13.163, -72.545), 'Tanzania': (-2.333, 34.833), 'Japan': (35.011, 135.768), 'Morocco': (31.629, -7.981), 'Iceland': (64.147, -21.942), 'Italy': (46.537, 12.135), 'Nepal': (28.004, 86.857), 'India': (27.175, 78.042)}
    e.vuuut = {
        'title': 'Tour operator',
        'description': 'A tour company with nine tours, eight destinations, bookable departures, guides, reviews, a map and travel guides.',
        'tools': ['events-tours'],
        'theme_settings': {'address': '1480 Pearl Street, Boulder, CO 80302', 'email': 'hello@fernway.example', 'hero_image': img(FRIENDS)},
        'mega_menus': [{'name': 'Milepost menu', 'primary': True, 'data': mega}],
        'maps': [{'name': 'Tours', 'slug': 'tours', 'height': 480, 'zoom': 0, 'pin': 'green', 'places': [
            {'title': p[0], 'latitude': coords[p[0]][0], 'longitude': coords[p[0]][1], 'address': '', 'description': p[8], 'url': f'/{tdc.slugify(p[0])}-tours/', 'tint': 'green'} for p in PLACES]}],
        'forms': [
            {'name': 'Plan my trip', 'submit_label': 'Send my plans', 'success_message': 'Thank you. A guide will write to you within one working day.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('select', 'Where would you like to go?', False, [p[0] for p in PLACES] + ['I am not sure yet']), field('text', 'When?', False), field('radio', 'Who is coming?', False, ['Just me', 'Two of us', 'A family', 'A group of friends']),
                        field('checkboxes', 'What do you enjoy?', False, ['Walking', 'Culture', 'Wildlife', 'Food', 'Doing very little']), field('textarea', 'Tell us about your trip', False)]},
            {'name': 'Ask a question', 'submit_label': 'Send my question', 'success_message': 'Thank you. We will reply within one working day.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('textarea', 'Your question', True)]}],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'body': b, 'source': 'google', 'featured': i < 4} for i, (a, r, n, b) in enumerate(REVIEWS)],
    }
    e.write()
    path = os.path.join(tdc.ROOT, 'milepost', 'demo', 'milepost-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
