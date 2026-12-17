/* Tools → Reviews on the site.
 *
 * The page is the same for every visitor (so it can be cached); this adds
 * what differs or moves:
 *  - a signed-in member writes as themselves: the name and email fields go;
 *  - the form posts in place and says how it went;
 *  - the carousel and the spotlight step through their reviews;
 *  - after a plain (no-script) post, ?review= / ?review_error= is shown.
 */
(function () {
  'use strict';
  var root = (document.querySelector('link[rel="stylesheet"][href*="/reviews/assets/"]') || {}).href || '';
  var base = root ? root.split('/reviews/assets/')[0] : '';

  var memberAsked = null;
  function member() {
    if (!memberAsked) {
      memberAsked = fetch(base + '/members/api/member/', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
        .then(function (r) { return r.ok && r.status !== 204 ? r.json() : null; })
        .catch(function () { return null; });
    }
    return memberAsked;
  }

  function say(form, text, bad) {
    var m = form.querySelector('.vrv-msg');
    if (!m) { return; }
    m.textContent = text;
    m.classList.toggle('is-error', !!bad);
    m.hidden = false;
  }

  function wireForm(form) {
    var t = form.querySelector('input[name="t"]');
    if (t) { t.value = String(Date.now()); }
    member().then(function (m) {
      if (!m || !m.email) { return; }
      var row = form.querySelector('.vrv-row');
      if (!row) { return; }
      row.querySelectorAll('input').forEach(function (i) { i.required = false; });
      row.hidden = true;
      var as = document.createElement('p');
      as.className = 'vrv-as';
      as.appendChild(document.createTextNode('Posting as '));
      var b = document.createElement('b');
      b.textContent = m.name || m.email;
      as.appendChild(b);
      row.parentNode.insertBefore(as, row);
    });
    form.addEventListener('submit', function (e) {
      if (!window.fetch || !window.FormData) { return; }
      e.preventDefault();
      var btn = form.querySelector('.vrv-send');
      if (btn) { btn.disabled = true; }
      fetch(form.action, {
        method: 'POST',
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
        body: new URLSearchParams(new FormData(form))
      })
        .then(function (r) { return r.json().catch(function () { return { ok: false, message: 'Something went wrong. Please try again.' }; }); })
        .then(function (d) {
          say(form, d.message || '', !d.ok);
          if (d.ok) {
            form.querySelectorAll('input:not([type=hidden]):not([type=radio]), textarea').forEach(function (i) { i.value = ''; });
            form.querySelectorAll('input[type=radio]').forEach(function (i) { i.checked = false; });
            form.querySelectorAll('fieldset, label').forEach(function (x) { x.hidden = true; });
            if (btn) { btn.hidden = true; }
          }
        })
        .catch(function () { say(form, 'Your review could not be sent. Check your connection and try again.', true); })
        .then(function () { if (btn) { btn.disabled = false; } });
    });
  }

  function wireCarousel(block) {
    var track = block.querySelector('.vrv-cards');
    var prev = block.querySelector('.vrv-prev');
    var next = block.querySelector('.vrv-next');
    if (!track || !prev || !next) { return; }
    if (block.classList.contains('vrv-quote')) {
      var cards = Array.prototype.slice.call(track.children);
      var at = 0;
      var show = function (i) {
        at = (i + cards.length) % cards.length;
        cards.forEach(function (c, n) { c.hidden = n !== at; });
      };
      prev.addEventListener('click', function () { show(at - 1); });
      next.addEventListener('click', function () { show(at + 1); });
      return;
    }
    var step = function (dir) {
      var card = track.firstElementChild;
      var w = card ? card.getBoundingClientRect().width + 20 : track.clientWidth * 0.8;
      track.scrollBy({ left: dir * w, behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
    };
    prev.addEventListener('click', function () { step(-1); });
    next.addEventListener('click', function () { step(1); });
  }

  function afterPlainPost() {
    var q = new URLSearchParams(location.search);
    var ok = q.get('review'), bad = q.get('review_error');
    if (!ok && !bad) { return; }
    var form = document.querySelector('[data-vrv-form]');
    if (!form) { return; }
    var d = form.closest('details');
    if (d) { d.open = true; }
    say(form, ok || bad, !!bad);
    form.scrollIntoView({ block: 'center' });
  }

  function init() {
    document.querySelectorAll('[data-vrv-form]').forEach(wireForm);
    document.querySelectorAll('.vrv-carousel, .vrv-quote').forEach(wireCarousel);
    afterPlainPost();
  }
  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', init); } else { init(); }
})();
