#!/usr/bin/env python3
"""Build content/themes/bellhop/demo/ (the pages as Markdown and the site).

    python3 tools/demos/bellhop-demo.py

Bellhop's sample is the help center of a made-up booking system for small
hotels: a helpdesk with eight topics, documentation in four parts, six tutorials and
product updates, plus a contact page with a form.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
demo = os.path.join(tdc.ROOT, 'bellhop', 'demo')
D = {}
q = lambda s: json.dumps(s, ensure_ascii=False)
A, G = '/helpdesk/', '/docs/'


def topic(space, n, slug, title, text, pages):
    D[f'{space}/{n}0-{slug}/_index.md'] = f'---\ntitle: {q(title)}\ndescription: {q(text)}\n---\n'
    for i, (s, t, summary, ago, body) in enumerate(pages):
        D[f'{space}/{n}0-{slug}/{i + 1}0-{s}.md'] = f'---\ntitle: {q(t)}\nsummary: {q(summary)}\ndays_ago: {ago}\n---\n\n{body.strip()}\n'


topic('helpdesk', 1, 'getting-started', 'Getting started', 'Set up your house and take the first booking.', [
    ('set-up-your-house', 'Set up your house', 'Rooms, prices and photos in about twenty minutes.', 8, f'''
Your house is ready when three things are in place: rooms, prices and a way to pay.

1. Open **Settings → Rooms** and add each room type, such as Double or Family. Enter how many you have of each.
2. Open **Prices** and enter a price for each room type. You can add seasons later.
3. Open **Settings → Payments** and connect your bank account.
4. Press **Go live**. Your booking page is now online.

> [!TIP]
> Add at least five photos for each room. Rooms with photos are booked about twice as often.

The guide [Your first week]({G}your-first-week/) shows what to do next.'''),
    ('import-bookings', 'Import bookings from another system', 'Bring your existing bookings with a file.', 21, '''
Export your bookings from the old system as a CSV file. Then open **Bookings → Import** and choose the file.

| Column | Needed | Example |
| --- | --- | --- |
| Arrival | Yes | 2027-03-14 |
| Departure | Yes | 2027-03-17 |
| Room | Yes | Double |
| Name | Yes | Ana Ruiz |
| Email | No | ana@example.com |

You see a preview before anything is saved. Bookings that would overlap are marked in red.'''),
    ('free-trial', 'What happens after the free trial?', 'You choose a plan, or your account pauses.', 34, '''
The trial lasts 30 days and includes every feature. We remind you five days before it ends.

If you do not choose a plan, your booking page goes offline. Your data stays in your account for another 90 days.'''),
    ('supported-devices', 'Which devices can I use?', 'Any modern browser, plus apps for iPhone and Android.', 40, '''
The system runs in current versions of Chrome, Safari, Firefox and Edge. There are also apps for iPhone (iOS 16 or later) and Android (10 or later).

The apps show the calendar without a connection. Changes are sent when you are online again.''')])
topic('helpdesk', 2, 'bookings', 'Bookings', 'Create, move, extend and cancel.', [
    ('create-a-booking', 'Create a booking by hand', 'For guests who call or stand at the desk.', 6, '''
1. Open the **Calendar** and drag across the nights in the row of the room.
2. Enter the name of the guest. If they have stayed before, choose them from the list.
3. Choose **Pay now**, **Pay on arrival** or **Send a link**.
4. Press **Save**.

The guest receives a confirmation if you entered an email address.'''),
    ('change-dates', 'Change the dates of a booking', 'Drag it, or open it and choose new dates.', 5, '''
Drag the booking to its new place in the calendar, or pull its right edge to make it longer. You can also open the booking and choose **Change dates**.

The price is calculated again. If you want to keep the old one, turn on **Keep the price** before you save.

> [!NOTE]
> Bookings from other sites, such as Booking.com, have to be changed there. The change appears here within a few minutes.'''),
    ('cancel-a-booking', 'Cancel a booking', 'And return the money, if you want to.', 11, f'''
Open the booking and choose **Cancel**. You see what the guest has paid and how much your rules allow you to keep.

- **Refund by the rules** returns the amount that your cancellation rules define.
- **Refund everything** returns the full amount.
- **No refund** keeps the money.

The room is free again at once. See [When does a refund arrive?]({A}refund-time/)'''),
    ('double-booking', 'Two bookings for the same room', 'How it happens and what to do first.', 9, f'''
A double booking happens when two sites sell the last room within the same few minutes.

1. Look at **Bookings → Conflicts**. Both bookings are listed there.
2. Move one of them to another room of the same or a better type.
3. If the house is full, call the guest who booked last.

To avoid it, hold back one room. The guide [Avoid double bookings]({G}avoid-double-bookings/) explains how.'''),
    ('block-a-room', 'Block a room', 'For repairs, for friends or for yourself.', 28, '''
Drag across the nights in the calendar and choose **Block** instead of a name. Blocked nights are closed on every site at once.''')])
topic('helpdesk', 3, 'guests', 'Guests', 'Messages, check-in and house rules.', [
    ('online-check-in', 'Turn on online check-in', 'Guests fill in their details before they arrive.', 13, '''
Open **Settings → Check-in** and turn on **Online check-in**. Guests receive a link two days before their stay. They enter their name, address and the number of their passport.

You see a green mark next to every guest who has finished.

> [!IMPORTANT]
> Some countries ask you to report guests to the authorities. Choose your country in the same place and the form asks for the right details.'''),
    ('automatic-messages', 'Send messages automatically', 'Before, during and after a stay.', 17, '''
Open **Messages → Automatic**. Three messages are ready to use: directions, a welcome and a thank-you.

Press a message to change its words and its time. Words in curly brackets, such as `{first_name}`, are replaced for each guest.'''),
    ('find-a-guest', 'Find a guest', 'Search by name, email, phone or booking number.', 31, '''
Press **/** anywhere and start to type. The search looks at names, email addresses, phone numbers and booking numbers. It also finds guests from earlier years.'''),
    ('delete-guest-data', 'Delete the data of a guest', 'When a guest asks you to.', 45, '''
Open the guest and choose **Delete personal data**. Name, contact details and messages are removed. The booking and the invoice stay without a name, because the law asks you to keep them.''')])
topic('helpdesk', 4, 'payments', 'Payments and invoices', 'Take money, return it and get it to your bank.', [
    ('when-do-i-get-paid', 'When does the money reach my bank?', 'Two business days after a guest pays.', 4, '''
Payments by card arrive two business days after the guest has paid. The first payment takes up to seven days, because your bank account is checked.

You can see each transfer under **Payments → Transfers**, with the bookings that belong to it.'''),
    ('refund-time', 'When does a refund arrive?', 'Usually within five to ten days.', 10, '''
We send a refund on the same day. The bank of the guest then needs five to ten days to show it.

If a guest cannot find the money after ten days, open the payment and copy the **reference number**. The bank can find the refund with it.'''),
    ('change-an-invoice', 'Change an invoice', 'Add a company name or correct the address.', 19, '''
Open the booking and choose **Invoice → Edit**. You can change the address, the tax number and the text at the bottom.

An invoice that was already sent cannot be changed. Choose **Correct** instead: it cancels the old one and creates a new one with its own number.'''),
    ('payment-failed', 'The payment of a guest failed', 'Send a new link, or ask for another card.', 15, '''
Banks refuse a payment without telling us the exact reason. These steps solve most cases:

1. Open the booking and press **Send a new link**.
2. Ask the guest to approve the payment in the app of their bank.
3. If it fails again, ask for another card.

The room stays reserved for 24 hours.'''),
    ('city-tax', 'Add a city tax', 'Per person and night, or as a share of the price.', 38, '''
Open **Settings → Taxes** and choose **Add a tax**. Enter the amount and whether it is counted per person, per night or as a percentage. Set an age for children who do not pay.

The tax has its own line on every invoice and its own report at the end of the month.''')])
topic('helpdesk', 5, 'booking-sites', 'Booking sites', 'Connect Booking.com, Airbnb and others.', [
    ('connect-booking-com', 'Connect Booking.com', 'Rooms and prices in both places at once.', 7, '''
1. Open **Sites → Add** and choose Booking.com.
2. Sign in to Booking.com and open **Account → Connectivity provider**.
3. Search for our name and press **Request connection**.
4. Come back and match each of your rooms.

The first exchange takes up to an hour. After that, changes arrive within two minutes.'''),
    ('connect-airbnb', 'Connect Airbnb', 'Sign in once and match your listings.', 12, '''
Open **Sites → Add**, choose Airbnb and sign in. All of your listings appear. Match each one with a room, or press **Create** to add it as a new room.

Messages from Airbnb guests appear in your inbox, too.'''),
    ('prices-do-not-match', 'The price on a booking site is different', 'Look for a discount or a currency.', 16, '''
In most cases one of these is the reason:

- A discount is active on the other site, such as a deal for mobile phones.
- The guest sees another currency, and the site has rounded the price.
- Taxes are included on one site and added on the other.

If none of them applies, open **Sites**, choose the site and press **Send all prices again**.'''),
    ('stop-a-site', 'Stop selling on a site', 'For a few days or for good.', 33, '''
Open **Sites**, choose the site and turn off **Sell here**. All rooms are closed there within two minutes. Bookings that were already made stay valid.''')])
topic('helpdesk', 6, 'team', 'Your team', 'Invite people and decide what they see.', [
    ('invite-someone', 'Invite someone to your team', 'By email, with a role.', 14, '''
Open **Settings → Team**, press **Invite** and enter an email address. Choose a role:

| Role | Can see | Can change |
| --- | --- | --- |
| Owner | Everything | Everything |
| Manager | Everything except the plan | Bookings, prices, team |
| Reception | Calendar, guests | Bookings |
| Housekeeping | Room list | Status of rooms |

The link in the invitation works for seven days.'''),
    ('housekeeping-list', 'Use the housekeeping list', 'Which rooms to clean, in the right order.', 25, '''
The list shows every room with a departure today. Rooms with an arrival on the same day are at the top.

Press a room when it is clean. Reception sees the change at once.'''),
    ('someone-left', 'Someone has left the team', 'Remove their access in one step.', 42, '''
Open **Settings → Team**, choose the person and press **Remove**. They are signed out on every device. Their notes and bookings stay.''')])
topic('helpdesk', 7, 'account', 'Your account', 'Plan, password and data.', [
    ('reset-password', 'Reset your password', 'With a link to your email address.', 3, '''
1. Open the sign-in page and choose **Forgot your password?**
2. Enter your email address.
3. Open the link that we send you. It works for one hour.

> [!TIP]
> Nothing in your inbox? Look in the spam folder, and check that you used the address you signed up with.'''),
    ('change-plan', 'Change your plan', 'Up at once, down at the end of the month.', 18, '''
Open **Settings → Plan**. A larger plan starts immediately, and you pay only for the days that are left. A smaller plan starts with the next month.'''),
    ('two-step-sign-in', 'Turn on two-step sign-in', 'A code from your phone protects your account.', 23, '''
Open **Your profile → Security** and press **Turn on**. Scan the picture with an app such as 1Password or Google Authenticator and enter the code.

Save the ten recovery codes in a safe place. You need one of them if you lose your phone.'''),
    ('close-account', 'Close your account', 'And take your data with you.', 50, '''
Open **Settings → Plan** and choose **Close account**. Before that, download your bookings, guests and invoices under **Settings → Export**.

We delete everything after 30 days. Until then you can come back.''')])
topic('helpdesk', 8, 'troubleshooting', 'Troubleshooting', 'When something does not work as it should.', [
    ('page-does-not-load', 'A page does not load', 'Four quick checks.', 20, '''
1. Reload the page.
2. Try a private window. If it works there, an extension of your browser is the reason.
3. Check the [updates](/updates/) for a notice about a disruption.
4. Send us a message with the address of the page and the time.'''),
    ('no-emails', 'Guests do not get my emails', 'Check the address, then the sender.', 22, '''
Open the booking and look at **Messages**. Next to each message you see whether it was delivered, opened or returned.

If many messages are returned, connect your own domain under **Settings → Email**. Messages from your own address arrive more reliably.'''),
    ('printer', 'The receipt is cut off', 'Choose the right paper size.', 47, '''
Open **Settings → Printing** and choose **80 mm** or **58 mm**. In the print window of your browser, turn off **Headers and footers** and set the margins to **None**.''')])

topic('docs', 1, 'first-steps', 'First steps', 'From an empty calendar to a running house.', [
    ('your-first-week', 'Your first week', 'What to do on each day, from the first room to the first guest.', 9, f'''
This plan has worked for hundreds of small houses. Each day takes less than an hour.

## Day 1: Rooms

Add your room types and count them. Do not worry about texts yet. A name, a number and one photo are enough.

## Day 2: Prices

Enter one price for each room type. Then open **Seasons** and mark your busiest weeks. A season changes the price by a percentage, so you do not have to enter every night.

| Season | Change |
| --- | --- |
| Summer holidays | +25% |
| November | −15% |
| New Year | +40%, at least three nights |

## Day 3: Payments

Connect your bank account. Decide how much guests pay when they book. Most houses ask for 30%.

## Day 4: Booking sites

Connect the sites you use. See [Connect Booking.com]({A}connect-booking-com/) and [Connect Airbnb]({A}connect-airbnb/).

> [!WARNING]
> Do not connect two sites on the same day. If something does not match, it is much easier to find with one site at a time.

## Day 5: Your team

Invite your colleagues and choose [a role]({A}invite-someone/) for each.

## Day 6 and 7: Practice

Make two bookings for yourself. Move one, cancel the other and look at the emails that a guest receives.'''),
    ('booking-page', 'Your booking page', 'Colors, texts and the button for your website.', 14, '''
Every house has its own booking page. You can use it alone or put a button on your website.

## Make it yours

Open **Booking page → Design**. Choose a color and a cover photo. The page is available in 14 languages. Texts that you write yourself, such as the house rules, can be translated with one press.

## Add the button to your website

Copy this line to the place where the button should appear:

```html
<script src="https://book.bellhop.example/button.js" data-house="sea-view"></script>
```

## What guests see first

Rooms are sorted by price, the lowest first. To show your best room first, open **Booking page → Order** and drag it to the top.''')])
topic('docs', 2, 'prices', 'Prices', 'Seasons, discounts and rules.', [
    ('seasons', 'Seasons and special days', 'Let prices follow the calendar.', 12, '''
A season is a period with its own price. Seasons can overlap: the one that is higher in the list wins.

## Create a season

1. Open **Prices → Seasons** and press **Add**.
2. Choose the dates. Tick **Every year** if they repeat.
3. Enter a price or a percentage.

## Rules for a season

| Rule | Use it for |
| --- | --- |
| Shortest stay | Long weekends and trade fairs |
| Arrival on certain days | Weekly stays in summer |
| Closed for arrivals | Days without staff at the desk |

## Special days

For a single night, press the price in the calendar and type a new one. It has priority over every season.'''),
    ('discounts', 'Discounts and codes', 'For regular guests, long stays and quiet weeks.', 26, '''
## Automatic discounts

- **Long stay**: from a number of nights that you choose.
- **Early booking**: some weeks before arrival.
- **Last minute**: in the last days before arrival.

Only the highest one counts. Discounts are not added together.

## Codes

Create a code under **Prices → Codes**. You can limit it to a room, to a period or to a number of uses. Guests enter it on your booking page.

> [!NOTE]
> Codes work on your own booking page only. Other sites have their own offers.''')])
topic('docs', 3, 'every-day', 'Every day', 'Arrivals, rooms and busy weekends.', [
    ('a-day-at-the-desk', 'A day at the desk', 'The screen Today, explained from top to bottom.', 11, '''
**Today** is the first screen in the morning. It has four parts.

## Arrivals

Guests who have finished the online check-in have a green mark. Press a name to see the room, the time of arrival and open payments.

## Departures

Open amounts are red. Press **Settle** to take a payment by card or to send a link.

## Rooms

The status changes when housekeeping marks a room as clean. A room that is needed today and is not ready by two o'clock is shown in orange.

## Notes

Notes are for your team only. They stay until someone marks them as done.'''),
    ('avoid-double-bookings', 'Avoid double bookings', 'Three settings that make them rare.', 16, '''
With several booking sites, the last room can be sold twice within a few minutes. These settings help.

## Hold back the last room

Open **Sites → Safety** and turn on **Hold back the last room**. The last room of each type is then sold on your own page only.

## Close on the day of arrival

Choose a time after which other sites can no longer book for today. Six in the evening is a good start.

## Let bookings move by themselves

If you have several rooms of the same type, turn on **Assign rooms automatically**. New bookings then find the best place, and small gaps are filled first.'''),
    ('groups', 'Groups and long stays', 'One booking for many rooms.', 36, '''
## Create a group

Open the calendar, hold **Shift** and choose the rooms. Save them with one name. A group has one invoice, or one for each room.

## Rooming list

Send the organizer a link. They enter who sleeps where, and you see it in the calendar.

## Long stays

For stays of more than 28 nights, choose **Monthly invoice**. Guests then pay at the beginning of every month.''')])
topic('docs', 4, 'reports', 'Reports', 'What your house earned, and why.', [
    ('read-your-numbers', 'Read your numbers', 'Occupancy, average price and what they say together.', 24, '''
| Number | What it means |
| --- | --- |
| Occupancy | The share of nights that were sold |
| Average price | Income from rooms, divided by the nights that were sold |
| Income per room | Income divided by all nights, sold or not |

## Look at them together

If occupancy rises and the average price falls, your prices may be too low. If both rise, keep going.

**Income per room** joins the two. It is the best number to compare one month with the same month last year.

## Send a report

Open **Reports**, choose a report and press **Send every month**. Your accountant receives it on the first day of the month.'''),
    ('export-for-accounting', 'Export for your accountant', 'Invoices, payments and taxes in one file.', 30, '''
1. Open **Reports → Accounting**.
2. Choose the month.
3. Choose a format: CSV, Excel, DATEV or Xero.
4. Press **Download**.

The file contains every invoice, every payment and the taxes for each rate. Corrections of older invoices are marked.''')])


def up(slug, title, summary, ago, labels, body):
    D[f'updates/{slug}.md'] = f'---\ntitle: {q(title)}\nsummary: {q(summary)}\ndays_ago: {ago}\nlabels: {labels}\n---\n\n{body.strip()}\n'


up('groups-one-invoice', 'One invoice for a whole group', 'Groups can now pay together or room by room.', 4, 'new', f'''
Open a group and choose **Invoice for everyone**. The organizer pays once, and each guest still finds their name on the list.

You can change your mind until the invoice is sent. The guide [Groups and long stays]({G}groups/) shows how.''')
up('faster-calendar', 'The calendar opens twice as fast', 'Also with a hundred rooms.', 13, 'improved', '''
The calendar loads only the days that you see. Scrolling through a whole year is smooth, on phones too.

- Today is marked with a line.
- Weekends have a soft background.
- Press **T** to jump back to today.''')
up('airbnb-messages', 'Answer Airbnb guests from your inbox', 'All conversations in one place.', 27, 'new', f'''
Messages from Airbnb now appear in **Messages**, next to emails and texts. Your automatic messages work there as well.

If you connected Airbnb earlier, open **Sites** and press **Allow messages** once.''')
up('invoice-rounding', 'Invoices round every tax line the same way', 'A cent was missing now and then.', 41, 'fixed', '''
Invoices with two tax rates could differ by one cent from the payment. New invoices are correct. Invoices that were already sent do not change.''')
up('housekeeping-app', 'Housekeeping in the app', 'The room list works without a connection.', 56, 'new, improved', '''
The list is now part of the apps for iPhone and Android. It works in the cellar, too: changes are sent as soon as the phone is online.''')
up('two-step', 'Two-step sign-in for the whole team', 'Owners can ask everyone to turn it on.', 69, 'new', '''
Open **Settings → Team → Security** and choose **Required for everyone**. People who have not turned it on are asked to do so when they sign in next time.''')

for name, text in D.items():
    path = os.path.join(demo, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w').write(text)
kept = {os.path.join(demo, n) for n in D}
extra = [os.path.join(r, f) for r, _, fs in os.walk(demo) for f in fs if f.endswith('.md') and os.path.join(r, f) not in kept]
if extra:
    print('no longer written, remove by hand:', *extra, sep='\n  ')

e = tdc.Export('bellhop')
team = e.user('Bellhop support', 'We answer every message.')
# Tutorials are regular posts with the tag "Tutorials". The pictures are drawn by
# bellhop-pictures.mjs and lie in the theme.
e.tag('Tutorials', 'Follow along, one step at a time.')
LESSONS = [
    ('Plan a full weekend in the calendar', 'calendar', 'Place a group, two families and a late arrival without leaving a gap.', [
        ('p', 'A wedding wants three rooms from Sunday to Thursday, and the weekend before is almost full. In this tutorial you find room for everyone and move one booking on the way.'),
        ('h2', 'What you need'), ('ul', ['A house with at least four rooms in the calendar', 'About ten minutes', 'Two or three practice bookings, which you can cancel afterwards']),
        ('h2', 'Step 1: Look at two weeks'), ('p', 'Open the Calendar and choose Two weeks at the top. Weekends have a soft background. Look for rooms with a gap of one night, because they are the hardest to sell.'),
        ('h2', 'Step 2: Create the group'), ('p', 'Hold Shift and choose Sunday to Thursday in three rooms. Release the key and enter one name for all of them. The three bookings now have the same color.'),
        ('h2', 'Step 3: Close the gap'), ('p', 'Drag the booking next to the gap into another room of the same type. The guest does not receive a message, because the dates and the price stay the same.'),
        ('h2', 'Step 4: Note the late arrival'), ('p', 'Open the booking and enter the time of arrival. After eight in the evening, the guest receives the code for the door by itself.'),
        ('h2', 'Check the result'), ('p', 'Every room of the group shows the same name, and no room has a gap of a single night. To undo a step, press Ctrl Z in the calendar.')]),
    ('Set prices for the summer season', 'prices', 'Create a season, raise the weekend and ask for three nights.', [
        ('p', 'At the end of this tutorial, two weeks in July cost a quarter more, weekends a little more than that, and guests stay at least three nights.'),
        ('h2', 'What you need'), ('ul', ['A price for each room type', 'The dates of the school holidays in your area']),
        ('h2', 'Step 1: Create the season'), ('p', 'Open Prices, then Seasons, and press Add. Name it Summer season and choose 11 July to 24 July. Turn on Every year if the dates repeat.'),
        ('h2', 'Step 2: Raise the price'), ('p', 'Choose Percentage and enter 25. The preview on the left shows the new price of every night at once.'),
        ('h2', 'Step 3: Add the weekend'), ('p', 'Turn on Weekend price and add 20 for Saturday and Sunday. It is added after the percentage.'),
        ('h2', 'Step 4: Set the shortest stay'), ('p', 'Enter 3 under Shortest stay. Guests who choose fewer nights see the next dates that are possible.'),
        ('h2', 'Check the result'), ('p', 'Open your booking page in a private window and choose two nights in July. The page should offer three.')]),
    ('Set up online check-in', 'check-in', 'Guests fill in their details at home and pick up only the key.', [
        ('p', 'With online check-in, arrivals take a minute instead of ten. You choose the questions, add your house rules and test the form with a booking of your own.'),
        ('h2', 'What you need'), ('ul', ['Your house rules as a short text', 'An email address for the test']),
        ('h2', 'Step 1: Turn it on'), ('p', 'Open Settings, then Check-in, and turn on Online check-in. Choose your country, so that the form asks for the details the law requires.'),
        ('h2', 'Step 2: Choose the questions'), ('p', 'Name and address are always there. Add the time of arrival and one question of your own, such as food allergies. Leave out everything you do not use.'),
        ('h2', 'Step 3: Add the house rules'), ('p', 'Paste your text under House rules. Guests confirm it with a tick, and the confirmation is saved with the booking.'),
        ('h2', 'Step 4: Test the form'), ('p', 'Create a booking for tomorrow with your own email address and open the link on your phone.'),
        ('h2', 'Check the result'), ('p', 'The booking has a green mark, and your answers are listed in it. You can now cancel the test.')]),
    ('Write your first automatic message', 'messages', 'Send directions two days before every arrival.', [
        ('p', 'Most guests ask the same three things before they arrive: how to get there, where to park and when they can check in. One message answers all of them.'),
        ('h2', 'What you need'), ('ul', ['The directions to your house', 'The time from which rooms are ready']),
        ('h2', 'Step 1: Choose a template'), ('p', 'Open Messages, then Automatic, and choose Directions. It is already set to two days before arrival.'),
        ('h2', 'Step 2: Write the text'), ('p', 'Keep it short. Blue words, such as the first name, are filled in for each guest. Press Insert to add another one.'),
        ('h2', 'Step 3: Add the translation'), ('p', 'Press Translate and choose the languages of your guests. Read the result once before you save it. Names of streets should stay as they are.'),
        ('h2', 'Step 4: Send a test'), ('p', 'Press Send a test. The message arrives with the details of your next booking.'),
        ('h2', 'Check the result'), ('p', 'Open any booking for next week. Under Messages you see Directions with the day on which it will be sent.')]),
    ('Prepare the rooms with the housekeeping list', 'rooms', 'Clean in the right order and let reception know when a room is ready.', [
        ('p', 'The housekeeping list sorts the rooms of the day by the next arrival. This tutorial shows it from both sides: the phone in the corridor and the screen at the desk.'),
        ('h2', 'What you need'), ('ul', ['The app on a phone', 'A colleague with the role Housekeeping']),
        ('h2', 'Step 1: Open the list'), ('p', 'Sign in to the app with the role Housekeeping. The list opens by itself. Rooms with an arrival today are at the top.'),
        ('h2', 'Step 2: Start a room'), ('p', 'Press a room once. It now says In progress, and nobody else starts there.'),
        ('h2', 'Step 3: Report a problem'), ('p', 'Press the camera, take a picture and write a few words. Reception sees it in the notes of the room.'),
        ('h2', 'Step 4: Finish the room'), ('p', 'Press the room again. At the desk, its status changes to Ready at the same moment.'),
        ('h2', 'Check the result'), ('p', 'When the last room is ready, the list shows the time you needed. You can compare it with last week under Reports.')]),
    ('Read your first monthly report', 'report', 'Three numbers that show whether your prices are right.', [
        ('p', 'You do not need a spreadsheet to understand a month. This tutorial takes one report and explains what to look at first.'),
        ('h2', 'What you need'), ('ul', ['One full month of bookings', 'The same month of last year, if you have it']),
        ('h2', 'Step 1: Open the report'), ('p', 'Open Reports, then Occupancy, and choose the last month. The dark column is the month you have chosen.'),
        ('h2', 'Step 2: Read the three numbers'), ('p', 'Occupancy shows how full you were, and the average price what a night brought in. Income per room joins the two.'),
        ('h2', 'Step 3: Compare two months'), ('p', 'Press Compare and choose the same month of last year. A higher occupancy with a lower income per room means that your prices were too low.'),
        ('h2', 'Step 4: Send it every month'), ('p', 'Press Send every month and enter the address of your accountant.'),
        ('h2', 'Check the result'), ('p', 'Write down one decision, such as a higher price for Fridays. Look at the report again in four weeks.')]),
]
for i, (title, pic, ex, blocks) in enumerate(LESSONS):
    e.post(title, blocks, tags=['Tutorials'], authors=[team], excerpt=ex, image=f'/assets/images/tutorial-{pic}.webp', days_ago=2 + i * 6)
e.post('Contact us', [('p', 'Tell us what you wanted to do and what happened instead. If it is about a booking, please add its number.')], authors=[team], kind='page', slug='contact', excerpt='We usually reply within two hours.', days_ago=20)
e.post('About this sample', [('p', 'This sample shows the Bellhop theme with the help center of a made-up booking system for small hotels.'), ('ul', ['The helpdesk answers one question at a time.', 'The documentation explains larger tasks from start to finish.', 'Tutorials are regular posts with the tag Tutorials.', 'Updates say what is new.']), ('p', 'Write your own pages under Apps, Docs & Updates, and tutorials under Posts.')], authors=[team], kind='page', slug='about', excerpt='A sample for the Bellhop theme.', days_ago=20)
for k, v in (('title', 'Bellhop'), ('description', 'The booking system for small hotels and guesthouses.')):
    e.setting(k, v)
e.menu('navigation', [('Helpdesk', '/helpdesk/'), ('Documentation', '/docs/'), ('Tutorials', '/tag/tutorials/'), ('Updates', '/updates/')])
e.menu('secondary_navigation', [('Contact', '/contact/'), ('About', '/about/')])
FORM = [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'What is it about?', False, ['A booking', 'Payments and invoices', 'Booking sites', 'My account', 'Something else']), ('textarea', 'How can we help?', True, []))]
e.vuuut = {
    'theme': 'bellhop', 'title': 'Help center', 'description': 'The help center of a booking system: 32 answers in eight topics, documentation in four parts, six tutorials, product updates and a contact form.',
    'tools': [], 'theme_settings': {'contact_email': 'help@bellhop.example', 'contact_phone': '+1 503 555 0148', 'contact_hours': 'Every day from 8 a.m. to 8 p.m.', 'topic_icons': 'bookings:calendar, guests:bell, booking-sites:globe, team:people, account:user, prices:card, every-day:bell, first-steps:rocket, reports:chart'},
    'docs': [
        {'folder': 'helpdesk', 'kind': 'help', 'path': 'helpdesk', 'name': 'Helpdesk', 'intro': 'Short answers to single questions.', 'search_hint': 'Search for an answer'},
        {'folder': 'docs', 'kind': 'guide', 'path': 'docs', 'name': 'Documentation', 'intro': 'Larger tasks, explained from start to finish.', 'search_hint': 'Search the documentation'},
        {'folder': 'updates', 'kind': 'updates', 'path': 'updates', 'name': 'Product updates', 'intro': 'New features, improvements and corrections.', 'search_hint': 'Search the updates'}],
    'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We usually reply within two hours.', 'fields': FORM}],
}
e.write()
print(len([n for n in D if n.startswith('helpdesk') and '_index' not in n]), 'answers,', len([n for n in D if n.startswith('docs') and '_index' not in n]), 'guides,', len([n for n in D if n.startswith('updates')]), 'updates')
