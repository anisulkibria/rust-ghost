#!/usr/bin/env python3
"""Build content/themes/dashlight/demo/dashlight-demo.json.

    python3 tools/demos/dashlight-demo.py

Hartwell Motors, a made-up car dealer in Columbus, Ohio, for the Dashlight
theme: sixteen cars as posts tagged Cars (custom fields of
demo/custom-fields.json filled in), the inventory, compare, valuation,
financing, service, about and contact pages, three news posts, reviews, a map,
an offers slider, five forms and menus. No app sample is needed. Prices and figures are
examples. Photographs are Unsplash; replace them with your own.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=1600, more=''):
    return f'https://images.unsplash.com/photo-{pid}?{more}w={w}&q=80&auto=format&fit=crop'


def close(pid, x, y, z):
    """A closer view of the same photo."""
    return img(pid, 1400, f'h=933&crop=focalpoint&fp-x={x}&fp-y={y}&fp-z={z}&')


RS7, MODEL3, CRV, COROLLA = '1616422285623-13ff0162193c', '1560958089-b8a1929cea89', '1519641471654-76ce0107ad1b', '1623869675781-80aa31012a5a'
SEVEN, ACCENT, EXPED, AMG = '1601362840469-51e4d8d58785', '1619767886558-efdc259cde1a', '1533473359331-0135ef1b58bf', '1605559424843-9e4c228bf1c2'
ALTIMA, MUSTANG, CAMRY, ROVER = '1581540222194-0def2dda95b8', '1494976388531-d1058494cdd8', '1621007947382-bb3c3994e3fb', '1563720223185-11003d516935'
M4, FIAT, CAMARO, M5 = '1580273916550-e323be2ae537', '1549317661-bd32c8ce0db2', '1562911791-c7a97b729ec5', '1555215695-3004980ad54e'
WHEEL, ENGINE, TOOLS, OIL = '1449965408869-eaa3f722e40d', '1486262715619-67b85e0b08d3', '1530046339160-ce3e530c7d2f', '1487754180451-c456f719a1fc'
LOT, ROAD, GCLASS, SHAKE = '1506521781263-d8422e82f27a', '1568605117036-5fe5e7bab0b7', '1553440569-bcc63803a83d', '1521791136064-7986c2920216'
PAPERS, MECHANIC, STREET = '1454165804606-c3d57bc86b40', '1615906655593-ad0386982a0f', '1493238792000-8113da705763'
P1, P2, P3, P4 = '1556157382-97eda2d62296', '1580489944761-15a19d654956', '1507003211169-0a1dd7228f2d', '1573496359142-b8d87734a5a2'

SAFE = ['Adaptive cruise control', 'Lane keeping assist', 'Automatic emergency braking', 'Blind spot monitoring', 'Rear view camera']
COMFORT = ['Apple CarPlay and Android Auto', 'Heated front seats', 'Dual-zone climate control', 'Wireless phone charging', 'Keyless entry']
SPORT = ['Sport exhaust', 'Adaptive suspension', 'Carbon fiber trim', 'Heated and ventilated seats', 'Premium sound system', 'Head-up display']

# name, photo, condition, make, year, price, before, miles, body, fuel, gearbox, economy, engine, power, drive, seats, color, status, focus (x, y), excerpt, text, equipment
CARS = [
    ('Audi RS\u00a07 Performance', RS7, 'New', 'Audi', '2026', '$128,400', '', '12 miles', 'Hatchback', 'Gasoline', 'Automatic', '14/21 mpg', '4.0L twin-turbo V8', '621 hp', 'All-wheel drive', '5', 'Nardo gray', 'Available', (.32, .62), 'Impressive power and everyday comfort in one elegant car.', 'The RS 7 Performance combines a powerful V8 engine with all-wheel drive and a luxurious interior. It offers generous space for five and a large trunk.', SPORT),
    ('Tesla Model\u00a03 Long Range', MODEL3, 'New', 'Tesla', '2026', '$42,490', '', '8 miles', 'Sedan', 'Electric', 'Automatic', '363 miles range', 'Dual electric motors', '394 hp', 'All-wheel drive', '5', 'Pearl white', 'Available', (.72, .68), 'An electric sedan with a long range and low running costs.', 'With up to 363 miles of range, the Model 3 is ready for daily driving and long trips. A home charger can be installed by our service team.', SAFE + ['Glass roof', '15-inch touchscreen']),
    ('Honda CR\u2011V EX\u2011L', CRV, 'New', 'Honda', '2026', '$36,850', '', '15 miles', 'SUV', 'Hybrid', 'Automatic', '40/34 mpg', '2.0L hybrid', '204 hp', 'All-wheel drive', '5', 'Platinum white', 'Available', (.7, .62), 'A spacious and efficient hybrid SUV for the whole family.', 'The CR-V offers a comfortable interior, a large cargo area and excellent fuel economy. It is an ideal choice for families.', SAFE + COMFORT),
    ('Toyota Corolla LE', COROLLA, 'New', 'Toyota', '2026', '$23,460', '', '10 miles', 'Sedan', 'Hybrid', 'Automatic', '53/46 mpg', '1.8L hybrid', '138 hp', 'Front-wheel drive', '5', 'Super white', 'Available', (.6, .7), 'Reliable, comfortable and very economical.', 'The Corolla hybrid is one of the most economical cars in its class. It comes with a complete package of safety features as standard.', SAFE + ['Apple CarPlay and Android Auto', 'LED headlights']),
    ('BMW 760i xDrive', SEVEN, 'New', 'BMW', '2026', '$121,300', '$126,800', '640 miles', 'Sedan', 'Gasoline', 'Automatic', '18/26 mpg', '4.4L twin-turbo V8', '536 hp', 'All-wheel drive', '5', 'Mineral gray', 'Available', (.62, .55), 'First-class comfort and advanced technology.', 'This demonstrator from our own fleet offers exceptional comfort on every journey. It includes the executive rear seat package.', SPORT + ['Massage seats']),
    ('Hyundai Accent Limited', ACCENT, 'New', 'Hyundai', '2025', '$18,950', '$20,600', '22 miles', 'Sedan', 'Gasoline', 'Automatic', '33/41 mpg', '1.6L four-cylinder', '120 hp', 'Front-wheel drive', '5', 'Phantom black', 'Available', (.45, .6), 'A well-equipped compact sedan at an attractive price.', 'The Accent Limited is an affordable new car with a full warranty and a long list of standard equipment.', COMFORT),
    ('Ford Expedition XLT', EXPED, 'New', 'Ford', '2025', '$59,900', '$64,200', '18 miles', 'SUV', 'Gasoline', 'Automatic', '16/22 mpg', '3.5L twin-turbo V6', '400 hp', 'All-wheel drive', '8', 'Star white', 'Available', (.72, .66), 'Room for eight people and all of their luggage.', 'The Expedition offers three full rows of seats and strong towing capacity. It is perfect for large families and long trips.', SAFE + ['Third-row seats', 'Towing package']),
    ('Mercedes\u2011AMG GT', AMG, 'New', 'Mercedes-Benz', '2026', '$136,050', '', '30 miles', 'Coupe', 'Gasoline', 'Automatic', '14/21 mpg', '4.0L twin-turbo V8', '577 hp', 'All-wheel drive', '4', 'Sun yellow', 'Reserved', (.6, .62), 'A true sports car with outstanding performance.', 'The AMG GT combines precise handling with a refined interior. Contact us to arrange a personal presentation.', SPORT),
    ('Nissan Altima SV', ALTIMA, 'Used', 'Nissan', '2020', '$17,900', '$19,500', '34,200 miles', 'Sedan', 'Gasoline', 'Automatic', '28/39 mpg', '2.5L four-cylinder', '188 hp', 'Front-wheel drive', '5', 'Deep blue', 'Available', (.5, .55), 'One owner, full service history and new tires.', 'This Altima has been carefully maintained and comes with a complete service history. All four tires were replaced this year.', SAFE + ['Remote start']),
    ('Ford Mustang GT', MUSTANG, 'Used', 'Ford', '2018', '$31,500', '', '28,400 miles', 'Coupe', 'Gasoline', 'Manual', '15/25 mpg', '5.0L V8', '460 hp', 'Rear-wheel drive', '4', 'Shadow black', 'Available', (.5, .5), 'The classic American sports car in excellent condition.', 'This Mustang GT has the popular manual transmission and performance package. It passed our full inspection without any faults.', ['Performance package', 'Sport exhaust', 'Heated front seats', 'Premium sound system']),
    ('Toyota Camry XSE', CAMRY, 'Used', 'Toyota', '2021', '$24,700', '', '22,100 miles', 'Sedan', 'Gasoline', 'Automatic', '27/38 mpg', '2.5L four-cylinder', '206 hp', 'Front-wheel drive', '5', 'Midnight black', 'Available', (.5, .58), 'Low mileage and the remaining factory warranty.', 'A comfortable and reliable sedan with low mileage. The remaining factory warranty is included in the price.', SAFE + COMFORT),
    ('Range Rover Sport HSE', ROVER, 'Used', 'Land Rover', '2019', '$44,900', '$48,300', '39,800 miles', 'SUV', 'Gasoline', 'Automatic', '17/23 mpg', '3.0L supercharged V6', '340 hp', 'All-wheel drive', '5', 'Santorini black', 'Available', (.5, .5), 'Luxury and capability on any road.', 'This Range Rover Sport was serviced regularly by an authorized dealer. It offers a premium interior and excellent all-terrain capability.', SPORT + ['Panoramic roof']),
    ('BMW M4 Coupe', M4, 'Used', 'BMW', '2019', '$52,300', '', '26,700 miles', 'Coupe', 'Gasoline', 'Automatic', '17/23 mpg', '3.0L twin-turbo inline-6', '444 hp', 'Rear-wheel drive', '4', 'Sapphire black', 'Available', (.45, .55), 'A sporty coupe with full service history.', 'The M4 is known for its precise steering and strong performance. This car has two previous owners and a complete service history.', SPORT),
    ('Fiat\u00a0500 Lounge', FIAT, 'Used', 'Fiat', '2018', '$10,900', '', '41,500 miles', 'Hatchback', 'Gasoline', 'Automatic', '28/33 mpg', '1.4L turbo four-cylinder', '135 hp', 'Front-wheel drive', '4', 'Light blue', 'Available', (.5, .62), 'A compact car that is easy to drive and park.', 'The Fiat 500 is a stylish choice for the city. It is economical, easy to park and in very good condition.', ['Glass roof', 'Bluetooth', 'Parking sensors', 'Air conditioning']),
    ('Chevrolet Camaro SS', CAMARO, 'Used', 'Chevrolet', '2014', '$21,400', '$23,900', '54,300 miles', 'Coupe', 'Gasoline', 'Automatic', '15/24 mpg', '6.2L V8', '400 hp', 'Rear-wheel drive', '4', 'Bright yellow', 'Available', (.4, .55), 'A powerful V8 coupe with an eye-catching design.', 'This Camaro SS is in very good condition inside and out. The brakes and battery were recently replaced.', ['Sport exhaust', 'Leather seats', 'Rear spoiler', 'Premium sound system']),
    ('BMW M5 Competition', M5, 'Used', 'BMW', '2020', '$72,800', '', '31,900 miles', 'Sedan', 'Gasoline', 'Automatic', '15/21 mpg', '4.4L twin-turbo V8', '617 hp', 'All-wheel drive', '5', 'Alpine white', 'Sold', (.4, .55), 'High performance and everyday practicality.', 'The M5 Competition offers the comfort of a business sedan with the performance of a sports car.', SPORT),
]

POSTS = [
    ('How to choose the right car for your family', CRV, 'Space, safety and running costs: what to consider before you buy.', [('p', 'Choosing a family car is an important decision. Start by thinking about how you use your car every day and how many seats you need.'), ('h2', 'What to look for'), ('ul', ['Enough space for child seats and luggage', 'A high safety rating', 'Good fuel economy', 'A comfortable ride on long trips']), ('p', 'Our sales team is happy to help you compare different models and arrange a test drive.')]),
    ('New or used: which is better for you?', SHAKE, 'The advantages of both options at a glance.', [('p', 'A new car offers the latest technology, a full warranty and the equipment of your choice. A used car offers excellent value and a lower monthly payment.'), ('h2', 'Our advice'), ('p', 'Compare the total cost, including insurance and maintenance. All of our used cars pass a 150-point inspection and come with a warranty.')]),
    ('Five tips to keep your car in good condition', OIL, 'Simple maintenance steps that protect the value of your car.', [('p', 'Regular maintenance keeps your car safe and helps it hold its value.'), ('ul', ['Change the oil on schedule.', 'Check the tire pressure every month.', 'Replace worn wiper blades.', 'Test the brakes and lights regularly.', 'Keep a record of every service.']), ('p', 'You can book a service appointment online at any time.')]),
]

REVIEWS = [
    ('Laura Bennett', 'Bought a Honda CR-V', 5, 'The team was friendly and patient, and the price was clear from the beginning. We are very happy with our new car.'),
    ('James Carter', 'Sold a Ford F-150', 5, 'I received a fair offer for my truck and the paperwork was finished in less than an hour. Highly recommended.'),
    ('Sofia Martinez', 'Service customer', 5, 'Fast appointment, honest advice and a fair price. I have been bringing my car here for years.'),
    ('Daniel Kim', 'Bought a Toyota Camry', 4, 'A good selection of used cars and a helpful finance team. The process was easy from start to finish.'),
]


def main():
    e = tdc.Export('dashlight')
    tom = e.user('Thomas Hartwell', 'Owner of Hartwell Motors.', 'Columbus, Ohio', image=img(P1, 400))
    e.tag('Cars', 'All vehicles that are currently available at our dealership.')
    e.tag('New cars', 'New vehicles with full factory warranty.')
    e.tag('Used cars', 'Inspected used vehicles with warranty.')
    e.tag('Specials', 'Vehicles with a reduced price.')
    e.tag('News', 'Advice and news from our dealership.')
    fields = {}
    for i, (name, pid, cond, make, year, price, before, miles, body, fuel, box, eco, eng, power, drive, seats, color, status, (x, y), ex, text, equip) in enumerate(CARS):
        tags = ['Cars', 'New cars' if cond == 'New' else 'Used cars'] + (['Specials'] if before else [])
        title = f'{year} {name}'
        post = e.post(title, [('p', text), ('p', 'All of our vehicles are inspected before the sale. We are happy to answer your questions and arrange a test drive.')], tags=tags, authors=[tom], excerpt=ex, image=img(pid, 2000), days_ago=2 + i)
        f = {'car_price': price, 'car_condition': cond, 'car_status': status, 'car_make': make, 'car_year': year, 'car_miles': miles, 'car_body': body, 'car_fuel': fuel, 'car_gearbox': box, 'car_economy': eco, 'car_engine': eng, 'car_power': power, 'car_drive': drive, 'car_seats': seats, 'car_color': color, 'car_stock': f'HM-{1041 + i * 7}',
             'car_photos': [close(pid, x, y, 1.7), close(pid, max(.1, x - .18), min(.9, y + .08), 2.4), img(WHEEL, 1400), img(ENGINE, 1400)][:3 if fuel == 'Electric' else 4], 'car_features': equip}
        if before:
            f['car_old_price'] = before
        fields[post] = f

    def url(name, year):
        return '/' + tdc.slugify(f'{year} {name}') + '/'

    e.post('Inventory', [], authors=[tom], kind='page', slug='inventory', days_ago=40, excerpt='New and used vehicles, all inspected and ready for a test drive.', image=img(LOT))
    e.post('Compare cars', [], authors=[tom], kind='page', slug='compare', days_ago=40, excerpt='See prices, equipment and technical data side by side.')
    us = e.post('About us', [
        ('h2', 'A family business since 1998'),
        ('p', 'Hartwell Motors was founded by the Hartwell family in Columbus. Since then we have helped thousands of customers find the right car.'),
        ('p', 'We offer new and used vehicles, financing, valuations and a full-service workshop in one place. Our prices are clear and our advice is honest.'),
        ('p', 'Visit our showroom, take a test drive and get to know our team. We look forward to meeting you.')],
        tags=['#dealer'], authors=[tom], kind='page', slug='about-us', days_ago=40, image=img(STREET, 2000), excerpt='Your trusted car dealer in Columbus, Ohio.')
    fields[us] = {
        'doors_photo': img(LOT, 2200),
        'why_list': ['Finance | Easy financing | Flexible financing options with clear terms and fast approval.', 'Cars | Large selection | New and used vehicles from leading brands for every budget.', 'Warranty | Inspected and insured | Every used car passes a 150-point inspection and includes a warranty.', 'Service | Service and repairs | Certified technicians and original parts in our own workshop.'],
        'story_photo': img(GCLASS, 2200), 'story_heading': 'Your trusted car dealer in Columbus', 'story_text': 'For more than 25 years, our family business has helped customers find the right car. We offer honest advice, clear prices and reliable service after the sale.',
        'figures_list': ['25+ | years in business', '180 | vehicles in stock', '12,000 | cars sold', '4.8 | average customer rating'],
        'team_list': [f'Thomas Hartwell | Owner and general manager | (614) 555-0148 | {img(P1, 800)}', f'Rachel Moore | Sales manager | (614) 555-0149 | {img(P2, 800)}', f'David Reyes | Finance advisor | (614) 555-0151 | {img(P3, 800)}', f'Emily Clark | Service advisor | (614) 555-0152 | {img(P4, 800)}']}
    sell = e.post('Sell your car', [('h2', 'A fair price without the stress'), ('p', 'We buy cars of all makes and models, even if you do not buy from us. Send us the details of your car and you will receive a free valuation within one business day.'), ('ul', ['Free valuation without obligation', 'Payment on the same day', 'We take care of the paperwork', 'Trade-in available'])], tags=['#guide'], authors=[tom], kind='page', slug='sell-your-car', days_ago=40, image=img(SHAKE, 2000), excerpt='Get a free valuation and a fair offer for your car.')
    fields[sell] = {'guide_steps': ['Send us the details | Fill in the short form with the make, model, year and mileage of your car.', 'Receive your valuation | We review your information and contact you within one business day.', 'Bring your car | After a short inspection, we confirm the offer and pay you on the same day.'],
                    'questions_list': ['Which documents do I need? | Please bring the title, the registration, a valid ID and all keys.', 'Can I sell a car with an open loan? | Yes. We contact your lender and settle the remaining amount.', 'How long is the offer valid? | Our offer is valid for seven days.']}
    fin = e.post('Financing', [('h2', 'Financing that fits your budget'), ('p', 'We work with several banks and credit unions to find the best conditions for you. Use the calculator to get an estimate of your monthly payment.'), ('ul', ['Loans from 12 to 84 months', 'New and used vehicles', 'Trade-in as a down payment', 'Fast decision'])], tags=['#guide'], authors=[tom], kind='page', slug='financing', days_ago=40, image=img(PAPERS, 2000), excerpt='Clear terms and flexible payments for your next car.')
    fields[fin] = {'questions_list': ['What do I need to apply? | A valid ID, proof of income and proof of address.', 'Can I pay off my loan early? | Yes, you can pay off your loan at any time without a fee.', 'Do I need a down payment? | A down payment is not always required, but it lowers your monthly payment.']}
    svc = e.post('Service and repairs', [('h2', 'Certified service for all makes'), ('p', 'Our workshop offers maintenance and repairs for all makes and models. We use original parts and explain every repair before we begin.'), ('ul', ['Certified technicians', 'Original parts', '12-month warranty on repairs', 'Free courtesy car on request'])], tags=['#workshop'], authors=[tom], kind='page', slug='service', days_ago=40, image=img(TOOLS, 2000), excerpt='Reliable maintenance and repairs from certified technicians.')
    fields[svc] = {'workshop_list': ['Oil change | Synthetic oil, a new filter and a visual inspection | From $69', 'Tire service | Tire change, balancing and storage | From $80', 'Brake service | Inspection and replacement of pads and discs | From $189', 'Annual inspection | A 50-point check with a written report | $99', 'Air conditioning | Cleaning, leak test and refill | From $129', 'Diagnostics | Electronic diagnosis of all systems | $89']}
    e.post('Contact', [], authors=[tom], kind='page', slug='contact', days_ago=40, excerpt='Visit our showroom, call us or send us a message.', image=img(ROAD, 2000))
    for title, slug, a, b in [('Privacy policy', 'privacy', 'What we collect', 'Your name, your contact details and the information you send us through our forms.'), ('Terms and conditions', 'terms', 'Prices', 'All prices exclude tax, title and registration fees. Errors and prior sale are excepted.')]:
        e.post(title, [('p', 'This is sample text. Replace it with your own before you publish your site.'), ('h2', a), ('p', b)], authors=[tom], kind='page', slug=slug, days_ago=40)
    for i, (title, pic, ex, blocks) in enumerate(POSTS):
        e.post(title, blocks, tags=['News'], authors=[tom], excerpt=ex, image=img(pic), days_ago=5 + i * 12)

    e.setting('title', 'Hartwell')
    e.setting('description', 'Hartwell Motors is a family-owned car dealer in Columbus, Ohio, with new and used vehicles, financing and service.')
    e.setting('navigation', [{'label': 'Home', 'url': '/'}, {'label': 'Inventory', 'url': '/inventory/', 'children': [{'label': 'All vehicles', 'url': '/inventory/'}, {'label': 'New cars', 'url': '/inventory/?condition=New'}, {'label': 'Used cars', 'url': '/inventory/?condition=Used'}, {'label': 'Special offers', 'url': '/tag/specials/'}, {'label': 'Compare cars', 'url': '/compare/'}]},
                             {'label': 'Sell your car', 'url': '/sell-your-car/'}, {'label': 'Financing', 'url': '/financing/'}, {'label': 'Service', 'url': '/service/'}, {'label': 'About us', 'url': '/about-us/', 'children': [{'label': 'Our company', 'url': '/about-us/'}, {'label': 'News', 'url': '/tag/news/'}]}, {'label': 'Contact', 'url': '/contact/'}], kind='array')
    e.menu('secondary_navigation', [('Inventory', '/inventory/'), ('Sell your car', '/sell-your-car/'), ('Financing', '/financing/'), ('News', '/tag/news/'), ('Privacy', '/privacy/'), ('Terms', '/terms/')])

    def field(kind, label, required=False, options=()):
        return {'kind': kind, 'label': label, 'required': required, 'options': list(options), 'placeholder': '', 'help': ''}
    who = [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone number', True)]
    e.vuuut = {
        'title': 'Car dealer',
        'description': 'A dealership with an offers slider, sixteen cars, search and comparison, financing, valuations, service prices, a team, reviews, news, forms and a map.',
        'tools': [],
        'theme_settings': {'address': '2210 Olentangy River Road, Columbus, OH 43202', 'email': 'sales@hartwell.example', 'instagram': 'https://www.instagram.com/'},
        'maps': [{'name': 'Dealership', 'slug': 'dealership', 'height': 460, 'zoom': 13, 'pin': 'amber', 'places': [{'title': 'Hartwell Motors', 'latitude': 40.0101, 'longitude': -83.0234, 'address': '2210 Olentangy River Road, Columbus, OH 43202', 'description': 'Showroom, service and parts.', 'url': '/contact/', 'tint': 'amber'}]}],
        'sliders': [{'name': 'Current offers', 'data': {
            'kind': 'slider',
            'layout': {'width': 'full', 'height': 'fixed', 'height_px': 680, 'height_px_m': 740},
            'motion': {'effect': 'fade', 'speed': 800, 'autoplay': True, 'delay': 7000, 'pause_hover': False, 'loop': True},
            'nav': {'arrows': 'square', 'arrows_pos': 'corner', 'dots': 'none', 'progress': False, 'pause': True, 'keyboard': True, 'drag': True},
            'style': {'tone': 'light', 'accent': '#f7b733', 'overlay': 0, 'overlay_color': '#23282b', 'position': 'center-right', 'align': 'center', 'panel': 'dial', 'panel_color': '#c2540a', 'panel_size': 490},
            'slides': [
                {'id': 'rs7', 'image': img(RS7, 2400), 'alt': 'Audi RS 7 on a mountain road', 'eyebrow': 'New 2026', 'heading': 'Audi RS\u00a07 Performance', 'figure': '$2,283', 'figure_note': 'a month', 'text': 'for 60 months, 10% down', 'button': 'View this car', 'url': url('Audi RS 7 Performance', 2026), 'anim': 'fade-up'},
                {'id': 'seven', 'image': img(SEVEN, 2400), 'alt': 'BMW 7 Series beside the water', 'eyebrow': 'Special offer', 'heading': 'BMW 760i xDrive', 'figure': '$2,157', 'figure_note': 'a month', 'text': 'for 60 months, 10% down', 'button': 'View this car', 'url': url('BMW 760i xDrive', 2026), 'anim': 'fade-up'},
                {'id': 'exped', 'image': img(EXPED, 2400), 'alt': 'Ford Expedition in the desert', 'eyebrow': 'Special offer', 'heading': 'Ford Expedition XLT', 'figure': '$1,065', 'figure_note': 'a month', 'text': 'for 60 months, 10% down', 'button': 'View this car', 'url': url('Ford Expedition XLT', 2025), 'anim': 'fade-up'}]}}],
        'forms': [
            {'name': 'Book a test drive', 'submit_label': 'Request a test drive', 'success_message': 'Thank you for your request. We will contact you shortly to confirm the appointment.', 'fields': [field('text', 'Car', True)] + who + [field('date', 'Preferred date', True), field('select', 'Preferred time', False, ['Morning', 'Afternoon', 'Evening']), field('textarea', 'Message')]},
            {'name': 'Value my car', 'submit_label': 'Request a valuation', 'success_message': 'Thank you. You will receive your valuation within one business day.', 'fields': [field('text', 'Make and model', True), field('number', 'Year', True), field('number', 'Mileage', True), field('select', 'Condition', True, ['Excellent', 'Good', 'Fair', 'Needs repair'])] + who},
            {'name': 'Apply for financing', 'submit_label': 'Send request', 'success_message': 'Thank you. Our finance team will contact you within one business day.', 'fields': who + [field('text', 'Which car are you interested in?'), field('number', 'Down payment'), field('select', 'Length of the loan', False, ['24 months', '36 months', '48 months', '60 months', '72 months', '84 months'])]},
            {'name': 'Book a service', 'submit_label': 'Request an appointment', 'success_message': 'Thank you. We will contact you shortly to confirm your appointment.', 'fields': [field('text', 'Your car', True), field('select', 'Service', True, ['Oil change', 'Tire service', 'Brake service', 'Annual inspection', 'Air conditioning', 'Diagnostics', 'Other'])] + who + [field('date', 'Preferred date', True)]},
            {'name': 'Send a message', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We will reply within one business day.', 'fields': [field('text', 'Your name', True), field('email', 'Email', True), field('phone', 'Phone number'), field('textarea', 'Your message', True)]}],
        'reviews': [{'author': a, 'role': r, 'rating': n, 'body': b, 'source': 'google', 'featured': i < 3} for i, (a, r, n, b) in enumerate(REVIEWS)],
    }
    e.write()
    path = os.path.join(tdc.ROOT, 'dashlight', 'demo', 'dashlight-demo.json')
    data = json.load(open(path))
    for p in data['db'][0]['data']['posts']:
        if p['id'] in fields:
            p['fields'] = fields[p['id']]
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
