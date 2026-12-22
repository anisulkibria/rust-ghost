#!/usr/bin/env python3
"""Build content/themes/plenum/demo/plenum-demo.json.

    python3 tools/demos/plenum-demo.py

Merritt Heating & Air, a made-up HVAC company in Denver, for the Plenum
theme: three plans and nine services as pages tagged #plan and #service (with
the custom fields of demo/custom-fields.json filled in), the about, prices,
FAQ and contact pages, six jobs, six articles, reviews, two forms, settings
and menus. The visits people can book come from the Booking app's
`booking-hvac` sample (Rust: crates/vuuut-admin-ui/src/booking/sample.rs). Photographs are Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

SAY = 'Merritt Heating & Air'


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


SOFA, ROOM, PALE = '1583847268964-b28dc8f51f92', '1513694203232-719a280e022f', '1631679706909-1844bbd07221'
TECH, TECH_UP, TECH_FACE = '1621905251189-08b45d6a269e', '1621905251918-48416bd8575a', '1621905252507-b35492cc74b4'
FAMILY, SNOW_HOUSE, THERMOSTAT = '1581952976147-5a2d15560349', '1513584684374-8bab748fbf90', '1545259741-2ea3ebf61fa3'
RADIATOR, PIPES, CAT, INSULATION = '1599028274511-e02a767949a3', '1607472586893-edb57bdc0e39', '1573865526739-10659fec78a5', '1607400201889-565b1ee75f8e'
SOFA_KIDS = '1476703993599-0035a21b17a9'
BEDROOM, LOFT, OFFICE, CAFE = '1615874959474-d609969a20ed', '1600210492486-724fe5c67fb0', '1578991624414-276ef23a534f', '1555396273-367ea4eb4db5'
KITCHEN, PORCH, SNOW, BITS, TAP, STUDIO = '1556912173-3bb406ef7e77', '1570129477492-45c003edd2be', '1491002052546-bf38f186af56', '1581244277943-fe4a9c777189', '1542013936693-884638332954', '1497366811353-6870744d04b2'

PLANS = [
    ('One-off repairs', 'repairs', TECH_UP, 'Gauges', 'One visit, one fee', '$89', 'to come out and find the fault',
     'Something has stopped working and you want it working again. We find the fault, tell you the price, and fix it while we are there.',
     [('h2', 'How a repair visit goes'),
      ('p', 'We ring when we are half an hour away. The technician spends the first part of the visit finding out what is actually wrong, which is not always what it looks like, and then shows you.'),
      ('p', 'You get the price in writing before anything is taken apart. If you say yes, most repairs are done on the same visit, because the van carries the parts that fail most often.'),
      ('h2', 'If it is not worth repairing'), ('p', 'We will say so. A new compressor in a fifteen-year-old system is money you will not see again, and we would rather tell you than sell you one.')],
     ['The callout fee comes off the repair', 'A written price before we start', 'Parts for the common faults on the van', '12 months on parts and labor']),
    ('Care plan', 'care-plan', FAMILY, 'Calendar', 'Looked after all year', '$19', 'a month for one system',
     'Two visits a year, one before summer and one before winter, so the first hot day is not the day you find out.',
     [('h2', 'Two visits, in the right months'), ('p', 'In spring we look after the cooling: coils cleaned, refrigerant checked, drain cleared. In fall we look after the heat: burner, heat exchanger and flue, with a combustion test you get a copy of.'),
      ('h2', 'You go to the front of the line'), ('p', 'When it is ninety-eight degrees and everybody in Denver is ringing at once, plan customers are seen first. There is no callout fee either, day or night.')],
     ['Spring and fall tune-ups', 'No callout fee, any time', 'First in line on busy days', '15% off repairs', 'Filters changed at each visit', 'Stop whenever you like']),
    ('Installations', 'installations', LOFT, 'House', 'New systems, fitted properly', '0%', 'finance for 18 months, on approval',
     'A new furnace, air conditioner or heat pump, sized for your home by measuring it instead of guessing.',
     [('h2', 'We measure first'), ('p', 'A system that is too big costs more, wears out sooner and leaves rooms clammy. We do a room-by-room load calculation, look at the ducts, and give you two or three options with the running costs written next to each.'),
      ('h2', 'Then we fit it'), ('p', 'Most homes take one or two days. We put down floor covers, take the old unit away, pull the permit and register the warranty. You never have to chase paperwork.')],
     ['Room-by-room load calculation', 'Permit and inspection handled', 'Old equipment taken away', '10-year parts warranty', 'A check-up after the first month', 'Rebate forms filled in for you']),
]

SERVICES = [
    ('Air conditioning', 'air-conditioning', LOFT, 'Air conditioner', 'From $129', 'for a cooling tune-up',
     'Central air and ductless units, repaired, serviced and replaced. Most no-cool calls are a small part, and we carry it.',
     'Blowing warm, icing up, tripping the breaker or simply not keeping up: each of those points to something different, and the first job is to work out which. We check pressures, airflow and the electrical side before we say a word about parts.',
     'Ductless for the room that never cools', 'The bedroom over the garage, the sunroom, the attic office. A wall unit takes about a day to fit, needs no ducts, and only runs when you are in there.',
     ['Refrigerant pressures and leak check', 'Condenser and evaporator coils cleaned', 'Drain line cleared', 'Capacitor and contactor tested']),
    ('Heating and furnaces', 'heating', SOFA_KIDS, 'Furnace', 'From $129', 'for a heating tune-up',
     'Gas and electric furnaces, looked after by people who own a combustion analyzer and use it.',
     'A furnace that starts and stops, smells odd or leaves the back bedroom cold is telling you something. We test the burner, the heat exchanger and the flue, and give you a copy of the readings.',
     'If you smell gas', 'Leave the house, then ring Xcel Energy from outside. Ring us after that. Please do not go back in to look for the leak.',
     ['Combustion test with a printed result', 'Heat exchanger inspected', 'Flame sensor and igniter cleaned', 'Carbon monoxide check in every room']),
    ('Heat pumps', 'heat-pumps', SNOW_HOUSE, 'Heat pump', 'From $9,800', 'fitted, before rebates',
     'One unit that heats in winter and cools in summer. The new ones keep working well below zero.',
     'A heat pump moves heat instead of making it, which is why it can put out three times the energy it uses. Cold-climate models hold their output on the kind of January night Denver gets a few of every year.',
     'Keep the furnace, or not', 'Some homes do best with both: the heat pump does most of the winter and gas takes the coldest week. We run the numbers for your house and your bills, then you choose.',
     ['Load calculation for your home', 'Cold-climate equipment', 'Rebate and tax credit paperwork', 'Quiet pad and snow stand']),
    ('Ductwork', 'ductwork', INSULATION, 'Ductwork', 'From $249', 'to test and seal',
     'Leaky ducts can lose a quarter of the air you have paid to heat. We test, seal and rebuild them.',
     'Hot upstairs and cold downstairs is usually the ducts and rarely the furnace. We pressure-test the whole run, find where the air is going and seal it, and we can rebalance the dampers while we are up there.',
     'Seen before and after', 'You get the leakage figure before we start and again when we finish, so you know what you bought.',
     ['Duct pressure test', 'Joints sealed with mastic', 'Dampers balanced room by room', 'Photos of what we found']),
    ('Indoor air quality', 'air-quality', BEDROOM, 'Air filter', 'From $79', 'for an air check',
     'Filters, humidifiers and fresh air for dry winters, wildfire smoke and people who sneeze.',
     'Denver air is dry in January and smoky in August. A better filter helps with one and a whole-house humidifier with the other, and neither needs a machine in every room.',
     'What we would not sell you', 'Ozone generators, and most gadgets that glow. The things that work are a sealed filter, enough humidity and some fresh air.',
     ['Particle and humidity readings', 'Filter cabinet sized to your blower', 'Whole-house humidifiers', 'Fresh air ventilation']),
    ('Smart thermostats', 'thermostats', THERMOSTAT, 'Thermostat', '$249', 'supplied and fitted',
     'Fitted, wired and set up on your phone, then explained until it makes sense.',
     'Most people buy a clever thermostat and then use it as a plain one. We fit it, set a schedule around when you are home, and show everybody in the house how to change it.',
     'Heat pumps need the right one', 'The wrong thermostat will run the backup heat all winter and you will only notice on the bill. We check that before we wire anything.',
     ['Compatibility check first', 'New wire run if you need one', 'Schedule and phone app set up', 'Utility rebate claimed']),
    ('Boilers and radiators', 'boilers-and-radiators', RADIATOR, 'Radiator', 'From $149', 'for a boiler service',
     'Hot-water and steam heat in the older houses, which are our favorite ones to work on.',
     'Plenty of homes in Capitol Hill and Wash Park still run on radiators, and there is nothing wrong with that. We bleed, balance and repair them, and we can fit a modern boiler to a hundred-year-old system.',
     'Knocking and cold spots', 'Banging pipes are water where steam should be. Cold tops are trapped air. Both are cheap to put right.',
     ['Boiler cleaned and tested', 'Radiators bled and balanced', 'Valves and air vents replaced', 'Pressure and expansion tank checked']),
    ('Water heaters', 'water-heaters', TAP, 'Water heater', 'From $1,650', 'fitted, tank included',
     'Tanks, tankless and heat pump water heaters, often fitted on the day you ring.',
     'If there is water on the basement floor, turn the cold valve above the tank clockwise and ring us. We keep forty and fifty gallon tanks in the shop.',
     'Tankless is not always the answer', 'It is a good one for a busy house with gas and room for the flue. For two people in a condo, a plain tank pays for itself sooner.',
     ['Same-day tank replacement', 'Expansion tank and pan', 'Permit and inspection', 'Old tank taken away']),
    ('Commercial HVAC', 'commercial', OFFICE, 'Rooftop unit', 'Fixed yearly price', 'per building',
     'Rooftop units, restaurants, offices and shops. We come before you open or after you close.',
     'A broken rooftop unit on a Friday in July is a lost weekend for a restaurant. Our contract customers have a technician who knows their roof, and parts for their units on our shelf.',
     'One bill, no surprises', 'We price a year of maintenance for the whole building, with response times in the contract and a report after each visit.',
     ['Quarterly maintenance', 'Four-hour response', 'Work outside opening hours', 'A report after every visit']),
]

JOBS = [
    ('A heat pump for a glass house in Golden', SNOW_HOUSE, 'Golden', 'Four-ton cold-climate heat pump, two zones', 'Three days', '68 degrees inside at 4 below',
     'The owners loved the view and hated the living room from November to March. The old furnace was the right size for a house with walls.',
     'We measured heat loss window by window, split the house into two zones and put the outdoor unit on a stand above the drift line. The first real test was a week of nights below zero in January, and nobody touched the thermostat.'),
    ('Two rooftop units before Saturday service', CAFE, 'RiNo, Denver', 'Two ten-ton rooftop units', 'One night', 'Open by noon',
     'The kitchen hit 102 degrees on a Thursday. The restaurant had 180 covers booked for Saturday.',
     'We borrowed a crane, closed one lane at eleven at night and had both old units off the roof by one. The new ones were running before the bakery next door opened.'),
    ('Radiators kept, boiler changed', PORCH, 'Park Hill, Denver', 'Condensing boiler, eleven original radiators', 'Two days', 'Gas use down by 31%',
     'A 1908 house with every radiator still in place, and a boiler from 1974 doing its best in the basement.',
     'We flushed the pipes, rebuilt the valves and fitted a small condensing boiler that adjusts itself to the weather outside. The radiators were cleaned, painted and put back where they had always been.'),
    ('One quiet system for a loft', LOFT, 'LoDo, Denver', 'Slim-duct heat pump', 'Two days', 'You can hear the clock',
     'Eighteen-foot ceilings, brick walls and an air handler that sounded like a bus.',
     'We hid a slim unit above the hallway and ran one long linear vent along the beam. The owner rang the next morning to ask whether it was on.'),
    ('An office that stopped arguing about the thermostat', STUDIO, 'Denver Tech Center', 'Five zones on one heat pump', 'Two weekends', 'No complaints since May',
     'The north side wore coats while the south side opened windows, and there was tape over the thermostat.',
     'We gave each side its own zone and its own control, then moved the sensor out of the sunbeam it had been sitting in since 2011.'),
    ('Fresh air for a new kitchen', KITCHEN, 'Lakewood', 'Balanced fresh-air ventilator and range hood supply', 'One day', 'The back door shuts by itself again',
     'The new range hood was so strong that it pulled the back door open and the fireplace smoke in.',
     'The house needed as much air coming in as going out. We fitted a ventilator that brings it in, warmed by the air on its way out.'),
]

POSTS = [
    ('How often should you really change the filter?', THERMOSTAT, 'Every month, every three months, or when it looks like a sweater. A straight answer.',
     [('p', 'The box says ninety days. The box does not know about your dog.'), ('h2', 'Our rule'),
      ('ul', ['One-inch filter: every two months', 'With pets or smoke in the air: every month', 'Four-inch filter: every six months']),
      ('p', 'Hold it up to a window. If you cannot see light through it, neither can your furnace. A blocked filter is behind about one in five of the no-heat calls we go to, and it is the only one of them you can fix for eleven dollars.')]),
    ('Six things to check before you ring us', BITS, 'We would rather you saved the callout fee. Start with the switch at the bottom of the stairs.',
     [('p', 'This is the list we go through on the phone. It fixes more systems than you would think.'),
      ('ul', ['Is the thermostat on, and are its batteries alive?', 'Is the furnace switch on? It looks like a light switch and somebody has flipped it', 'Has the breaker tripped?', 'Is the filter blocked?', 'Are the vents open, and is the sofa off them?', 'Is the outdoor unit buried in leaves or snow?']),
      ('p', 'If all six are fine, ring us. You have already done the first ten minutes of the job.')]),
    ('Getting the heat pump through a Denver winter', SNOW, 'It is meant to steam. It is not meant to be a snowman.',
     [('p', 'Every January we get calls about smoke coming out of a heat pump. It is steam. The unit is melting its own frost, and it does that a few times a day.'),
      ('h2', 'What to do'), ('p', 'Clear the snow two feet back on every side. Do not chip at ice on the fins, and never pour hot water on it. If it is solid ice for more than a few hours, switch to emergency heat and ring us.')]),
    ('What a furnace tune-up is for', TECH_FACE, 'Forty-five minutes, eleven checks and one number that matters.',
     [('p', 'A tune-up is mostly cleaning and measuring. The number that matters is carbon monoxide in the flue, and it is the reason we carry an analyzer and do not go by the color of the flame.'),
      ('h2', 'Ask to see the readings'), ('p', 'Whoever does yours, ask for the printout. If there is not one, nobody measured.')]),
    ('Why one room is always cold', RADIATOR, 'It is hardly ever the furnace. Four usual suspects, cheapest first.',
     [('p', 'Start with the vent: is it open, and is it under a rug? Then the damper in the duct, which may have been closed by somebody in 1998.'),
      ('p', 'After that it is a leak in the duct, or a duct that was too small on the day it was fitted. Both can be measured, and neither needs a bigger furnace.')]),
    ('Pets, hair and your return vent', CAT, 'They sleep on the warm spot. So does everything they shed.',
     [('p', 'The return vent is where the air goes back in, and it is usually near the floor, next to the best place in the house to sleep.'),
      ('p', 'Vacuum the grille when you do the carpet, go up one filter grade, and put the bed two feet to the left. The cat will move back. Try anyway.')]),
]

FAQ = [
    ('Do you charge to come out?', 'Yes. It is $89 from Monday to Saturday between 7am and 8pm, and $169 at any other time. If you go ahead with the repair, we take it off the bill. Care plan customers never pay it.'),
    ('How soon can you get here?', 'For no heat in winter, or no cooling when somebody in the house is very young, very old or unwell, usually within two hours. For anything else, most often the same day or the next.'),
    ('Which areas do you cover?', 'Denver and the towns around it: Lakewood, Golden, Arvada, Littleton, Englewood, Centennial, Aurora and Broomfield. If you are a little further out, ask.'),
    ('What does the care plan cost?', '$19 a month for one heating and cooling system, $29 for two. You can stop whenever you like.'),
    ('How long does a new system take to fit?', 'One day for a straight swap, two if we are changing ducts as well. You will have heat or cooling each night.'),
    ('Do you offer finance?', 'Yes, 0% for 18 months on systems over $4,000, subject to approval. It takes about ten minutes and does not affect the price.'),
    ('Can you service a system somebody else fitted?', 'Of course. Most of the systems we look after were fitted by somebody else.'),
    ('Do you take the old equipment away?', 'Always, and we recover the refrigerant properly before we do.'),
    ('Will you take your boots off?', 'We wear covers indoors and put sheets down where we work. The house should look as it did, only warmer.'),
    ('Do you help with rebates?', 'We fill in the utility and tax credit forms for anything we install, and tell you what you will get back before you decide.'),
]

REVIEWS = [
    ('Samantha R.', 'Lakewood', 5, 'google', 'Our furnace quit at ten at night with a new baby in the house. They were here by midnight, and it was a forty-dollar part. They could have sold me a furnace and they didn’t.'),
    ('Daniel O.', 'Golden', 5, 'google', 'Three companies quoted us without measuring anything. Merritt spent an hour with a tape measure, then recommended the smaller, cheaper system. It has been perfect.'),
    ('Priya N.', 'Park Hill', 5, 'google', 'They saved our old radiators when everybody else wanted to rip them out. Tidy, on time, and good company as well.'),
    ('Marcus L.', 'Restaurant owner, RiNo', 5, 'google', 'Two rooftop units swapped overnight and we opened on Saturday. I still don’t quite know how.'),
    ('Ellen W.', 'Arvada', 4, 'google', 'Busy week so I waited two days, but they told me that up front and rang each morning. The work itself was spotless.'),
]


def main():
    e = tdc.Export('plenum')
    ruth = e.user('Ruth Merritt', 'Runs the company her father started in 1987. Still goes on calls when it snows.', 'Denver', image=img('1573497019940-1c28c88b4f3e', 400))
    theo = e.user('Theo Banks', 'Lead technician. Owns four thermometers and trusts one.', 'Denver', image=img('1540569014015-19a7be504e3a', 400))
    fields, extra = {}, {}

    e.tag('Projects', 'A few of the homes and buildings we have worked on lately.', img(SOFA))
    e.tag('Blog', 'Short answers from the people who go down into the basement.', img(ROOM))

    visits = {'repairs': 'repair-visit', 'installations': 'new-system-quote', 'air-conditioning': 'cooling-tune-up', 'heating': 'heating-tune-up',
              'heat-pumps': 'new-system-quote', 'boilers-and-radiators': 'boiler-service', 'ductwork': 'repair-visit'}
    # Pages. Cards run oldest first, so the first in each list is the oldest.
    for i, (title, slug, pic, draw, sub, price, note, ex, blocks, inc) in enumerate(PLANS):
        pid = e.post(title, blocks, tags=['#plan'], authors=[ruth], excerpt=ex, image=img(pic), kind='page', slug=slug, days_ago=60 - i)
        fields[pid] = {'plan_drawing': draw, 'plan_subtitle': sub, 'plan_price': price, 'plan_price_note': note, 'plan_included': inc, 'plan_visit': visits.get(slug, '')}
    for i, (title, slug, pic, draw, price, note, ex, p1, h2, p2, inc) in enumerate(SERVICES):
        pid = e.post(title, [('p', p1), ('h2', h2), ('p', p2)], tags=['#service'], authors=[ruth], excerpt=ex, image=img(pic),
                     kind='page', slug=slug, days_ago=50 - i)
        fields[pid] = {'drawing': draw, 'price': price, 'price_note': note, 'included': inc, 'visit': visits.get(slug, '')}

    e.post('Services', [], authors=[ruth], kind='page', slug='services', days_ago=39, excerpt='Everything that heats, cools or moves the air in a building.')
    about = e.post('About us', [
        ('h2', 'Our mission'),
        ('p', 'Bill Merritt started the company in 1987 with one van and a rule: tell people what is wrong before you tell them what it costs. His daughter Ruth runs it now, there are eleven vans, and the rule has not changed.'),
        ('p', 'We are paid by the job, never on commission. Nobody who comes to your house earns more by selling you something bigger. It is a small thing, and it is most of the reason people ring us again.')],
        tags=['#about'], authors=[ruth], kind='page', slug='about-us', days_ago=39, image=img(TECH, 1400), excerpt='A family company, working on Denver’s heating and cooling since 1987.')
    fields[about] = {
        'reasons': ['Day and night callouts | No heat at 3am is an emergency, so a person answers the phone at 3am. In winter we are usually with you inside two hours.',
                    'Licensed and insured | Every technician is licensed and EPA certified, and has passed a background check. You see their name and photo before they arrive.',
                    'Our work is guaranteed | Repairs are covered for a year and new systems for ten. If it is not right, we come back and put it right for nothing.'],
        'reasons_photo': img(FAMILY, 1400), 'service_heading': 'Our service',
        'service_text': 'You will know who is coming, when, and what it will cost. The technician rings when they are half an hour away, wears covers indoors, and shows you the fault before quoting for it.\n\nWhen the work is done you get photos, readings and a plain account of what we did, by email. If there is something to keep an eye on, we say so and leave it at that.',
        'service_photo': img(THERMOSTAT, 1400)}
    prices = e.post('Prices', [
        ('h2', 'What a callout costs'),
        ('p', 'One fee to come out and find the fault. If you go ahead with the repair, we take the fee off the bill.')],
        tags=['#prices'], authors=[ruth], kind='page', slug='prices', days_ago=39, excerpt='Callout fees and what common repairs come to.')
    fields[prices] = {
        'fees': ['Standard callout | $89 | Monday to Saturday, 7am to 8pm | Same day or next | A licensed technician | Comes off the price of the repair',
                 'Emergency callout | $169 | Nights, Sundays and holidays | Usually inside two hours | A licensed technician | Comes off the price of the repair'],
        'repairs_note': 'Parts and labor, for most homes. You always get the exact price in writing first.',
        'repairs': ['Thermostat | $180 to $320', 'Capacitor | $190 to $290', 'Flame sensor or igniter | $160 to $340', 'Drain line cleared | $140 to $220',
                    'Blower motor | $480 to $950', 'Refrigerant leak | $420 to $1,400', 'Heat exchanger | $1,600 to $2,900']}
    faq = e.post('FAQ', [('h2', 'Frequently asked questions'), ('p', 'The things people ask before they book. If yours is not here, ring us; somebody picks up.')],
                 authors=[ruth], kind='page', slug='faq', days_ago=39, excerpt='Fees, times, areas, finance and boots.')
    contact = e.post('Contact us', [('p', 'We use your details to answer you, and for nothing else.')], tags=['#contact'], authors=[ruth], kind='page',
                     slug='contact', days_ago=39, excerpt='Ring, write, or fill in the form.')
    fields[contact] = {'form': 'Contact', 'form_heading': 'Send us a message',
                       'phone_text': 'The office is open from 7am to 8pm, Monday to Saturday. At any other hour, the technician on call answers.',
                       'email_text': 'For quotes, invoices and photos of strange noises. We answer the same working day.',
                       'areas': ['Denver', 'Lakewood', 'Golden', 'Arvada', 'Littleton', 'Englewood', 'Centennial', 'Aurora', 'Broomfield', 'Westminster']}
    e.post('Privacy policy', [('p', 'This is sample text. Replace it with your own policy before you open your site.'),
                              ('h2', 'What we keep'), ('p', 'Your name, address, phone number and the history of the work we have done for you.'),
                              ('h2', 'Who sees it'), ('p', 'Our office and the technician who comes to you. We do not sell or share it for marketing.')],
           authors=[ruth], kind='page', slug='privacy', days_ago=39)
    e.post('Terms and conditions', [('p', 'This is sample text. Replace it with your own terms before you open your site.'),
                                    ('h2', 'Quotes'), ('p', 'A written quote holds for thirty days.'),
                                    ('h2', 'Warranty'), ('p', 'Repairs are covered for twelve months, parts and labor. New systems carry a ten-year parts warranty.')],
           authors=[ruth], kind='page', slug='terms', days_ago=39)

    for i, (title, pic, place, system, took, result, p1, p2) in enumerate(JOBS):
        pid = e.post(title, [('p', p1), ('h2', 'What we did'), ('p', p2)], tags=['Projects'], authors=[theo], excerpt=p1, image=img(pic), days_ago=4 + i * 16)
        fields[pid] = {'place': place, 'system': system, 'took': took, 'result': result}
    for i, (title, pic, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=['Blog'], authors=[[ruth, theo][i % 2]], excerpt=ex, image=img(pic), days_ago=2 + i * 11)

    e.setting('title', SAY)
    e.setting('description', 'Heating, cooling and air quality for homes and businesses in Denver, since 1987.')
    e.setting('accent_color', '#0079c1')
    kids = [{'label': s[0], 'url': f'/{s[1]}/'} for s in SERVICES]
    e.setting('navigation', [{'label': 'Home', 'url': '/'}, {'label': 'Services', 'url': '/services/', 'children': kids}, {'label': 'About us', 'url': '/about-us/'},
                             {'label': 'Projects', 'url': '/tag/projects/'}, {'label': 'Blog', 'url': '/tag/blog/'}, {'label': 'Contact us', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('FAQ', '/faq/'), ('Prices', '/prices/'), ('Care plan', '/care-plan/'), ('Terms and conditions', '/terms/'), ('Privacy policy', '/privacy/')])

    def field(kind, label, required=False, options=(), placeholder=''):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': placeholder, 'help': ''}
    e.vuuut = {
        'title': 'HVAC company',
        'description': 'A heating and cooling company with services, care plans, prices, jobs, reviews, online booking and a callback form.',
        'tools': ['booking-hvac'],
        'theme_settings': {
            'hero_image': img(SOFA), 'band_image': img(ROOM), 'cta_image': img(PALE), 'email': 'hello@merritt.example',
            'hero_text': 'Working across Denver today',
        },
        'menus': [{'name': 'Top bar', 'slug': 'topbar', 'items': [{'label': 'Book a visit', 'url': '/book/'}, {'label': 'FAQ', 'url': '/faq/'}, {'label': 'Prices', 'url': '/prices/'}]}],
        'forms': [
            {'name': 'Request a callback', 'submit_label': 'Request a callback', 'success_message': 'Thank you. We’ll ring you back within the hour, or first thing in the morning if it’s late.',
             'fields': [field('phone', 'Phone number', True), field('email', 'Email')]},
            {'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you. We’ll answer the same working day.',
             'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone number'), field('text', 'Where you are'), field('textarea', 'Your message', True)]},
        ],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'body': b, 'source': s, 'featured': i < 4} for i, (a, r, n, s, b) in enumerate(REVIEWS)],
    }
    e.write()

    path = os.path.join(tdc.ROOT, 'plenum', 'demo', 'plenum-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
        if p['id'] == faq:
            doc = json.loads(p['lexical'])
            for q, a in FAQ:
                doc['root']['children'].append({'type': 'toggle', 'version': 1, 'heading': q, 'content': f'<p>{a}</p>'})
                p['html'] += f'<h4>{q}</h4><p>{a}</p>'
            p['lexical'] = json.dumps(doc)
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
