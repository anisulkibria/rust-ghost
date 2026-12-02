/* Feiry: the theme's behaviour. Pages work without it (links, forms and
   the store's own script stand alone); this adds the announcement close,
   the mobile menu, search-in-collection, quantity steppers, the wishlist,
   the quick view, product tabs, Buy Now, photo zoom, colour swatches, the
   catalogue's live filters, the deal countdown and Load More. */
(function () {
  'use strict';
  var $ = function (sel, root) { return (root || document).querySelector(sel); };
  var $$ = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };
  var on = function (el, ev, fn) { if (el) { el.addEventListener(ev, fn); } };
  var esc = function (s) { var d = document.createElement('div'); d.textContent = s == null ? '' : String(s); return d.innerHTML; };
  var ready = function (fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } };

  /* a dialog or drawer: focus moves in, Escape and the overlay close it,
     focus returns to what opened it */
  var layer = function (el, closeSel) {
    var opener = null;
    var open = function (from) {
      opener = from || document.activeElement;
      el.hidden = false;
      requestAnimationFrame(function () { el.classList.add('is-open'); });
      document.body.classList.add('fy-locked');
      var first = $('button, [href], input', el);
      if (first) { setTimeout(function () { first.focus(); }, 60); }
    };
    var close = function () {
      if (el.hidden) { return; }
      el.classList.remove('is-open');
      document.body.classList.remove('fy-locked');
      setTimeout(function () { el.hidden = true; }, 250);
      if (opener && opener.focus) { opener.focus(); }
    };
    $$(closeSel, el).forEach(function (b) { on(b, 'click', close); });
    on(document, 'keydown', function (e) { if (e.key === 'Escape' && !el.hidden) { close(); } });
    return { open: open, close: close };
  };

  ready(function () {

    /* utility bar: the site's language by name, its flag, the currency's symbol */
    $$('[data-fy-locale]').forEach(function (box) {
      var loc = box.getAttribute('data-fy-locale') || 'en';
      var cur = box.getAttribute('data-fy-currency');
      try { var name = new Intl.DisplayNames([loc], { type: 'language' }).of(loc.split('-')[0]); if (name) { $('[data-fy-lang]', box).textContent = name.charAt(0).toUpperCase() + name.slice(1); } } catch (e) { /* older browser */ }
      var region = (loc.split('-')[1] || { en: 'GB', fr: 'FR', de: 'DE', es: 'ES', it: 'IT', nl: 'NL', pt: 'PT', sv: 'SE', da: 'DK', ja: 'JP', bn: 'BD' }[loc] || '').toUpperCase();
      if (/^[A-Z]{2}$/.test(region)) { $('[data-fy-flag]', box).textContent = String.fromCodePoint.apply(null, region.split('').map(function (c) { return 127397 + c.charCodeAt(0); })); }
      if (cur) {
        try {
          var sym = new Intl.NumberFormat(loc, { style: 'currency', currency: cur }).formatToParts(0).filter(function (p) { return p.type === 'currency'; })[0];
          if (sym && sym.value !== cur) { $('[data-fy-cur]', box).textContent = sym.value + ' ' + cur; }
        } catch (e) { /* unknown currency */ }
      }
    });

    /* the menu row is pinned while scrolling; once it is, it casts a shadow */
    var navRow = document.querySelector('.nav');
    if (navRow && 'IntersectionObserver' in window) {
      var mark = document.createElement('div');
      mark.setAttribute('aria-hidden', 'true');
      mark.style.cssText = 'height:1px;margin-bottom:-1px';
      navRow.parentNode.insertBefore(mark, navRow);
      new IntersectionObserver(function (entries) {
        navRow.classList.toggle('is-stuck', !entries[0].isIntersecting);
      }).observe(mark);
    }

    /* announcement bar: closed for the rest of the visit */
    var topbar = $('[data-fy-topbar]');
    if (topbar) {
      try { if (sessionStorage.getItem('feiry-topbar') === 'closed') { topbar.hidden = true; } } catch (e) { /* private mode */ }
      on($('[data-fy-topbar-close]', topbar), 'click', function () {
        topbar.hidden = true;
        try { sessionStorage.setItem('feiry-topbar', 'closed'); } catch (e) { /* private mode */ }
      });
    }

    /* mobile menu */
    var menuBtn = document.getElementById('mobileMenuBtn');
    var menu = document.getElementById('mobileMenu');
    if (menuBtn && menu) {
      var setMenu = function (open) {
        menu.classList.toggle('mobile-menu--open', open);
        menu.setAttribute('aria-hidden', String(!open));
        menuBtn.setAttribute('aria-expanded', String(open));
        document.body.classList.toggle('fy-locked', open);
        if (open) { var c = $('.mobile-menu__close', menu); if (c) { c.focus(); } } else { menuBtn.focus(); }
      };
      on(menuBtn, 'click', function () { setMenu(!menu.classList.contains('mobile-menu--open')); });
      $$('[data-fy-menu-close]', menu).forEach(function (b) { on(b, 'click', function () { setMenu(false); }); });
      on(document, 'keydown', function (e) { if (e.key === 'Escape' && menu.classList.contains('mobile-menu--open')) { setMenu(false); } });
    }

    /* header search: "All" searches the shop, a collection searches inside it */
    $$('[data-fy-search]').forEach(function (form) {
      var cat = $('[data-fy-search-cat]', form);
      if (!cat) { return; }
      var here = $$('option', cat).filter(function (o) { return o.value === location.pathname || location.href.indexOf(o.value) === 0 && o.value !== cat.options[0].value; })[0];
      if (here) { cat.value = here.value; }
      var sync = function () { form.action = cat.value; };
      on(cat, 'change', sync);
      sync();
    });

    /* quantity steppers */
    $$('[data-fy-qty]').forEach(function (box) {
      var input = $('input', box);
      $$('[data-step]', box).forEach(function (b) {
        on(b, 'click', function () {
          var max = +input.max || 99;
          input.value = Math.min(max, Math.max(1, (+input.value || 1) + +b.getAttribute('data-step')));
        });
      });
    });

    /* colour names on swatches: CSS knows some; outdoor colours it does not */
    var tones = {
      black: '#1a1a1a', white: '#f5f5f3', ivory: '#f1ebdd', cream: '#efe6d2', sand: '#d4c4a8', beige: '#d4c4a8', khaki: '#b7a97a',
      tan: '#c08a5b', camel: '#c19a6b', brown: '#5e3e2a', chocolate: '#3b2416', olive: '#6f7442', sage: '#9dae93', forest: '#2d4a3d',
      green: '#2d4a3d', moss: '#5f6b3a', navy: '#1a2e4a', blue: '#2c4f7c', sky: '#a9c4de', 'sky blue': '#a9c4de', teal: '#2f6f6a',
      red: '#c45a3a', rust: '#a85c4a', orange: '#d97b3f', yellow: '#e2b33c', mustard: '#c99a2e', grey: '#6a6a6a', gray: '#6a6a6a',
      charcoal: '#3a3a38', graphite: '#3a3d40', slate: '#5b6670', stone: '#b9b0a0', silver: '#c8c8c8', steel: '#8a9096', copper: '#b06b3c',
      brass: '#b5924c', burgundy: '#7c2536', plum: '#5e2b4a', pink: '#e8b4c0', coral: '#e07862', natural: '#d9c7a7', oak: '#c49a6c', walnut: '#6b4a32'
    };
    var paint = function (name) {
      var n = String(name || '').toLowerCase();
      if (/^#[0-9a-f]{3,8}$/.test(n)) { return n; }
      var key = Object.keys(tones).filter(function (k) { return n.indexOf(k) !== -1; }).sort(function (a, b) { return b.length - a.length; })[0];
      return key ? tones[key] : '';
    };
    $$('.color-option__swatch[data-fy-color]').forEach(function (sw) {
      sw.style.backgroundColor = paint(sw.getAttribute('data-fy-color')) || 'var(--c-pearl)';
    });

    /* ---------- wishlist ---------- */
    var KEY = 'feiry-wishlist';
    var read = function () { try { return JSON.parse(localStorage.getItem(KEY)) || []; } catch (e) { return []; } };
    var write = function (list) { try { localStorage.setItem(KEY, JSON.stringify(list)); } catch (e) { /* full or private */ } };
    var drawerEl = document.getElementById('fy-wishlist');
    var drawer = drawerEl ? layer(drawerEl, '[data-fy-wishlist-close]') : null;
    var renderWish = function () {
      var list = read();
      $$('[data-fy-wish-count]').forEach(function (c) { c.textContent = list.length; c.hidden = list.length === 0; });
      $$('[data-fy-wish]').forEach(function (b) {
        var card = b.closest('[data-fy-card]');
        var saved = !!card && list.some(function (i) { return i.url === card.getAttribute('data-url'); });
        b.setAttribute('aria-pressed', String(saved));
        b.classList.toggle('is-saved', saved);
      });
      if (!drawerEl) { return; }
      var ul = $('[data-fy-wish-list]', drawerEl);
      $('[data-fy-wish-empty]', drawerEl).hidden = list.length > 0;
      ul.innerHTML = list.map(function (i, n) {
        return '<li class="fy-wish__item">' +
          '<a class="fy-wish__img" href="' + esc(i.url) + '">' + (i.image ? '<img src="' + esc(i.image) + '" alt="" loading="lazy">' : '') + '</a>' +
          '<div class="fy-wish__body"><a class="fy-wish__name" href="' + esc(i.url) + '">' + esc(i.title) + '</a>' +
          '<p class="fy-wish__price">' + esc(i.price) + (i.compare ? ' <s>' + esc(i.compare) + '</s>' : '') + '</p>' +
          '<a class="fy-link" href="' + esc(i.url) + '">View product</a></div>' +
          '<button class="fy-wish__remove" type="button" data-n="' + n + '" aria-label="Remove ' + esc(i.title) + '">&times;</button></li>';
      }).join('');
      $$('.fy-wish__remove', ul).forEach(function (b) {
        on(b, 'click', function () { var l = read(); l.splice(+b.getAttribute('data-n'), 1); write(l); renderWish(); });
      });
    };
    on(document, 'click', function (e) {
      var b = e.target.closest && e.target.closest('[data-fy-wish]');
      if (!b) { return; }
      e.preventDefault();
      var card = b.closest('[data-fy-card]');
      if (!card) { return; }
      var url = card.getAttribute('data-url');
      var list = read();
      var at = list.findIndex(function (i) { return i.url === url; });
      if (at >= 0) { list.splice(at, 1); } else {
        list.unshift({ url: url, title: card.getAttribute('data-title'), image: card.getAttribute('data-image'), price: card.getAttribute('data-price'), compare: card.getAttribute('data-compare') });
      }
      write(list.slice(0, 60));
      renderWish();
    });
    $$('[data-fy-wishlist-open]').forEach(function (b) {
      on(b, 'click', function () { if (drawer) { renderWish(); drawer.open(b); } });
    });
    on(window, 'storage', function (e) { if (e.key === KEY) { renderWish(); } });
    renderWish();

    /* ---------- quick view ---------- */
    var qvEl = document.getElementById('fy-quickview');
    var qv = qvEl ? layer(qvEl, '[data-fy-qv-close]') : null;
    on(document, 'click', function (e) {
      var b = e.target.closest && e.target.closest('[data-fy-quickview]');
      if (!b || !qv) { return; }
      e.preventDefault();
      var card = b.closest('[data-fy-card]');
      var d = function (k) { return card.getAttribute('data-' + k) || ''; };
      var img = $('[data-fy-qv-img]', qvEl);
      img.src = d('image'); img.alt = d('title'); img.hidden = !d('image');
      var thumbs = $('[data-fy-qv-thumbs]', qvEl);
      var images = d('images').split('|').filter(Boolean);
      thumbs.innerHTML = images.length > 1 ? images.map(function (src, i) {
        return '<button type="button" class="fy-qv__thumb' + (i === 0 ? ' is-on' : '') + '" data-src="' + esc(src) + '" aria-label="Photo ' + (i + 1) + '"><img src="' + esc(src) + '" alt=""></button>';
      }).join('') : '';
      $$('.fy-qv__thumb', thumbs).forEach(function (t) {
        on(t, 'click', function () { img.src = t.getAttribute('data-src'); $$('.fy-qv__thumb', thumbs).forEach(function (x) { x.classList.toggle('is-on', x === t); }); });
      });
      var badge = $('[data-fy-qv-badge]', qvEl);
      badge.textContent = d('sold-out') === 'true' ? 'Sold out' : (d('save') ? '-' + d('save') + '%' : '');
      badge.hidden = !badge.textContent;
      $('[data-fy-qv-vendor]', qvEl).textContent = d('vendor');
      $('[data-fy-qv-title]', qvEl).textContent = d('title');
      $('[data-fy-qv-price]', qvEl).textContent = d('price');
      var was = $('[data-fy-qv-compare]', qvEl); was.textContent = d('compare'); was.hidden = !d('compare');
      var text = $('[data-fy-qv-text]', qvEl); text.textContent = d('excerpt'); text.hidden = !d('excerpt');
      /* one variant in stock: buy it here; options to choose: go to the page */
      var direct = !!d('variant') && d('sold-out') !== 'true';
      var form = $('[data-fy-qv-form]', qvEl);
      form.hidden = !direct;
      if (d('add')) { form.action = d('add'); }
      $('[data-fy-qv-variant]', qvEl).value = d('variant');
      var choose = $('[data-fy-qv-choose]', qvEl);
      choose.hidden = direct; choose.href = d('url');
      choose.firstChild.textContent = d('sold-out') === 'true' ? 'Sold out — view product ' : 'Choose options ';
      $('[data-fy-qv-more]', qvEl).href = d('url');
      qv.open(b);
    });

    /* ---------- product page ---------- */
    $$('[data-fy-tabs]').forEach(function (box) {
      var tabs = $$('[data-tab]', box);
      var show = function (tab) {
        tabs.forEach(function (t) {
          var active = t === tab;
          t.classList.toggle('product-tab--active', active);
          t.setAttribute('aria-selected', String(active));
          var pane = $('[data-pane="' + t.getAttribute('data-tab') + '"]', box);
          if (pane) { pane.classList.toggle('product-pane--active', active); }
        });
      };
      tabs.forEach(function (t) { on(t, 'click', function () { show(t); }); });
      if (tabs.length && !tabs.some(function (t) { return t.classList.contains('product-tab--active'); })) { show(tabs[0]); }
    });

    /* Buy Now: the same form, sent on to checkout */
    $$('[data-fy-buy-now]').forEach(function (b) {
      on(b, 'click', function () { var back = $('[data-fy-back]', b.form); if (back) { back.value = 'checkout'; } });
    });
    $$('#vs-add').forEach(function (b) {
      on(b, 'click', function () { var back = $('[data-fy-back]', b.form); if (back) { back.value = 'product'; } });
    });

    /* the gallery: the store's script swaps the photo; this keeps the
       thumbnail ring and the zoom in step */
    var thumbs = $$('.product-gallery__thumb');
    thumbs.forEach(function (t) { on(t, 'click', function () { thumbs.forEach(function (x) { x.classList.toggle('product-gallery__thumb--active', x === t); }); }); });
    var box = $('[data-fy-lightbox]');
    var zoom = $('[data-fy-zoom]');
    if (box && zoom) {
      var lb = layer(box, '.fy-lightbox__close');
      on(zoom, 'click', function () { var m = document.getElementById('vs-main-img'); if (m) { $('img', box).src = m.src; lb.open(zoom); } });
      on(box, 'click', function (e) { if (e.target === box) { lb.close(); } });
    }

    /* ---------- the catalogue's live filters ---------- */
    $$('[data-fy-filters]').forEach(function (rail) {
      var page = rail.closest('main') || document;
      var grid = $('[data-fy-grid]', page);
      var cards = grid ? $$('[data-fy-card]', grid) : [];
      var count = $('[data-fy-count]', page);
      /* "Showing 1-12 of 24 products", as designed */
      if (count && cards.length) {
        var pg = +count.getAttribute('data-page') || 1, lim = +count.getAttribute('data-limit') || cards.length, tot = +count.getAttribute('data-total') || cards.length;
        var first = (pg - 1) * lim + 1;
        count.textContent = 'Showing ' + first + '-' + (first + cards.length - 1) + ' of ' + tot + (tot === 1 ? ' product' : ' products');
      }
      var initial = count ? count.textContent : '';
      var nomatch = $('[data-fy-nomatch]', page);
      var active = $('[data-fy-active]', page);
      var tagsBox = active && $('[data-fy-active-tags]', active);

      /* the filter groups fold */
      $$('.filter-group__toggle', rail).forEach(function (t) {
        on(t, 'click', function () {
          var open = t.getAttribute('aria-expanded') !== 'true';
          t.setAttribute('aria-expanded', String(open));
          t.parentNode.classList.toggle('filter-group--closed', !open);
        });
      });
      /* the category we are in */
      $$('[data-fy-here]', rail).forEach(function (a) {
        var p = a.pathname || a.getAttribute('href');
        a.classList.toggle('filter-checkbox--active', p === location.pathname);
      });
      /* phones: the rail is a drawer */
      $$('[data-fy-filters-open]', page).forEach(function (b) {
        on(b, 'click', function () { rail.classList.toggle('is-open'); b.setAttribute('aria-expanded', String(rail.classList.contains('is-open'))); });
      });
      if (!cards.length) { return; }

      var money = function (cents) {
        var cur = rail.getAttribute('data-currency');
        try { return new Intl.NumberFormat(document.documentElement.lang || undefined, { style: 'currency', currency: cur || 'USD', maximumFractionDigits: 0 }).format(cents / 100); } catch (e) { return String(Math.round(cents / 100)); }
      };

      /* colour and brand lists from the cards on the page */
      var tally = function (attr, split) {
        var seen = {};
        cards.forEach(function (c) {
          (split ? (c.getAttribute(attr) || '').split('|') : [c.getAttribute(attr) || '']).filter(Boolean).forEach(function (v) { seen[v] = (seen[v] || 0) + 1; });
        });
        return Object.keys(seen).sort().map(function (k) { return [k, seen[k]]; });
      };
      var build = function (group, entries, swatch) {
        var wrap = $('[data-fy-group="' + group + '"]', rail);
        if (!wrap || entries.length < 2) { return; }
        $('[data-fy-list="' + group + '"]', rail).innerHTML = entries.map(function (e) {
          return swatch
            ? '<li class="color-list__item"><label class="color-swatch"><input type="checkbox" data-fy-filter="' + group + '" value="' + esc(e[0]) + '"><span class="color-swatch__swatch" style="background:' + (paint(e[0]) || 'var(--c-pearl)') + '"></span><span class="color-swatch__label">' + esc(e[0]) + '</span></label></li>'
            : '<li class="filter-list__item"><label class="filter-checkbox"><input type="checkbox" data-fy-filter="' + group + '" value="' + esc(e[0]) + '"><span class="filter-checkbox__box"></span><span class="filter-checkbox__label">' + esc(e[0]) + '</span><span class="filter-checkbox__count">' + e[1] + '</span></label></li>';
        }).join('');
        wrap.hidden = false;
      };
      build('color', tally('data-colors', true), true);
      build('brand', tally('data-vendor', false), false);

      /* the price slider, from the cheapest to the dearest piece shown */
      var prices = cards.map(function (c) { return +c.getAttribute('data-price-cents') || 0; });
      var lo = Math.floor(Math.min.apply(null, prices) / 100) * 100;
      var hi = Math.ceil(Math.max.apply(null, prices) / 100) * 100;
      var pmin = $('[data-fy-price-min]', rail), pmax = $('[data-fy-price-max]', rail);
      var range = $('[data-fy-price-range]', rail);
      if (pmin && pmax && hi > lo) {
        var step = Math.max(100, Math.round((hi - lo) / 50 / 100) * 100);
        [pmin, pmax].forEach(function (i) { i.min = lo; i.max = hi; i.step = step; });
        pmin.value = lo; pmax.value = hi;
        $('[data-fy-price-group]', rail).hidden = false;
      }
      var priceText = function () {
        var a = Math.min(+pmin.value, +pmax.value), b = Math.max(+pmin.value, +pmax.value);
        $('[data-fy-price-from]', rail).textContent = money(a);
        $('[data-fy-price-to]', rail).textContent = money(b);
        if (range && hi > lo) { range.style.left = ((a - lo) / (hi - lo) * 100) + '%'; range.style.right = ((hi - b) / (hi - lo) * 100) + '%'; }
        return [a, b];
      };

      var apply = function () {
        var picked = function (g) { return $$('[data-fy-filter="' + g + '"]:checked', rail).map(function (i) { return i.value; }); };
        var colors = picked('color'), brands = picked('brand'), stock = picked('stock');
        var band = (pmin && hi > lo) ? priceText() : null;
        var shown = 0;
        cards.forEach(function (c) {
          var ok = true;
          if (colors.length) { var cs = (c.getAttribute('data-colors') || '').split('|'); ok = colors.some(function (x) { return cs.indexOf(x) !== -1; }); }
          if (ok && brands.length) { ok = brands.indexOf(c.getAttribute('data-vendor')) !== -1; }
          if (ok && stock.indexOf('in') !== -1) { ok = c.getAttribute('data-sold-out') !== 'true'; }
          if (ok && stock.indexOf('sale') !== -1) { ok = c.getAttribute('data-sale') === 'true'; }
          if (ok && band) { var p = +c.getAttribute('data-price-cents') || 0; ok = p >= band[0] && p <= band[1]; }
          c.hidden = !ok;
          if (ok) { shown += 1; }
        });
        var filtered = shown !== cards.length;
        if (count) { count.textContent = filtered ? shown + ' of ' + cards.length + ' shown' : initial; }
        if (nomatch) { nomatch.hidden = shown !== 0; }
        if (active && tagsBox) {
          var tags = [];
          $$('[data-fy-filter]:checked', rail).forEach(function (i) { tags.push({ label: i.parentNode.textContent.trim().replace(/\s*\d+$/, ''), clear: function () { i.checked = false; } }); });
          if (band && (band[0] > lo || band[1] < hi)) { tags.push({ label: money(band[0]) + ' – ' + money(band[1]), clear: function () { pmin.value = lo; pmax.value = hi; } }); }
          tagsBox.innerHTML = '';
          tags.forEach(function (t) {
            var b = document.createElement('button');
            b.type = 'button'; b.className = 'active-filter-tag';
            b.innerHTML = '<span>' + esc(t.label) + '</span> &times;';
            b.setAttribute('aria-label', 'Remove filter ' + t.label);
            on(b, 'click', function () { t.clear(); apply(); });
            tagsBox.appendChild(b);
          });
          active.hidden = tags.length === 0;
        }
      };
      on(rail, 'change', function (e) { if (e.target.matches('[data-fy-filter]')) { apply(); } });
      [pmin, pmax].forEach(function (i) { on(i, 'input', apply); });
      $$('[data-fy-clear]', page).forEach(function (b) {
        on(b, 'click', function () {
          $$('[data-fy-filter]', rail).forEach(function (i) { i.checked = false; });
          if (pmin) { pmin.value = lo; pmax.value = hi; }
          apply();
        });
      });
      if (pmin && hi > lo) { priceText(); }

      /* grid or list */
      $$('[data-view]', page).forEach(function (b) {
        on(b, 'click', function () {
          var list = b.getAttribute('data-view') === 'list';
          grid.classList.toggle('collection-products--list', list);
          $$('[data-view]', page).forEach(function (x) { x.classList.toggle('view-btn--active', x === b); x.setAttribute('aria-pressed', String(x === b)); });
          try { localStorage.setItem('feiry-view', list ? 'list' : 'grid'); } catch (e) { /* private */ }
        });
      });
      try { if (localStorage.getItem('feiry-view') === 'list') { var lb2 = $('[data-view="list"]', page); if (lb2) { lb2.click(); } } } catch (e) { /* private */ }
    });

    /* ---------- the deal's countdown ---------- */
    $$('[data-fy-countdown]').forEach(function (box) {
      var raw = box.getAttribute('data-fy-countdown').trim();
      var end = new Date(/T/.test(raw) ? raw : raw + 'T23:59:59');
      if (isNaN(end)) { box.hidden = true; return; }
      var pad = function (n) { return (n < 10 ? '0' : '') + n; };
      var tick = function () {
        var s = Math.floor((end - new Date()) / 1000);
        if (s <= 0) { box.textContent = 'This deal has ended'; return; }
        $('[data-d]', box).textContent = pad(Math.floor(s / 86400));
        $('[data-h]', box).textContent = pad(Math.floor(s % 86400 / 3600));
        $('[data-m]', box).textContent = pad(Math.floor(s % 3600 / 60));
        $('[data-s]', box).textContent = pad(s % 60);
        setTimeout(tick, 1000);
      };
      tick();
    });

    /* ---------- Load More in the journal ---------- */
    $$('[data-fy-more]').forEach(function (more) {
      var btn = $('[data-fy-more-btn]', more);
      var link = $('[data-fy-more-link]', more);
      if (!btn || !window.fetch || !window.DOMParser) { return; }
      btn.hidden = false;
      if (link) { link.hidden = true; }
      on(btn, 'click', function () {
        var url = more.getAttribute('data-fy-more');
        btn.disabled = true; btn.textContent = 'Loading…';
        fetch(url, { credentials: 'same-origin' }).then(function (r) { return r.text(); }).then(function (html) {
          var doc = new DOMParser().parseFromString(html, 'text/html');
          var list = more.parentNode;
          $$('[data-fy-posts] > .blog-post', doc).forEach(function (post) {
            post.classList.remove('blog-post--featured');
            list.insertBefore(document.importNode(post, true), more);
          });
          var next = $('[data-fy-more]', doc);
          if (next) { more.setAttribute('data-fy-more', next.getAttribute('data-fy-more')); btn.disabled = false; btn.textContent = 'Load More Articles'; } else { more.remove(); }
        }).catch(function () { window.location.href = url; });
      });
    });
  });
})();
