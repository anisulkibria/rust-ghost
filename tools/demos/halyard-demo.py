#!/usr/bin/env python3
"""Build content/themes/halyard/demo/halyard-demo.json.

    python3 tools/demos/halyard-demo.py

A SaaS product site for the Halyard theme: four platform pages (#feature),
customer stories (tag customers), a changelog (tag changelog), journal
articles, eight testimonials (#testimonial), questions (#faq), pricing and
contact pages, two paid tiers with benefits, and the menus. Photographs
are Unsplash (checked to resolve on 2026-12-18); replace them with your own.
Load with `vuuut import-content FILE [--with-settings]`.
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)


def img(pid, w=2000):
    return f'https://images.unsplash.com/photo-{pid}?w={w}&q=80&auto=format&fit=crop'


def face(pid):
    return f'https://images.unsplash.com/photo-{pid}?w=300&h=300&q=80&auto=format&fit=crop&crop=faces'


TEAM_LAPTOPS = '1522071820081-009f0129c71c'
TEAM_MEETING = '1552664730-d307ca884978'
OFFICE_MEETING = '1556761175-5973dc0f32e7'
BUSINESS_PEOPLE = '1600880292203-757bb62b4baf'
PEOPLE_LAPTOPS = '1551434678-e076c223a692'
OFFICE = '1497366216548-37526070297c'
DESK = '1497215728101-856f4ea42174'
WOMAN_LAPTOP = '1531482615713-2afd69097998'
COWORKING = '1504384308090-c894fdcc538d'
ANALYTICS = '1460925895917-afdab827c52f'
DASHBOARD = '1551288049-bebda4e38f71'
WHITEBOARD = '1553877522-43269d4ea984'
MEETING = '1517245386807-bb43f82c33c4'
PRESENTATION = '1542744173-8e7e53415bb0'
TEAM_TABLE = '1519389950473-47ba0277781c'
WOMAN_TECH = '1573164713988-8665fc963095'
LAPTOP_HANDS = '1486312338219-ce68d2c6f44d'
LAPTOP_CODE = '1488590528505-98d2b5aba04b'
CODE = '1555066931-4365d14bab8c'
LAB = '1581091226825-a6a2a5aee158'
WAREHOUSE = '1586528116311-ad8dd3c8310d'
FREIGHT = '1566576912321-d58ddd7a6088'
CLINIC = '1576091160399-112ba8d25d1d'

HERO_OFFICE = '1590650153855-d9e808231d41'

FACES = ['1494790108377-be9c29b29330', '1507003211169-0a1dd7228f2d', '1438761681033-6461ffad8d80',
         '1500648767791-00dcc994a43e', '1534528741775-53994a69daeb', '1472099645785-5658abf4ff4e',
         '1544005313-94ddf0286df2', '1506794778202-cad84cf45f1d', '1531123897727-8f129e1688ce',
         '1519085360753-af0119f7cbe7']


def benefits(e, tier_name, names):
    tier = [t for t in e.products if t['name'] == tier_name][0]
    for i, n in enumerate(names):
        bid = tdc.oid(e.theme, 'benefit', n)
        if not any(b['id'] == bid for b in e.benefits):
            e.benefits.append({"id": bid, "name": n, "slug": tdc.slugify(n), "created_at": tdc.NOW, "updated_at": tdc.NOW})
        e.products_benefits.append({"id": tdc.oid(e.theme, 'pb', tier_name, n), "product_id": tier['id'], "benefit_id": bid, "sort_order": i})


def main():
    e = tdc.Export('halyard')
    e.benefits, e.products_benefits = [], []

    maya = e.user('Maya Chen', 'Head of product. Writes about calm software and the work it saves.', 'London', face(FACES[0]))
    dev = e.user('Dev Patel', 'Engineering lead. Keeps the lights on and the latency low.', 'Bengaluru', face(FACES[1]))
    ana = e.user('Ana Ruiz', 'Customer success. Has onboarded more than 400 teams.', 'Lisbon', face(FACES[2]))

    # ---- platform pages (#feature), oldest first so the tour keeps this order
    features = [
        ('Connect every source', 'Stripe, your CRM, your database and your help desk, merged into one record per customer and kept in sync every two minutes.', DASHBOARD,
         [('p', 'Most teams run on six tools that each know a slice of the customer. Halyard reads all of them and keeps one clean record per account, so the numbers in Monday’s meeting are the same numbers everyone else sees.'),
          ('h2', 'Two-way sync, not another export'), ('p', 'Changes flow both ways. Fix a company name in Halyard and it is fixed in your CRM. Close a ticket in your help desk and the account health updates within minutes.'),
          ('ul', ['140 native connectors', 'Postgres, MySQL, BigQuery and Snowflake', 'Field-level mapping with history', 'Duplicate detection you can review'])]),
        ('Automate the routine', 'Draw a workflow once: triggers, conditions, AI steps and people. Halyard runs it every time and logs every run.', LAPTOP_CODE,
         [('p', 'Workflows are drawn, not coded. Start from one of 200 templates or a blank canvas, then add the steps your team already does by hand.'),
          ('h2', 'A person stays in the loop'), ('p', 'Any step that touches a customer can wait for approval. Drafts collect in one inbox, and you approve, edit or skip them in a click.'),
          ('ul', ['Versioned workflows with one-click rollback', 'Replay any past run', 'Rate limits and quiet hours', 'Branching on any field'])]),
        ('Decide together', 'Every account, alert and draft has a thread. Your team and your automations work in the same place, with the context attached.', TEAM_TABLE,
         [('p', 'Decisions used to happen in chat and get lost there. In Halyard the conversation sits next to the account it is about, with the numbers and history beside it.'),
          ('h2', 'Mentions that carry context'), ('p', 'Mention a teammate and they get the account, the trigger and the draft, not just a link. Autopilot can be mentioned too: ask it to summarise, draft or look something up.')]),
        ('Measure what changed', 'Goals, cohorts and revenue reports that update themselves, and the hours each workflow saved, counted for you.', ANALYTICS,
         [('p', 'Reports are built from the same records your workflows use, so there is nothing to reconcile. Set a goal, pick the accounts it covers, and watch progress daily.'),
          ('h2', 'See what the automation is worth'), ('p', 'Every run records the time it would have taken by hand. The Hours saved report adds them up by team and by workflow, so you know what to build next.')]),
    ]
    for i, (title, ex, pic, blocks) in enumerate(features):
        e.post(title, blocks, tags=['#feature'], authors=[maya], excerpt=ex, image=img(pic), kind='page', days_ago=90 - i)

    # ---- testimonials (#testimonial): title = person, excerpt = quote, photo = portrait
    quotes = [
        ('Priya Nair, VP Operations at Larkspur Freight', 'We replaced four tools and a spreadsheet nobody trusted. Our Monday meeting went from arguing about numbers to deciding what to do about them.'),
        ('Tom Becker, Head of RevOps at Pinecrest', 'The approval step sold it. Our reps get the drafts, the context and the reason, and nothing goes out without a person saying yes.'),
        ('Elena Sousa, Customer Success Lead at Halcyon Health', 'Health scores used to be a guess. Now an account that slips gets a plan, an owner and a draft check-in before lunch.'),
        ('Marcus Reyes, Founder of Fieldnote', 'We set it up in an afternoon. A week later it had already saved more hours than our last hire.'),
        ('Hannah Okafor, COO at Mosaic Health', 'Security review took one call. SOC 2 report, SSO, audit log, data in the EU. Our CISO was almost disappointed.'),
        ('Jonah Weiss, Growth at Parcel', 'The workflow canvas is the first automation tool my whole team actually uses, not just the one person who built it.'),
        ('Sofia Lindqvist, Finance Director at Kestrel', 'Revenue reports now match the bank. That sentence alone is worth the subscription.'),
        ('Daniel Kim, CTO at Orbitra', 'The API is a joy. Everything we can click, we can script, and the webhooks arrive in order.'),
    ]
    for i, (who, q) in enumerate(quotes):
        e.post(who, [('p', q)], tags=['#testimonial'], excerpt=q, image=face(FACES[(i + 3) % len(FACES)]), kind='page', days_ago=80 - i)

    # ---- questions (#faq)
    faqs = [
        ('How long does setup take?', 'Most teams connect their first sources and run a workflow on the same day. Bigger rollouts with SSO and custom fields take about a week, and we help with every step on the Scale plan.'),
        ('Do you charge per seat?', 'No. Every plan includes unlimited users. You pay for the plan and the runs your workflows use, so inviting the whole company costs nothing extra.'),
        ('Is my data used to train AI models?', 'Never. AI steps run on your records only while they run, every suggestion cites its sources, and nothing is kept for training, by us or by our model providers.'),
        ('Where is my data stored?', 'In the region you choose when you create the workspace: the US, the EU or the UK. Backups stay in the same region.'),
        ('Can I cancel at any time?', 'Yes. Plans run month to month or year to year, you can export everything as CSV or through the API, and we delete your data within 30 days of closing the workspace.'),
        ('Do you offer discounts for non-profits and startups?', 'Yes: 50% off Team for registered non-profits, and a year of Team for free for startups in partner programmes. Write to us with the details.'),
    ]
    for i, (q, a) in enumerate(faqs):
        e.post(q, [('p', a)], tags=['#faq'], excerpt=a, kind='page', days_ago=70 - i)

    # ---- customer stories
    stories = [
        ('How Larkspur Freight cut month-end close from nine days to two', 'Logistics',
         'Forty dispatchers, three systems and a finance team that used to rebuild the numbers every month.', WAREHOUSE),
        ('Halcyon Health saves 31 accounts a quarter with one workflow', 'Healthcare',
         'A renewal-rescue workflow spots slipping accounts early and drafts the check-in for the owner.', CLINIC),
        ('Pinecrest’s sales team got back a day a week', 'Financial services',
         'Routing, enrichment and follow-ups moved to Autopilot, and the reps kept the conversations.', BUSINESS_PEOPLE),
    ]
    for i, (title, industry, ex, pic) in enumerate(stories):
        e.post(title, [
            ('p', ex),
            ('h2', 'The problem'), ('p', 'Every report started with an export. Three people spent the first week of each month reconciling numbers between tools, and by the time they matched, the month was half over.'),
            ('h2', 'What they built'), ('p', 'The team connected their billing, CRM and operations database in an afternoon, then drew two workflows: one to flag mismatched invoices, one to draft the follow-up for the account owner.'),
            ('quote', 'We stopped arguing about whose number was right. There is only one number now.'),
            ('h2', 'The result'), ('ul', ['Close time down by 78%', 'Two finance analysts moved to forecasting', 'Every draft still approved by a person'])],
            tags=['customers', industry], authors=[ana], excerpt=ex, image=img(pic), days_ago=12 + i * 9)

    # ---- changelog
    log = [
        ('Autopilot runs overnight', 'Schedule workflows for quiet hours and wake up to a tidy approval inbox.'),
        ('Replay any past run', 'Rerun a workflow exactly as it ran, against today’s data or the original.'),
        ('Goals on every report', 'Set a target on any chart and see the gap update daily.'),
        ('EU data residency for all plans', 'Free and Team workspaces can now choose the EU region too.'),
        ('Faster search, everywhere', 'The command bar now searches accounts, runs and threads in under 50 ms.'),
    ]
    for i, (title, ex) in enumerate(log):
        e.post(title, [('p', ex), ('h3', 'What changed'), ('ul', ['Available on every plan today', 'No setup needed: it is on for new workspaces', 'Existing workspaces can switch it on in Settings']), ('p', 'Questions or ideas? Reply to the product update email; it reaches the team that built it.')],
               tags=['changelog'], authors=[dev], excerpt=ex, image=img([DASHBOARD, LAPTOP_HANDS, ANALYTICS, OFFICE, CODE][i]) if i < 2 else None, days_ago=1 + i * 6)

    # ---- journal
    journal = [
        ('The case against busywork dashboards', 'Product', 'A dashboard nobody acts on is a screensaver. Here is how we decide what goes on ours.', DESK, maya, True),
        ('What 400 onboardings taught us about change', 'Operations', 'The tools are rarely the hard part. Habits are. Five patterns from the teams that stuck with it.', TEAM_MEETING, ana, False),
        ('How we keep p95 latency under 40 ms', 'Engineering', 'Regional read replicas, ruthless caching and a budget for every query.', LAPTOP_CODE, dev, False),
        ('Writing workflows your team will trust', 'Product', 'Approvals, clear names and a log anyone can read. Trust is a design problem.', WHITEBOARD, maya, False),
        ('A calmer way to run Monday meetings', 'Operations', 'One number per goal, one owner per number, and fifteen minutes on the clock.', MEETING, ana, False),
        ('Our security review checklist, published', 'Engineering', 'Everything your CISO will ask, answered in one page.', WOMAN_TECH, dev, False),
    ]
    for i, (title, topic, ex, pic, author, feat) in enumerate(journal):
        e.post(title, [
            ('p', ex),
            ('h2', 'Start with the decision'), ('p', 'Before adding a chart, write down the decision it should change. If nobody can name one, the chart does not ship. That rule removed half of our first dashboard.'),
            ('h2', 'Make the next step obvious'), ('p', 'Every number on the page links to the accounts behind it and to the workflow that can act on them. Looking and doing are one click apart.'),
            ('h3', 'A small example'), ('p', 'When churn risk rises, the card shows which accounts moved, why, and a button to start the renewal-rescue workflow for all of them.'),
            ('quote', 'Good software makes the right thing the easy thing.'),
            ('h2', 'Keep it calm'), ('p', 'Fewer alerts, better ones. We batch notifications, respect quiet hours and never send a customer anything without a person’s approval.')],
            tags=['Journal', topic], authors=[author], excerpt=ex, image=img(pic), featured=feat, days_ago=3 + i * 7)

    # ---- pages
    e.page('Pricing', [('h2', 'Compare plans'),
                       ('ul', ['Free: 1 workspace, 3 workflows, 1,000 runs a month', 'Team: unlimited workflows, 25,000 runs, approvals, SSO', 'Scale: 250,000 runs, audit log, SCIM, data residency, a named success manager']),
                       ('p', 'Need more runs or a custom agreement? Talk to us and we will put together a plan that fits.')],
           'pricing', 'Unlimited users on every plan.', [maya])
    e.page('Contact', [('p', 'Tell us what you are trying to fix and we will show you how Halyard handles it, with your own data if you like. Demos take 30 minutes.'),
                       ('h2', 'Sales'), ('p', 'sales@example.com'), ('h2', 'Support'), ('p', 'support@example.com, answered by a person, usually within the hour.')],
           'contact', 'Book a demo or ask us anything.', [ana])
    e.page('About', [('p', 'Halyard is a small, independent team building software that does the routine work and leaves the judgement to people.'),
                     ('h2', 'How we work'), ('ul', ['Calm over clever', 'Show the work', 'People approve, software prepares'])],
           'about', 'The team behind the product.', [maya])

    # ---- tiers
    e.tier('Team', 4900, 49000, 'For growing teams that want their week back.')
    e.tier('Scale', 14900, 149000, 'For companies running operations on Halyard.')
    benefits(e, 'Team', ['Unlimited workflows', '25,000 runs a month', 'Approvals and shared inbox', 'SSO with Google and Microsoft', 'Email support within the hour'])
    benefits(e, 'Scale', ['Everything in Team', '250,000 runs a month', 'Audit log and SCIM', 'EU, US or UK data residency', 'A named success manager'])

    # ---- settings + menus
    e.setting('title', 'Halyard')
    e.setting('description', 'Run the whole business on one calm system: your data, your workflows and your team in one place.')
    e.menu('navigation', [('Product', '/#tour'), ('Workflows', '/#workflows'), ('Customers', '/tag/customers/'),
                          ('Pricing', '/pricing/'), ('Changelog', '/tag/changelog/'), ('Journal', '/tag/journal/')])
    e.menu('secondary_navigation', [('Platform', '/#tour'), ('Workflows', '/#workflows'), ('Security', '/#platform'),
                                    ('Pricing', '/pricing/'), ('Customers', '/tag/customers/'), ('Changelog', '/tag/changelog/'),
                                    ('Journal', '/tag/journal/'), ('About', '/about/'), ('Contact', '/contact/')])

    # write, with the benefits tables added to the export
    import json
    e.write()
    path = os.path.join(tdc.ROOT, 'halyard', 'demo', 'halyard-demo.json')
    data = json.load(open(path))
    data['db'][0]['data']['benefits'] = e.benefits
    data['db'][0]['data']['products_benefits'] = e.products_benefits
    # Tools → Demo content reads this header: the card's words and the
    # theme settings it fills where they are empty (here the hero photo).
    data['vuuut'] = {
        'title': 'Halyard SaaS demo',
        'description': 'A software product: platform tour, customer stories, changelog, testimonials, questions and two paid plans.',
        'theme_settings': {'hero_style': 'Photo split', 'hero_image': img(HERO_OFFICE, 1800)},
    }
    with open(path, 'w') as f:
        json.dump(data, f, ensure_ascii=False, indent=1)


if __name__ == '__main__':
    main()
