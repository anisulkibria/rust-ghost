#!/usr/bin/env python3
"""Build content/themes/autograph/demo/: the articles of Noah Reyes, a made-up
designer and photographer in Valencia. Projects, services, experience and
client words come from the portfolio sample `designer-photographer`.

    python3 tools/demos/autograph-demo.py
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

photo = lambda i, w=1600: f'https://images.unsplash.com/photo-{i}?w={w}&q=80&auto=format&fit=crop'
FACE = 'https://images.unsplash.com/photo-1501196354995-cbb51c65aaea?w=600&h=600&q=80&auto=format&fit=crop&crop=faces'
e = tdc.Export('autograph')
noah = e.user('Noah Reyes', 'Designer and photographer in Valencia. Teaches a workshop on daylight twice a year.', 'Valencia, Spain', image=FACE)
e.tag('Photography', 'Light, equipment and working with people.')
e.tag('Design', 'Brands, colors and sketchbooks.')
e.tag('Travel', 'Trips for work, and what I take with me.')
for tag, color in zip(e.tags, ('#6165f4', '#fb406c', '#00c8e3')):
    tag['accent_color'] = color

POSTS = [
    ('How to use hard sunlight in a portrait', ['Photography'], '1529139574466-a303027c1d8b', 'Many photographers wait for clouds. At noon you only need a wall, a hat and a little patience.', [
        ('p', 'In Valencia the sun shines on most days of the year, so I had to learn to work with it. Hard light gives clear shadows and strong colors, and both can help a portrait.'),
        ('h2', 'Look for a plain wall'), ('p', 'A light wall reflects the sun and softens the dark side of the face. Avoid a busy background, because every shadow already adds a shape to the picture.'),
        ('h2', 'Turn the person, not the camera'), ('p', 'Ask the person to turn slowly until the shadow of the nose becomes short. That is usually the most flattering angle, and it also stops them from squinting.'),
        ('quote', 'If the shadow looks good on the ground, it will look good on the face.'),
        ('h2', 'Three settings to begin with'), ('ul', ['Expose for the bright side of the face', 'Use the lowest ISO your camera has', 'Close the aperture to f/5.6 or f/8']),
        ('p', 'Take breaks in the shade. People relax there, and the picture after the break is often the best one.')]),
    ('Five color palettes I return to', ['Design'], '1572044162444-ad60f128bdea', 'Each one began with something I saw on the street, and each has worked for a real client.', [
        ('p', 'I keep a folder of colors that I photograph on walks. When a new project starts, I open the folder before I open a design program.'),
        ('h2', 'Where they come from'), ('ul', ['Tiles from an old kitchen: green, cream and dark red', 'A fishing boat: blue, white and rust', 'The market in July: orange, pink and leaf green', 'A school notebook: navy, gray and one yellow line', 'Wet sand: beige, brown and pale blue']),
        ('h2', 'How I test them'), ('p', 'I print each palette on ordinary paper and leave it on the table for a week. Colors that still look right on the last day go to the client.')]),
    ('What I pack for a week of photographs', ['Travel', 'Photography'], '1522199710521-72d69614c702', 'One bag, two lenses and a list that gets shorter every year.', [
        ('p', 'My first work trip needed two suitcases. Today everything fits into one bag that goes under the seat of a plane.'),
        ('h2', 'Always in the bag'), ('ul', ['One camera and two small lenses', 'Three batteries and one charger', 'Two memory cards for each day', 'A notebook and a soft pencil', 'A white cloth, which is useful as a reflector and as a towel']),
        ('h2', 'What stays at home'), ('p', 'I no longer take a tripod. If the light is too low, I put the camera on a wall or a chair. I miss a picture now and then, but I walk much further.')]),
    ('How to feel at ease in front of a camera', ['Photography'], '1522075469751-3a6694fb2f61', 'Advice I give to clients on the day before their portrait.', [
        ('p', 'Almost everyone tells me that they do not look good in photographs. They usually mean that nobody has given them time.'),
        ('h2', 'Before we meet'), ('p', 'Wear something you have worn often. New clothes feel stiff, and you will notice them all day. Bring a second shirt in another color.'),
        ('h2', 'During the hour'), ('p', 'We begin with a walk and a coffee. I take pictures from the start, and I show you a few of them after ten minutes. Most people relax when they see that it is going well.'),
        ('h2', 'What to do with your hands'), ('p', 'Hold something. A cup, a book or the edge of a table is enough. Hands that have a task look natural.')]),
    ('Why I still sketch on paper', ['Design'], '1581291518857-4e27b48ff24e', 'A pencil is slower than a mouse, and that is the reason I use one.', [
        ('p', 'Every logo I have designed began as a page of small drawings. On paper I make thirty in an hour, and nobody expects any of them to be finished.'),
        ('h2', 'Small and many'), ('p', 'I draw each idea at the size of a coin. If it works at that size, it will work on a business card and in the corner of a website.'),
        ('h2', 'Show the page to the client'), ('p', 'I bring the sketchbook to the first meeting. People speak more freely about a pencil drawing than about a finished screen, and we find the right direction sooner.')]),
    ('Two days in Lisbon with one lens', ['Travel'], '1547624643-3bf761b09502', 'I left the zoom at home and learned to walk closer.', [
        ('p', 'A client asked for pictures of the city at night. I took a single 35 mm lens and two pairs of comfortable shoes.'),
        ('h2', 'The first evening'), ('p', 'With one lens you stop choosing and start moving. I walked up to signs, windows and people, and I asked before I took a portrait. Only one person said no.'),
        ('h2', 'What I brought home'), ('p', 'From four hundred pictures the client chose nineteen. Twelve of them were made within ten steps of a doorway, because that is where the light was.')]),
    ('How I plan a workshop for beginners', ['Photography', 'Design'], '1516035069371-29a1b244cc32', 'Six people, one table and an exercise every half hour.', [
        ('p', 'I have taught the daylight workshop fourteen times. The plan has become simpler each time.'),
        ('h2', 'The morning'), ('p', 'We look at one window for an hour. Everyone takes the same portrait at nine, ten and eleven, and we compare the prints on the table.'),
        ('h2', 'The afternoon'), ('p', 'Pairs go out for two hours with a single task, such as finding five kinds of shade. The task keeps them busy, so they forget to worry about the camera.'),
        ('h2', 'The next workshop'), ('p', 'Groups are small, and beginners are welcome. Send me a message if you want to hear about the next date.')]),
]
for i, (title, tags, img, excerpt, body) in enumerate(POSTS):
    e.post(title, body, tags=tags, authors=[noah], excerpt=excerpt, image=photo(img), days_ago=6 + i * 24)
e.post('Stories', [('p', 'Articles about photography, design and travel.')], authors=[noah], kind='page', slug='stories', days_ago=200)
for k, v in (('title', 'Noah Reyes'), ('description', 'Designer and photographer in Valencia.')):
    e.setting(k, v)
e.menu('navigation', [('Projects', '/portfolio/'), ('Services', '/portfolio/services/'), ('About', '/portfolio/about/'), ('Stories', '/stories/'), ('Contact', '/portfolio/contact/')])
e.menu('secondary_navigation', [('Résumé', '/portfolio/resume/')])
e.vuuut = {
    'theme': 'autograph', 'title': 'Designer and photographer',
    'description': 'The portfolio of a designer and photographer: eight projects, four services, a photo diary, experience and seven articles.',
    'tools': ['designer-photographer'],
    'builder_home': 'autograph-homepage.json',
    'theme_settings': {'roles': 'Designer; Photographer; Teacher', 'time': 'Photography | 40; Brand design | 30; Websites | 20; Workshops | 10',
                       'works_photo': photo('1606819717115-9159c900370b', 2000), 'contact_photo': photo('1455390582262-044cdead277a')},
}
e.write()
