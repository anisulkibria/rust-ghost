#!/usr/bin/env python3
"""Build content/themes/tandem/demo/ (the pages as Markdown and the site).

    python3 tools/demos/tandem-demo.py

Tandem's sample is the help center of a made-up shift planner for cafés and
shops: a helpdesk with eight topics, documentation in four parts, six tutorials
(posts with the tag "Tutorials") and product updates, plus a contact page.
"""
import importlib.util, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)
demo = os.path.join(tdc.ROOT, 'tandem', 'demo')
D = {}
q = lambda s: json.dumps(s, ensure_ascii=False)
A, G = '/helpdesk/', '/docs/'


def topic(space, n, slug, title, text, pages):
    D[f'{space}/{n}0-{slug}/_index.md'] = f'---\ntitle: {q(title)}\ndescription: {q(text)}\n---\n'
    for i, (s, t, summary, ago, body) in enumerate(pages):
        D[f'{space}/{n}0-{slug}/{i + 1}0-{s}.md'] = f'---\ntitle: {q(t)}\nsummary: {q(summary)}\ndays_ago: {ago}\n---\n\n{body.strip()}\n'


topic('helpdesk', 1, 'getting-started', 'Getting started', 'Create your account and plan the first week.', [
    ('create-your-account', 'Create your account', 'You need an email address and the name of your business.', 7, f'''
1. Open the sign-up page and enter your email address.
2. Press the link in the message that we send you.
3. Enter the name of your business and choose your time zone.
4. Add your first location.

You can now add your team. The guide [Your first schedule]({G}your-first-schedule/) shows the next steps.'''),
    ('import-your-team', 'Import your team from a file', 'Add everyone at once with a spreadsheet.', 19, '''
Save your spreadsheet as a CSV file, open **Team → Import** and choose the file. These columns are read:

| Column | Needed | Example |
| --- | --- | --- |
| Name | Yes | Mina Park |
| Email or phone | Yes | mina@example.com |
| Role | No | Barista |
| Hours per week | No | 24 |

You see a preview before anyone receives an invitation.'''),
    ('supported-phones', 'Which phones can my team use?', 'iPhone from iOS 16, Android from version 10.', 33, '''
The app runs on iPhones with iOS 16 or later and on Android phones with version 10 or later. People without a smartphone can open their shifts in any browser.

The app shows the last schedule without a connection.'''),
    ('trial', 'How long is the free trial?', '30 days, with every feature.', 40, '''
The trial lasts 30 days and includes everything. You do not have to enter a card.

If you do not choose a plan, your schedules can still be read for 90 days, but no longer changed.''')])
topic('helpdesk', 2, 'schedule', 'Schedule', 'Create, copy and publish shifts.', [
    ('create-a-shift', 'Create a shift', 'Drag across the hours, then choose a person.', 5, '''
1. Open the **Schedule** and drag across the hours in the row of a person.
2. Choose the role, such as Bar or Till.
3. Add a break, if there is one.
4. Press **Save**.

The shift has a dashed border until you publish the week.'''),
    ('copy-last-week', 'Copy the schedule of last week', 'Start from what already works.', 8, '''
Open the new week and press **Copy → Last week**. Shifts of people who are on leave stay open, and you see them at the top.

> [!TIP]
> Save a good week as a template. You find it under **Copy → Templates**.'''),
    ('publish', 'Publish a schedule', 'Everyone receives their own shifts.', 6, '''
Press **Publish** at the top right. Each person receives a notification with their shifts, and only theirs.

If you change something later, press **Publish changes**. Only people whose shifts have changed are told.'''),
    ('overlap', 'Why is a shift marked in red?', 'It overlaps, breaks a rule or falls on a day off.', 12, f'''
Point at the shift to see the reason. The most common ones are:

- The person already works somewhere else at that time.
- There are fewer than eleven hours since the last shift.
- The person is on leave.

You can publish a week with red shifts, except for overlaps. The rules are explained in [Working time rules]({G}working-time-rules/).'''),
    ('open-shifts', 'Offer an open shift', 'Let the team decide who takes it.', 15, '''
Create a shift without a person and turn on **Offer to the team**. Everyone with the right role sees it in the app and can ask for it. You confirm one person, and the others are told.''')])
topic('helpdesk', 3, 'time-clock', 'Time clock', 'Clock in, take breaks and correct times.', [
    ('clock-in', 'Clock in and out', 'With the app or the tablet at the counter.', 4, '''
Open the app and press **Clock in**. On the tablet at the counter, enter your four-digit code.

You can clock in ten minutes before your shift. Managers can change this under **Settings → Time clock**.'''),
    ('forgot-to-clock-out', 'Someone forgot to clock out', 'Correct the time on the timesheet.', 3, '''
1. Open **Timesheets** and choose the day.
2. Press the red time and enter the right one.
3. Add a short note, such as "Forgot to clock out".

The person sees the correction in the app and can answer it.'''),
    ('location-check', 'The app says I am too far away', 'Allow the location, or use the tablet.', 14, '''
Your workplace has turned on the location check. The app looks at your position once, at the moment you clock in.

- Allow the location for the app in the settings of your phone.
- Step outside for a moment. Thick walls can disturb the signal.
- Use the tablet at the counter, which does not need a location.'''),
    ('breaks', 'Record a break', 'Start and end it, or let it be deducted.', 26, '''
Press **Start break** and later **End break**. If your workplace deducts breaks automatically, these buttons are not shown, and 30 minutes are taken off after six hours.''')])
topic('helpdesk', 4, 'leave', 'Leave and absence', 'Holidays, sick days and swaps.', [
    ('request-leave', 'Ask for time off', 'Choose the days and send the request.', 9, '''
Open **Leave** in the app and press **New request**. Choose the days and the kind of leave. You see how many days you have left before you send it.

Your manager receives the request at once. You get an answer in the app and by email.'''),
    ('swap-a-shift', 'Swap a shift with a colleague', 'Both agree, then a manager confirms.', 10, '''
1. Open your shift and press **Swap**.
2. Choose a colleague and one of their shifts, or ask everyone.
3. When your colleague agrees, your manager receives the request.

The schedule changes when the manager has confirmed it. Until then, both of you keep your own shifts.'''),
    ('sick-day', 'Report a sick day', 'In the app, before your shift starts.', 18, '''
Open **Leave** and choose **Sick today**. Your manager is told, and your shift is offered to the team if your workplace allows it. You can add a certificate as a photo later.'''),
    ('days-left', 'The number of days left is wrong', 'Check the start date and the days from last year.', 29, '''
Open the person under **Team** and look at **Leave**. In most cases, the start date is missing or the days from last year have not been added. Press **Correct** to change the number, and add a note.''')])
topic('helpdesk', 5, 'pay', 'Hours and pay', 'Approve hours and send them to payroll.', [
    ('approve-hours', 'Approve hours', 'Once a week, in a few minutes.', 11, '''
Open **Timesheets**. Days without a difference to the schedule are already marked in green. Look at the orange ones, correct them if needed and press **Approve week**.

Approved hours can no longer be changed by the team.'''),
    ('export-payroll', 'Send hours to payroll', 'As a file, or with a connection.', 13, f'''
Open **Pay → Export**, choose the month and press **Download**. If you use Gusto, Xero or DATEV, connect it once and press **Send** instead.

The guide [Prepare the end of the month]({G}end-of-the-month/) goes through every step.'''),
    ('overtime', 'How is overtime counted?', 'Per day or per week, as your contract says.', 24, '''
Open the person under **Team** and choose a contract. Overtime starts after the hours of the day or the week, depending on the contract. It has its own column on the timesheet.'''),
    ('night-rate', 'Add a rate for nights and Sundays', 'It is added to the normal hours by itself.', 35, '''
Open **Pay → Extra rates** and press **Add**. Choose the hours, the days and a percentage. The rate applies from the next shift and can also be added to past weeks that are not approved yet.''')])
topic('helpdesk', 6, 'team', 'Your team', 'Invite people and decide what they see.', [
    ('invite', 'Invite someone', 'By email or with a text message.', 16, '''
Open **Team**, press **Invite** and enter an email address or a phone number. Choose a role:

| Role | Can see | Can change |
| --- | --- | --- |
| Owner | Everything | Everything |
| Manager | Their locations | Schedule, times, leave |
| Employee | Own shifts, team schedule | Own requests |

The invitation works for seven days.'''),
    ('left-the-team', 'Someone has left the team', 'End the contract and keep the records.', 27, '''
Open the person and choose **End contract**. Enter the last day. After that day they can no longer sign in, and their open shifts are free. Hours and documents stay in the archive.'''),
    ('two-locations', 'One person works in two locations', 'Add both, and the hours are counted together.', 36, '''
Open the person and add the second place under **Locations**. Both managers see when the person is already working. Hours are added up on one timesheet.''')])
topic('helpdesk', 7, 'account', 'Your account', 'Password, plan and notifications.', [
    ('reset-password', 'Reset your password', 'With a link to your email address.', 2, '''
1. Open the sign-in page and choose **Forgot your password?**
2. Enter your email address or your phone number.
3. Open the link that we send you. It works for one hour.

> [!TIP]
> Signed up with your phone number? You receive a code instead of a link.'''),
    ('notifications', 'Get fewer notifications', 'Choose what reaches you, and when.', 21, '''
Open your profile and choose **Notifications**. You can turn off each kind on its own and set quiet hours. New shifts always arrive, because your plans depend on them.'''),
    ('change-plan', 'Change your plan', 'Larger at once, smaller from the next month.', 30, '''
Open **Settings → Plan**. A larger plan starts immediately, and you pay only for the days that are left. A smaller plan starts with the next month.''')])
topic('helpdesk', 8, 'troubleshooting', 'Troubleshooting', 'When something does not work as it should.', [
    ('schedule-not-visible', 'I cannot see my shifts', 'The week may not be published yet.', 17, '''
1. Pull the list down to load it again.
2. Look at the top of the week. **Draft** means that it is not published yet.
3. Check that you are signed in with the address your manager has invited.

If you still see nothing, ask your manager to send the invitation again.'''),
    ('no-notifications', 'Notifications do not arrive', 'Check the phone first, then the app.', 22, '''
Allow notifications for the app in the settings of your phone and turn off battery saving for it. Then open **Notifications** in your profile and press **Send a test**.'''),
    ('tablet-offline', 'The tablet at the counter is offline', 'You can still clock in.', 31, '''
The tablet saves every time and sends it when the connection is back. An orange cloud at the top shows that times are waiting. Do not sign out until it is gone.''')])

topic('docs', 1, 'first-steps', 'First steps', 'From an empty calendar to a published week.', [
    ('your-first-schedule', 'Your first schedule', 'Set up one location and publish a week in half an hour.', 9, f'''
At the end of this page you have a location, a small team and a week that everyone can see.

## Add a location

Open **Settings → Locations** and enter the name, the address and the opening hours. The schedule shows only these hours, plus one hour before and after.

## Add roles

A role is what someone does during a shift, such as Bar, Till or Kitchen. Give each one a color. Most cafés need three or four.

## Add your team

Enter each person with a name and an email address or a phone number. Choose the roles they can do. You can invite them now or when the first schedule is ready.

> [!NOTE]
> Nobody sees the schedule before you publish it. You can try things without disturbing anyone.

## Plan the week

Drag across the hours to create a shift. Press **D** to copy it to the next day. The line at the bottom shows how many people work at each hour.

## Publish

Look at the red marks, then press **Publish**. Read [Why is a shift marked in red?]({A}overlap/) if you are not sure about one.'''),
    ('locations-and-roles', 'Locations and roles', 'Build the frame that every schedule uses.', 18, '''
## When to add a location

Add a location for every address. Do not use locations for areas of the same shop, such as the terrace. Roles are better for that.

## Name your roles

Name a role after the task and not after the person. "Morning bar" still fits when somebody new takes over.

| Good | Less good |
| --- | --- |
| Bar | Mina's shift |
| Kitchen, cold | Kitchen 2 |
| Opening | Early |

## Set how many people you need

Open a location and choose **Needs**. Enter how many people you want for each role and hour. The schedule then shows where someone is missing.''')])
topic('docs', 2, 'planning', 'Planning', 'Templates, rules and availability.', [
    ('templates', 'Work with templates', 'Save a good week and use it again.', 14, '''
A template contains shifts without a date. It can include people, or only roles.

## Create a template

1. Open a week that worked well.
2. Press **Copy → Save as template**.
3. Give it a name, such as "Summer, terrace open".

## Use it

Open an empty week and choose the template. People who are on leave are left out, and their shifts are open.

## Change it

A template does not change when you change a week. Open **Schedule → Templates** to edit it.'''),
    ('working-time-rules', 'Working time rules', 'Let the schedule check breaks, rest and hours.', 20, '''
Rules are checked while you plan. A red mark shows a shift that breaks one.

## Rules you can turn on

| Rule | Usual value |
| --- | --- |
| Rest between two shifts | 11 hours |
| Longest shift | 10 hours |
| Days in a row | 6 |
| Break after | 6 hours |

## Exceptions

Open a person to set other values, for example for people under 18. These have priority over the rules of the location.

> [!WARNING]
> The values above are examples. Ask your advisor which rules apply where you work.'''),
    ('availability', 'Ask for availability', 'Know who can work before you start.', 28, '''
## Weekly availability

Everyone can enter the hours in which they are able to work. In the schedule, other hours have a grey background.

## Ask for one month

Press **Ask the team** and choose a month and a date for the answer. People receive a reminder two days before.

## What you see

Point at a day to see who is free. The list shows the people with the fewest hours at the top.''')])
topic('docs', 3, 'hours', 'Hours and pay', 'From the time clock to payroll.', [
    ('time-clock-setup', 'Set up the time clock', 'On phones, on a tablet, or both.', 16, '''
## On a tablet

Install the app on a tablet, sign in as a manager and choose **Use as time clock**. The tablet then shows only the clock. To leave this view, you need your password.

## On phones

Turn on **Clock in with the app** for a location. With the location check, it works only within 100 meters.

## Rounding

Times can be rounded to 5, 10 or 15 minutes. The exact time is always kept and can be seen on the timesheet.'''),
    ('end-of-the-month', 'Prepare the end of the month', 'A checklist for the last working day.', 25, f'''
Plan about twenty minutes for ten people.

1. Open **Timesheets** and filter by **Not approved**.
2. Correct missing times. See [Someone forgot to clock out]({A}forgot-to-clock-out/).
3. Check overtime and extra rates.
4. Approve the last week.
5. Open **Pay → Export** and send the hours.

After the export, the month is closed. If you have to correct something later, add it to the next month.''')])
topic('docs', 4, 'managing', 'Managing', 'Costs, reports and permissions.', [
    ('labor-cost', 'Watch your labor cost', 'See what a week costs before you publish it.', 23, '''
Enter an hourly rate for each person. The schedule then shows the cost of every day at the bottom.

## Compare with sales

Enter the sales you expect, or connect your till. The share next to the cost shows how both fit together. Many cafés aim for 25 to 35 percent.

## Who can see it

Only owners see hourly rates. Managers see the total of a day, if you allow it.'''),
    ('permissions', 'Permissions in detail', 'What each role may do, and how to change it.', 32, '''
| Task | Owner | Manager | Employee |
| --- | --- | --- | --- |
| Publish the schedule | Yes | Yes | No |
| Approve hours | Yes | Yes | No |
| See hourly rates | Yes | Optional | No |
| Change the plan | Yes | No | No |

Open **Settings → Permissions** to change what managers may do. The change applies at once and to all locations.''')])


def up(slug, title, summary, ago, labels, body):
    D[f'updates/{slug}.md'] = f'---\ntitle: {q(title)}\nsummary: {q(summary)}\ndays_ago: {ago}\nlabels: {labels}\n---\n\n{body.strip()}\n'


up('open-shifts', 'Offer open shifts to the whole team', 'Everyone with the right role can ask for them.', 3, 'new', f'''
Create a shift without a person and offer it to the team. People ask for it in the app, and you confirm one of them.

The answer [Offer an open shift]({A}open-shifts/) shows how it works.''')
up('faster-copy', 'Copying a week takes one second', 'Also with more than a hundred shifts.', 12, 'improved', '''
Large weeks used to take up to ten seconds. The schedule now copies them in one step.

- People on leave are left out.
- Open shifts are listed at the top.
- You can undo the copy with one press.''')
up('extra-rates', 'Different rates for nights and Sundays', 'They are added to the timesheet by themselves.', 24, 'new', '''
Open **Pay → Extra rates** to add a percentage for certain hours or days. The export has a separate column for each rate.''')
up('break-rounding', 'Breaks are rounded like working time', 'Some timesheets were off by five minutes.', 37, 'fixed', '''
If you round times to 15 minutes, breaks are now rounded in the same way. Weeks that are already approved do not change.''')
up('tablet-photos', 'Clock in on the tablet with a photo', 'An optional check for shared codes.', 52, 'new', '''
Turn on **Photo at the clock** for a location. The picture is shown next to the time and deleted after 30 days.''')
up('calendar-subscription', 'Shifts in your own calendar', 'For Apple, Google and Outlook.', 66, 'new, improved', '''
Open your profile and choose **Calendar**. Your shifts appear in the calendar of your phone and change with the schedule.''')

for name, text in D.items():
    path = os.path.join(demo, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w').write(text)
kept = {os.path.join(demo, n) for n in D}
extra = [os.path.join(r, f) for r, _, fs in os.walk(demo) for f in fs if f.endswith('.md') and os.path.join(r, f) not in kept]
if extra:
    print('no longer written, remove by hand:', *extra, sep='\n  ')

e = tdc.Export('tandem')
team = e.user('Tandem support', 'We answer every message.')
e.tag('Tutorials', 'Learn by doing, one step at a time.')
N, S_, C = 'What you need', 'Step', 'Check the result'
LESSONS = [
    ('Plan a week in fifteen minutes', 'schedule', 'Start from last week, fill the gaps and publish.', [
        ('p', 'A new week rarely starts from zero. In this tutorial you copy the last one, replace two people who are on leave and publish the result.'),
        ('h2', N), ('ul', ['A published week', 'At least four people in your team']),
        ('h2', 'Step 1: Copy last week'), ('p', 'Open the new week and press Copy, then Last week. Shifts of people on leave are now open. You find them in the first row.'),
        ('h2', 'Step 2: Fill the open shifts'), ('p', 'Press an open shift. The list shows who has the right role and is free, with the fewest hours at the top. Choose a person.'),
        ('h2', 'Step 3: Check the busy hours'), ('p', 'Look at the line at the bottom. It turns orange where fewer people work than you need. Pull the edge of a shift to make it longer.'),
        ('h2', 'Step 4: Publish'), ('p', 'Press Publish. Everyone receives their own shifts.'),
        ('h2', C), ('p', 'The dashed borders are gone, and the week says Published at the top.')]),
    ('Set up a tablet as a time clock', 'clock', 'Give your team one place to clock in, right at the counter.', [
        ('p', 'An old tablet is all you need. After this tutorial, everyone can clock in with a four-digit code.'),
        ('h2', N), ('ul', ['A tablet with a connection to the internet', 'Your password as a manager', 'A stand or a hook near the door']),
        ('h2', 'Step 1: Install the app'), ('p', 'Install the app on the tablet and sign in with your own account.'),
        ('h2', 'Step 2: Turn on the clock'), ('p', 'Open Settings, then Time clock, and choose Use as time clock. Select the location. The tablet now shows only the clock.'),
        ('h2', 'Step 3: Hand out the codes'), ('p', 'Everyone finds their code in the app, under Profile. People without the app receive it from you.'),
        ('h2', 'Step 4: Try it'), ('p', 'Enter your own code and press Clock in. Wait a minute, then clock out.'),
        ('h2', C), ('p', 'Your test is on the timesheet of today. Delete it there.')]),
    ('Ask the team when they can work', 'availability', 'Collect the free hours for next month before you plan.', [
        ('p', 'Planning is easier if you know who can work. This tutorial collects the answers of the whole team in two days.'),
        ('h2', N), ('ul', ['A team that uses the app', 'Two days until you want to plan']),
        ('h2', 'Step 1: Ask'), ('p', 'Open Schedule, then Availability, and press Ask the team. Choose the month and a date for the answer.'),
        ('h2', 'Step 2: Answer as an employee'), ('p', 'Open the request on your phone. Press a day to mark it as free, and hold it to enter hours.'),
        ('h2', 'Step 3: Remind the rest'), ('p', 'The list shows who has not answered. Press Remind to write to all of them.'),
        ('h2', C), ('p', 'Open the first week of the month. Hours in which someone cannot work have a grey background.')]),
    ('Approve the hours of a week', 'timesheet', 'Find what does not match and correct it.', [
        ('p', 'Most days match the schedule. You only look at the ones that do not, and that takes a few minutes.'),
        ('h2', N), ('ul', ['A week in which your team used the time clock']),
        ('h2', 'Step 1: Open the week'), ('p', 'Open Timesheets and choose last week. Green days match the schedule. Orange days do not.'),
        ('h2', 'Step 2: Look at the orange days'), ('p', 'Press a day to see both times next to each other. Choose the planned time or the real one, or enter your own.'),
        ('h2', 'Step 3: Add a note'), ('p', 'Write why you have changed a time. The person sees the note in the app.'),
        ('h2', 'Step 4: Approve'), ('p', 'Press Approve week. The hours are now ready for payroll.'),
        ('h2', C), ('p', 'All days are green, and the week has a lock.')]),
    ('Handle a swap between two people', 'swap', 'From the request to the changed schedule.', [
        ('p', 'Two people want to swap a shift. Follow the request through three phones: the one who asks, the one who agrees and yours.'),
        ('h2', N), ('ul', ['Two people with the same role', 'A published week']),
        ('h2', 'Step 1: Ask for a swap'), ('p', 'Open your shift, press Swap and choose a colleague. Pick one of their shifts.'),
        ('h2', 'Step 2: Agree'), ('p', 'The colleague receives a notification and sees both shifts. Press Agree.'),
        ('h2', 'Step 3: Confirm as a manager'), ('p', 'Open Requests. If the swap breaks a rule, you see it here. Press Confirm.'),
        ('h2', C), ('p', 'Both names have changed places in the schedule, and both people have been told.')]),
    ('Keep an eye on your labor cost', 'cost', 'Compare what a week costs with what it brings in.', [
        ('p', 'You enter two numbers and see at once whether a week is too expensive. You can still change it before you publish.'),
        ('h2', N), ('ul', ['The role Owner', 'The hourly rate of each person']),
        ('h2', 'Step 1: Enter the rates'), ('p', 'Open Team and add an hourly rate for each person. Only owners can see it.'),
        ('h2', 'Step 2: Enter your sales'), ('p', 'Open the week and press the line at the bottom. Enter the sales you expect for each day.'),
        ('h2', 'Step 3: Find the expensive day'), ('p', 'Look for the highest share. It is often a quiet day with the same team as on a busy one.'),
        ('h2', 'Step 4: Change one shift'), ('p', 'Let one shift start later, and watch the share change.'),
        ('h2', C), ('p', 'The share of the whole week is now lower than before. Write it down and compare it with the next one.')]),
]
for i, (title, pic, ex, blocks) in enumerate(LESSONS):
    e.post(title, blocks, tags=['Tutorials'], authors=[team], excerpt=ex, image=f'/assets/images/tutorial-{pic}.webp', days_ago=2 + i * 6)
e.post('Contact us', [('p', 'Tell us what you wanted to do and what happened instead. A screenshot often helps.')], authors=[team], kind='page', slug='contact', excerpt='We usually reply within two hours.', days_ago=20)
e.post('About this sample', [('p', 'This sample shows the Tandem theme with the help center of a made-up shift planner for cafés and shops.'), ('ul', ['The helpdesk answers one question at a time.', 'The documentation explains larger tasks from start to finish.', 'Tutorials are regular posts with the tag Tutorials.', 'Updates say what is new.']), ('p', 'Write your own pages under Apps, Docs & Updates, and tutorials under Posts.')], authors=[team], kind='page', slug='about', excerpt='A sample for the Tandem theme.', days_ago=20)
for k, v in (('title', 'Tandem'), ('description', 'Shift planning for cafés, shops and other small teams.')):
    e.setting(k, v)
e.menu('navigation', [('Documentation', '/docs/'), ('Helpdesk', '/helpdesk/'), ('Tutorials', '/tag/tutorials/'), ('Updates', '/updates/')])
e.menu('secondary_navigation', [('Contact', '/contact/'), ('About', '/about/')])
FORM = [{'kind': k, 'label': l, 'required': r, 'options': o, 'placeholder': '', 'help': ''} for k, l, r, o in (('text', 'Your name', True, []), ('email', 'Email', True, []), ('select', 'What is it about?', False, ['The schedule', 'The time clock', 'Hours and pay', 'My account', 'Something else']), ('textarea', 'How can we help?', True, []))]
e.vuuut = {
    'theme': 'tandem', 'title': 'Help center', 'description': 'The help center of a shift planner: a helpdesk in eight topics, documentation in four parts, six tutorials, product updates and a contact form.',
    'tools': [], 'theme_settings': {'contact_email': 'help@tandem.example', 'contact_phone': '+1 503 555 0172', 'contact_hours': 'Monday to Saturday, 7 a.m. to 9 p.m.', 'topic_icons': 'getting-started:rocket, schedule:calendar, time-clock:clock, leave:home, pay:card, team:people, account:user, planning:calendar, hours:clock, managing:chart, first-steps:rocket'},
    'docs': [
        {'folder': 'docs', 'kind': 'guide', 'path': 'docs', 'name': 'Documentation', 'intro': 'Larger tasks, explained from start to finish.', 'search_hint': 'Search the documentation'},
        {'folder': 'helpdesk', 'kind': 'help', 'path': 'helpdesk', 'name': 'Helpdesk', 'intro': 'Short answers to single questions.', 'search_hint': 'Search for an answer'},
        {'folder': 'updates', 'kind': 'updates', 'path': 'updates', 'name': 'Product updates', 'intro': 'New features, improvements and corrections.', 'search_hint': 'Search the updates'}],
    'forms': [{'name': 'Contact', 'submit_label': 'Send message', 'success_message': 'Thank you for your message. We usually reply within two hours.', 'fields': FORM}],
}
e.write()
print(len([n for n in D if n.startswith('helpdesk') and '_index' not in n]), 'answers,', len([n for n in D if n.startswith('docs') and '_index' not in n]), 'guides,', len([n for n in D if n.startswith('updates')]), 'updates')
