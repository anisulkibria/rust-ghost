/* Silvergrain — the theme's behaviour. No dependencies.
 *
 * 1. Header: solid once the page scrolls past a full-bleed photograph.
 * 2. Phone menu: a panel from the left, with a scrim.
 * 3. Info drawer: a modal dialog from the right; tone and gallery density
 *    are remembered in localStorage (applied before paint in default.hbs).
 * 4. Hero: the viewfinder readout follows the slider (Tools → Slider &
 *    Carousel). A slide's eyebrow "Place | 35mm, f/2, 1/500, ISO 100"
 *    becomes the place and the exposure cells; each new frame the focus
 *    point locks in safelight red.
 * 5. Justified rows: each tile grows with its photograph's proportions.
 * 6. The homepage name is sized to fill the page's width.
 * 7. Filter bar on the work index filters in place.
 * 8. Kind words: previous / next.
 * 9. Lightbox for story galleries and post images: keys, swipe, filmstrip.
 */
(function () {
  'use strict';
  var doc = document;
  var root = doc.documentElement;
  var reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  function $(sel, ctx) { return (ctx || doc).querySelector(sel); }
  function $$(sel, ctx) { return Array.prototype.slice.call((ctx || doc).querySelectorAll(sel)); }
  function store(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* private mode */ } }

  /* 1. header -------------------------------------------------------------- */
  var head = $('[data-sg-head]');
  var over = $('.sg-over');
  if (head) {
    var onScroll = function () {
      var y = window.scrollY;
      head.classList.toggle('is-scrolled', y > 8);
      if (over) { head.classList.toggle('is-solid', y > over.offsetHeight - head.offsetHeight - 8); }
    };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('resize', onScroll);
  }

  /* 2. phone menu ---------------------------------------------------------- */
  var nav = $('[data-sg-nav]');
  var scrim = $('.sg-scrim');
  var burger = $('.sg-head__burger');
  function setNav(on) {
    if (!nav) { return; }
    nav.classList.toggle('is-open', on);
    if (scrim) { scrim.hidden = !on; }
    if (burger) { burger.setAttribute('aria-expanded', on ? 'true' : 'false'); }
    doc.body.style.overflow = on ? 'hidden' : '';
    if (on) { var first = $('a, button', nav); if (first) { first.focus(); } } else if (burger) { burger.focus(); }
  }
  $$('[data-sg-nav-toggle]').forEach(function (b) {
    b.addEventListener('click', function () { setNav(!(nav && nav.classList.contains('is-open'))); });
  });
  doc.addEventListener('keydown', function (e) { if (e.key === 'Escape' && nav && nav.classList.contains('is-open')) { setNav(false); } });

  /* 3. info drawer --------------------------------------------------------- */
  var drawer = $('[data-sg-drawer]');
  if (drawer && drawer.showModal) {
    $$('[data-sg-drawer-open]').forEach(function (b) {
      b.addEventListener('click', function () { drawer.showModal(); b.setAttribute('aria-expanded', 'true'); });
    });
    $$('[data-sg-drawer-close]').forEach(function (b) { b.addEventListener('click', function () { drawer.close(); }); });
    drawer.addEventListener('click', function (e) { if (e.target === drawer) { drawer.close(); } });
    drawer.addEventListener('close', function () { $$('[data-sg-drawer-open]').forEach(function (b) { b.setAttribute('aria-expanded', 'false'); }); });
    var prefs = $('[data-sg-prefs]', drawer);
    if (prefs) {
      var sync = function () {
        $$('input', prefs).forEach(function (i) { i.checked = root.dataset[i.name] === i.value; });
      };
      sync();
      prefs.addEventListener('change', function (e) {
        var i = e.target;
        root.dataset[i.name] = i.value;
        store('sg-' + i.name, i.value);
        if (i.name === 'grid') { $$('[data-sg-jgrid]').forEach(function (g) { g.dispatchEvent(new Event('sg:relayout')); }); }
      });
    }
  }

  /* 4. hero readout -------------------------------------------------------- */
  var hero = $('[data-sg-hero]');
  var slider = hero && $('.vsl', hero);
  if (hero && slider) {
    // One per frame (a ticker would repeat them; a hero slider never does).
    var slides = $$('.vsl-slide', slider).filter(function (s, i, all) { return all.findIndex(function (o) { return o.getAttribute('data-i') === s.getAttribute('data-i'); }) === i; });
    var pad = function (n) { return (n < 10 ? '0' : '') + n; };
    var nowEl = $('[data-sg-now]', hero);
    var totalEl = $('[data-sg-total]', hero);
    var placeEl = $('[data-sg-place]', hero);
    var exifEl = $('[data-sg-exif]', hero);
    var focus = $('[data-sg-focus]', hero);
    if (totalEl) { totalEl.textContent = pad(slides.length); }
    var labels = [
      { test: /^\d+(\.\d+)?\s*mm$/i, dt: 'Lens' },
      { test: /^(f|ƒ)\s*\/?\s*\d/i, dt: 'Aperture' },
      { test: /^1\/\d+|^\d+(\.\d+)?\s*s$|^\d+"$/i, dt: 'Shutter' },
      { test: /^iso/i, dt: 'ISO' }
    ];
    var last = -1;
    var paint = function () {
      var active = $('.vsl-slide.is-active', slider);
      if (!active) { return; }
      var i = Number(active.getAttribute('data-i')) || 0;
      if (i === last) { return; }
      last = i;
      if (nowEl) { nowEl.textContent = pad(i + 1); }
      var eyebrow = $('.vsl-eyebrow', active);
      var raw = eyebrow ? eyebrow.textContent.trim() : '';
      var parts = raw.split('|');
      var place = (parts[0] || '').trim();
      var settings = parts.length > 1 ? parts.slice(1).join('|').split(',') : [];
      if (placeEl) { placeEl.textContent = place; }
      if (exifEl) {
        exifEl.textContent = '';
        settings.map(function (s) { return s.trim(); }).filter(Boolean).forEach(function (s) {
          var kind = labels.find(function (l) { return l.test.test(s); });
          var div = doc.createElement('div');
          var dt = doc.createElement('dt');
          var dd = doc.createElement('dd');
          dt.textContent = kind ? kind.dt : 'Setting';
          dd.textContent = kind && kind.dt === 'ISO' ? s.replace(/^iso\s*/i, '') : s.replace(/^f\s*\/?\s*/i, 'ƒ/');
          div.appendChild(dt); div.appendChild(dd); exifEl.appendChild(div);
        });
      }
      if (focus && !reduce) {
        focus.classList.remove('is-locking');
        void focus.offsetWidth;
        focus.classList.add('is-locking');
      }
    };
    paint();
    new MutationObserver(paint).observe(slider, { subtree: true, attributes: true, attributeFilter: ['class'] });
    var step = function (dir) {
      var btn = $(dir > 0 ? '.vsl-next' : '.vsl-prev', slider);
      if (btn) { btn.click(); return; }
      slider.dispatchEvent(new KeyboardEvent('keydown', { key: dir > 0 ? 'ArrowRight' : 'ArrowLeft', bubbles: true }));
    };
    var p = $('[data-sg-hero-prev]', hero);
    var n = $('[data-sg-hero-next]', hero);
    if (p) { p.addEventListener('click', function () { step(-1); }); }
    if (n) { n.addEventListener('click', function () { step(1); }); }
    if (slides.length < 2) { $$('.sg-readout__nav', hero).forEach(function (el) { el.hidden = true; }); }
  }

  /* 5. justified rows ------------------------------------------------------ */
  function ratio(img) {
    var tile = img.closest('.sg-jt');
    if (!tile || !img.naturalWidth) { return; }
    var r = img.naturalWidth / img.naturalHeight;
    tile.style.setProperty('--r', Math.max(0.4, Math.min(3.2, r)).toFixed(3));
  }
  $$('img[data-sg-ratio]').forEach(function (img) {
    if (img.complete) { ratio(img); } else { img.addEventListener('load', function () { ratio(img); }, { once: true }); }
  });

  /* 6. the homepage name, sized to fill the page's width ---------------------- */
  $$('[data-sg-fit]').forEach(function (h) {
    var word = h.firstElementChild;
    if (!word) { return; }
    var fit = function () {
      h.style.fontSize = '100px';
      var w = word.getBoundingClientRect().width;
      if (!w) { return; }
      // Never taller than about half the window, so a short name stays a name.
      var size = Math.min(100 * h.clientWidth / w, window.innerHeight * 0.5);
      h.style.fontSize = Math.floor(size * 0.995) + 'px';
    };
    fit();
    if (doc.fonts && doc.fonts.ready) { doc.fonts.ready.then(fit); }
    var t = 0;
    window.addEventListener('resize', function () { clearTimeout(t); t = setTimeout(fit, 120); });
  });

  /* 7. filter in place on the work index ------------------------------------- */
  var filter = $('[data-sg-filter]');
  var grid = $('.sg-work [data-sg-jgrid]');
  if (filter && grid && !$('[data-filter][aria-current]:not([data-filter=""])', filter)) {
    filter.addEventListener('click', function (e) {
      var a = e.target.closest('[data-filter]');
      if (!a || e.metaKey || e.ctrlKey || e.shiftKey) { return; }
      e.preventDefault();
      var slug = a.getAttribute('data-filter');
      $$('[data-filter]', filter).forEach(function (o) { if (o === a) { o.setAttribute('aria-current', 'page'); } else { o.removeAttribute('aria-current'); } });
      $$('.sg-jt', grid).forEach(function (t) {
        t.hidden = !!slug && (' ' + t.getAttribute('data-cats') + ' ').indexOf(' ' + slug + ' ') === -1;
      });
      if (history.replaceState) { history.replaceState(null, '', a.href); }
    });
  }

  /* 8. kind words ------------------------------------------------------------ */
  $$('[data-sg-words]').forEach(function (w) {
    var track = $('[data-sg-words-track]', w);
    if (!track) { return; }
    var by = function (d) { track.scrollBy({ left: d * track.clientWidth, behavior: reduce ? 'auto' : 'smooth' }); };
    var pv = $('[data-sg-words-prev]', w), nx = $('[data-sg-words-next]', w);
    if (pv) { pv.addEventListener('click', function () { by(-1); }); }
    if (nx) { nx.addEventListener('click', function () { by(1); }); }
  });

  /* 9. lightbox -------------------------------------------------------------- */
  var lb = $('[data-sg-lb]');
  if (lb && lb.showModal) {
    var lbImg = $('[data-sg-lb-img]', lb);
    var lbNow = $('[data-sg-lb-now]', lb);
    var lbTotal = $('[data-sg-lb-total]', lb);
    var lbTitle = $('[data-sg-lb-title]', lb);
    var lbCap = $('[data-sg-lb-cap]', lb);
    var strip = $('[data-sg-lb-strip]', lb);
    var items = [], at = 0, opener = null;

    var full = function (src) { return src; };
    var collect = function (scope) {
      var list = [];
      $$('[data-sg-zoom], .kg-image-card img, .kg-gallery-image img', scope).forEach(function (el) {
        var img = el.tagName === 'IMG' ? el : $('img', el);
        if (!img) { return; }
        var fig = img.closest('figure');
        var cap = fig && $('figcaption', fig);
        list.push({ el: el, src: full(el.getAttribute('href') || img.currentSrc || img.src), thumb: img.currentSrc || img.src, alt: img.alt || '', cap: cap && !img.closest('.kg-gallery-image') ? cap.textContent.trim() : '' });
      });
      return list;
    };
    var show = function (i) {
      at = (i + items.length) % items.length;
      var it = items[at];
      lbImg.classList.add('is-loading');
      var next = new Image();
      next.onload = next.onerror = function () { lbImg.src = it.src; lbImg.alt = it.alt; lbImg.classList.remove('is-loading'); };
      next.src = it.src;
      lbNow.textContent = String(at + 1);
      lbCap.textContent = it.cap;
      $$('button', strip).forEach(function (b, k) {
        if (k === at) { b.setAttribute('aria-current', 'true'); b.scrollIntoView({ block: 'nearest', inline: 'center', behavior: reduce ? 'auto' : 'smooth' }); } else { b.removeAttribute('aria-current'); }
      });
      [1, -1].forEach(function (d) { var o = items[(at + d + items.length) % items.length]; if (o) { new Image().src = o.src; } });
    };
    var open = function (scope, start, el) {
      items = collect(scope);
      if (!items.length) { return; }
      opener = el || null;
      lbTotal.textContent = String(items.length);
      lbTitle.textContent = scope.getAttribute('data-sg-gallery') || '';
      strip.textContent = '';
      items.forEach(function (it, k) {
        var b = doc.createElement('button');
        b.type = 'button';
        b.setAttribute('aria-label', 'Photograph ' + (k + 1));
        var t = doc.createElement('img');
        t.src = it.thumb; t.alt = ''; t.loading = 'lazy';
        b.appendChild(t);
        b.addEventListener('click', function () { show(k); });
        strip.appendChild(b);
      });
      strip.hidden = items.length < 2;
      $$('.sg-lb__nav', lb).forEach(function (b) { b.hidden = items.length < 2; });
      lb.showModal();
      show(start);
    };
    lb.addEventListener('close', function () { lbImg.removeAttribute('src'); if (opener && opener.focus) { opener.focus(); } });
    $('[data-sg-lb-close]', lb).addEventListener('click', function () { lb.close(); });
    $('[data-sg-lb-prev]', lb).addEventListener('click', function () { show(at - 1); });
    $('[data-sg-lb-next]', lb).addEventListener('click', function () { show(at + 1); });
    lb.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowRight') { e.preventDefault(); show(at + 1); }
      else if (e.key === 'ArrowLeft') { e.preventDefault(); show(at - 1); }
    });
    var sx = null;
    lb.addEventListener('pointerdown', function (e) { if (e.pointerType !== 'mouse') { sx = e.clientX; } });
    lb.addEventListener('pointerup', function (e) {
      if (sx === null) { return; }
      var d = e.clientX - sx; sx = null;
      if (Math.abs(d) > 50) { show(at + (d < 0 ? 1 : -1)); }
    });

    doc.addEventListener('click', function (e) {
      var target = e.target.closest('[data-sg-zoom], .kg-image-card img, .kg-gallery-image img');
      if (!target || e.metaKey || e.ctrlKey || e.shiftKey) { return; }
      if (target.closest('a:not([data-sg-zoom])')) { return; }
      var scope = target.closest('[data-sg-gallery]');
      if (!scope) { return; }
      e.preventDefault();
      var list = collect(scope);
      var idx = list.findIndex(function (it) { return it.el === target; });
      open(scope, Math.max(0, idx), target.closest('a, button') || target);
    });
    $$('[data-sg-lb-start]').forEach(function (b) {
      b.addEventListener('click', function () {
        var scope = b.closest('.sg-gallery');
        var g = scope && $('[data-sg-gallery]', scope);
        if (g) { open(g, 0, b); }
      });
    });
  }
})();
