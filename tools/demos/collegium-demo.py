#!/usr/bin/env python3
"""Build content/themes/collegium/demo/collegium-demo.json.

    python3 tools/demos/collegium-demo.py

A university's news, its three study pathways, the newsroom page and the
menus, plus a `vuuut` header that loads the tools a university runs on:
the Northbridge University institute (faculties, programmes, staff,
notices, calendar), online courses, the university events programme and
its careers board. Photographs are Unsplash (checked to resolve on
2026-12-11); replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


CAMPUS_GOTHIC = '1568792923760-d70635a89fdc'
CAMPUS_LAWN = '1562774053-701939374585'
CAMPUS_BRICK = '1592280771190-3e2e4d571952'
CAMPUS_HALL = '1607237138185-eedd9c632b0b'
GRADUATION = '1541339907198-e08756dedf3f'
LIBRARY_GLASS = '1564981797816-1043664bf78d'
LIBRARY_AISLE = '1427504494785-3a9ca7044f45'
LIBRARY_RARE = '1532012197267-da84d127e765'
LIBRARY_LONG = '1481627834876-b7833e8f5570'
LECTURE = '1606761568499-6d2451b23c66'
STUDENTS_GROUP = '1517486808906-6ca8b3f04846'
STUDY_GROUP = '1522202176988-66273c2fd55f'
CLASSROOM = '1571260899304-425eee4c7efc'
WORKSPACE = '1559136555-9303baea8ebd'
LAB = '1554475901-4538ddfbccc2'
LAB_GLASS = '1532094349884-543bc11b234d'
HEALTH = '1576091160550-2173dba999ef'
WRITING = '1434030216411-0b793f4b4173'
MIC = '1475721027785-f74eccf877e2'


def collegium():
    e = tdc.Export('collegium')
    news = e.user('Eleanor Hart', 'Head of news at the university. Tips and stories to the press office, any time.', 'Northbridge')
    sci = e.user('Dr Amina Yusuf', 'Associate Professor of Computer Science, working on language and learning machines.', 'Northbridge')
    stu = e.user('Kwame Mensah', "Second-year law student and the Student Union's communications officer.", 'Northbridge')

    for name, desc in [
        ('Research', 'What our academics are discovering, and why it matters.'),
        ('Student life', 'Clubs, halls, sport, music and the rest of student life.'),
        ('Admissions', 'Applying, open days, fees and funding.'),
        ('Campus', 'Buildings, libraries, gardens and the life of the campus.'),
        ('Alumni', 'Where our graduates go, and what they do there.'),
        ('Engineering', 'News from the Faculty of Engineering.'),
        ('Health', 'Public health, medicine and wellbeing.'),
    ]:
        e.tag(name, desc)

    # the three stories that lead the homepage (featured)
    e.post('Northbridge opens a new home for engineering and computing', [
        ('p', 'The Harlow Building opened its doors this week: six floors of teaching labs, a 240-seat lecture theatre and the university’s first robotics hall, built around a glass atrium that students have already claimed as the best place on campus to work.'),
        ('h2', 'Built around how students learn'),
        ('p', 'The building was designed with students in the room. Every floor has open project space beside the labs, the lecture theatre records every session automatically, and the robotics hall can be split into four bays for team projects.'),
        ('quote', 'We asked students where they actually work, and the answer was: anywhere there is a plug, a whiteboard and somebody to argue with. So we built that.'),
        ('p', 'Professor Kenji Watanabe, Dean of Engineering, said the building would let the faculty grow its intake of computer scientists by a third over five years.'),
        ('ul', ['240-seat Harlow Lecture Theatre with a hearing loop', 'Robotics hall with four reconfigurable bays', 'Open study space on every floor, open 24 hours in term', 'Rooftop solar meeting a fifth of the building’s needs']),
    ], ['Campus', 'Engineering'], [news], 'Six floors of labs, a robotics hall and a 240-seat lecture theatre, designed with the students who will use them.',
        img(CAMPUS_BRICK), 'The Harlow Building, seen from Library Square.', featured=True, days_ago=1)

    e.post('Congratulations to the winter graduates of 2026', [
        ('p', 'More than nine hundred students crossed the stage of the Great Hall last week, in four ceremonies over two days, cheered on by families who had travelled from thirty-eight countries.'),
        ('p', 'The honorary degrees went to a marine biologist, a children’s author and the founder of the city’s food bank, who told the graduates that the most useful thing they had learned was how to ask a good question.'),
        ('quote', 'You leave with a degree. I hope you also leave with the habit of not being satisfied with the first answer.'),
        ('p', 'Photographs from every ceremony are online, and the recordings will be available until the end of January.'),
    ], ['Alumni', 'Student life'], [news], 'Nine hundred graduates, four ceremonies and families from thirty-eight countries in the Great Hall.',
        img(GRADUATION), featured=True, days_ago=3)

    e.post('Inside the library’s rare books room', [
        ('p', 'Behind a door on the second floor of the University Library are eleven thousand books printed before 1800, four hundred manuscripts and the city’s oldest surviving map. This winter, for the first time, the public can book a seat at its table.'),
        ('h2', 'A room for reading, not just for keeping'),
        ('p', 'The special collections team has spent two years cataloguing and photographing the collection, and every item can now be found in the library search. Readers can request up to five items a day.'),
        ('p', 'On the evening of Library Late, the curators will bring out the map, a fifteenth-century book of hours and the first edition of a novel written by a Northbridge student in 1847.'),
    ], ['Campus', 'Research'], [news], 'Eleven thousand early printed books, four hundred manuscripts — and, from this winter, a seat at the table for anyone.',
        img(LIBRARY_GLASS), featured=True, days_ago=5)

    # the rest of the newsroom
    e.post('Designed enzymes that break down plastic bottles in hours', [
        ('p', 'Researchers in the Faculty of Natural Sciences have designed an enzyme that breaks down PET, the plastic in drinks bottles, in under ten hours at temperatures a recycling plant can reach cheaply.'),
        ('p', 'The team, led by Professor Ingrid Larsen, combined machine learning with laboratory evolution to make the enzyme stable at sixty degrees, where the plastic softens and is easier to digest.'),
        ('quote', 'Recycling bottles into bottles, again and again, without the quality dropping, is now an engineering problem rather than a scientific one.'),
        ('p', 'The work is published this week and the university has filed a patent with a recycling company in the north of England.'),
    ], ['Research'], [sci], 'A Northbridge team combined machine learning and lab evolution to recycle PET at temperatures a plant can reach cheaply.',
        img(LAB), days_ago=2)

    e.post('Applications for 2027 entry are now open', [
        ('p', 'Applications for undergraduate and postgraduate programmes starting in September 2027 are now open, and can be made online in about fifteen minutes.'),
        ('h2', 'What you need'),
        ('ul', ['Your qualifications and predicted grades', 'A personal statement of up to 4,000 characters', 'The name and email of one referee']),
        ('p', 'Every applicant gets a reference number to follow their application. Our admissions team answers questions by email and phone, and every faculty runs a session at the open day.'),
    ], ['Admissions'], [news], 'Undergraduate and postgraduate applications for September 2027 open today — about fifteen minutes online.',
        img(STUDENTS_GROUP), days_ago=4)

    e.post('Six things I wish I had known in my first term', [
        ('p', 'I arrived at Northbridge two years ago with two suitcases, a reading list I had not started and no idea where the law library was. Here is what I would tell that person.'),
        ('ul', ['Go to the first week of every society, then keep two', 'Office hours are not just for problems', 'The library is quieter on the fourth floor', 'Cook with your flatmates on Sundays', 'Write the essay plan before the reading, not after', 'Say yes to the open day ambassador job']),
        ('p', 'Most of all: everybody else is as new as you are. The people who look like they know what they are doing mostly arrived a week earlier.'),
    ], ['Student life'], [stu], 'A second-year law student on societies, office hours and the quiet floor of the library.',
        img(STUDY_GROUP), days_ago=6)

    e.post('Can machines understand language? A public lecture', [
        ('p', 'Language models write essays and pass exams. But understanding is a slippery word. In this term’s public lecture, Dr Amina Yusuf will explain how the models work, where they fail, and what that tells us about our own minds.'),
        ('p', 'The lecture is free and open to everyone, in the Harlow Lecture Theatre and online.'),
    ], ['Research', 'Engineering'], [sci], 'Dr Amina Yusuf on what today’s language models can and cannot do — free, in person and online.',
        img(LECTURE), days_ago=7)

    e.post('A new master’s in public health, built with the city', [
        ('p', 'The Faculty of Health Sciences has redesigned its Master of Public Health around a year-long placement with the city council, the hospital trust and community organisations.'),
        ('p', 'Students will spend two days a week inside a public health team, working on real problems from vaccination uptake to air quality.'),
    ], ['Health', 'Admissions'], [news], 'Two days a week inside a real public health team, from vaccination to air quality.',
        img(HEALTH), days_ago=9)

    e.post('Alumni return to mentor the class of 2028', [
        ('p', 'One hundred and twenty graduates — engineers, lawyers, teachers and founders — have signed up to mentor current students this year, the largest group since the programme began.'),
        ('p', 'Mentors meet their students once a month for a year, online or on campus, and many open doors to internships.'),
    ], ['Alumni', 'Student life'], [stu], 'One hundred and twenty graduates are back to mentor current students, the most since the scheme began.',
        img(WORKSPACE), days_ago=11)

    e.post('Good luck to everyone sitting exams this winter', [
        ('p', 'Exams begin on the eighth of February. The library is open around the clock from the first of the month, with extra quiet study space in the Great Hall, free tea from eight in the evening and wellbeing advisers on hand every afternoon.'),
        ('p', 'If you are unwell or something happens at home, tell us: the exams office can arrange extra time, a different room or a later sitting.'),
    ], ['Student life', '#banner'], [news], 'The library is open around the clock, with extra study space, free tea and advisers on hand. If something goes wrong, tell us.',
        img(LIBRARY_AISLE), days_ago=8)

    # the three pathways under the homepage course finder
    for n, (title, slug, excerpt, pic, blocks) in enumerate([
        ('Undergraduate study', 'undergraduate', "Bachelor's degrees in nine faculties, from your first lecture to graduation.", STUDENTS_GROUP, [
            ('p', "Our undergraduate degrees last three to five years and combine lectures, small-group seminars and a final-year project you design yourself."),
            ('h2', 'How to apply'), ('p', 'Apply online, with your qualifications, a personal statement and one reference. Every applicant gets a reference number to follow their application.'),
            ('ul', ['Open days in December and June', 'Scholarships for one in five students', 'A room in halls guaranteed in your first year'])]),
        ('Graduate study', 'graduate', "Taught master's degrees and funded doctoral research.", STUDY_GROUP, [
            ('p', "We offer one- and two-year taught master's degrees and doctoral research in every faculty, many with funding."),
            ('h2', 'Funding'), ('p', 'Funded PhD studentships cover fees and a tax-free stipend for four years. Master’s scholarships are awarded on merit and need.')]),
        ('Lifelong learning', 'lifelong-learning', 'Short online courses for curious minds, at any age.', WORKSPACE, [
            ('p', 'Our short online courses are open to everyone: learn a language, a craft or a new skill at your own pace, with a certificate anyone can verify.'),
            ('p', 'Most courses take a few hours a week and many are free.')]),
    ]):
        # oldest first, so the homepage (published_at asc) keeps this order
        e.post(title, blocks, ['#pathway'], [news], excerpt, img(pic, 1400), kind='page', slug=slug, days_ago=62 - n)

    e.post('News', [('p', 'The latest from Northbridge University.')], [], [news],
           'Stories from our faculties, labs, libraries and lecture halls.', kind='page', slug='news', days_ago=60)

    e.setting('navigation', [
        {"label": "Home", "url": "/"},
        {"label": "Study", "url": "/institute/programs/"},
        {"label": "Admissions", "url": "/institute/admissions/", "children": [
            {"label": "Undergraduate", "url": "/undergraduate/"},
            {"label": "Graduate", "url": "/graduate/"},
            {"label": "How to apply", "url": "/institute/admissions/"},
            {"label": "Results", "url": "/institute/results/"}]},
        {"label": "Online courses", "url": "/courses/"},
        {"label": "News", "url": "/news/"},
        {"label": "Events", "url": "/events/"},
        {"label": "The University", "url": "/institute/"},
    ], kind='array')
    e.setting('secondary_navigation', [
        {"label": "Students", "url": "/institute/portal/"},
        {"label": "Staff", "url": "/institute/faculty/"},
        {"label": "Alumni", "url": "/tag/alumni/"},
        {"label": "Careers", "url": "/jobs/"},
        {"label": "Visit", "url": "/events/"},
    ], kind='array')
    e.write()

    path = os.path.join(tdc.ROOT, 'collegium', 'demo', 'collegium-demo.json')
    with open(path) as f:
        data = json.load(f)
    out = {"vuuut": {
        "theme": "collegium",
        "title": "University",
        "description": "Northbridge University: nine faculties and fourteen programmes with staff and an academic calendar; a notice board and a tenders board with documents to download; online courses; a programme of lectures, open days and concerts; a careers board; and university news, study pathways and menus.",
        "tools": ["ims-university", "courses", "events-university", "jobs-university", "notices-university"],
        "theme_settings": {
            "established": "1891",
            "hero_notice": "Applications for 2027 entry are open",
            "stats": "1891 | Year founded; 4,200 | Students; 9 | Faculties and schools; 38 | Countries our students come from",
        },
    }}
    out.update(data)
    with open(path, 'w') as f:
        json.dump(out, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    collegium()
