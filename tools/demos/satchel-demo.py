#!/usr/bin/env python3
"""Build content/themes/satchel/demo/satchel-demo.json.

    python3 tools/demos/satchel-demo.py

An English-medium school's news, a News page and the menus, plus a `vuuut`
header that loads the tools a school runs on: Brightwater International
School in the Institute (stages, classes from Playgroup to A level,
teachers, notices, term dates) and the school's events calendar.
Photographs are Unsplash (checked to resolve on 2026-12-11); replace them
with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


CLASS_BUSY = '1509062522246-3755977927d7'
KIDS_WRITING = '1588072432836-e10032774350'
TEACHER_CLASS = '1577896851231-70ef18881754'
LOVE_TO_LEARN = '1546410531-bb4caa6b424d'
KIDS_PEACE = '1488521787991-ed7bbaae773c'
TODDLER = '1516627145497-ae6968895b74'
PAINT_GIRL = '1503454537195-1dcabb73ffb9'
THREE_GIRLS = '1607453998774-d533f65dac99'
BACKPACKS = '1594608661623-aa0bd3a69d98'
TRACK = '1461896836934-ffe607ba8211'
CHALKBOARD = '1522661067900-ab829854a57f'
STORY_CIRCLE = '1588075592446-265fd1e6e76f'
LIBRARY_GIRL = '1584697964358-3e14ca57658b'
PLAYDOUGH = '1564429238817-393bd4286b2d'
TEENS = '1543269865-cbf427effbad'
LAB = '1532094349884-543bc11b234d'
MIC = '1511671782779-c97d3d27a1d4'


def satchel():
    e = tdc.Export('satchel')
    office = e.user('Sadia Karim', 'Communications at Brightwater. Photos and stories from every stage of the school.', 'Brightwater')
    head = e.user('Elizabeth Rahman', 'Principal of Brightwater International School.', 'Brightwater')
    teacher = e.user('Daniel Brooks', 'Head of Primary, Class 4 enthusiast and keeper of the class tortoise.', 'Brightwater')

    for name, desc in [
        ('Early Years', 'Playgroup, Nursery and KG.'),
        ('Primary', 'Class 1 to 5.'),
        ('Secondary', 'Class 6 to 8.'),
        ('O & A Level', 'Two years of O level, then two of A level.'),
        ('Sport', 'Matches, sports day and the houses.'),
        ('Arts', 'Music, drama and art.'),
        ('Results', 'Examination results and achievements.'),
    ]:
        e.tag(name, desc)

    e.post('Our O level class of 2026: 74% of grades at A* or A', [
        ('p', 'Results day is always loud, and this year it was louder than ever. Our second-year O level students collected their Cambridge O level results this week, and almost three quarters of all grades were A* or A.'),
        ('h2', 'Every student, every subject'),
        ('p', 'Twelve students achieved straight A* grades, and every single student passed English and mathematics. Just as pleasing were the students who beat their own predictions by two grades or more.'),
        ('quote', 'Results like these come from years of patient teaching, from Playgroup onwards. Thank you to every teacher who has taught this class along the way.'),
        ('ul', ['74% of grades at A* or A', '12 students with straight A*', '100% pass in English and mathematics', 'Highest-ever results in Physics and Economics']),
    ], ['Results', 'O & A Level'], [head], 'Twelve students with straight A* grades, and every student passed English and maths.',
        img(TEENS), 'O level students on results morning.', featured=True, days_ago=1)

    e.post('A morning in KG: owls, robins and a great deal of glitter', [
        ('p', 'If you have ever wondered what happens between drop-off and pick-up in KG, the answer is: a lot. We spent a morning with the Owls and the Robins to find out.'),
        ('p', 'Phonics at nine, number songs at half past, then outside to the garden to look for minibeasts. Snack time is a lesson in itself — in sharing, pouring and waiting your turn.'),
        ('quote', 'They come in at four not knowing their letters, and leave at five reading us stories. Every year it feels like magic.'),
        ('p', 'Visits to the Early Years can be booked through the admissions office any weekday morning.'),
    ], ['Early Years'], [office], 'Phonics, number songs, minibeasts and a great deal of glitter — a morning with our youngest learners.',
        img(STORY_CIRCLE), featured=True, days_ago=3)

    e.post('Sports Day: Green house takes the cup for the first time in six years', [
        ('p', 'Under a clear December sky, eight hundred children ran, jumped and threw for their houses on the main field — and Green house finally broke Red house’s five-year winning streak.'),
        ('p', 'The parents’ race was, as ever, the most fiercely contested event of the day.'),
    ], ['Sport'], [teacher], 'Eight hundred children, four houses and one very competitive parents’ race.', img(TRACK), days_ago=6)

    e.post('Class 8 scientists build a weather station on the roof', [
        ('p', 'Our Class 8 science club has spent the term building a working weather station, and it now reports temperature, rainfall and wind speed to a screen in the school library every ten minutes.'),
        ('p', 'The data is already being used in geography lessons across the school.'),
    ], ['Secondary'], [teacher], 'Temperature, rainfall and wind speed every ten minutes, built by the Class 8 science club.', img(LAB), days_ago=9)

    e.post('The Winter Concert: two hundred students, one stage', [
        ('p', 'From the KG choir to the A level band, more than two hundred students will take the stage of the Main Hall for this year’s Winter Concert. Rehearsals are well under way.'),
    ], ['Arts'], [office], 'The junior choir, the orchestra and the A level band, in one evening.', img(MIC), days_ago=12)

    e.post('Why we teach handwriting before keyboards', [
        ('p', 'Parents often ask why our youngest pupils still learn to write by hand. The short answer: writing letters by hand helps children learn to read them.'),
        ('p', 'From Class 3 we introduce typing alongside handwriting, so that by secondary school every child is fluent in both.'),
    ], ['Primary'], [teacher], 'Writing letters by hand helps children learn to read them. Here is how we balance both.', img(KIDS_WRITING), days_ago=15)

    e.post('A level university offers: Toronto, Edinburgh, Melbourne and home', [
        ('p', 'Our A level students have received their first university offers, from Toronto and Edinburgh to Melbourne, Kuala Lumpur and Dhaka. Our university guidance team has worked with every student on their applications since their first A level year.'),
    ], ['O & A Level', 'Results'], [head], 'Offers from four continents, and a guidance team that has been with every student since their first A level year.', img(LIBRARY_GIRL), days_ago=19)

    e.post('Art week: every child, one giant mural', [
        ('p', 'For art week, every child in the school — all eight hundred of them — added something to a single mural along the playground wall.'),
    ], ['Arts', 'Primary'], [office], 'Eight hundred children, one wall and a great many paintbrushes.', img(PAINT_GIRL), days_ago=24)

    e.post('News', [('p', 'The latest from Brightwater International School.')], [], [office],
           'Stories, photos and achievements from every stage of the school.', kind='page', slug='news', days_ago=60)

    e.setting('navigation', [
        {"label": "Home", "url": "/"},
        {"label": "Our school", "url": "/institute/", "children": [
            {"label": "About us", "url": "/institute/"},
            {"label": "Stages of the school", "url": "/institute/departments/"},
            {"label": "Our teachers", "url": "/institute/faculty/"},
            {"label": "Term dates", "url": "/institute/calendar/"}]},
        {"label": "Classes", "url": "/institute/programs/"},
        {"label": "Admissions", "url": "/institute/admissions/", "children": [
            {"label": "How to apply", "url": "/institute/admissions/"},
            {"label": "Book a visit", "url": "/events/"},
            {"label": "Fees", "url": "/institute/programs/"}]},
        {"label": "School life", "url": "/events/"},
        {"label": "News", "url": "/news/"},
    ], kind='array')
    e.setting('secondary_navigation', [
        {"label": "Parent portal", "url": "/institute/portal/"},
        {"label": "Results", "url": "/institute/results/"},
        {"label": "Term dates", "url": "/institute/calendar/"},
    ], kind='array')
    e.write()

    path = os.path.join(tdc.ROOT, 'satchel', 'demo', 'satchel-demo.json')
    with open(path) as f:
        data = json.load(f)
    out = {"vuuut": {
        "theme": "satchel",
        "title": "School",
        "description": "Brightwater International School, Playgroup to A level: five stages and sixteen classes with teachers and term dates; a notice board with forms, routines and fee schedules to download; open mornings, sports day, a concert and clubs; school news and menus.",
        "tools": ["ims-school", "events-school", "notices-school"],
        "theme_settings": {
            "hero_image": img(CLASS_BUSY, 1400),
            "hero_image_2": img(TODDLER, 600),
            "stats": "800 | Children, aged 3 to 18; 1 : 12 | Teachers to children; 74% | A* or A at O level; 2004 | The year we opened",
        },
    }}
    out.update(data)
    with open(path, 'w') as f:
        json.dump(out, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    satchel()
