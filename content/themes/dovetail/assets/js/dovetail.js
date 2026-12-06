/* Dovetail — the theme's one script. Everything it touches works without
 * it (links, the store's forms, the sort select); this adds:
 *   - money and monthly prices (EMI) in the store's currency;
 *   - Saved pieces (localStorage) and the quick view;
 *   - rails, tabs, the phone menu;
 *   - category filters built from the cards, and "Show more";
 *   - on a product: swatches, quantity, Buy now, zoom, lightbox, share,
 *     measured drawings, "Will it fit?" and recently viewed. */
(function () {
  'use strict';

  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var NS = 'http://www.w3.org/2000/svg';
  var cfgEl = $('[data-dt-config]');
  var cfg = cfgEl ? cfgEl.dataset : {};
  var UNIT = cfg.units === 'in' ? 'in' : 'cm';
  var CM = UNIT === 'in' ? 2.54 : 1;            // one unit, in centimetres
  var WALK = UNIT === 'in' ? 30 : 75;           // room to walk past furniture
  var EMI = parseInt(cfg.emi, 10) || 0;
  var LOCALE = (cfg.locale || 'en').replace('_', '-');
  var CURRENCY = (cfg.currency || 'USD').toUpperCase();

  /* ---------------------------------------------------------------- money */
  var fmt, minor = 100;
  try {
    fmt = new Intl.NumberFormat(LOCALE, { style: 'currency', currency: CURRENCY, maximumFractionDigits: 0 });
    minor = Math.pow(10, new Intl.NumberFormat('en', { style: 'currency', currency: CURRENCY }).resolvedOptions().minimumFractionDigits);
  } catch (e) { fmt = { format: function (n) { return CURRENCY + ' ' + Math.round(n).toLocaleString(); } }; }
  function money(cents) { return fmt.format(cents / minor); }
  function monthly(cents) { return EMI > 0 && cents > 0 ? money(Math.ceil(cents / EMI)) : ''; }

  function toast(text) {
    var t = $('.dt-toast');
    if (!t) return;
    t.textContent = text; t.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(function () { t.hidden = true; }, 2600);
  }

  /* -------------------------------------------------- header and menu */
  var head = $('[data-dt-head]');
  function measure() {
    if (!head) return;
    var service = $('.dt-service');
    var h = head.offsetHeight;
    document.documentElement.style.setProperty('--head-h', h + 'px');
    document.documentElement.style.setProperty('--hero-off', (h + (service ? service.offsetHeight : 0)) + 'px');
  }
  measure();
  window.addEventListener('resize', measure);

  var menu = $('[data-dt-menu]');
  var scrim = $('.dt-scrim');
  function setMenu(open) {
    if (!menu) return;
    menu.classList.toggle('is-open', open);
    if (scrim) scrim.hidden = !open;
    $$('.dt-head__burger').forEach(function (b) { b.setAttribute('aria-expanded', String(open)); });
    document.body.style.overflow = open ? 'hidden' : '';
    if (open) { var f = $('a, input, button', menu); if (f) f.focus(); }
  }
  $$('[data-dt-menu-toggle]').forEach(function (b) {
    b.addEventListener('click', function () { setMenu(!menu.classList.contains('is-open')); });
  });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && menu && menu.classList.contains('is-open')) setMenu(false); });

  /* ------------------------------------------------- sizes on cards */
  if (UNIT === 'in') document.documentElement.style.setProperty('--fp', (0.16 * 2.54) + 'px');
  $$('[data-dt-dims]').forEach(function (s) { s.textContent = s.textContent.trim() + ' ' + UNIT; });
  $$('[data-dt-len]').forEach(function (d) { d.textContent = d.dataset.dtLen + ' ' + UNIT; });
  $$('[data-dt-unit-name]').forEach(function (s) { s.textContent = UNIT === 'in' ? 'inches' : 'cm'; });
  $$('[data-dt-unit-short]').forEach(function (s) { s.textContent = UNIT; });

  function paintEmi(root) {
    if (!EMI) return;
    $$('[data-dt-emi]', root).forEach(function (p) {
      var m = monthly(parseInt(p.dataset.dtEmi, 10));
      if (m) { p.textContent = m + '/mo for ' + EMI + ' months'; p.hidden = false; }
    });
  }
  paintEmi(document);

  /* ------------------------------------------------------- saved pieces */
  var KEY = 'dovetail-saved';
  function saved() { try { return JSON.parse(localStorage.getItem(KEY)) || []; } catch (e) { return []; } }
  function store(list) { try { localStorage.setItem(KEY, JSON.stringify(list.slice(0, 60))); } catch (e) { /* private mode */ } }
  function pieceOf(el) {
    var d = el.dataset;
    return { h: d.handle, t: d.title, u: d.url, i: d.image, p: d.price };
  }
  function isSaved(h) { return saved().some(function (x) { return x.h === h; }); }
  function syncWish() {
    var list = saved();
    $$('[data-dt-wish-count]').forEach(function (b) { b.textContent = list.length; b.hidden = !list.length; });
    $$('[data-dt-wish-toggle]').forEach(function (btn) {
      var owner = btn.closest('[data-dt-card], [data-dt-product]');
      if (!owner) return;
      var on = list.some(function (x) { return x.h === owner.dataset.handle; });
      btn.setAttribute('aria-pressed', String(on));
      var label = $('[data-dt-wish-label]', btn);
      if (label) label.textContent = on ? 'Saved' : 'Save';
    });
    var ul = $('[data-dt-wish-list]');
    if (!ul) return;
    ul.innerHTML = '';
    list.forEach(function (x) {
      var li = document.createElement('li');
      li.innerHTML = '<a href=""><img alt="" loading="lazy"></a><a href=""><b></b><span></span></a><button type="button" class="dt-iconbtn" aria-label="Remove"><svg class="dt-i" aria-hidden="true"><use href="#i-close"/></svg></button>';
      var links = $$('a', li);
      links.forEach(function (a) { a.href = x.u; });
      var img = $('img', li); if (x.i) img.src = x.i; else img.remove();
      $('b', li).textContent = x.t; $('span', li).textContent = x.p || '';
      $('button', li).addEventListener('click', function () { store(saved().filter(function (y) { return y.h !== x.h; })); syncWish(); });
      ul.appendChild(li);
    });
  }
  document.addEventListener('click', function (e) {
    var btn = e.target.closest('[data-dt-wish-toggle]');
    if (!btn) return;
    var owner = btn.closest('[data-dt-card], [data-dt-product]');
    if (!owner) return;
    var p = pieceOf(owner);
    var list = saved();
    if (isSaved(p.h)) { store(list.filter(function (x) { return x.h !== p.h; })); toast('Removed from Saved'); }
    else { list.unshift(p); store(list); toast('Saved. Find it under the heart, top right.'); }
    syncWish();
  });
  syncWish();
  window.addEventListener('storage', function (e) { if (e.key === KEY) syncWish(); });

  var wish = $('[data-dt-wish]');
  $$('[data-dt-wish-open]').forEach(function (b) { b.addEventListener('click', function () { if (wish && wish.showModal) wish.showModal(); }); });

  /* every dialog closes on its × and on a click outside it */
  $$('dialog').forEach(function (d) {
    d.addEventListener('click', function (e) { if (e.target === d || e.target.closest('[data-dt-close]')) d.close(); });
  });

  /* --------------------------------------------------------- quick view */
  var qv = $('[data-dt-qv]');
  function openQuick(card) {
    if (!qv || !qv.showModal) { location.href = card.dataset.url; return; }
    var d = card.dataset;
    var img = $('[data-qv-img]', qv);
    img.src = d.image || ''; img.alt = d.title;
    var thumbs = $('[data-qv-thumbs]', qv); thumbs.innerHTML = '';
    (d.images || '').split('|').filter(Boolean).forEach(function (src, i) {
      var b = document.createElement('button'); b.type = 'button'; b.className = i ? '' : 'on';
      b.setAttribute('aria-label', 'Photo ' + (i + 1));
      b.innerHTML = '<img alt="">'; b.firstChild.src = src;
      b.addEventListener('click', function () { img.src = src; $$('button', thumbs).forEach(function (x) { x.classList.toggle('on', x === b); }); });
      thumbs.appendChild(b);
    });
    if (thumbs.children.length < 2) thumbs.innerHTML = '';
    $('[data-qv-title]', qv).textContent = d.title;
    $('[data-qv-model]', qv).textContent = d.model ? 'Model ' + d.model + (d.material ? ', ' + d.material : '') : (d.material || '');
    $('[data-qv-price]', qv).textContent = d.price;
    $('[data-qv-compare]', qv).textContent = d.compare || '';
    $('[data-qv-emi]', qv).textContent = monthly(parseInt(d.cents, 10)) ? 'or ' + monthly(parseInt(d.cents, 10)) + '/mo for ' + EMI + ' months' : '';
    $('[data-qv-excerpt]', qv).textContent = d.excerpt || '';
    var dims = [d.w, d.d, d.h].filter(Boolean);
    $('[data-qv-size]', qv).textContent = dims.length === 3 ? 'W ' + d.w + ' × D ' + d.d + ' × H ' + d.h + ' ' + UNIT : '';
    var form = $('[data-qv-form]', qv);
    form.hidden = !(d.variant && d.add && d.out !== '1');
    form.action = d.add || '';
    $('[data-qv-variant]', qv).value = d.variant || '';
    var link = $('[data-qv-link]', qv);
    link.href = d.url;
    link.textContent = form.hidden ? (d.out === '1' ? 'See details' : 'Choose options') : 'See full details';
    qv.showModal();
  }
  document.addEventListener('click', function (e) {
    var b = e.target.closest('[data-dt-quick]');
    if (b) openQuick(b.closest('[data-dt-card]'));
  });

  /* -------------------------------------------------------------- rails */
  $$('[data-dt-rail]').forEach(function (rail) {
    var sec = rail.closest('section');
    var prev = $('[data-dt-rail-prev]', sec), next = $('[data-dt-rail-next]', sec);
    function step(dir) { rail.scrollBy({ left: dir * rail.clientWidth * 0.9, behavior: 'smooth' }); }
    function ends() {
      if (prev) prev.disabled = rail.scrollLeft < 4;
      if (next) next.disabled = rail.scrollLeft + rail.clientWidth > rail.scrollWidth - 4;
    }
    if (prev) prev.addEventListener('click', function () { step(-1); });
    if (next) next.addEventListener('click', function () { step(1); });
    rail.addEventListener('scroll', ends, { passive: true });
    rail.addEventListener('keydown', function (e) { if (e.key === 'ArrowRight') { step(1); e.preventDefault(); } if (e.key === 'ArrowLeft') { step(-1); e.preventDefault(); } });
    ends();
  });

  /* --------------------------------------------------------------- tabs */
  $$('[data-dt-tabs]').forEach(function (box) {
    var tabs = $$('[role=tab]', box);
    function pick(tab) {
      tabs.forEach(function (t) {
        var on = t === tab;
        t.setAttribute('aria-selected', String(on)); t.tabIndex = on ? 0 : -1;
        var panel = document.getElementById(t.getAttribute('aria-controls'));
        if (panel) panel.hidden = !on;
      });
    }
    tabs.forEach(function (t, i) {
      t.addEventListener('click', function () { pick(t); });
      t.addEventListener('keydown', function (e) {
        var j = e.key === 'ArrowRight' ? i + 1 : e.key === 'ArrowLeft' ? i - 1 : -1;
        if (j < 0 && e.key !== 'ArrowLeft') return;
        var to = tabs[(j + tabs.length) % tabs.length]; pick(to); to.focus(); e.preventDefault();
      });
    });
  });

  /* --------------------------------------------------- category filters */
  var SWATCH = {
    walnut: '#5b3a29', 'dark walnut': '#43291c', teak: '#9a6a3c', oak: '#c49a6c', 'natural oak': '#c9a273', 'white oak': '#d8c3a0',
    'smoked oak': '#6e5643', ash: '#d9c9ab', beech: '#d7b98e', maple: '#e1c79c', mango: '#a77a4c', sheesham: '#8a5a37', mahogany: '#6e2f24',
    cherry: '#8a3b2a', ebony: '#2a2523', black: '#22201f', charcoal: '#3b3f42', graphite: '#4a4e51', slate: '#5f6a70', grey: '#8d918e', gray: '#8d918e',
    stone: '#b8b1a3', sand: '#d6c3a1', oat: '#d9cdb6', oatmeal: '#d9cdb6', linen: '#e6dcc8', cream: '#efe6d2', ivory: '#f1ead9', white: '#f4f2ee', chalk: '#ece9e1',
    sage: '#9caf88', olive: '#6b7148', moss: '#5d6b3c', forest: '#2f4a37', green: '#3f6b4c', teal: '#2b6b66', petrol: '#1f4f5a', navy: '#26354d', blue: '#4f6f9a', 'dusty blue': '#7f97ad',
    rust: '#b5532f', terracotta: '#c0643f', clay: '#b3704f', mustard: '#d9a42a', ochre: '#c98f2b', saffron: '#e0a12b', blush: '#e2b9a8', rose: '#c98b86', plum: '#5e3448',
    cognac: '#9a4e22', tan: '#b98552', caramel: '#a8692f', brown: '#6b4a33', chocolate: '#4a2f22', natural: '#d2b48c', rattan: '#cfa86e', cane: '#cfa86e', brass: '#b99350', chrome: '#c9ccce'
  };
  function swatch(name) {
    var n = String(name || '').trim().toLowerCase();
    if (SWATCH[n]) return SWATCH[n];
    var words = n.split(/[\s/-]+/).reverse();
    for (var i = 0; i < words.length; i++) if (SWATCH[words[i]]) return SWATCH[words[i]];
    return null;
  }

  var cat = $('[data-dt-catalogue]');
  if (cat) catalogue(cat);

  function catalogue(root) {
    var grid = $('[data-dt-grid]', root);
    var panel = $('[data-dt-filters]', root);
    if (!grid || !panel) return;
    var openBtn = $('[data-dt-filters-open]', root);
    var state = { type: [], material: [], colors: [], seats: [], instock: false, min: null, max: null };
    var range = { lo: 0, hi: 0 };
    var minIn = $('[data-dt-min]', panel), maxIn = $('[data-dt-max]', panel);

    function cards() { return $$('[data-dt-card]', grid); }
    function values(card, key) {
      var v = card.dataset[key] || '';
      return key === 'colors' ? v.split('|').filter(Boolean) : (v ? [v] : []);
    }
    function build() {
      var list = cards();
      ['type', 'material', 'colors', 'seats'].forEach(function (key) {
        var box = $('[data-facet="' + key + '"]', panel);
        var opts = box && $('[data-opts]', box);
        if (!opts) return;
        var counts = {};
        list.forEach(function (c) { values(c, key).forEach(function (v) { counts[v] = (counts[v] || 0) + 1; }); });
        var names = Object.keys(counts).sort(function (a, b) { return key === 'seats' ? parseFloat(a) - parseFloat(b) : a.localeCompare(b); });
        box.hidden = names.length < (key === 'type' ? 2 : 1);
        opts.innerHTML = '';
        names.forEach(function (v) {
          var label = document.createElement('label');
          var on = state[key].indexOf(v) > -1;
          if (key === 'colors') {
            label.className = 'dt-swatch'; label.title = v;
            label.innerHTML = '<input type="checkbox"><span></span>';
            var col = swatch(v); if (col) label.lastChild.style.setProperty('--sw', col);
            label.firstChild.setAttribute('aria-label', v + ' (' + counts[v] + ')');
          } else {
            label.className = 'dt-check';
            label.innerHTML = '<input type="checkbox"><span></span><small></small>';
            label.children[1].textContent = key === 'seats' ? v + (v === '1' ? ' seat' : ' seats') : v;
            label.children[2].textContent = counts[v];
          }
          var input = label.firstChild;
          input.checked = on;
          input.addEventListener('change', function () {
            var arr = state[key];
            if (input.checked) arr.push(v); else arr.splice(arr.indexOf(v), 1);
            apply();
          });
          opts.appendChild(label);
        });
      });
      var prices = list.map(function (c) { return parseInt(c.dataset.cents, 10) || 0; });
      var lo = Math.min.apply(null, prices), hi = Math.max.apply(null, prices);
      var stepSize = Math.max(minor, Math.pow(10, Math.floor(Math.log10(Math.max(hi - lo, 1))) - 1));
      range.lo = Math.floor(lo / stepSize) * stepSize; range.hi = Math.ceil(hi / stepSize) * stepSize;
      var priceBox = $('[data-facet="price"]', panel);
      priceBox.hidden = !(hi > lo);
      [minIn, maxIn].forEach(function (inp) { inp.min = range.lo; inp.max = range.hi; inp.step = stepSize; });
      minIn.value = state.min == null ? range.lo : state.min;
      maxIn.value = state.max == null ? range.hi : state.max;
      paintRange();
    }
    function paintRange() {
      var a = +minIn.value, b = +maxIn.value, span = (range.hi - range.lo) || 1;
      $('[data-dt-min-out]', panel).textContent = money(a);
      $('[data-dt-max-out]', panel).textContent = money(b);
      var fill = $('[data-dt-range-fill]', panel);
      fill.style.left = ((a - range.lo) / span * 100) + '%';
      fill.style.right = (100 - (b - range.lo) / span * 100) + '%';
    }
    function onRange(e) {
      var a = +minIn.value, b = +maxIn.value;
      if (a > b) { if (e.target === minIn) minIn.value = b; else maxIn.value = a; }
      state.min = +minIn.value > range.lo ? +minIn.value : null;
      state.max = +maxIn.value < range.hi ? +maxIn.value : null;
      paintRange(); apply();
    }
    minIn.addEventListener('input', onRange); maxIn.addEventListener('input', onRange);
    var stock = $('[data-dt-instock]', panel);
    stock.addEventListener('change', function () { state.instock = stock.checked; apply(); });

    function matches(c) {
      var cents = parseInt(c.dataset.cents, 10) || 0;
      if (state.min != null && cents < state.min) return false;
      if (state.max != null && cents > state.max) return false;
      if (state.instock && c.dataset.out === '1') return false;
      return ['type', 'material', 'colors', 'seats'].every(function (k) {
        if (!state[k].length) return true;
        var have = values(c, k);
        return state[k].some(function (v) { return have.indexOf(v) > -1; });
      });
    }
    function apply() {
      var shown = 0;
      cards().forEach(function (c) { var ok = matches(c); c.hidden = !ok; if (ok) shown++; });
      $$('[data-dt-shown]', root).forEach(function (s) { s.textContent = shown; });
      var btnN = $('[data-dt-shown-btn]', root); if (btnN) btnN.textContent = shown;
      $('[data-dt-nomatch]', root).hidden = shown > 0;
      chips();
    }
    function chips() {
      var ul = $('[data-dt-active]', root); ul.innerHTML = '';
      var n = 0;
      function chip(text, clear) {
        n++;
        var li = document.createElement('li'), b = document.createElement('button');
        b.type = 'button'; b.textContent = text; b.setAttribute('aria-label', 'Remove filter ' + text);
        b.addEventListener('click', function () { clear(); build(); apply(); });
        li.appendChild(b); ul.appendChild(li);
      }
      ['type', 'material', 'colors', 'seats'].forEach(function (k) {
        state[k].forEach(function (v) { chip(k === 'seats' ? v + ' seats' : v, function () { state[k].splice(state[k].indexOf(v), 1); }); });
      });
      if (state.min != null || state.max != null) chip(money(state.min == null ? range.lo : state.min) + ' to ' + money(state.max == null ? range.hi : state.max), function () { state.min = state.max = null; });
      if (state.instock) chip('In stock', function () { state.instock = false; stock.checked = false; });
      var badge = $('[data-dt-active-n]', root);
      if (badge) { badge.textContent = n; badge.hidden = !n; }
    }
    $$('[data-dt-clear]', root).forEach(function (b) {
      b.addEventListener('click', function () {
        state = { type: [], material: [], colors: [], seats: [], instock: false, min: null, max: null };
        stock.checked = false; build(); apply();
      });
    });

    /* the panel: beside the grid on wide screens, a drawer on phones */
    panel.hidden = false;
    if (openBtn) openBtn.hidden = false;
    function drawer(open) {
      panel.classList.toggle('is-open', open);
      document.body.style.overflow = open ? 'hidden' : '';
      if (open) panel.focus && $('summary', panel).focus();
    }
    if (openBtn) openBtn.addEventListener('click', function () { drawer(true); });
    $$('[data-dt-filters-close]', panel).forEach(function (b) { b.addEventListener('click', function () { drawer(false); if (openBtn) openBtn.focus(); }); });
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && panel.classList.contains('is-open')) drawer(false); });

    /* pieces per row */
    var density = $('[data-dt-density]', root);
    if (density) {
      density.hidden = false;
      var savedCols = parseInt(localStorage.getItem('dovetail-cols'), 10);
      function cols(n) {
        grid.style.setProperty('--cols', n);
        $$('button', density).forEach(function (b) { b.setAttribute('aria-pressed', String(+b.dataset.cols === n)); });
      }
      if (savedCols >= 2 && savedCols <= 4) cols(savedCols);
      density.addEventListener('click', function (e) {
        var b = e.target.closest('button[data-cols]'); if (!b) return;
        cols(+b.dataset.cols); try { localStorage.setItem('dovetail-cols', b.dataset.cols); } catch (err) { /* ignore */ }
      });
    }

    /* Show more: the next page's pieces join this grid */
    var pager = $('[data-dt-pager]', root);
    var next = pager && $('[data-dt-next]', pager);
    if (pager) pager.classList.add('is-js');
    if (next) {
      next.addEventListener('click', function (e) {
        e.preventDefault();
        if (next.getAttribute('aria-busy') === 'true') return;
        next.setAttribute('aria-busy', 'true'); next.textContent = 'Loading…';
        fetch(next.href, { credentials: 'same-origin' }).then(function (r) { return r.text(); }).then(function (html) {
          var doc = new DOMParser().parseFromString(html, 'text/html');
          var incoming = $$('[data-dt-grid] [data-dt-card]', doc);
          incoming.forEach(function (c) { grid.appendChild(document.importNode(c, true)); });
          paintEmi(grid); syncWish();
          $$('[data-dt-dims]', grid).forEach(function (s) { if (!/[a-z]$/.test(s.textContent.trim())) s.textContent = s.textContent.trim() + ' ' + UNIT; });
          var more = $('[data-dt-next]', doc);
          var progress = $('[data-dt-progress]', pager);
          if (progress) progress.value = cards().length;
          if (more) { next.href = more.href; next.textContent = 'Show more pieces'; next.removeAttribute('aria-busy'); }
          else next.remove();
          build(); apply();
          if (incoming[0]) { var a = $('a[href]:not([tabindex])', grid.lastElementChild && incoming[0].isConnected ? incoming[0] : grid.lastElementChild); if (a) a.focus({ preventScroll: true }); }
        }).catch(function () { location.href = next.href; });
      });
    }
    build(); apply();
  }

  /* ------------------------------------------------------------ product */
  var pdp = $('[data-dt-product]');
  if (pdp) product(pdp);

  function product(root) {
    /* swatches for wood, fabric, colour and finish options */
    $$('.dt-opt[data-name]', root).forEach(function (fs) {
      var name = (fs.dataset.name || '').toLowerCase();
      var faces = $$('[data-sw]', fs);
      var painted = faces.filter(function (f) { return swatch(f.dataset.sw); });
      if (!/colou?r|finish|fabric|wood|upholster|leather|material/.test(name) || painted.length < faces.length) return;
      fs.classList.add('dt-opt--swatch');
      faces.forEach(function (f) { f.style.setProperty('--sw', swatch(f.dataset.sw)); f.parentNode.title = f.dataset.sw; });
    });

    /* quantity */
    var qty = $('[data-dt-qty]', root);
    if (qty) {
      var input = $('input', qty);
      $$('button', qty).forEach(function (b) {
        b.addEventListener('click', function () {
          var max = parseInt(input.max, 10) || 99;
          input.value = Math.min(max, Math.max(1, (parseInt(input.value, 10) || 1) + parseInt(b.dataset.step, 10)));
        });
      });
    }

    /* Buy now: the same form, straight on to checkout */
    var buyNow = $('[data-dt-buynow]', root), back = $('[data-dt-back]', root), addBtn = $('#vs-add');
    if (buyNow && back) {
      buyNow.addEventListener('click', function () { back.value = 'checkout'; });
      if (addBtn) addBtn.addEventListener('click', function () { back.value = 'product'; });
      if (addBtn) new MutationObserver(function () { buyNow.disabled = addBtn.disabled; }).observe(addBtn, { attributes: true, attributeFilter: ['disabled'] });
    }

    /* monthly price, following the chosen variant */
    var emiLine = $('[data-dt-emi-live]', root), select = $('#vs-variant'), row = $('#vs-price-row');
    function emi() {
      if (!emiLine) return;
      var opt = select && select.selectedOptions && select.selectedOptions[0];
      var cents = parseInt(opt ? opt.dataset.cents : root.dataset.cents, 10);
      var m = monthly(cents);
      emiLine.hidden = !m;
      if (m) emiLine.innerHTML = 'Or <b></b> a month for ' + EMI + ' months' + (cfg.emiNote ? ' <small></small>' : '');
      if (m) { $('b', emiLine).textContent = m; var sm = $('small', emiLine); if (sm) sm.textContent = cfg.emiNote; }
    }
    emi();
    if (row) new MutationObserver(emi).observe(row, { childList: true, subtree: true });

    /* zoom into a photo under the pointer (mouse only) */
    var main = $('#vs-main-img');
    var shots = $$('[data-dt-zoom]', root);
    if (matchMedia('(hover: hover) and (pointer: fine)').matches) {
      shots.forEach(function (fig) {
        fig.addEventListener('mousemove', function (e) {
          var r = fig.getBoundingClientRect();
          fig.style.setProperty('--zx', ((e.clientX - r.left) / r.width * 100) + '%');
          fig.style.setProperty('--zy', ((e.clientY - r.top) / r.height * 100) + '%');
        });
        fig.addEventListener('mouseenter', function () { fig.classList.add('is-zoom'); });
        fig.addEventListener('mouseleave', function () { fig.classList.remove('is-zoom'); });
      });
    }

    /* full screen: from the button, or a click on any photo, at that photo */
    var lb = $('[data-dt-lightbox-box]', root);
    if (lb && lb.showModal) {
      var tpl = $('template[data-dt-lb-list]', lb);
      var srcs = tpl ? $$('i', tpl.content).map(function (i) { return i.dataset.src; }) : [];
      var idx = 0, big = $('[data-dt-lb-img]', lb), count = $('[data-dt-lb-count]', lb);
      var showAt = function (i) {
        if (!srcs.length) return;
        idx = (i + srcs.length) % srcs.length;
        // the first photo is the chosen variant's, as on the page
        big.src = srcs[idx];
        count.textContent = (idx + 1) + ' of ' + srcs.length;
      };
      $$('[data-dt-lb-step]', lb).forEach(function (b) { b.hidden = srcs.length < 2; b.addEventListener('click', function () { showAt(idx + parseInt(b.dataset.dtLbStep, 10)); }); });
      lb.addEventListener('keydown', function (e) { if (e.key === 'ArrowRight') showAt(idx + 1); if (e.key === 'ArrowLeft') showAt(idx - 1); });
      // at the photo the page is showing
      var current = function () { var i = main ? srcs.indexOf(main.getAttribute('src')) : 0; return i < 0 ? 0 : i; };
      $$('[data-dt-lightbox]', root).forEach(function (b) { b.addEventListener('click', function (e) { e.stopPropagation(); showAt(current()); lb.showModal(); }); });
      shots.forEach(function (fig) { fig.addEventListener('click', function (e) { if (!e.target.closest('button')) { showAt(current()); lb.showModal(); } }); });
    }

    /* share */
    var share = $('[data-dt-share]', root);
    if (share) share.addEventListener('click', function () {
      var data = { title: root.dataset.title, url: location.href.split('?')[0] };
      if (navigator.share) { navigator.share(data).catch(function () {}); return; }
      if (navigator.clipboard) navigator.clipboard.writeText(data.url).then(function () { toast('Link copied'); });
    });

    /* recently viewed (this browser) */
    var RKEY = 'dovetail-recent';
    var recent = [];
    try { recent = JSON.parse(localStorage.getItem(RKEY)) || []; } catch (e) { recent = []; }
    var me = pieceOf(root);
    var others = recent.filter(function (x) { return x.h !== me.h; });
    try { localStorage.setItem(RKEY, JSON.stringify([me].concat(others).slice(0, 12))); } catch (e) { /* ignore */ }
    var rsec = $('[data-dt-recent]', root), rul = $('[data-dt-recent-list]', root);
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

    var W = parseFloat(root.dataset.w), D = parseFloat(root.dataset.d), H = parseFloat(root.dataset.h), S = parseFloat(root.dataset.seat);
    if (W > 0) drawing($('[data-dt-drawing]', root), W, D, H, S);
    if (W > 0 && D > 0) fitPlanner(root, W, D, H);
  }

  /* --------------------------------------------- measured views (SVG) */
  function el(name, attrs, text) {
    var n = document.createElementNS(NS, name);
    Object.keys(attrs || {}).forEach(function (k) { n.setAttribute(k, attrs[k]); });
    if (text != null) n.textContent = text;
    return n;
  }
  function num(v) { return (Math.round(v * 10) / 10).toString(); }
  /* a dimension line with end ticks and its number */
  function dim(svg, x1, y1, x2, y2, label, side) {
    var g = el('g');
    g.appendChild(el('line', { x1: x1, y1: y1, x2: x2, y2: y2, class: 'dt-dw-dim' }));
    var vertical = x1 === x2, t = 7;
    [[x1, y1], [x2, y2]].forEach(function (p) {
      g.appendChild(el('line', vertical
        ? { x1: p[0] - t, y1: p[1], x2: p[0] + t, y2: p[1], class: 'dt-dw-dim' }
        : { x1: p[0], y1: p[1] - t, x2: p[0], y2: p[1] + t, class: 'dt-dw-dim' }));
    });
    var tx = vertical ? x1 + (side || 1) * 12 : (x1 + x2) / 2;
    var ty = vertical ? (y1 + y2) / 2 + 4 : y1 + (side || -1) * 10;
    g.appendChild(el('text', { x: tx, y: ty, class: 'dt-dw-txt', 'text-anchor': vertical ? (side < 0 ? 'end' : 'start') : 'middle' }, label));
    svg.appendChild(g);
  }
  function drawing(fig, W, D, H, S) {
    if (!fig) return;
    var px = Math.round(Math.max(300, Math.min(600, (fig.clientWidth || 560) - 40))), m = px < 440 ? 46 : 60;
    var s = (px - 2 * m) / W;                       // pixels per unit
    var fh = (H > 0 ? H : 0) * s, ph = (D > 0 ? D : 0) * s;
    var gap = 70, h = m + fh + (fh ? gap : 0) + ph + m - 10;
    var svg = el('svg', { viewBox: '0 0 ' + px + ' ' + h, role: 'img', 'aria-label': 'Measured drawing: ' + num(W) + ' wide' + (D ? ', ' + num(D) + ' deep' : '') + (H ? ', ' + num(H) + ' high' : '') + ' ' + UNIT });
    var x0 = m, y = m;
    if (fh) {
      svg.appendChild(el('text', { x: x0, y: y - 30, class: 'dt-dw-lbl' }, 'Front'));
      svg.appendChild(el('rect', { x: x0, y: y, width: W * s, height: fh, class: 'dt-dw-body' }));
      if (S > 0 && S < H) svg.appendChild(el('line', { x1: x0, y1: y + fh - S * s, x2: x0 + W * s, y2: y + fh - S * s, class: 'dt-dw-seat' }));
      dim(svg, x0, y - 14, x0 + W * s, y - 14, num(W), -1);
      dim(svg, x0 + W * s + 18, y, x0 + W * s + 18, y + fh, num(H), 1);
      if (S > 0 && S < H) dim(svg, x0 - 18, y + fh - S * s, x0 - 18, y + fh, num(S) + ' seat', -1);
      y += fh + gap;
    }
    if (ph) {
      svg.appendChild(el('text', { x: x0, y: y - 30, class: 'dt-dw-lbl' }, 'From above'));
      svg.appendChild(el('rect', { x: x0, y: y, width: W * s, height: ph, class: 'dt-dw-body' }));
      if (!fh) dim(svg, x0, y - 14, x0 + W * s, y - 14, num(W), -1);
      dim(svg, x0 + W * s + 18, y, x0 + W * s + 18, y + ph, num(D), 1);
    }
    fig.insertBefore(svg, fig.firstChild);
  }

  /* ----------------------------------------------------- Will it fit? */
  function fitPlanner(root, W, D, H) {
    var dlg = $('[data-dt-fit]', root), openBtn = $('[data-dt-fit-open]', root);
    if (!dlg || !openBtn || !dlg.showModal) { if (openBtn) openBtn.hidden = true; return; }
    var form = $('[data-dt-fit-form]', dlg), plan = $('[data-dt-fit-plan]', dlg), out = $('[data-dt-fit-verdict]', dlg);
    var KEYS = 'dovetail-room';
    try { var last = JSON.parse(localStorage.getItem(KEYS)); if (last && last.u === UNIT) { form.room_w.value = last.w || ''; form.room_d.value = last.d || ''; form.door.value = last.door || ''; } } catch (e) { /* ignore */ }
    openBtn.addEventListener('click', function () { dlg.showModal(); if (form.room_w.value) check(); else form.room_w.focus(); });
    form.addEventListener('submit', function (e) { e.preventDefault(); check(); });
    function line(text, kind) { var li = document.createElement('li'); li.textContent = text; if (kind) li.className = kind; out.appendChild(li); }
    function check() {
      var rw = parseFloat(form.room_w.value), rd = parseFloat(form.room_d.value), door = parseFloat(form.door.value);
      if (!(rw > 0 && rd > 0)) return;
      try { localStorage.setItem(KEYS, JSON.stringify({ u: UNIT, w: rw, d: rd, door: door || '' })); } catch (e) { /* ignore */ }
      out.innerHTML = '';
      var u = ' ' + UNIT, spareW = rw - W, front = rd - D;
      var tooWide = spareW < 0, tooDeep = front < 0;
      if (tooWide) line('Too long for the wall by ' + num(-spareW) + u + '.', 'is-bad');
      else line('Fits the wall with ' + num(spareW) + u + ' to spare (' + num(spareW / 2) + u + ' each side if centred).');
      if (tooDeep) line('Deeper than the room by ' + num(-front) + u + '.', 'is-bad');
      else if (front < WALK) line('Leaves ' + num(front) + u + ' in front. Most people need about ' + WALK + u + ' to walk past.', 'is-tight');
      else line('Leaves ' + num(front) + u + ' clear in front to walk past.');
      if (door > 0) {
        var narrow = H > 0 ? Math.min(D, H) : D;
        var margin = UNIT === 'in' ? 1 : 2;
        if (door >= narrow + margin) line('Goes through a ' + num(door) + u + ' door on its ' + num(narrow) + u + ' side.');
        else line('Its narrowest side is ' + num(narrow) + u + ', wider than the ' + num(door) + u + ' door. Ask us about delivery unassembled.', 'is-bad');
      }
      /* the plan, to scale: the room, the piece against the far wall, the walkway */
      var px = 640, pad = 24, s = (px - 2 * pad) / Math.max(rw, W);
      var vh = Math.max(rd, D) * s + 2 * pad;
      var svg = el('svg', { viewBox: '0 0 ' + px + ' ' + vh });
      var rx = pad + (Math.max(rw, W) - rw) * s / 2;
      svg.appendChild(el('rect', { x: rx, y: pad, width: rw * s, height: rd * s, class: 'dt-fit-room' }));
      var bx = pad + (Math.max(rw, W) - W) * s / 2;
      if (!tooDeep) svg.appendChild(el('rect', { x: bx, y: pad + D * s, width: W * s, height: Math.min(WALK, front) * s, class: 'dt-fit-walk' }));
      svg.appendChild(el('rect', { x: bx, y: pad, width: W * s, height: D * s, class: 'dt-fit-piece' + (tooWide || tooDeep ? ' is-bad' : '') }));
      plan.innerHTML = ''; plan.appendChild(svg);
    }
  }
})();
