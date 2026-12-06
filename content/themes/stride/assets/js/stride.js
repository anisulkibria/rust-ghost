/* Stride — the theme's one script. Everything it touches works without it
 * (links, the store's forms, the sort select); this adds:
 *   - the phone menu and header measurements;
 *   - on cards: colourway thumbnails that swap the photo, and the size run
 *     that adds a size to the bag in the background;
 *   - Favourites (localStorage), quick view, tabs, rails;
 *   - on listings: sidebar filters built from the cards (size, colour,
 *     category, label, price, stock), Hide filters, pieces per row, the
 *     featured tile, "Load more";
 *   - on a product: colourway photos, the fit finder, zoom, full screen,
 *     the size guide, sharing and recently viewed. */
(function () {
  'use strict';

  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var cfgEl = $('[data-st-config]');
  var cfg = cfgEl ? cfgEl.dataset : {};
  var LOCALE = (cfg.locale || 'en').replace('_', '-');
  var CURRENCY = (cfg.currency || 'USD').toUpperCase();
  var SYSTEM = (cfg.sizeSystem || 'EU').toUpperCase();
  var fmt, minor = 100;
  try {
    fmt = new Intl.NumberFormat(LOCALE, { style: 'currency', currency: CURRENCY, maximumFractionDigits: 0 });
    minor = Math.pow(10, new Intl.NumberFormat('en', { style: 'currency', currency: CURRENCY }).resolvedOptions().minimumFractionDigits);
  } catch (e) { fmt = { format: function (n) { return CURRENCY + ' ' + Math.round(n).toLocaleString(); } }; }
  function money(cents) { return fmt.format(cents / minor); }

  function toast(html) {
    var t = $('.st-toast');
    if (!t) return;
    t.innerHTML = html; t.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(function () { t.hidden = true; }, 3200);
  }
  function esc(s) { var d = document.createElement('div'); d.textContent = s; return d.innerHTML; }

  /* ------------------------------------------------------------- header */
  var head = $('[data-st-head]');
  function measure() {
    if (!head) return;
    var util = $('.st-util'), bar = $('.st-announce');
    var h = head.offsetHeight;
    document.documentElement.style.setProperty('--head-h', h + 'px');
    document.documentElement.style.setProperty('--hero-off', (h + (util ? util.offsetHeight : 0) + (bar ? bar.offsetHeight : 0)) + 'px');
  }
  measure();
  window.addEventListener('resize', measure);
  var menu = $('[data-st-menu]'), scrim = $('.st-scrim');
  function setMenu(open) {
    if (!menu) return;
    menu.classList.toggle('is-open', open);
    if (scrim) scrim.hidden = !open;
    $$('.st-head__burger').forEach(function (b) { b.setAttribute('aria-expanded', String(open)); });
    document.body.style.overflow = open ? 'hidden' : '';
  }
  $$('[data-st-menu-toggle]').forEach(function (b) { b.addEventListener('click', function () { setMenu(!menu.classList.contains('is-open')); }); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && menu && menu.classList.contains('is-open')) setMenu(false); });

  /* ------------------------------------------------------- colour names */
  var SW = {
    black: '#141414', white: '#f6f6f4', ivory: '#efe9dc', cream: '#ece3cf', bone: '#e6dfd0', sail: '#ede6d6', sand: '#d8c4a2', khaki: '#b1a27b',
    grey: '#9a9da3', gray: '#9a9da3', smoke: '#8c8f95', charcoal: '#3a3c40', graphite: '#4a4d52', silver: '#c5c8cc', 'wolf grey': '#b6b9bd',
    red: '#d22f27', crimson: '#b0202d', burgundy: '#6c1d2a', coral: '#ef7b62', orange: '#f07a2b', volt: '#d7f04a', yellow: '#f2c94c', gum: '#c9a27c',
    tan: '#b98552', camel: '#c19a6b', brown: '#6b4a33', chocolate: '#4a2f22', cognac: '#9a4e22', olive: '#6b7148', sage: '#9caf88', green: '#2f8a57',
    forest: '#1f4d3a', teal: '#2b7a7a', mint: '#a8dcc5', blue: '#2f5fd0', cobalt: '#1f3fe0', navy: '#1c2747', sky: '#9cc6ea', 'royal blue': '#2747c9',
    purple: '#6a3fa0', lilac: '#bfa9de', pink: '#f1a6c0', blush: '#e8bdb3', rose: '#d08c8a', nude: '#dcb49a', beige: '#d9c7a8', taupe: '#8b7d6f',
    multi: 'conic-gradient(#d22f27, #f2c94c, #2f8a57, #1f3fe0, #d22f27)', multicolour: 'conic-gradient(#d22f27, #f2c94c, #2f8a57, #1f3fe0, #d22f27)'
  };
  function swatch(name) {
    var n = String(name || '').trim().toLowerCase();
    if (SW[n]) return SW[n];
    var words = n.split(/[\s/-]+/).reverse();
    for (var i = 0; i < words.length; i++) if (SW[words[i]]) return SW[words[i]];
    return null;
  }

  /* ------------------------------------------------------ card behaviour */
  function cards(root) {
    // colourway thumbnails swap the card's photo; "+n" for the rest
    $$('.st-card__ways', root).forEach(function (ul) {
      if (ul.dataset.ready) return;
      ul.dataset.ready = '1';
      var total = parseInt(ul.dataset.total, 10) || 0, shown = $$('li', ul).length;
      if (total > shown) { var li = document.createElement('li'); li.className = 'st-card__more'; li.textContent = '+' + (total - shown); ul.appendChild(li); }
      var card = ul.closest('[data-st-card]'), img = $('[data-st-card-img]', card);
      $$('[data-st-way]', ul).forEach(function (b) {
        b.addEventListener('mouseenter', pick); b.addEventListener('click', pick);
        function pick() {
          if (!img) return;
          img.src = b.dataset.stWay;
          card.classList.toggle('is-swapped', !b.parentNode.matches(':first-child'));
          $$('[data-st-way]', ul).forEach(function (x) { x.classList.toggle('on', x === b); });
        }
      });
    });
  }
  cards(document);

  // A tap on a size adds it to the bag here, without leaving the page.
  function cartCount() {
    var link = $('[data-vs-cart-link]'), badge = $('[data-vs-cart-count]');
    var url = cfgEl && document.querySelector('script[data-count-url]');
    var src = url ? url.getAttribute('data-count-url') : null;
    if (!src || !badge) return;
    fetch(src, { credentials: 'same-origin', cache: 'no-store' }).then(function (r) { return r.json(); }).then(function (j) {
      badge.textContent = j.count; badge.hidden = !j.count;
      if (link) link.setAttribute('aria-label', 'Bag, ' + j.count + ' items');
    }).catch(function () {});
  }
  document.addEventListener('click', function (e) {
    var a = e.target.closest('.st-run__size');
    if (!a || a.classList.contains('is-out')) return;
    var card = a.closest('[data-st-card]'), add = card && card.dataset.add;
    if (!add || !window.fetch) return;
    e.preventDefault();
    a.classList.add('is-adding');
    var body = new URLSearchParams({ variant_id: a.dataset.variant, qty: '1' });
    fetch(add, { method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: body.toString() })
      .then(function (r) {
        if (!r.ok) throw new Error();
        var bag = $('[data-vs-cart-link]');
        toast('Added ' + esc(card.dataset.title) + ', size ' + esc(a.dataset.size) + (bag ? ' <a href="' + bag.getAttribute('href') + '">View bag</a>' : ''));
        cartCount();
      })
      .catch(function () { location.href = a.href; })
      .then(function () { a.classList.remove('is-adding'); });
  });

  /* --------------------------------------------------------- favourites */
  var KEY = 'stride-favourites';
  function saved() { try { return JSON.parse(localStorage.getItem(KEY)) || []; } catch (e) { return []; } }
  function store(list) { try { localStorage.setItem(KEY, JSON.stringify(list.slice(0, 80))); } catch (e) { /* private mode */ } }
  function pieceOf(el) { var d = el.dataset; return { h: d.handle, t: d.title, u: d.url, i: d.image, p: d.price }; }
  function syncFav() {
    var list = saved();
    $$('[data-st-wish-count]').forEach(function (b) { b.textContent = list.length; b.hidden = !list.length; });
    $$('[data-st-wish-toggle]').forEach(function (btn) {
      var owner = btn.closest('[data-st-card], [data-st-product]');
      if (!owner) return;
      var on = list.some(function (x) { return x.h === owner.dataset.handle; });
      btn.setAttribute('aria-pressed', String(on));
      var label = $('[data-st-fav-label]', btn); if (label) label.textContent = on ? 'Favourited' : 'Favourite';
    });
    var ul = $('[data-st-wish-list]');
    if (!ul) return;
    ul.innerHTML = '';
    list.forEach(function (x) {
      var li = document.createElement('li');
      li.innerHTML = '<a><img alt="" loading="lazy"></a><a><b></b><span></span></a><button type="button" class="st-icon" aria-label="Remove"><svg class="st-i" aria-hidden="true"><use href="#s-close"/></svg></button>';
      $$('a', li).forEach(function (a) { a.href = x.u; });
      if (x.i) $('img', li).src = x.i; else $('img', li).remove();
      $('b', li).textContent = x.t; $('span', li).textContent = x.p || '';
      $('button', li).addEventListener('click', function () { store(saved().filter(function (y) { return y.h !== x.h; })); syncFav(); });
      ul.appendChild(li);
    });
  }
  document.addEventListener('click', function (e) {
    var btn = e.target.closest('[data-st-wish-toggle]');
    if (!btn) return;
    var owner = btn.closest('[data-st-card], [data-st-product]');
    if (!owner) return;
    var p = pieceOf(owner), list = saved();
    if (list.some(function (x) { return x.h === p.h; })) { store(list.filter(function (x) { return x.h !== p.h; })); toast('Removed from Favourites'); }
    else { list.unshift(p); store(list); toast('Added to Favourites'); }
    syncFav();
  });
  syncFav();
  window.addEventListener('storage', function (e) { if (e.key === KEY) syncFav(); });
  var fav = $('[data-st-wish]');
  $$('[data-st-wish-open]').forEach(function (b) { b.addEventListener('click', function () { if (fav && fav.showModal) fav.showModal(); }); });
  $$('dialog').forEach(function (d) { d.addEventListener('click', function (e) { if (e.target === d || e.target.closest('[data-st-close]')) d.close(); }); });

  /* --------------------------------------------------------- quick view */
  var qv = $('[data-st-qv]');
  document.addEventListener('click', function (e) {
    var b = e.target.closest('[data-st-quick]');
    if (!b) return;
    var card = b.closest('[data-st-card]'), d = card.dataset;
    if (!qv || !qv.showModal) { location.href = d.url; return; }
    var img = $('[data-qv-img]', qv), thumbs = $('[data-qv-thumbs]', qv);
    img.src = d.image || ''; img.alt = d.title; thumbs.innerHTML = '';
    (d.images || '').split('|').filter(Boolean).forEach(function (src, i) {
      var t = document.createElement('button'); t.type = 'button'; t.className = i ? '' : 'on'; t.setAttribute('aria-label', 'Photo ' + (i + 1));
      t.innerHTML = '<img alt="">'; t.firstChild.src = src;
      t.addEventListener('click', function () { img.src = src; $$('button', thumbs).forEach(function (x) { x.classList.toggle('on', x === t); }); });
      thumbs.appendChild(t);
    });
    if (thumbs.children.length < 2) thumbs.innerHTML = '';
    $('[data-qv-type]', qv).textContent = d.type || '';
    $('[data-qv-title]', qv).textContent = d.title;
    $('[data-qv-price]', qv).textContent = d.price;
    $('[data-qv-compare]', qv).textContent = d.compare || '';
    $('[data-qv-excerpt]', qv).textContent = d.excerpt || '';
    $('[data-qv-sizes]', qv).textContent = '';
    var form = $('[data-qv-form]', qv);
    form.hidden = !(d.variant && d.add && d.out !== '1');
    form.action = d.add || '';
    $('[data-qv-variant]', qv).value = d.variant || '';
    var link = $('[data-qv-link]', qv); link.href = d.url; link.textContent = form.hidden ? 'Choose options' : 'See full details';
    qv.showModal();
  });

  /* ----------------------------------------------------- tabs and rails */
  function tablist(list, onpick) {
    var tabs = $$('[role=tab]', list);
    function pick(tab, focus) {
      tabs.forEach(function (t) { var on = t === tab; t.setAttribute('aria-selected', String(on)); t.tabIndex = on ? 0 : -1; });
      if (focus) tab.focus();
      onpick(tab);
    }
    tabs.forEach(function (t, i) {
      t.addEventListener('click', function () { pick(t); });
      t.addEventListener('keydown', function (e) {
        var j = e.key === 'ArrowRight' ? i + 1 : e.key === 'ArrowLeft' ? i - 1 : null;
        if (j === null) return;
        e.preventDefault(); pick(tabs[(j + tabs.length) % tabs.length], true);
      });
    });
  }
  $$('[data-st-picks]').forEach(function (sec) {
    var list = $('[role=tablist]', sec);
    if (!list) return;
    tablist(list, function (tab) {
      $$('[role=tab]', list).forEach(function (t) { var p = document.getElementById(t.getAttribute('aria-controls')); if (p) p.hidden = t !== tab; });
    });
  });
  $$('[data-st-rail]').forEach(function (rail) {
    var sec = rail.closest('section'), prev = $('[data-st-rail-prev]', sec), next = $('[data-st-rail-next]', sec);
    function step(dir) { rail.scrollBy({ left: dir * rail.clientWidth * 0.9, behavior: 'smooth' }); }
    if (prev) prev.addEventListener('click', function () { step(-1); });
    if (next) next.addEventListener('click', function () { step(1); });
  });

  /* ------------------------------------------------------------ listing */
  var list = $('[data-st-listing]');
  if (list) listing(list);

  function listing(root) {
    var grid = $('[data-st-grid]', root), panel = $('[data-st-filters]', root), bar = $('[data-st-bar]', root);
    if (!grid || !panel) return;
    var stock = $('[data-st-instock]', panel), toggle = $('[data-st-filters-toggle]', bar), label = toggle && $('[data-st-filters-label]', toggle);
    var KEYS = ['sizes', 'colors', 'type', 'label'];
    var state = { sizes: [], colors: [], type: [], label: [], min: null, max: null, instock: false };
    var range = { lo: 0, hi: 0 };
    var phone = matchMedia('(max-width: 1000px)');

    function all() { return $$('[data-st-card]', grid); }
    function vals(c, k) { var v = c.dataset[k] || ''; return (k === 'colors' || k === 'sizes') ? v.split('|').filter(Boolean) : (v ? [v] : []); }
    function cents(c) { return parseInt(c.dataset.cents, 10) || 0; }
    function matches(c, skip) {
      if (skip !== 'price' && state.min != null && cents(c) < state.min) return false;
      if (skip !== 'price' && state.max != null && cents(c) > state.max) return false;
      if (state.instock && c.dataset.out === '1') return false;
      return KEYS.every(function (k) {
        if (k === skip || !state[k].length) return true;
        var have = vals(c, k);
        return state[k].some(function (v) { return have.indexOf(v) > -1; });
      });
    }
    function filtering() { return KEYS.some(function (k) { return state[k].length; }) || state.min != null || state.max != null || state.instock; }

    var ORDER = ['XXS', 'XS', 'S', 'M', 'L', 'XL', 'XXL', 'One size'];
    function sortVals(key, names) {
      if (key === 'sizes') return names.sort(function (a, b) {
        var i = ORDER.indexOf(a), j = ORDER.indexOf(b);
        if (i > -1 || j > -1) return (i < 0 ? 99 : i) - (j < 0 ? 99 : j);
        return parseFloat(a) - parseFloat(b) || a.localeCompare(b);
      });
      return names.sort();
    }
    function facet(key) {
      var box = $('[data-facet="' + key + '"]', panel), opts = box && $('[data-opts]', box);
      if (!opts) return;
      var counts = {};
      all().forEach(function (c) { if (matches(c, key)) vals(c, key).forEach(function (v) { counts[v] = (counts[v] || 0) + 1; }); });
      var names = sortVals(key, Object.keys(all().reduce(function (m, c) { vals(c, key).forEach(function (v) { m[v] = 1; }); return m; }, {})));
      box.hidden = names.length < (key === 'type' || key === 'label' ? 2 : 1);
      opts.innerHTML = '';
      names.forEach(function (v) {
        var lab = document.createElement('label'), on = state[key].indexOf(v) > -1;
        if (key === 'sizes') { lab.className = 'st-sz'; lab.innerHTML = '<input type="checkbox"><span></span>'; lab.children[1].textContent = v; }
        else if (key === 'colors') {
          lab.className = 'st-sw'; lab.innerHTML = '<input type="checkbox"><span></span><span></span>';
          var col = swatch(v); if (col) lab.children[1].style.setProperty('--sw', col);
          lab.children[2].textContent = v;
        } else { lab.className = 'st-check'; lab.innerHTML = '<input type="checkbox"><span></span><small></small>'; lab.children[1].textContent = v; lab.children[2].textContent = counts[v] || 0; }
        var input = lab.firstChild;
        input.checked = on;
        if (!counts[v] && !on) lab.style.opacity = '.4';
        input.addEventListener('change', function () {
          var arr = state[key];
          if (input.checked) arr.push(v); else arr.splice(arr.indexOf(v), 1);
          apply(key);
        });
        opts.appendChild(lab);
      });
      badge(box, state[key].length);
    }
    function badge(box, n) { var b = $('.st-facet__n', box); if (b) { b.textContent = n; b.hidden = !n; } }
    function priceFacet() {
      var box = $('[data-facet="price"]', panel), opts = $('[data-opts]', box);
      var prices = all().map(cents), lo = Math.min.apply(null, prices), hi = Math.max.apply(null, prices);
      box.hidden = !(hi > lo);
      if (box.hidden) return;
      var stepv = Math.max(minor, Math.pow(10, Math.floor(Math.log10(Math.max(hi - lo, 1))) - 1));
      range.lo = Math.floor(lo / stepv) * stepv; range.hi = Math.ceil(hi / stepv) * stepv;
      opts.innerHTML = '<div class="st-range"><div class="st-range__track"><span class="st-range__fill"></span><input type="range" aria-label="Lowest price"><input type="range" aria-label="Highest price"></div><p class="st-range__out"><output></output><output></output></p></div>';
      var ins = $$('input', opts), outs = $$('output', opts), fill = $('.st-range__fill', opts);
      ins.forEach(function (i) { i.min = range.lo; i.max = range.hi; i.step = stepv; });
      ins[0].value = state.min == null ? range.lo : state.min; ins[1].value = state.max == null ? range.hi : state.max;
      function draw() {
        var a = +ins[0].value, b = +ins[1].value, span = (range.hi - range.lo) || 1;
        outs[0].textContent = money(a); outs[1].textContent = money(b);
        fill.style.left = ((a - range.lo) / span * 100) + '%'; fill.style.right = (100 - (b - range.lo) / span * 100) + '%';
      }
      ins.forEach(function (i, k) {
        i.addEventListener('input', function () {
          if (+ins[0].value > +ins[1].value) ins[k].value = ins[1 - k].value;
          state.min = +ins[0].value > range.lo ? +ins[0].value : null;
          state.max = +ins[1].value < range.hi ? +ins[1].value : null;
          draw(); apply('price');
        });
      });
      draw();
      badge(box, state.min != null || state.max != null ? 1 : 0);
    }
    function chips() {
      var ul = $('[data-st-active]', root); ul.innerHTML = '';
      function chip(text, clear) {
        var li = document.createElement('li'), b = document.createElement('button');
        b.type = 'button'; b.textContent = text; b.setAttribute('aria-label', 'Remove ' + text);
        b.addEventListener('click', function () { clear(); build(); apply(); });
        li.appendChild(b); ul.appendChild(li);
      }
      KEYS.forEach(function (k) { state[k].forEach(function (v) { chip(k === 'sizes' ? 'Size ' + v : v, function () { state[k].splice(state[k].indexOf(v), 1); }); }); });
      if (state.min != null || state.max != null) chip(money(state.min == null ? range.lo : state.min) + ' to ' + money(state.max == null ? range.hi : state.max), function () { state.min = state.max = null; });
      if (state.instock) chip('In stock', function () { state.instock = false; stock.checked = false; });
    }
    function feature() {
      // the first featured product spans two columns while nothing is filtered
      all().forEach(function (c) { c.classList.remove('is-feature'); });
      if (filtering() || phone.matches) return;
      var f = all().filter(function (c) { return c.dataset.featured === '1' && !c.hidden; })[0];
      if (f) f.classList.add('is-feature');
    }
    function apply(keep) {
      var shown = 0;
      all().forEach(function (c) { var ok = matches(c); c.hidden = !ok; if (ok) shown++; });
      $$('[data-st-shown]', root).forEach(function (s) { s.textContent = shown; });
      $('[data-st-nomatch]', root).hidden = shown > 0;
      KEYS.forEach(function (k) { if (k !== keep) facet(k); else badge($('[data-facet="' + k + '"]', panel), state[k].length); });
      if (keep === 'price') badge($('[data-facet="price"]', panel), state.min != null || state.max != null ? 1 : 0);
      chips(); feature();
    }
    function build() { KEYS.forEach(facet); priceFacet(); }
    if (stock) stock.addEventListener('change', function () { state.instock = stock.checked; apply(); });
    $$('[data-st-clear]', root).forEach(function (b) { b.addEventListener('click', function () { state = { sizes: [], colors: [], type: [], label: [], min: null, max: null, instock: false }; if (stock) stock.checked = false; build(); apply(); }); });

    /* Hide filters (wide screens) / Filter sheet (phones) */
    panel.hidden = false;
    if (toggle) {
      toggle.hidden = false;
      var collapsed = localStorage.getItem('stride-filters') === 'hidden';
      var sync = function () {
        if (phone.matches) { label.textContent = 'Filter'; toggle.setAttribute('aria-expanded', String(panel.classList.contains('is-open'))); return; }
        root.classList.toggle('is-collapsed', collapsed);
        label.textContent = collapsed ? 'Show filters' : 'Hide filters';
        toggle.setAttribute('aria-expanded', String(!collapsed));
      };
      toggle.addEventListener('click', function () {
        if (phone.matches) { panel.classList.add('is-open'); document.body.style.overflow = 'hidden'; sync(); return; }
        collapsed = !collapsed;
        try { localStorage.setItem('stride-filters', collapsed ? 'hidden' : 'shown'); } catch (e) { /* ignore */ }
        sync();
      });
      $$('[data-st-filters-close]', panel).forEach(function (b) { b.addEventListener('click', function () { panel.classList.remove('is-open'); document.body.style.overflow = ''; sync(); }); });
      (phone.addEventListener ? phone.addEventListener('change', function () { sync(); feature(); }) : null);
      sync();
    }
    var density = $('[data-st-density]', bar);
    if (density) {
      density.hidden = false;
      var cols = function (n) { grid.style.setProperty('--cols', n); $$('button', density).forEach(function (b) { b.setAttribute('aria-pressed', String(+b.dataset.cols === n)); }); };
      var savedCols = parseInt(localStorage.getItem('stride-cols'), 10);
      if (savedCols >= 2 && savedCols <= 4) cols(savedCols);
      density.addEventListener('click', function (e) {
        var b = e.target.closest('button[data-cols]'); if (!b) return;
        cols(+b.dataset.cols); try { localStorage.setItem('stride-cols', b.dataset.cols); } catch (err) { /* ignore */ }
      });
    }
    build(); apply();

    var pager = $('[data-st-pager]', root), next = pager && $('[data-st-next]', pager);
    if (pager) pager.classList.add('is-js');
    if (next) next.addEventListener('click', function (e) {
      e.preventDefault();
      if (next.getAttribute('aria-busy') === 'true') return;
      next.setAttribute('aria-busy', 'true'); next.textContent = 'Loading…';
      fetch(next.href, { credentials: 'same-origin' }).then(function (r) { return r.text(); }).then(function (html) {
        var doc = new DOMParser().parseFromString(html, 'text/html');
        $$('[data-st-grid] [data-st-card]', doc).forEach(function (c) { grid.appendChild(document.importNode(c, true)); });
        cards(grid); syncFav();
        var p = $('[data-st-progress]', pager); if (p) p.style.setProperty('--p', all().length);
        var more = $('[data-st-next]', doc);
        if (more) { next.href = more.href; next.textContent = 'Load more'; next.removeAttribute('aria-busy'); } else next.remove();
        build(); apply();
      }).catch(function () { location.href = next.href; });
    });
  }

  /* ------------------------------------------------------------ product */
  var pdp = $('[data-st-product]');
  if (pdp) product(pdp);

  // Foot length (cm) to a shoe size: the last is about 1.5 cm longer than
  // the foot, and a Paris point is 2/3 cm.
  function sizeFor(cm, system) {
    var eu = (cm + 1.5) * 1.5;
    // US men's and UK sizes sit about 33 and 34 below EU
    if (system === 'US') return Math.round((eu - 33) * 2) / 2;
    if (system === 'UK') return Math.round((eu - 34) * 2) / 2;
    return Math.round(eu * 2) / 2;
  }

  function product(root) {
    // colourways as photos: the Colour option's values become pictures
    var ways = {};
    (root.dataset.ways || '').split('||').filter(Boolean).forEach(function (pair) { var p = pair.split('::'); if (p[1]) ways[p[0]] = p[1]; });
    $$('.st-opt[data-name]', root).forEach(function (fs) {
      var faces = $$('[data-sw]', fs);
      if (!/colou?r|finish/i.test(fs.dataset.name)) return;
      if (faces.every(function (f) { return ways[f.dataset.sw]; }) && Object.keys(ways).length > 1) {
        fs.classList.add('st-opt--ways');
        faces.forEach(function (f) { f.style.setProperty('--way', 'url("' + ways[f.dataset.sw].replace(/"/g, '') + '")'); f.parentNode.title = f.dataset.sw; });
      } else if (faces.every(function (f) { return swatch(f.dataset.sw); })) {
        fs.classList.add('st-opt--swatch');
        faces.forEach(function (f) { f.style.setProperty('--sw', swatch(f.dataset.sw)); f.parentNode.title = f.dataset.sw; });
      }
    });

    // the store's script names the button "Add to cart"; here it is a bag
    var add = $('#vs-add');
    if (add) {
      var bagify = function () { if (/add to cart/i.test(add.textContent)) add.textContent = 'Add to bag'; };
      new MutationObserver(bagify).observe(add, { childList: true });
      bagify();
    }

    // the fit finder
    var finder = $('[data-st-finder]', root), foot = $('[data-st-foot]', root), out = $('[data-st-finder-out]', root);
    $$('[data-st-finder-open]', root).forEach(function (b) {
      b.addEventListener('click', function () { if (!finder) return; finder.hidden = !finder.hidden; if (!finder.hidden) foot.focus(); });
    });
    if (foot) foot.addEventListener('input', function () {
      var cm = parseFloat(foot.value), sizes = $$('.st-opt[data-name="Size" i] .st-pill', root);
      sizes.forEach(function (p) { p.classList.remove('is-suggested'); });
      if (!(cm >= 10 && cm <= 35)) { out.textContent = 'Enter a length between 10 and 35 cm.'; return; }
      var fit = (root.dataset.fit || '').toLowerCase();
      var want = sizeFor(cm, SYSTEM) + (/small/.test(fit) ? 0.5 : /large|big/.test(fit) ? -0.5 : 0);
      var best = null, gap = Infinity;
      sizes.forEach(function (p) {
        var n = parseFloat(String($('input', p).value).replace(/[^0-9.]/g, ''));
        if (isNaN(n)) return;
        var g = Math.abs(n - want) + (p.classList.contains('na') ? 0.01 : 0);
        if (g < gap) { gap = g; best = p; }
      });
      if (!best || gap > 1.5) { out.innerHTML = 'For a ' + cm + ' cm foot we suggest <b>' + SYSTEM + ' ' + want + '</b>, which this shoe does not come in.'; return; }
      best.classList.add('is-suggested');
      var v = $('input', best).value;
      out.innerHTML = 'We suggest <b>' + SYSTEM + ' ' + esc(v) + '</b>' + (/small/.test(fit) ? ', half a size up because it runs small.' : /large|big/.test(fit) ? ', half a size down because it runs large.' : '.') + (best.classList.contains('na') ? ' It is sold out right now.' : ' Tap it to choose it.');
    });

    var main = $('#vs-main-img'), fig = $('[data-st-zoom]', root);
    if (fig && main && matchMedia('(hover: hover) and (pointer: fine)').matches) {
      fig.addEventListener('mousemove', function (e) {
        var r = fig.getBoundingClientRect();
        fig.style.setProperty('--zx', ((e.clientX - r.left) / r.width * 100) + '%');
        fig.style.setProperty('--zy', ((e.clientY - r.top) / r.height * 100) + '%');
      });
      fig.addEventListener('mouseenter', function () { fig.classList.add('is-zoom'); });
      fig.addEventListener('mouseleave', function () { fig.classList.remove('is-zoom'); });
    }
    var lb = $('[data-st-lightbox-box]', root);
    if (lb && lb.showModal) {
      var tpl = $('template[data-st-lb-list]', lb);
      var srcs = tpl ? $$('i', tpl.content).map(function (i) { return i.dataset.src; }) : [];
      var at = 0, big = $('[data-st-lb-img]', lb), count = $('[data-st-lb-count]', lb);
      var showAt = function (i) { if (!srcs.length) return; at = (i + srcs.length) % srcs.length; big.src = srcs[at]; count.textContent = (at + 1) + ' of ' + srcs.length; };
      var current = function () { var i = main ? srcs.indexOf(main.getAttribute('src')) : 0; return i < 0 ? 0 : i; };
      $$('[data-st-lb-step]', lb).forEach(function (b) { b.hidden = srcs.length < 2; b.addEventListener('click', function () { showAt(at + parseInt(b.dataset.stLbStep, 10)); }); });
      lb.addEventListener('keydown', function (e) { if (e.key === 'ArrowRight') showAt(at + 1); if (e.key === 'ArrowLeft') showAt(at - 1); });
      $$('[data-st-lightbox]', root).forEach(function (b) { b.addEventListener('click', function (e) { e.stopPropagation(); showAt(current()); lb.showModal(); }); });
      if (fig) fig.addEventListener('click', function (e) { if (!e.target.closest('button')) { showAt(current()); lb.showModal(); } });
    }
    var guide = $('[data-st-guide]', root);
    $$('[data-st-guide-open]', root).forEach(function (b) { b.addEventListener('click', function () { if (guide && guide.showModal) guide.showModal(); }); });
    var share = $('[data-st-share]', root);
    if (share) share.addEventListener('click', function () {
      var data = { title: root.dataset.title, url: location.href.split('?')[0] };
      if (navigator.share) { navigator.share(data).catch(function () {}); return; }
      if (navigator.clipboard) navigator.clipboard.writeText(data.url).then(function () { toast('Link copied'); });
    });
    var RKEY = 'stride-recent', recent = [];
    try { recent = JSON.parse(localStorage.getItem(RKEY)) || []; } catch (e) { recent = []; }
    var me = pieceOf(root), others = recent.filter(function (x) { return x.h !== me.h; });
    try { localStorage.setItem(RKEY, JSON.stringify([me].concat(others).slice(0, 12))); } catch (e) { /* ignore */ }
    var rsec = $('[data-st-recent]', root), rul = $('[data-st-recent-list]', root);
    if (rsec && rul && others.length) {
      others.slice(0, 6).forEach(function (x) {
        var li = document.createElement('li');
        li.innerHTML = '<a><img alt="" loading="lazy"><b></b><span></span></a>';
        $('a', li).href = x.u; if (x.i) $('img', li).src = x.i; else $('img', li).remove();
        $('b', li).textContent = x.t; $('span', li).textContent = x.p || '';
        rul.appendChild(li);
      });
      rsec.hidden = false;
    }
  }
})();
