/* Sorrel — everything here reads the posts' custom fields (Tools → Custom
 * fields → Recipe), either from a card's data-* attributes or from the
 * recipe's own JSON. The page is complete without it: this adds the
 * filters, the time dials, the In season band, the servings scaler, the
 * ingredient ticks, cook mode, printing and the Recipe structured data.
 */
(function () {
  'use strict';

  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var num = function (v) { var n = parseFloat(v); return isFinite(n) ? n : 0; };

  /* ------------------------------------------------------------ chrome */

  function chrome() {
    var head = $('[data-sr-head]');
    if (head) {
      var onScroll = function () { head.classList.toggle('is-scrolled', window.scrollY > 8); };
      window.addEventListener('scroll', onScroll, {passive: true});
      onScroll();
      var menu = $('[data-sr-menu]', head);
      if (menu) {
        menu.addEventListener('click', function () {
          var open = head.classList.toggle('is-open');
          menu.setAttribute('aria-expanded', String(open));
        });
      }
    }
    var scheme = $('[data-sr-scheme]');
    if (scheme) {
      scheme.addEventListener('click', function () {
        var root = document.documentElement;
        var dark = root.dataset.scheme ? root.dataset.scheme === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches;
        root.dataset.scheme = dark ? 'light' : 'dark';
        try { localStorage.setItem('sorrel-scheme', root.dataset.scheme); } catch (e) { /* private mode */ }
      });
    }
  }

  /* ------------------------------------------------------------- dials */

  // Ready-in time, and an arc that fills toward two hours.
  function dials(root) {
    var all = $$('[data-sr-dial]', root);
    var paint = function (d) {
      var total = num(d.dataset.prep) + num(d.dataset.cook);
      var b = $('[data-sr-total]', d);
      if (b && total) { b.textContent = total; }
      d.style.setProperty('--p', Math.max(6, Math.min(100, total / 120 * 100)).toFixed(1));
    };
    if (!('IntersectionObserver' in window)) { all.forEach(paint); return; }
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) { paint(e.target); io.unobserve(e.target); }
      });
    }, {rootMargin: '0px 0px -10% 0px'});
    all.forEach(function (d) {
      var b = $('[data-sr-total]', d);
      var total = num(d.dataset.prep) + num(d.dataset.cook);
      if (b && total) { b.textContent = total; }
      io.observe(d);
    });
  }

  /* ----------------------------------------------------------- filters */

  function browse() {
    var box = $('[data-sr-browse]');
    if (!box) { return; }
    var grid = $('[data-sr-grid]', box);
    var cards = $$('[data-recipe]', grid);
    var filters = $('[data-sr-filters]', box);
    var count = $('[data-sr-count]', box);
    var empty = $('[data-sr-empty]', box);
    var recipes = cards.filter(function (c) { return c.dataset.cook || c.dataset.course; });
    if (!recipes.length || !filters) {
      if (count) { count.textContent = cards.length ? cards.length + (cards.length === 1 ? ' story' : ' stories') : ''; }
      return;
    }

    var courses = [];
    recipes.forEach(function (c) { var k = c.dataset.course; if (k && courses.indexOf(k) === -1) { courses.push(k); } });
    var holder = $('[data-sr-courses]', filters);
    courses.forEach(function (k) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'sr-chip';
      b.dataset.filter = 'course:' + k;
      b.textContent = k;
      holder.appendChild(b);
    });
    filters.hidden = false;

    function matches(card, f) {
      if (f === 'all') { return true; }
      if (f === 'quick') { var t = num(card.dataset.prep) + num(card.dataset.cook); return t > 0 && t <= 30; }
      var parts = f.split(':');
      if (parts[0] === 'diet') { return (' ' + card.dataset.diet + ' ').indexOf(' ' + parts[1] + ' ') !== -1; }
      if (parts[0] === 'level') { return card.dataset.level === parts[1]; }
      if (parts[0] === 'course') { return card.dataset.course === parts[1]; }
      return true;
    }

    function apply(f) {
      var shown = 0;
      cards.forEach(function (c) {
        var on = matches(c, f);
        c.hidden = !on;
        if (on) { shown++; c.style.animation = 'none'; void c.offsetWidth; c.style.animation = ''; }
      });
      grid.classList.toggle('is-filtered', f !== 'all');
      $$('[data-filter]', filters).forEach(function (b) { b.classList.toggle('is-on', b.dataset.filter === f); });
      if (empty) { empty.hidden = shown !== 0; }
      if (count) {
        var r = f === 'all' ? recipes.length : shown;
        count.textContent = r + (r === 1 ? ' recipe' : ' recipes') + (f === 'all' ? ' on this page' : '');
      }
    }

    box.addEventListener('click', function (e) {
      var b = e.target.closest('[data-filter]');
      if (b) { apply(b.dataset.filter); }
    });
    apply('all');
  }

  /* --------------------------------------------------------- in season */

  function season() {
    var band = $('[data-sr-season]');
    if (!band) { return; }
    var m = new Date().getMonth();
    var name = m >= 2 && m <= 4 ? 'Spring' : m >= 5 && m <= 7 ? 'Summer' : m >= 8 && m <= 10 ? 'Autumn' : 'Winter';
    var picks = $$('[data-sr-grid] [data-recipe]').filter(function (c) { return c.dataset.season === name; });
    if (picks.length < 2) {
      picks = picks.concat($$('[data-sr-grid] [data-recipe]').filter(function (c) { return c.dataset.season === 'All year'; }));
    }
    if (picks.length < 2) { return; }
    $('[data-sr-season-name]', band).textContent = name + ', on the table';
    var row = $('[data-sr-season-row]', band);
    picks.slice(0, 8).forEach(function (c) {
      var copy = c.cloneNode(true);
      copy.hidden = false;
      copy.classList.remove('is-featured');
      copy.removeAttribute('data-recipe');
      row.appendChild(copy);
    });
    band.hidden = false;
    dials(band);
  }

  /* ------------------------------------------------- the recipe itself */

  var FRACTIONS = {'½': .5, '⅓': 1 / 3, '⅔': 2 / 3, '¼': .25, '¾': .75, '⅛': .125, '⅜': .375, '⅝': .625, '⅞': .875, '⅕': .2, '⅖': .4, '⅗': .6, '⅘': .8, '⅙': 1 / 6};
  var QTY = /^\s*(\d+(?:[.,]\d+)?\s*(?:[½⅓⅔¼¾⅛⅜⅝⅞⅕⅖⅗⅘⅙]|\s\d+\/\d+)?|\d+\/\d+|[½⅓⅔¼¾⅛⅜⅝⅞⅕⅖⅗⅘⅙])(?:\s*[-–]\s*(\d+(?:[.,]\d+)?|\d+\/\d+|[½⅓⅔¼¾⅛⅜⅝⅞⅕⅖⅗⅘⅙]))?/;

  function parseAmount(s) {
    s = s.trim().replace(',', '.');
    var total = 0;
    s.split(/\s+/).forEach(function (part) {
      var m = part.match(/^(\d+(?:\.\d+)?)?([½⅓⅔¼¾⅛⅜⅝⅞⅕⅖⅗⅘⅙])?$/);
      if (m) { total += (m[1] ? parseFloat(m[1]) : 0) + (m[2] ? FRACTIONS[m[2]] : 0); return; }
      var f = part.match(/^(\d+)\/(\d+)$/);
      if (f && +f[2]) { total += +f[1] / +f[2]; }
    });
    return total;
  }

  function formatAmount(n) {
    if (n >= 10) { return String(Math.round(n)); }
    var whole = Math.floor(n);
    var rest = n - whole;
    var best = null;
    [[0, ''], [.25, '¼'], [1 / 3, '⅓'], [.5, '½'], [2 / 3, '⅔'], [.75, '¾'], [1, '']].forEach(function (p) {
      if (best === null || Math.abs(rest - p[0]) < Math.abs(rest - best[0])) { best = p; }
    });
    if (Math.abs(rest - best[0]) < .06) {
      if (best[0] === 1) { return String(whole + 1); }
      return (whole ? whole : '') + best[1] || '0';
    }
    return (Math.round(n * 10) / 10).toString();
  }

  function recipe() {
    var dataEl = $('#sr-recipe-data');
    if (!dataEl) { return; }
    var data = {};
    var meta = {};
    try { data = JSON.parse(dataEl.textContent) || {}; } catch (e) { data = {}; }
    try { meta = JSON.parse(($('#sr-recipe-meta') || {}).textContent || '{}') || {}; } catch (e) { meta = {}; }

    // Ingredients: quantities wrapped so they can be scaled; "Heading:" lines.
    var lines = $$('[data-sr-ingredients] [data-sr-line]');
    lines.forEach(function (span) {
      var text = span.textContent;
      var li = span.closest('li');
      if (/:\s*$/.test(text)) {
        li.className = 'is-heading';
        li.textContent = text.replace(/:\s*$/, '');
        return;
      }
      var m = text.match(QTY);
      if (!m) { return; }
      var q = document.createElement('span');
      q.className = 'sr-qty';
      q.dataset.a = parseAmount(m[1]);
      if (m[2]) { q.dataset.b = parseAmount(m[2]); }
      q.textContent = m[0].trim();
      span.textContent = '';
      span.appendChild(q);
      span.appendChild(document.createTextNode(text.slice(m[0].replace(/\s+$/, '').length)));
    });

    var scaler = $('[data-sr-scaler]');
    if (scaler) {
      var base = num(scaler.dataset.base) || 1;
      var serves = base;
      var out = $('[data-sr-serves]', scaler);
      var paint = function () {
        out.textContent = serves;
        var k = serves / base;
        $$('.sr-qty').forEach(function (q) {
          var a = formatAmount(num(q.dataset.a) * k);
          q.textContent = q.dataset.b ? a + '–' + formatAmount(num(q.dataset.b) * k) : a;
        });
      };
      $('[data-sr-less]', scaler).addEventListener('click', function () { if (serves > 1) { serves--; paint(); } });
      $('[data-sr-more]', scaler).addEventListener('click', function () { if (serves < 99) { serves++; paint(); } });
      scaler.hidden = false;
    }

    // Ticks survive a reload: the cook is mid-recipe with flour on their hands.
    var key = 'sorrel-ticks:' + location.pathname;
    var boxes = $$('[data-sr-ingredients] input[type="checkbox"]');
    var clear = $('[data-sr-clear]');
    var saved = [];
    try { saved = JSON.parse(localStorage.getItem(key) || '[]'); } catch (e) { saved = []; }
    var store = function () {
      var on = boxes.map(function (b, i) { return b.checked ? i : -1; }).filter(function (i) { return i >= 0; });
      try { localStorage.setItem(key, JSON.stringify(on)); } catch (e) { /* private mode */ }
      if (clear) { clear.hidden = !on.length; }
    };
    boxes.forEach(function (b, i) {
      b.checked = saved.indexOf(i) !== -1;
      b.addEventListener('change', store);
    });
    if (clear) {
      clear.addEventListener('click', function () { boxes.forEach(function (b) { b.checked = false; }); store(); });
      clear.hidden = !boxes.some(function (b) { return b.checked; });
    }

    // Steps: tap one to mark it done.
    $$('[data-sr-steps] li').forEach(function (li) {
      li.addEventListener('click', function () { li.classList.toggle('is-done'); });
    });

    cookMode(data.method || []);

    $$('[data-sr-print]').forEach(function (b) {
      b.hidden = false;
      b.addEventListener('click', function () { window.print(); });
    });

    // Recipe structured data, for search engines, from the same fields.
    var ld = {
      '@context': 'https://schema.org',
      '@type': 'Recipe',
      name: meta.name || document.title,
      image: meta.image ? [meta.image] : undefined,
      datePublished: meta.published || undefined,
      recipeYield: data.servings ? String(data.servings) : undefined,
      prepTime: data.prep_time ? 'PT' + data.prep_time + 'M' : undefined,
      cookTime: data.cook_time ? 'PT' + data.cook_time + 'M' : undefined,
      totalTime: (data.prep_time || data.cook_time) ? 'PT' + (num(data.prep_time) + num(data.cook_time)) + 'M' : undefined,
      recipeCategory: data.course || undefined,
      recipeCuisine: data.cuisine || undefined,
      recipeIngredient: (data.ingredients || []).filter(function (l) { return !/:\s*$/.test(l); }),
      recipeInstructions: (data.method || []).map(function (t) { return {'@type': 'HowToStep', text: t}; }),
      suitableForDiet: [data.vegan && 'https://schema.org/VeganDiet', data.vegetarian && 'https://schema.org/VegetarianDiet', data.gluten_free && 'https://schema.org/GlutenFreeDiet'].filter(Boolean)
    };
    var s = document.createElement('script');
    s.type = 'application/ld+json';
    s.textContent = JSON.stringify(ld);
    document.head.appendChild(s);
  }

  function cookMode(steps) {
    var dialog = $('[data-sr-cook-dialog]');
    var openers = $$('[data-sr-cook]');
    if (!dialog || !steps.length || typeof dialog.showModal !== 'function') { return; }
    var at = 0;
    var lock = null;
    var stepEl = $('[data-sr-cook-step]', dialog);
    var progress = $('[data-sr-cook-progress]', dialog);
    var dots = $('[data-sr-cook-dots]', dialog);
    var prev = $('[data-sr-cook-prev]', dialog);
    var next = $('[data-sr-cook-next]', dialog);
    steps.forEach(function () { dots.appendChild(document.createElement('i')); });
    function paint() {
      stepEl.textContent = steps[at];
      progress.textContent = 'Step ' + (at + 1) + ' of ' + steps.length;
      $$('i', dots).forEach(function (d, i) { d.classList.toggle('is-on', i === at); });
      prev.disabled = at === 0;
      next.textContent = at === steps.length - 1 ? 'Done ✓' : 'Next →';
    }
    function go(by) {
      if (at + by >= steps.length) { dialog.close(); return; }
      at = Math.max(0, at + by);
      paint();
    }
    openers.forEach(function (b) {
      b.hidden = false;
      b.addEventListener('click', function () {
        at = 0;
        paint();
        dialog.showModal();
        if (navigator.wakeLock) { navigator.wakeLock.request('screen').then(function (l) { lock = l; }).catch(function () {}); }
      });
    });
    prev.addEventListener('click', function () { go(-1); });
    next.addEventListener('click', function () { go(1); });
    $('[data-sr-cook-close]', dialog).addEventListener('click', function () { dialog.close(); });
    dialog.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowRight') { go(1); }
      if (e.key === 'ArrowLeft') { go(-1); }
    });
    dialog.addEventListener('close', function () { if (lock) { lock.release().catch(function () {}); lock = null; } });
  }

  function start() {
    chrome();
    dials();
    browse();
    season();
    recipe();
  }

  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', start); } else { start(); }
})();
