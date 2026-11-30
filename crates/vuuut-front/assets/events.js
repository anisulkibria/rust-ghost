/* The public events pages: the running ticket total, a confirm before
 * cancelling a registration, and the "Subscribe" pop-over with links for
 * Google, Apple and Outlook. Every link and form works without it; the
 * server prices and counts everything again on submit. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }

  function money(cents, currency) {
    try { return new Intl.NumberFormat(undefined, {style: 'currency', currency: currency}).format(cents / 100); } catch (e) { return (cents / 100).toFixed(2) + ' ' + currency; }
  }

  ready(function () {
    // Ticket total.
    document.querySelectorAll('form[data-register]').forEach(function (form) {
      var total = form.querySelector('[data-total]');
      if (!total) { return; }
      var currency = total.getAttribute('data-currency') || 'USD';
      function update() {
        var cents = 0, count = 0;
        form.querySelectorAll('select[data-qty]').forEach(function (sel) {
          var n = parseInt(sel.value, 10) || 0;
          var price = parseInt(sel.closest('.ve-ticket').querySelector('[data-price]').getAttribute('data-price'), 10) || 0;
          cents += n * price; count += n;
        });
        total.hidden = count === 0;
        total.querySelector('b').textContent = cents > 0 ? money(cents, currency) : 'Free';
      }
      form.addEventListener('change', update);
      update();
      form.addEventListener('submit', function () {
        var b = form.querySelector('button[type=submit]');
        if (b) { b.disabled = true; b.textContent = 'One moment…'; }
      });
    });

    // Confirm before cancelling.
    document.querySelectorAll('form[data-confirm-cancel]').forEach(function (f) {
      f.addEventListener('submit', function (e) {
        if (!window.confirm('Cancel your registration? Your place will go to someone else.')) { e.preventDefault(); }
      });
    });

    // Subscribe pop-over.
    document.querySelectorAll('a[data-subscribe]').forEach(function (a) {
      a.addEventListener('click', function (e) {
        e.preventDefault();
        var open = document.querySelector('.ve-subscribe-pop');
        if (open) { open.remove(); return; }
        var feed = new URL(a.getAttribute('href'), window.location.href).href;
        var webcal = feed.replace(/^https?:/, 'webcal:');
        var pop = document.createElement('div');
        pop.className = 've-subscribe-pop';
        function para(children) { var p = document.createElement('p'); children.forEach(function (c) { p.appendChild(c); }); return p; }
        function link(href, text) { var l = document.createElement('a'); l.href = href; l.textContent = text; l.target = '_blank'; l.rel = 'noopener'; return l; }
        function txt(t) { return document.createTextNode(t); }
        pop.appendChild(para([txt('New events appear in your calendar automatically.')]));
        pop.appendChild(para([
          link('https://calendar.google.com/calendar/r?cid=' + encodeURIComponent(webcal), 'Google Calendar'), txt(' · '),
          link(webcal, 'Apple Calendar'), txt(' · '),
          link('https://outlook.live.com/calendar/0/addfromweb?url=' + encodeURIComponent(feed), 'Outlook')
        ]));
        var input = document.createElement('input');
        input.readOnly = true; input.value = feed;
        input.addEventListener('focus', function () { input.select(); });
        pop.appendChild(para([txt('Or copy the feed address:')]));
        pop.appendChild(input);
        var bar = a.closest('.ve-toolbar');
        bar.style.position = 'relative';
        bar.appendChild(pop);
      });
    });
    document.addEventListener('click', function (e) {
      var pop = document.querySelector('.ve-subscribe-pop');
      if (pop && !pop.contains(e.target) && !e.target.closest('a[data-subscribe]')) { pop.remove(); }
    });
  });
})();
