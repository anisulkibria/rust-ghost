/* Ridgecap: header shadow, drawer, the instant estimate (carries the choice
 * and ZIP into the quote form), the roof-layer explainer, the before/after
 * slider, the financing calculator, counters and reveals. */
(function () {
  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };

  // Set the last two words of the hero title in red-pencil italic.
  $$('[data-rc-title]').forEach(function (h) {
    if (h.children.length) return;
    var words = h.textContent.trim().split(/\s+/);
    if (words.length < 3) return;
    var tail = words.splice(-2).join(' ');
    h.textContent = words.join(' ') + ' ';
    var em = document.createElement('em'); em.textContent = tail; h.appendChild(em);
  });

  var head = $('[data-rc-head]');
  if (head) {
    var stuck = function () { head.classList.toggle('is-stuck', window.scrollY > 10); };
    stuck(); window.addEventListener('scroll', stuck, { passive: true });
  }

  var drawer = $('[data-rc-drawer]'), burger = $('[data-rc-burger]');
  if (drawer && burger && drawer.showModal) {
    burger.addEventListener('click', function () { drawer.showModal(); burger.setAttribute('aria-expanded', 'true'); });
    drawer.addEventListener('close', function () { burger.setAttribute('aria-expanded', 'false'); });
    $$('[data-rc-drawer-close]', drawer).forEach(function (b) { b.addEventListener('click', function () { drawer.close(); }); });
    drawer.addEventListener('click', function (e) { if (e.target === drawer) drawer.close(); });
  }

  // The hero's instant estimate: hand what was picked to the quote form.
  var instant = $('[data-rc-instant]');
  if (instant) {
    instant.addEventListener('submit', function (e) {
      e.preventDefault();
      var need = (instant.querySelector('input[name=need]:checked') || {}).value || '';
      var zip = (instant.querySelector('input[name=zip]') || {}).value || '';
      var word = need.toLowerCase().split(' ').pop();
      var target = $('#estimate');
      if (target) target.scrollIntoView({ behavior: 'smooth' });
      var form = $('#estimate form.vf-form');
      if (!form) return;
      $$('input, select, textarea', form).forEach(function (el) {
        var label = (el.labels && el.labels[0] && el.labels[0].textContent) || '';
        var key = ((el.name || '') + ' ' + (el.id || '') + ' ' + label).toLowerCase();
        if (zip && /zip|postal|post code/.test(key) && !el.value) { el.value = zip; return; }
        if (!need || !/service|need|project|type|help|message|details/.test(key)) return;
        if (el.tagName === 'SELECT') {
          $$('option', el).forEach(function (o) { if (o.text.toLowerCase().indexOf(word) > -1) el.value = o.value; });
        } else if (el.type === 'radio' || el.type === 'checkbox') {
          if ((label || el.value).toLowerCase().indexOf(word) > -1) el.checked = true;
        } else if (!el.value) {
          el.value = el.tagName === 'TEXTAREA' ? need + (zip ? ' — ZIP ' + zip : '') : need;
        }
      });
    });
  }

  // Roof layers.
  var layers = $('[data-rc-layers]');
  if (layers) {
    var show = function (n) {
      $$('[role=tab]', layers).forEach(function (b) { b.setAttribute('aria-selected', b.dataset.layer === n ? 'true' : 'false'); });
      $$('[data-l]', layers).forEach(function (g) { g.classList.toggle('is-on', +g.dataset.l <= +n); });
      $$('[data-info]', layers).forEach(function (c) { c.classList.toggle('is-on', c.dataset.info === n); });
    };
    layers.addEventListener('click', function (e) { var b = e.target.closest('[data-layer]'); if (b) { show(b.dataset.layer); layers.classList.add('is-exploded'); } });
    layers.addEventListener('keydown', function (e) {
      if (['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight'].indexOf(e.key) < 0) return;
      var tabs = $$('[role=tab]', layers), i = tabs.indexOf(document.activeElement);
      if (i < 0) return;
      e.preventDefault();
      var next = tabs[(i + (e.key === 'ArrowDown' || e.key === 'ArrowRight' ? 1 : tabs.length - 1)) % tabs.length];
      next.focus(); next.click();
    });
    show('6');
    if ('IntersectionObserver' in window) {
      new IntersectionObserver(function (es, o) { es.forEach(function (en) { if (en.isIntersecting) { layers.classList.add('is-exploded'); o.disconnect(); } }); }, { threshold: .4 }).observe(layers);
    }
  }

  // Before / after.
  $$('[data-rc-ba]').forEach(function (ba) {
    var r = $('.rc-ba-range', ba);
    if (r) r.addEventListener('input', function () { ba.style.setProperty('--pos', r.value + '%'); });
  });

  // Financing: a standard amortised monthly payment.
  var fin = $('[data-rc-fin]');
  if (fin) {
    var apr = parseFloat(fin.dataset.apr) || 7.99;
    var cost = $('[data-rc-cost]', fin), out = $('[data-rc-cost-out]', fin), pay = $('[data-rc-pay]', fin);
    var fmt = function (n) { return '$' + Math.round(n).toLocaleString('en-US'); };
    var calc = function () {
      var p = +cost.value, n = +((fin.querySelector('input[name=rc-term]:checked') || {}).value || 120), r = apr / 1200;
      var m = r ? p * r / (1 - Math.pow(1 + r, -n)) : p / n;
      out.textContent = fmt(p); pay.textContent = fmt(m);
    };
    fin.addEventListener('input', calc); fin.addEventListener('change', calc); calc();
  }

  // Count the hero figures up once.
  var counts = $$('[data-rc-count]');
  if (counts.length && 'IntersectionObserver' in window && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    var io = new IntersectionObserver(function (es) {
      es.forEach(function (en) {
        if (!en.isIntersecting) return;
        io.unobserve(en.target);
        var el = en.target, raw = el.textContent.trim(), num = parseFloat(raw.replace(/,/g, ''));
        if (isNaN(num)) return;
        var dec = (raw.split('.')[1] || '').length, comma = raw.indexOf(',') > -1, t0 = null;
        var step = function (t) {
          if (!t0) t0 = t;
          var k = Math.min(1, (t - t0) / 1400), v = num * (1 - Math.pow(1 - k, 3));
          el.textContent = comma ? Number(v.toFixed(dec)).toLocaleString('en-US', { minimumFractionDigits: dec, maximumFractionDigits: dec }) : v.toFixed(dec);
          if (k < 1) requestAnimationFrame(step); else el.textContent = raw;
        };
        requestAnimationFrame(step);
      });
    }, { threshold: .6 });
    counts.forEach(function (c) { io.observe(c); });
  }

  if ('IntersectionObserver' in window) {
    var rv = new IntersectionObserver(function (es) { es.forEach(function (en) { if (en.isIntersecting) { en.target.classList.add('is-in'); rv.unobserve(en.target); } }); }, { rootMargin: '0px 0px -8% 0px' });
    $$('.rc-sec, .rc-estimate').forEach(function (s) { if (s.getBoundingClientRect().top > innerHeight) { s.setAttribute('data-rc-reveal', ''); rv.observe(s); } });
  }
})();
