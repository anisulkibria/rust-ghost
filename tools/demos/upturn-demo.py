#!/usr/bin/env python3
"""Build content/themes/upturn/demo/: the writing of Elena Marsh, a made-up SEO
and growth consultant. Case studies, services, experience and client words come
from the portfolio sample `growth-consultant`.

    python3 tools/demos/upturn-demo.py
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('tdc', os.path.join(HERE, 'theme-demo-content.py'))
tdc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tdc)

e = tdc.Export('upturn')
elena = e.user('Elena Marsh', 'Independent SEO and growth consultant.', 'Portland, Oregon')
e.tag('SEO', 'How search works, and how to use it for your business.')
e.tag('Growth', 'Finding customers, and keeping them.')
e.tag('Measurement', 'Numbers that help you decide.')

POSTS = [
    ('How to choose keywords that bring customers', ['SEO'], 'Search volume is the last thing to look at. Start with these three questions.', [
        ('p', 'Most keyword lists begin with the largest number. That is why so many websites rank for topics that never lead to a sale. I sort a list in a different order.'),
        ('h2', 'Would this person buy from you?'), ('p', 'Imagine the person behind the search. If they would not become a customer in the next year, move the keyword to the end of the list, no matter how many people search for it.'),
        ('h2', 'Can you give a better answer?'), ('p', 'Open the first five results and read them. If you have experience, data or examples that they lack, you have a good chance. If you would only repeat them, choose something else.'),
        ('h2', 'What does it cost you?'), ('p', 'Some pages take an hour, others take a month. Write down the effort next to each keyword. A small topic that you can cover well today is often worth more than a large one next year.'),
        ('h2', 'A simple score'), ('p', 'Give each keyword one to five points for each question and add them up. Look at search volume only when two keywords have the same score.')]),
    ('What to check before you move a website', ['SEO'], 'A list for the weeks before a relaunch, from the first plan to the first night.', [
        ('p', 'A new website often loses visitors because of small things that nobody checked. Most of them can be avoided with a list and enough time.'),
        ('h2', 'Eight weeks before'), ('ul', ['Export all addresses that receive visitors or links.', 'Decide for each one where it will lead.', 'Save your rankings and traffic, so that you can compare later.']),
        ('h2', 'Two weeks before'), ('ul', ['Test the redirects on a copy of the website.', 'Compare titles, headings and texts of your fifty best pages.', 'Check that search engines may visit the new pages.']),
        ('h2', 'On the day'), ('ul', ['Choose a day with little traffic, and never a Friday.', 'Send the new sitemap.', 'Watch error pages for the first two days.']),
        ('p', 'A small loss in the first two weeks is normal. If it lasts longer, look at the redirects first.')]),
    ('Three reports your team will read', ['Measurement'], 'Long dashboards are ignored. These three pages are enough for most companies.', [
        ('p', 'I have seen reports with sixty charts that nobody opened. A good report answers one question and fits on one page.'),
        ('h2', 'Are we growing?'), ('p', 'Show new customers per month and where they came from. Compare them with the same month of last year, not with the month before.'),
        ('h2', 'What worked?'), ('p', 'List the five pages that brought in the most customers. Add the date of the last update. You will soon see which pages deserve more time.'),
        ('h2', 'What do we do next?'), ('p', 'Name three tasks, each with a person and a date. Without this part, a report is only a history lesson.')]),
    ('Update old pages before you write new ones', ['SEO'], 'The fastest growth often comes from pages you already have.', [
        ('p', 'When a company asks me for new content, I look at the old content first. A page on position eight needs far less work to reach position three than a new page needs to appear at all.'),
        ('h2', 'Find the right pages'), ('p', 'Look for pages between position four and fifteen. Sort them by the number of times they were shown. The first twenty are your list.'),
        ('h2', 'Improve what is missing'), ('p', 'Compare each page with the results above it. Usually an example, a table or a clear answer in the first paragraph is missing. Add it and remove what is out of date.'),
        ('h2', 'Wait, then measure'), ('p', 'Give each change four weeks. Write down what you did, so that you can repeat what works.')]),
    ('When paid ads and SEO should work together', ['Growth'], 'They are often run by different teams. That is expensive.', [
        ('p', 'Ads show within days which words lead to a sale. Search needs months. Teams that share what they learn save both time and money.'),
        ('h2', 'Test with ads first'), ('p', 'Before you write a guide, buy a few hundred clicks for the same topic. If nobody signs up, a good ranking will not change that.'),
        ('h2', 'Stop paying twice'), ('p', 'If you rank first for a keyword, try a week without the ad. In many cases, most visitors arrive anyway. Use the money for topics where you do not rank yet.')]),
    ('How long does SEO take?', ['SEO', 'Growth'], 'An honest answer, with numbers from twenty projects.', [
        ('p', 'It is the first question in almost every call. The answer depends on your website, but the pattern is similar in most projects.'),
        ('h2', 'The first three months'), ('p', 'You repair, decide and prepare. Traffic hardly changes. This is the time when many companies give up.'),
        ('h2', 'Months four to nine'), ('p', 'New and improved pages begin to rank. In my last twenty projects, traffic grew by 40 percent on average in this phase.'),
        ('h2', 'After a year'), ('p', 'Pages support each other, and new ones rank faster. This is when search becomes cheaper than ads.')]),
]
for i, (title, tags, ex, blocks) in enumerate(POSTS):
    e.post(title, blocks, tags=tags, authors=[elena], excerpt=ex, days_ago=3 + i * 17)
e.post('Writing', [('p', 'All articles.')], authors=[elena], kind='page', slug='writing', excerpt='What I learn while working on real websites.', days_ago=20)
e.post('About this sample', [('p', 'This sample shows the Upturn theme with the portfolio of a made-up consultant. The clients and their numbers are made up, too.'), ('ul', ['Case studies, services, experience and client words are in Apps, Portfolio.', 'The articles are regular posts.'])], authors=[elena], kind='page', slug='about-this-sample', excerpt='A sample for the Upturn theme.', days_ago=20)
for k, v in (('title', 'Elena Marsh'), ('description', 'Independent SEO and growth consultant.')):
    e.setting(k, v)
e.menu('navigation', [('Case studies', '/portfolio/'), ('Services', '/portfolio/services/'), ('About', '/portfolio/about/'), ('Writing', '/writing/')])
e.menu('secondary_navigation', [('Résumé', '/portfolio/resume/'), ('Contact', '/portfolio/contact/')])
e.vuuut = {
    'theme': 'upturn', 'title': 'SEO and growth consultant',
    'description': 'The portfolio of an independent consultant: six case studies with growth charts, four services, client words, experience and six articles.',
    'tools': ['growth-consultant'], 'theme_settings': {'hero_portrait': '/assets/images/portrait.webp'},
}
e.write()
