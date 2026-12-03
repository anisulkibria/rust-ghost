/* Parlance: the header's shadow, light/dark, the search palette (⌘K or /),
 * the mobile drawer, the homepage's latest-topic filter and scroll reveals. */
(function () {
  var doc = document.documentElement;

  var head = document.querySelector('[data-pa-head]');
  if (head) {
    var onScroll = function () { head.classList.toggle('is-stuck', window.scrollY > 8); };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
  }

  document.querySelectorAll('[data-pa-scheme-toggle]').forEach(function (toggle) {
    toggle.addEventListener('click', function () {
      var now = doc.getAttribute('data-pa-scheme');
      var dark = now === 'dark' || (now === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);
      var next = dark ? 'light' : 'dark';
      doc.setAttribute('data-pa-scheme', next);
      try { localStorage.setItem('pa-scheme', next); } catch (e) {}
    });
  });

  document.querySelectorAll('[data-pa-top]').forEach(function (a) {
    a.addEventListener('click', function (e) { e.preventDefault(); window.scrollTo({ top: 0, behavior: 'smooth' }); });
  });

  var search = document.querySelector('[data-pa-search]');
  if (search && search.showModal) {
    var input = search.querySelector('[data-pa-search-input]');
    var open = function () { if (!search.open) { search.showModal(); setTimeout(function () { input && input.focus(); }, 30); } };
    document.querySelectorAll('[data-pa-search-open]').forEach(function (b) { b.addEventListener('click', open); });
    var close = search.querySelector('[data-pa-search-close]');
    if (close) close.addEventListener('click', function () { search.close(); });
    search.addEventListener('click', function (e) { if (e.target === search) search.close(); });
    document.addEventListener('keydown', function (e) {
      var typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target && e.target.tagName) || '') || (e.target && e.target.isContentEditable);
      if ((e.key === 'k' && (e.metaKey || e.ctrlKey)) || (e.key === '/' && !typing)) { e.preventDefault(); open(); }
    });
  }

  var drawer = document.querySelector('[data-pa-drawer]');
  var burger = document.querySelector('[data-pa-burger]');
  if (drawer && burger && drawer.showModal) {
    burger.addEventListener('click', function () { drawer.showModal(); burger.setAttribute('aria-expanded', 'true'); });
    drawer.addEventListener('close', function () { burger.setAttribute('aria-expanded', 'false'); });
    var dc = drawer.querySelector('[data-pa-drawer-close]');
    if (dc) dc.addEventListener('click', function () { drawer.close(); });
    drawer.addEventListener('click', function (e) { if (e.target === drawer) drawer.close(); });
  }

  var seg = document.querySelector('[data-pa-seg]');
  var list = document.querySelector('[data-pa-list]');
  if (seg && list) {
    seg.addEventListener('click', function (e) {
      var b = e.target.closest('button[data-filter]');
      if (!b) return;
      seg.querySelectorAll('button').forEach(function (x) { x.classList.toggle('on', x === b); x.setAttribute('aria-selected', x === b); });
      var f = b.getAttribute('data-filter');
      var shown = 0;
      list.querySelectorAll('.pa-trow').forEach(function (row) {
        var ok = f === 'all' || (f === 'solved' && row.dataset.solved === 'true') || (f === 'unanswered' && row.dataset.replies === '0');
        row.hidden = !ok;
        if (ok) shown++;
      });
      var empty = list.querySelector('.pa-list-empty');
      if (empty) empty.hidden = shown > 0;
    });
  }

  if ('IntersectionObserver' in window) {
    var items = document.querySelectorAll('.pa-block');
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) { if (en.isIntersecting) { en.target.classList.add('is-in'); io.unobserve(en.target); } });
    }, { rootMargin: '0px 0px -8% 0px' });
    items.forEach(function (el) {
      var r = el.getBoundingClientRect();
      if (r.top > window.innerHeight) { el.setAttribute('data-pa-reveal', ''); io.observe(el); }
    });
  }
})();
