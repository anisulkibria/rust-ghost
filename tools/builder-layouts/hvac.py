"""HVAC content shared by Tempra and Breezeway."""
PHONE = '(602) 555-0177'
TEL = 'tel:(602) 555-0177'

REVIEWS = [
    ("Our mini-split in the casita is whisper quiet. They explained every option without any pressure.", 'Priya N.'),
    ("Comfort Club is worth every penny. Priority scheduling during the first heat wave, and they caught a failing capacitor before it quit.", 'Jennifer S.'),
    ("They talked us out of a whole new system and replaced a $180 part instead. That honesty earned them a customer for life.", 'Miguel & Ana R.'),
    ("The text with the technician's photo and live arrival time is such a nice touch. Professional from start to finish.", 'Darnell W.'),
    ("The install crew was spotless. Booties, drop cloths, and they even cleaned the old filter grille. Our upstairs is finally cool.", 'Tom B.'),
    ("AC died on a Saturday in July at 4pm. A technician was here by 6, had it running by 7, and the price was exactly what he quoted at the door.", 'Karen L.'),
]

FAQS = [
    ('How fast can you get here?', 'Call before 2pm and we can usually be there the same day, seven days a week. For emergencies we run technicians around the clock with no overtime charges.'),
    ('Do you charge overtime for nights or weekends?', 'Never. Your price is the same at 2pm on a Tuesday as it is at midnight on a holiday.'),
    ('How much does a new AC system cost?', "It depends on your home's size, ductwork and the efficiency you choose. We measure and give you three options with exact, upfront prices — plus any rebates you qualify for."),
    ('Repair or replace — how do I decide?', "A good rule: if the system is over 12 years old and the repair costs more than a third of a new one, replacement usually wins. We'll show you the numbers either way."),
    ("What's included in a tune-up?", 'Coil and drain cleaning, refrigerant and electrical checks, motor and capacitor testing, thermostat calibration and a written report — about 40 checks in all.'),
    ('Do you offer financing?', "Yes, including 0% options on qualifying systems. Applying takes two minutes and won't affect your credit score."),
]

PLANS = [
    ('Essential', '14', 'One system, the basics done right.', ['2 tune-ups a year', '10% off repairs', 'Priority scheduling'], ['No overtime charges', 'Filter delivery'], False),
    ('Plus', '24', 'For homes that rely on their AC.', ['2 tune-ups a year', '15% off repairs', 'Front-of-line scheduling', 'No overtime charges, ever'], ['Filter delivery'], True),
    ('Premier', '39', 'Total coverage for the whole house.', ['2 tune-ups, every system', '20% off repairs', 'Same-day guarantee', 'No overtime charges, ever', 'Filters delivered quarterly'], [], False),
]

STEPS = [('Tell us what\'s wrong', 'Takes under a minute'), ('Pick a 2-hour window', 'Evenings and Saturdays too'), ('Upfront price on arrival', 'Approve before any work starts')]

FILTER_JS = r"""
document.querySelectorAll('[data-tp-filter]').forEach(function(f){
  var wrap=f.closest('.vb-s'); if(!wrap) return;
  f.addEventListener('click',function(e){
    var b=e.target.closest('[data-f]'); if(!b) return;
    f.querySelectorAll('button').forEach(function(x){x.classList.toggle('on',x===b)});
    wrap.querySelectorAll('.vb-pc').forEach(function(c){
      var t=' '+(c.getAttribute('data-tags')||'')+' ';
      c.classList.toggle('is-hidden', b.dataset.f!=='all' && t.indexOf(' '+b.dataset.f+' ')<0);
    });
  });
});
"""
