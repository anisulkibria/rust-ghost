/* Tempra: the thermostat (drag, keys or buttons; it tints the page cool or
 * warm), the same-day countdown, the symptom picker, the services filter,
 * the energy-savings calculator, the drawer and reveals. */
(function () {
  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var body = document.body;

  // The hero title's last two words take the cool-to-warm gradient.
  $$('[data-tp-title]').forEach(function (h) {
    if (h.children.length) return;
    var words = h.textContent.trim().split(/\s+/);
    if (words.length < 3) return;
    var tail = words.splice(-2).join(' ');
    h.textContent = words.join(' ') + ' ';
    var s = document.createElement('span'); s.className = 'tp-grad'; s.textContent = tail; h.appendChild(s);
  });

  var head = $('[data-tp-head]');
  if (head) {
    var stuck = function () { head.classList.toggle('is-stuck', window.scrollY > 10); };
    stuck(); window.addEventListener('scroll', stuck, { passive: true });
  }

  var drawer = $('[data-tp-drawer]'), burger = $('[data-tp-burger]');
  if (drawer && burger && drawer.showModal) {
    burger.addEventListener('click', function () { drawer.showModal(); burger.setAttribute('aria-expanded', 'true'); });
    drawer.addEventListener('close', function () { burger.setAttribute('aria-expanded', 'false'); });
    $$('[data-tp-drawer-close]', drawer).forEach(function (b) { b.addEventListener('click', function () { drawer.close(); }); });
    drawer.addEventListener('click', function (e) { if (e.target === drawer) drawer.close(); });
  }

  // The thermostat.
  var dial = $('[data-tp-dial]');
  if (dial) {
    var MIN = 60, MAX = 84;
    var range = $('[data-tp-range]', dial), tempOut = $('[data-tp-temp]', dial), feel = $('[data-tp-feel]', dial);
    var modeLabel = $('[data-tp-mode-label]', dial), ctaLabel = $('[data-tp-cta-label]');
    var snow = modeLabel ? modeLabel.querySelector('svg').outerHTML : '';
    var flame = '<svg class="tp-i" width="16" height="16" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22c4 0 7-2.7 7-7 0-3-1.5-5.4-3.5-7.5-.3 2-1.3 3.3-2.7 3.8.4-3.6-1.3-6.8-4.3-9.3.2 3.4-1.6 5.6-3.2 7.6C3.9 11.3 5 13.6 5 15c0 4.3 3 7 7 7z"/></svg>';

    var ticks = $('.tp-dial-ticks', dial), ns = 'http://www.w3.org/2000/svg';
    for (var i = 0; i <= MAX - MIN; i++) {
      var a = (i / (MAX - MIN)) * 270 * Math.PI / 180, major = i % 4 === 0;
      var r1 = major ? 104 : 108, r2 = 116, l = document.createElementNS(ns, 'line');
      l.setAttribute('x1', 160 + r1 * Math.cos(a)); l.setAttribute('y1', 160 + r1 * Math.sin(a));
      l.setAttribute('x2', 160 + r2 * Math.cos(a)); l.setAttribute('y2', 160 + r2 * Math.sin(a));
      if (major) l.setAttribute('class', 'is-major');
      ticks.appendChild(l);
    }

    var set = function (t) {
      t = Math.max(MIN, Math.min(MAX, Math.round(t)));
      var p = (t - MIN) / (MAX - MIN), warm = t >= 74;
      dial.style.setProperty('--p', p.toFixed(3));
      dial.dataset.temp = t; range.value = t;
      tempOut.innerHTML = t + '<sup>°</sup>';
      body.setAttribute('data-tp-mode', warm ? 'warm' : 'cool');
      feel.textContent = t <= 64 ? 'Crisp and cool' : t <= 69 ? 'Cool and comfy' : t <= 73 ? 'Just right' : t <= 78 ? 'Warm and cozy' : 'Toasty';
      if (modeLabel) modeLabel.innerHTML = (warm ? flame : snow) + (warm ? ' Heating' : ' Cooling');
      if (ctaLabel) ctaLabel.textContent = warm ? 'Book heating service' : 'Book cooling service';
    };
    set(72);

    $$('[data-tp-step]', dial).forEach(function (b) {
      b.addEventListener('click', function (e) { e.stopPropagation(); set(+dial.dataset.temp + +b.dataset.tpStep); });
    });
    range.addEventListener('input', function () { set(+range.value); });
    dial.tabIndex = 0;
    dial.setAttribute('role', 'slider'); dial.setAttribute('aria-valuemin', MIN); dial.setAttribute('aria-valuemax', MAX); dial.setAttribute('aria-label', 'Thermostat');
    dial.addEventListener('keydown', function (e) {
      var d = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[e.key];
      if (d) { e.preventDefault(); set(+dial.dataset.temp + d); dial.setAttribute('aria-valuenow', dial.dataset.temp); }
    });
    var fromPointer = function (e) {
      var box = dial.getBoundingClientRect(), x = e.clientX - box.left - box.width / 2, y = e.clientY - box.top - box.height / 2;
      var deg = (Math.atan2(y, x) * 180 / Math.PI - 135 + 720) % 360;
      if (deg > 270) deg = deg > 315 ? 0 : 270;
      set(MIN + deg / 270 * (MAX - MIN));
    };
    var dragging = false;
    dial.addEventListener('pointerdown', function (e) {
      if (e.target.closest('button')) return;
      var box = dial.getBoundingClientRect(), dx = e.clientX - box.left - box.width / 2, dy = e.clientY - box.top - box.height / 2;
      if (Math.sqrt(dx * dx + dy * dy) < box.width * .3) return; // the face is not the ring
      dragging = true; dial.setPointerCapture(e.pointerId); fromPointer(e);
    });
    dial.addEventListener('pointermove', function (e) { if (dragging) fromPointer(e); });
    dial.addEventListener('pointerup', function () { dragging = false; });
  }

  // Same-day countdown, against the business's own cutoff.
  var counters = $$('[data-tp-countdown]');
  if (counters.length) {
    var tick = function () {
      counters.forEach(function (el) {
        var cut = (el.dataset.cutoff || '14:00').split(':'), now = new Date(), end = new Date();
        end.setHours(+cut[0] || 14, +cut[1] || 0, 0, 0);
        var day = now.getDay(), ms = end - now;
        if (day === 0 || ms <= 0) { el.innerHTML = 'Book now for <b>first appointment tomorrow</b>'; return; }
        var h = Math.floor(ms / 3600000), m = Math.floor(ms % 3600000 / 60000);
        el.innerHTML = '<b>' + (h ? h + 'h ' : '') + m + 'm</b> left to book same-day service';
      });
    };
    tick(); setInterval(tick, 30000);
  }

  // Symptom picker.
  var diag = $('[data-tp-diag]');
  if (diag) {
    diag.addEventListener('click', function (e) {
      var b = e.target.closest('[data-sym]'); if (!b) return;
      $$('[data-sym]', diag).forEach(function (x) { x.setAttribute('aria-selected', x === b ? 'true' : 'false'); });
      $$('[data-panel]', diag).forEach(function (p) { p.classList.toggle('is-on', p.dataset.panel === b.dataset.sym); });
    });
  }

  // Services filter.
  var filter = $('[data-tp-filter]'), svcs = $('[data-tp-svcs]');
  if (filter && svcs) {
    filter.addEventListener('click', function (e) {
      var b = e.target.closest('[data-f]'); if (!b) return;
      $$('button', filter).forEach(function (x) { x.classList.toggle('on', x === b); });
      $$('.tp-svc', svcs).forEach(function (s) {
        var cats = ' ' + (s.dataset.cats || '') + ' ';
        s.classList.toggle('is-hidden', b.dataset.f !== 'all' && cats.indexOf(' ' + b.dataset.f + ' ') < 0);
      });
    });
  }

  // Energy savings: yearly cooling cost scales with 1/SEER.
  var save = $('[data-tp-save]');
  if (save) {
    var bill = $('[data-tp-bill]', save), oldS = $('[data-tp-old]', save), newS = $('[data-tp-new]', save);
    var money = function (n) { return '$' + Math.round(n).toLocaleString('en-US'); };
    var fill = function (inp) { inp.style.setProperty('--fill', ((inp.value - inp.min) / (inp.max - inp.min) * 100) + '%'); };
    var calc = function () {
      [bill, oldS, newS].forEach(fill);
      var yr = +bill.value * 12, ratio = (+oldS.value) / (+newS.value * 0.95), yrNew = yr * Math.min(1, ratio);
      $('[data-tp-bill-out]', save).textContent = money(+bill.value);
      $('[data-tp-old-out]', save).textContent = oldS.value;
      $('[data-tp-new-out]', save).textContent = newS.value;
      $('[data-tp-save-n]', save).textContent = money(Math.max(0, yr - yrNew));
      $('[data-tp-yr-old]', save).textContent = money(yr);
      $('[data-tp-yr-new]', save).textContent = money(yrNew);
      $('[data-tp-bar-new]', save).style.setProperty('--v', (yrNew / yr).toFixed(3));
    };
    save.addEventListener('input', calc); calc();
  }

  if ('IntersectionObserver' in window) {
    var rv = new IntersectionObserver(function (es) { es.forEach(function (en) { if (en.isIntersecting) { en.target.classList.add('is-in'); rv.unobserve(en.target); } }); }, { rootMargin: '0px 0px -8% 0px' });
    $$('.tp-sec, .tp-book').forEach(function (s) { if (s.getBoundingClientRect().top > innerHeight) { s.setAttribute('data-tp-reveal', ''); rv.observe(s); } });
  }
})();
