#!/usr/bin/env python3
"""Build content/themes/pastille/demo/pastille-demo.json.

    python3 tools/demos/pastille-demo.py

A city magazine for the Pastille theme: 30 stories in six sections, five in
each, by six writers; About, Contact and All stories pages; the contact form.
Every section carries its color. One featured story leads the homepage, and the
next three featured ones fill Most read until the site has readers.
Photographs are Unsplash (checked to resolve on 2026-12-23).
"""
import html, importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

THEME = 'pastille'
SITE = 'Tramline'


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def face(pid):
    return f'https://images.unsplash.com/photo-{pid}?w=800&h=800&q=80&auto=format&fit=crop&crop=faces'


SECTIONS = [
    ('Business', '#c5bfe0', 'The companies, markets and working lives that keep the city moving.'),
    ('Politics', '#efe6c8', 'Decisions made at the town hall, and what they mean for the people who live here.'),
    ('Sports', '#e9cbcd', 'Clubs, courts, pools and the people who use them, from beginners to champions.'),
    ('Technology', '#bcd4df', 'New tools and the people who build them, explained in plain language.'),
    ('World', '#d0dabf', 'How the city is connected to the rest of the world, by trade, travel and friendship.'),
    ('Culture', '#f2d1b6', 'Music, film, books and exhibitions, and the places where they happen.'),
]


# ------------------------------------------------ a body with more than words
def rich(blocks):
    """("p"|"h2"|"h3"|"quote", text) with *italics*, ("ul", [..]),
    ("img", (photo, alt, caption, width)) and ("hr", None)."""
    nodes, parts, plain = [], [], []

    def runs(text):
        out, h = [], ''
        for i, bit in enumerate(text.split('*')):
            if bit:
                out.append(tdc._text(bit, 2 if i % 2 else 0))
                h += f'<em>{html.escape(bit)}</em>' if i % 2 else html.escape(bit)
        return out, h

    for kind, value in blocks:
        if kind == 'hr':
            nodes.append({"type": "horizontalrule", "version": 1})
            parts.append('<hr>')
        elif kind == 'img':
            pid, alt, caption, width = value
            nodes.append({"type": "image", "version": 1, "src": img(pid), "width": 2000, "height": 1333, "title": "",
                          "alt": alt, "caption": caption, "cardWidth": width, "href": ""})
            cls = 'kg-card kg-image-card' + ('' if width == 'regular' else f' kg-width-{width}') + (' kg-card-hascaption' if caption else '')
            parts.append(f'<figure class="{cls}"><img src="{img(pid)}" class="kg-image" alt="{html.escape(alt)}" loading="lazy">'
                         + (f'<figcaption>{html.escape(caption)}</figcaption>' if caption else '') + '</figure>')
        elif kind == 'ul':
            nodes.append(tdc._block('list', [tdc._block('listitem', [tdc._text(x)], value=i + 1) for i, x in enumerate(value)],
                                    listType='bullet', start=1, tag='ul'))
            parts.append('<ul>' + ''.join(f'<li>{html.escape(x)}</li>' for x in value) + '</ul>')
            plain += value
        else:
            kids, h = runs(value)
            words = value.replace('*', '')
            plain.append(words)
            if kind == 'p':
                nodes.append(tdc._block('paragraph', kids)); parts.append(f'<p>{h}</p>')
            elif kind == 'quote':
                nodes.append(tdc._block('extended-quote', kids)); parts.append(f'<blockquote>{h}</blockquote>')
            else:
                nodes.append(tdc._block('extended-heading', kids, tag=kind))
                parts.append(f'<{kind} id="{tdc.slugify(words)}">{h}</{kind}>')
    lexical = json.dumps({"root": tdc._block('root', nodes)}, ensure_ascii=False)
    return lexical, ''.join(parts), '\n\n'.join(plain)


tdc.body = rich

# (section, title, excerpt, photo, author, featured, [(kind, text), …])
STORIES = [
    ('Business', 'After-hours shopping brings the old market back to life',
     'Forty shops around the market square now stay open until ten. A year on, the evening trade has changed how the neighborhood works.',
     '1726835498689-b4f6dbcdbdfb', 'nadia', True, [
        ('p', 'At eight in the evening the market square used to be empty. The stalls were packed away by four, the shops closed at six, and the last people to cross the square were on their way home from somewhere else.'),
        ('p', 'That changed last winter, when a group of shop owners agreed to try something simple: they would all stay open until ten, two evenings a week, for three months.'),
        ('h2', 'A trial that kept going'),
        ('p', 'The trial began with eleven shops. By spring there were twenty-six, and the traders’ association asked its members to vote on making the hours permanent. Forty shops now take part, from the hardware store on the corner to the tailor who has worked on the square since 1988.'),
        ('p', 'Sales figures collected by the association show that evening trade now accounts for a fifth of the week’s income for the shops that joined. For the cafés and food counters it is closer to a third.'),
        ('img', ('1530427425868-037e7819fb3b', 'A long aisle between tall shelves', 'Shared storage behind the market hall lets small shops keep more in stock.', 'wide')),
        ('h2', 'Who comes in the evening'),
        ('p', 'The association asked nine hundred visitors why they came. Most live within a fifteen minute walk. Many said they work during the day and had not been inside some of the shops for years, although they passed them every morning.'),
        ('quote', 'We always thought our customers had gone to the big stores. They were at work. We were simply closed when they were free.'),
        ('p', 'The later hours have also changed the square itself. The city added lighting along the arcades and moved two bus stops closer, so that people can wait where it is bright and busy.'),
        ('h2', 'What it costs the shops'),
        ('p', 'Longer days need more staff, and that has been the hardest part. Several owners share employees between them: one person may work in the bookshop on Tuesday and in the cheese shop on Thursday. The association keeps the schedule and handles the contracts.'),
        ('ul', ['Shops take part on at least two evenings a week', 'Staff can work for several shops under one contract', 'The association pays for lighting and shared advertising']),
        ('h2', 'What happens next'),
        ('p', 'The association will publish its first full year of results in February. Two other neighborhoods have asked for the plan, and the city is looking at evening bus services to match.'),
        ('p', 'On the square, the question is no longer whether the shops should be open in the evening. It is whether the market stalls should be, too.'),
    ]),
    ('World', 'Six sister cities sign a joint plan for clean energy',
     'Engineers from six cities will share their designs, their data and their mistakes, so that no city has to start from zero.',
     '1451187580459-43490279c0fa', 'samuel', True, [
        ('p', 'The agreement signed on Monday is eleven pages long. It commits six cities on four continents to open their energy projects to each other, including the parts that did not work.'),
        ('h2', 'Why cities, not countries'), ('p', 'Cities run buses, heat public buildings and light streets. Those are practical problems, and the people who solve them usually know each other by first name. The plan builds on that.'),
        ('h2', 'The first three projects'), ('p', 'The partners begin with heating for schools, chargers for buses and a common way to measure how much energy a building uses. Each project is led by two cities that have already tried it.'),
        ('quote', 'The most useful thing we can send each other is an honest report.'),
        ('h2', 'How it is paid for'), ('p', 'Every city pays for its own work. A small shared fund covers travel, translation and the public website where all results will appear.'),
    ]),
    ('Sports', 'The fifty-meter pool reopens, and swimmers are already breaking records',
     'After two years of repairs, the city’s largest pool is full again from six in the morning until late at night.',
     '1710739513833-48b074290a8e', 'lena', True, [
        ('p', 'The first swimmers were waiting outside before the doors opened. By the end of the first week, more than four thousand people had used the pool.'),
        ('h2', 'What was repaired'), ('p', 'The old pool lost water faster than it could be filled. Builders replaced the basin, the filters and the roof, and added a movable floor so that one end can be used for lessons.'),
        ('h2', 'A faster pool'), ('p', 'The new basin is deeper, which makes for calmer water. At the first club meeting, juniors set five city records in one afternoon.'),
        ('h2', 'Lessons for every school'), ('p', 'From January every fourth grade class in the city has a weekly lesson here. The goal is that no child leaves elementary school without being able to swim.'),
    ]),
    ('Politics', 'City council approves a four-year budget with more money for schools',
     'After nine hours of debate, the council agreed on a plan that puts school buildings, buses and parks first.',
     '1768213022263-0414dc145dfd', 'daniel', True, [
        ('p', 'The vote came shortly after eleven at night. Thirty-one members voted for the budget, eighteen against, and two abstained.'),
        ('h2', 'Where the money goes'), ('ul', ['School buildings: new roofs and windows for 24 schools', 'Buses: a ten minute service on the eight busiest lines', 'Parks: one new park and repairs in fourteen others']),
        ('h2', 'What was cut'), ('p', 'The planned underground garage at the station will not be built. The council also postponed the renovation of its own offices by two years.'),
        ('h2', 'What the opposition says'), ('p', 'Members who voted against the plan said it depends on tax income that may not arrive. The council will review the numbers every six months.'),
    ]),
    ('Culture', 'The new conductor opens the season with a free concert',
     'For the first evening of the season, the orchestra leaves the concert hall and plays in the old tram depot.',
     '1779158467856-10447eb334ff', 'maya', False, [
        ('p', 'The orchestra’s new chief conductor wanted the first concert of the season to be open to everyone. The hall has eight hundred seats. The tram depot has room for three thousand people.'),
        ('h2', 'A different room'), ('p', 'A depot has a long echo, so the program was chosen for it: slow brass pieces, a choir and one short symphony. The technicians spent four nights hanging curtains between the columns.'),
        ('h2', 'Who came'), ('p', 'Organizers asked visitors at the door. More than half had never been to a concert by the orchestra.'),
        ('quote', 'People asked where to sit. We told them to sit wherever they could hear well.'),
        ('h2', 'The rest of the season'), ('p', 'Three more concerts will be played outside the hall: in a school, at the harbor and in the covered market.'),
    ]),
    ('Technology', 'The repair shop that gives old phones a second life',
     'In a workshop behind the station, twelve technicians repair nine hundred phones a month that would otherwise be thrown away.',
     '1592659762303-90081d34b277', 'samuel', False, [
        ('p', 'Most of the phones that arrive here have one fault: a battery, a screen or a charging port. The repair takes about forty minutes and costs less than a tenth of a new phone.'),
        ('h2', 'Learning to repair'), ('p', 'The shop trains its own technicians. The course lasts six months and is open to people without any experience in electronics.'),
        ('h2', 'Where the phones go'), ('p', 'Half are returned to their owners. The others are sold with a two year guarantee, or given to schools and advice centers.'),
        ('h2', 'Parts are the problem'), ('p', 'Some manufacturers make spare parts hard to get. The shop keeps a store of parts taken from phones that cannot be saved.'),
    ]),
    ('Business', 'Twelve cranes and counting: the harbor district takes shape',
     'Homes, a school and a ferry terminal are being built at the same time. We walked across the site with the people in charge.',
     '1575230167650-dce335edc7f4', 'daniel', False, [
        ('p', 'From the bridge you can count twelve cranes. By summer there will be fifteen. The harbor district is the largest building site the city has seen in forty years.'),
        ('h2', 'What is being built'), ('p', 'The plan includes two thousand homes, a school, a ferry terminal and a park along the water. One third of the homes will have a fixed rent.'),
        ('h2', 'Keeping the old quay'), ('p', 'The stone quay from 1890 stays. Builders number every stone they lift, clean it and put it back.'),
        ('h2', 'When people can move in'), ('p', 'The first homes will be ready in the fall of next year. The school opens twelve months later.'),
    ]),
    ('Culture', 'The museum tries silent evenings, and visitors stay longer',
     'No phones, no guided tours, no announcements. On the first Thursday of the month, the galleries belong to the pictures.',
     '1606819717115-9159c900370b', 'maya', True, [
        ('p', 'The idea came from a guard, who had noticed that people speak more quietly in the last hour before closing, and look for longer.'),
        ('h2', 'How it works'), ('p', 'Visitors leave their phones in a locker. Only one hundred people are let in at a time. Benches are moved in front of six chosen paintings.'),
        ('h2', 'What changed'), ('p', 'On a normal day visitors spend about an hour in the museum. On silent evenings the average is almost two.'),
        ('h2', 'Tickets'), ('p', 'Silent evenings cost the same as a normal ticket and can be booked two weeks ahead.'),
    ]),
    ('World', 'The night train to the coast returns after twenty years',
     'Fall asleep in the city and wake up by the sea. The first train leaves in March, with ninety beds and a dining car.',
     '1704489159451-a6fa7d43278f', 'samuel', False, [
        ('p', 'The last night train left the main station in 2006. Since then the trip to the coast has meant a flight, or a day of changing trains.'),
        ('h2', 'The timetable'), ('p', 'The train leaves at 10:20 p.m. and arrives at 8:05 a.m. It runs four nights a week in winter and every night in summer.'),
        ('h2', 'Inside the train'), ('p', 'The carriages are older ones that have been rebuilt, with new beds, windows and washrooms. There are compartments for one, two or four people.'),
        ('h2', 'What it costs'), ('p', 'A bed in a shared compartment starts at the price of a second class day ticket. Bicycles travel free outside the school holidays.'),
    ]),
    ('Politics', 'What the candidates for mayor say about housing',
     'We asked all five candidates the same ten questions. Here is where they agree, and where they do not.',
     '1565140834639-60452b8b0ae5', 'daniel', False, [
        ('p', 'Rents have risen by a fifth in five years, and every candidate names housing as the most important question of the election. Their answers are quite different.'),
        ('h2', 'Where they agree'), ('p', 'All five want to turn empty offices into homes, and all five would make building permits faster.'),
        ('h2', 'Where they differ'), ('p', 'Two candidates want the city to build homes itself. Two would sell public land to developers with conditions. One would do neither and lower the fees for private builders.'),
        ('h2', 'How we asked'), ('p', 'Every candidate received the questions in writing on the same day. We print the answers in full, in the order in which they arrived.'),
    ]),
    ('Sports', 'Running clubs fill the old athletics track again',
     'Six years ago the track was nearly closed. Today nineteen clubs share it, and the evening lanes are booked out until spring.',
     '1502904550040-7534597429ae', 'lena', False, [
        ('p', 'On Wednesday evenings there are two hundred people on the track. Some train for a marathon. Others are running their first full lap.'),
        ('h2', 'Saved by its neighbors'), ('p', 'When the city planned to close the track, people living nearby collected eleven thousand signatures and offered to look after it themselves.'),
        ('h2', 'A place for beginners'), ('p', 'The most popular group is for people who have not run since school. It meets twice a week and always finishes together.'),
        ('h2', 'New lights'), ('p', 'The floodlights were replaced last month. They use a third of the energy and can be switched on lane by lane.'),
    ]),
    ('Technology', 'A new telescope listens to the sky from the edge of the city',
     'The dish on the hill is thirty meters wide. Students and amateur astronomers will share it with the university.',
     '1714255288526-cc155b548aac', 'nadia', False, [
        ('p', 'The new telescope does not look at the sky, it listens. It picks up radio waves from clouds of gas between the stars.'),
        ('h2', 'Why here'), ('p', 'The hill lies in a quiet zone where few phones and transmitters disturb the signal. The university had been looking for such a place for eight years.'),
        ('h2', 'Open to everyone'), ('p', 'One night a week belongs to schools and clubs. They apply with a question, and a researcher helps them to plan the observation.'),
        ('h2', 'First results'), ('p', 'The team expects its first map of the sky in the summer. All data will be free to download.'),
    ]),
    ('Culture', 'A single-screen movie theater gets a second life',
     'The building stood empty for nine years. A group of four hundred members bought it, seat by seat.',
     '1760170437237-a3654545ab4c', 'maya', False, [
        ('p', 'The theater opened in 1934 and closed quietly in 2017. This month the curtain went up again, in front of a full house.'),
        ('h2', 'Four hundred owners'), ('p', 'Each member paid for one seat. In return they vote on the program and see twelve films a year.'),
        ('h2', 'Restored, not rebuilt'), ('p', 'The seats, the curtain and the ticket booth are original. The projector, the sound and the heating are new.'),
        ('h2', 'What is showing'), ('p', 'The program mixes new films with older ones, and there is a children’s screening every Saturday morning.'),
    ]),
    ('World', 'A day at the container port, where the city’s coffee arrives',
     'One ship, four thousand containers and eighteen hours to unload it. We followed a single load of coffee from the quay to the roaster.',
     '1699588999949-e25959a59550', 'nadia', False, [
        ('p', 'The ship arrives at four in the morning. By ten at night it has to leave again, because the next one is already waiting outside the harbor.'),
        ('h2', 'Eighteen hours'), ('p', 'Six cranes work at the same time. Each lifts one container every two minutes and sets it down on a driverless truck.'),
        ('h2', 'Following the coffee'), ('p', 'Our container holds three hundred sacks. Two samples are taken at the gate, tasted and checked before the load may leave the port.'),
        ('h2', 'The last nine miles'), ('p', 'The coffee travels by barge to a small roaster in the east of the city. Five days later it is in the shops.'),
    ]),
    ('Business', 'Inside the warehouse that delivers by bicycle',
     'Two hundred riders bring groceries, books and medicine to every part of the city, most of it within two hours.',
     '1530427425868-037e7819fb3b', 'nadia', False, [
        ('p', 'The warehouse is an old printing hall near the ring road. Trucks bring goods in at night. During the day, everything leaves by bicycle.'),
        ('h2', 'Why bicycles'), ('p', 'In the center a cargo bicycle is faster than a van from nine in the morning until six in the evening, because it never has to look for a place to park.'),
        ('h2', 'Permanent jobs'), ('p', 'All riders are employed, with paid vacation and winter clothing. The company says that is why most of them stay.'),
        ('h2', 'Growing carefully'), ('p', 'A second warehouse opens in the north in May. It will share its riders with the first.'),
    ]),
    ('Politics', 'Thousands ask for a better night bus network',
     'Nurses, bakers and bartenders marched to the town hall with a simple request: a way to get home after midnight.',
     '1591259622709-bdb033b4be2b', 'daniel', False, [
        ('p', 'About a sixth of the people who work in the city start or finish between midnight and five. After one o’clock, only three bus lines are running.'),
        ('h2', 'What they are asking for'), ('ul', ['Buses every thirty minutes on eight lines, all night', 'Better lighting at the forty busiest stops', 'One ticket that is also valid in shared taxis']),
        ('h2', 'What the city says'), ('p', 'The transportation department called the request reasonable and promised a cost estimate by the end of January.'),
        ('h2', 'What other cities do'), ('p', 'Cities of a similar size spend between two and four percent of their bus budget on night services. Here it is less than one.'),
    ]),
    ('Sports', 'Twenty new basketball courts, designed by the people who play on them',
     'Players chose the surface, the lights and the height of the fences. The first six courts opened this week.',
     '1494199505258-5f95387f933c', 'lena', False, [
        ('p', 'Before anything was built, the parks department spent a summer asking players what they needed. The answers were practical: a surface that does not get slippery, and light until ten.'),
        ('h2', 'Lower hoops for children'), ('p', 'Every location has at least one hoop at a lower height, so that younger children do not have to wait for the big court.'),
        ('h2', 'Quiet for the neighbors'), ('p', 'The boards are made from a material that absorbs sound. Residents were invited to listen before the choice was made.'),
        ('h2', 'Where the courts are'), ('p', 'Six are open now. The others follow by August, most of them next to schools.'),
    ]),
    ('Technology', 'Student nurses practice the difficult moments in a virtual room',
     'At the teaching hospital, a headset replaces the first nervous visit to the ward, and nobody is hurt by a mistake.',
     '1605647540924-852290f6b0d5', 'maya', False, [
        ('p', 'The patient on the screen is worried and asks the same question three times. The student has to answer calmly, while a monitor in the corner begins to beep.'),
        ('h2', 'Practice without risk'), ('p', 'Students repeat a situation as often as they like. Teachers can pause it, talk about it and start again.'),
        ('h2', 'What it cannot do'), ('p', 'Nobody learns to hold a hand with a headset. The hospital uses it before the first weeks on the ward, not in place of them.'),
        ('h2', 'Early results'), ('p', 'In the first year, students who practiced this way asked for help sooner and felt better prepared.'),
    ]),
    ('Culture', 'The record shop that presses its own vinyl',
     'Three friends bought a used press and put it in the cellar. Local bands can now order as few as fifty records.',
     '1603048588665-791ca8aea617', 'lena', False, [
        ('p', 'You can hear the press from the street. It takes thirty seconds to make a record, and about a day to get the temperature right.'),
        ('h2', 'Small numbers'), ('p', 'Large factories rarely accept orders below three hundred. Here a band can order fifty, and collect them on foot.'),
        ('h2', 'From the cellar to the shelf'), ('p', 'Every record made in the building is sold in the shop upstairs for at least a year. So far there are ninety-one.'),
        ('h2', 'Visit the press'), ('p', 'The cellar is open on the last Saturday of the month. Visitors can bring a recording and leave with a single copy.'),
    ]),
    ('Business', 'Empty offices find a new use as homes',
     'Two office towers near the station will become three hundred apartments. The architects explain why that is harder than it sounds.',
     '1659384895944-88e709169a58', 'nadia', False, [
        ('p', 'One in seven offices in the city is empty. At the same time, eleven thousand families are waiting for an affordable home. The two problems seem to answer each other.'),
        ('h2', 'The trouble with depth'), ('p', 'Office floors are deep, and the middle is far from any window. The architects cut a courtyard through the center of each tower to bring in light.'),
        ('h2', 'Water and noise'), ('p', 'An office floor has two kitchens. Three hundred apartments need three hundred, with pipes to match, and walls that keep out the sound of the neighbors.'),
        ('h2', 'The cost'), ('p', 'The conversion costs about the same as a new building, but uses less than half the concrete and is finished a year sooner.'),
    ]),
    ('World', 'Life on the north coast, where the lighthouse is still staffed',
     'Most lighthouses run on their own. On this rock, two people look after the light and the weather station.',
     '1764377850162-62faa4ddda62', 'samuel', False, [
        ('p', 'The boat comes every second Friday if the sea allows it. In November it came once.'),
        ('h2', 'Two weeks at a time'), ('p', 'The keepers work in pairs and change every two weeks. They look after the light, measure the weather every three hours and help when a boat is in trouble.'),
        ('h2', 'Why keep people here'), ('p', 'The coast guard tried to run the station without staff. It brought the keepers back after two winters, because storms damaged the instruments faster than anyone could repair them.'),
        ('h2', 'Visitors'), ('p', 'In summer twelve people a day may visit. The waiting list opens on the first of March.'),
    ]),
    ('Politics', 'The town hall opens its archive to everyone',
     'Eight hundred years of letters, maps and court records can now be read by anyone with a library card.',
     '1758413149985-acd44fa6eae6', 'daniel', False, [
        ('p', 'The oldest document in the cellar is a list of bakers from the thirteenth century. Until last week you needed a letter from a university to see it.'),
        ('h2', 'What you can find'), ('p', 'Most visitors look for their own street or family. The staff suggest starting with the maps, which show who lived where from 1760.'),
        ('h2', 'How to visit'), ('p', 'The reading room is open from Tuesday to Saturday. Order documents a day ahead, and bring a pencil: pens are not allowed.'),
        ('h2', 'Online, step by step'), ('p', 'About a tenth of the collection has been photographed. Volunteers add around two hundred pages a week.'),
    ]),
    ('Technology', 'How a small robotics lab won a worldwide contract',
     'Nineteen people in a former bakery build robot hands that can pick a strawberry without bruising it.',
     '1563968743333-044cef800494', 'samuel', False, [
        ('p', 'The hand has four fingers and feels how firmly it is holding something two hundred times a second. That is enough for a strawberry, an egg or a wine glass.'),
        ('h2', 'Eight years of small steps'), ('p', 'The founders began with a hand for people who had lost their own. The contract for fruit farms came later and now pays for the medical research.'),
        ('h2', 'Staying small'), ('p', 'The order is worth more than the lab earned in its first six years together. The hands will be built by a partner, so that the team can stay in the old bakery.'),
        ('h2', 'What comes next'), ('p', 'The first farms start in May. The team is already testing a softer finger for tomatoes.'),
    ]),
    ('Sports', 'A boxing gym that keeps its doors open until midnight',
     'Training is free for anyone under twenty-one. The coaches say the most important part is what happens after training.',
     '1645458314292-af7e370a9b52', 'lena', False, [
        ('p', 'There are two rules on the wall of the gym. Arrive on time. Greet everyone.'),
        ('h2', 'Open when others close'), ('p', 'The youth center across the street closes at eight. The gym stays open until midnight and serves a warm meal every evening.'),
        ('h2', 'Homework first'), ('p', 'Younger members do their homework in the back room before they are allowed to put on gloves. Three retired teachers take turns to help.'),
        ('h2', 'Where it leads'), ('p', 'Two members box for the national team. Four have become coaches. The gym is more proud of the nine who finished school this year.'),
    ]),
    ('Business', 'Family cafés pass to a new generation',
     'More than a hundred cafés will change hands in the next five years. Some of the children say yes, with conditions.',
     '1769542856662-b0f524e53101', 'maya', False, [
        ('p', 'The owners who opened their cafés in the eighties are ready to stop. Their children have often studied something else, and hesitate.'),
        ('h2', 'Yes, but differently'), ('p', 'Those who take over tend to change the hours before the menu. Many close two days a week, which their parents never did.'),
        ('h2', 'When nobody follows'), ('p', 'A new office at the chamber of commerce brings owners together with people looking for a café. It arranged fourteen handovers in its first year.'),
        ('h2', 'What stays'), ('p', 'Most regular guests stay. One new owner kept the old coffee machine for a year because the guests had asked for it.'),
    ]),
    ('World', 'The airport plans for fewer flights and longer stays',
     'A new terminal was on the drawing board. The city now wants better trains and guests who stay for a week.',
     '1726669251120-46ff8c7ce9a3', 'samuel', False, [
        ('p', 'For thirty years the plan was to grow. In November the airport’s owners, the city and the region, agreed on a limit instead.'),
        ('h2', 'A limit on flights'), ('p', 'The number of flights stays at the level of this year. Routes that can be reached by train in less than four hours will be given up first.'),
        ('h2', 'Longer visits'), ('p', 'Guests who stay a week spend more in small shops and travel less. The tourist office will advertise longer stays from spring.'),
        ('h2', 'The empty site'), ('p', 'The land reserved for the third terminal becomes a solar farm that will supply the first two.'),
    ]),
    ('Technology', 'Drones map the river before the spring floods',
     'Every February, a small team measures sixty miles of riverbank in four days. It used to take three months.',
     '1495811853829-7f743aca3770', 'daniel', False, [
        ('p', 'The drone flies at the height of a church tower and takes a picture every second. Software turns the pictures into a map that shows changes of less than an inch.'),
        ('h2', 'Finding weak places'), ('p', 'The team compares the new map with last year’s. Where the bank has moved, an engineer goes to look.'),
        ('h2', 'Warnings that arrive in time'), ('p', 'The measurements feed the flood forecast. Households near the river now receive a message up to nine hours ahead, instead of three.'),
        ('h2', 'Open data'), ('p', 'The maps are public. Farmers use them to plan their drains, and a kayak club uses them to plan its season.'),
    ]),
    ('Culture', 'One dancer, one light: the small stage that sells out every week',
     'The theater has sixty seats, no scenery and a waiting list. Its founders explain what they leave out, and why.',
     '1613592173563-cc06087dbebc', 'maya', False, [
        ('p', 'Every evening follows the same three rules: one performer, one light, forty minutes.'),
        ('h2', 'How it began'), ('p', 'Two dancers rented a former garage because they could not afford a theater. The single light was the only one they owned.'),
        ('h2', 'Why it works'), ('p', 'Performers from much larger stages ask to appear here. They like that nothing distracts from the movement.'),
        ('h2', 'How to get a seat'), ('p', 'Tickets for each month go on sale on the twentieth. Ten seats are kept for the evening box office.'),
    ]),
    ('Sports', 'The rowing season starts at five in the morning',
     'Before the ferries leave and the wind picks up, the river belongs to eight rowers and one voice.',
     '1569406125624-98ee19b01d4a', 'lena', False, [
        ('p', 'It is still dark when the boats are carried down to the water. By seven, when the first ferry leaves, the crews are back at breakfast.'),
        ('h2', 'Why so early'), ('p', 'The river is flat for two hours around sunrise. Later, wind and traffic make it too rough for the narrow racing boats.'),
        ('h2', 'Learning to row'), ('p', 'The club runs a course for adults every April. No experience is needed, except being able to swim.'),
        ('h2', 'The big race'), ('p', 'In June forty crews race from the old bridge to the harbor. The best places to watch are on the south bank.'),
    ]),
    ('Politics', 'Council meetings will move to the neighborhoods',
     'From next year, every second meeting takes place in a school or a sports hall, and residents may speak first.',
     '1665391222532-9940e1a75660', 'daniel', False, [
        ('p', 'The council chamber has forty seats for the public. On most evenings, six are taken. The council now wants to go where the people are.'),
        ('h2', 'Residents speak first'), ('p', 'The first thirty minutes of every meeting are reserved for questions. Answers that cannot be given at once are published within two weeks.'),
        ('h2', 'The first dates'), ('p', 'The tour starts in the harbor district in January, followed by the east and the north. Child care and sign language are provided.'),
        ('h2', 'A one year trial'), ('p', 'After twelve months the council will decide whether to continue. It will ask the people who came, and the people who did not.'),
    ]),
]


def main():
    e = tdc.Export(THEME)
    who = {
        'nadia': e.user('Nadia Verhoeven', 'Nadia runs the magazine and writes about business. She has reported on the city’s shops and markets for eleven years.', 'Editor in chief', face('1739391313544-b8ad62509770')),
        'daniel': e.user('Daniel Mensah', 'Daniel follows the town hall, from the budget to the bus lanes, and answers readers’ questions every Friday.', 'Politics editor', face('1726160182266-f5ff7f78682d')),
        'maya': e.user('Maya Lindgren', 'Maya writes about music, film and exhibitions, and looks after the weekly events page.', 'Culture editor', face('1591569033002-d49b7f05338f')),
        'samuel': e.user('Samuel Ortiz', 'Samuel covers technology and the city’s connections to the rest of the world.', 'Technology and world', face('1607990281513-2c110a25bd8c')),
        'lena': e.user('Lena Whitcombe', 'Lena writes about the city’s clubs, pools and playing fields, from youth teams to national finals.', 'Sports editor', face('1576092727582-b2508a9867e5')),
        'theo': e.user('Theo Marchetti', 'Theo chooses the pictures and takes many of them. He also designs the printed edition.', 'Photo editor', face('1700338664427-aa9c6ac608d7')),
    }
    for (name, color, words), pic in zip(SECTIONS, range(len(SECTIONS))):
        e.tag(name, words)
        e.tags[-1]['accent_color'] = color
        e.tags[-1]['created_at'] = f'2026-01-0{pic + 1}T09:00:00.000Z'

    for i, (section, title, excerpt, photo, author, featured, blocks) in enumerate(STORIES):
        e.post(title, blocks, tags=[section], authors=[who[author]], excerpt=excerpt, image=img(photo), featured=featured, days_ago=i)

    e.page('About us', [
        ('h2', 'Independent reporting *from around the corner*'),
        ('p', f'{SITE} is a magazine about one city and the people who live in it. We attend the meetings, walk through the building sites and visit the clubs, and we explain what we find in plain language.'),
        ('p', 'We belong to our readers. Subscriptions pay for the reporting, and no advertiser sees a story before you do.'),
        ('img', ('1714976326729-1ffbddfc1c2e', 'The editors around a table with laptops', '', 'regular')),
        ('hr', None),
        ('h2', 'What we *care about*'),
        ('h3', 'Accuracy'), ('p', 'Every figure is checked by a second person. When we make a mistake, we correct it at the top of the story and say what changed.'),
        ('h3', 'Fairness'), ('p', 'Everyone we write about has the chance to answer. We name our sources whenever we can, and explain why when we cannot.'),
        ('hr', None),
        ('img', ('1558095625-f882e3436125', 'The office, with brick walls and long desks', '', 'regular')),
        ('h2', 'Come and *visit us*'),
        ('p', 'The office on Mill Lane is open to readers every Friday afternoon. Bring a question, a comment or an idea for a story.'),
        ('p', 'You can also join a morning meeting and see how the magazine is put together. Write to us, and we will find a date.'),
    ], 'about-us', f'{SITE} is a magazine about one city and the people who live in it.', [who['nadia']])
    e.posts[-1]['feature_image'] = img('1522202176988-66273c2fd55f')
    e.page('Contact us', [
        ('h3', 'Address'), ('p', '14 Mill Lane'), ('p', 'Open Friday, 1 to 5 p.m.'),
        ('h3', 'Email and phone'), ('p', 'hello@example.com'), ('p', '(555) 010-0142'),
        ('h3', 'Send us a tip'), ('p', 'Your name stays with us unless you agree to be quoted.'),
    ], 'contact', 'Tell us about a story, ask a question or send a correction. We read every message and answer within two days.', [who['nadia']])
    e.page('All stories', [('p', 'Every story we have published, by section.')], 'stories', None, [who['nadia']])

    e.setting('title', SITE)
    e.setting('description', 'News and stories from around the city')
    e.menu('navigation', [(n, f'/tag/{tdc.slugify(n)}/') for n, _, _ in SECTIONS])
    e.menu('secondary_navigation', [('All stories', '/stories/'), ('About us', '/about-us/'), ('Contact', '/contact/')])
    e.vuuut = {
        'theme': THEME, 'title': 'City magazine',
        'description': 'A magazine with 30 stories in six colored sections by six writers.',
        'tools': [], 'theme_settings': {'instagram_url': 'https://www.instagram.com/', 'linkedin_url': 'https://www.linkedin.com/'},
        'forms': [{
            'name': 'Contact', 'submit_label': 'Send message',
            'success_message': 'Thank you for your message. We answer within two days.',
            'fields': [
                {'kind': 'text', 'label': 'First name', 'placeholder': 'Your first name', 'required': True, 'width': 'half'},
                {'kind': 'text', 'label': 'Last name', 'placeholder': 'Your last name', 'required': False, 'width': 'half'},
                {'kind': 'email', 'label': 'Email address', 'placeholder': 'Your email address', 'required': True, 'width': 'half'},
                {'kind': 'phone', 'label': 'Phone number', 'placeholder': 'Your phone number', 'required': False, 'width': 'half'},
                {'kind': 'text', 'label': 'Subject', 'placeholder': 'What is it about?', 'required': True, 'width': 'full'},
                {'kind': 'textarea', 'label': 'Message', 'placeholder': 'Your message', 'required': True, 'width': 'full'},
            ]}],
    }
    e.write()


if __name__ == '__main__':
    main()
