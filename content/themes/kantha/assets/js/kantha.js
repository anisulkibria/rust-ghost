/* Kantha — the theme's one script. Everything it touches works without it
 * (links, the store's forms, the sort select); this adds:
 *   - the phone menu, the search bar, header measurements;
 *   - colour swatches painted from colour names;
 *   - the wishlist (localStorage) and the quick view;
 *   - rails, the department tabs of "New this week", the craft band;
 *   - on listings: type tabs and filter pop-overs built from the cards,
 *     and "Show more";
 *   - on a product: swatches, quantity, Buy it now, zoom, full screen,
 *     the size guide, sharing and recently viewed. */
(function () {
  'use strict';

  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var cfgEl = $('[data-kt-config]');
  var cfg = cfgEl ? cfgEl.dataset : {};
  var LOCALE = (cfg.locale || 'en').replace('_', '-');
  var CURRENCY = (cfg.currency || 'USD').toUpperCase();
  var fmt, minor = 100;
  try {
    fmt = new Intl.NumberFormat(LOCALE, { style: 'currency', currency: CURRENCY, maximumFractionDigits: 0 });
    minor = Math.pow(10, new Intl.NumberFormat('en', { style: 'currency', currency: CURRENCY }).resolvedOptions().minimumFractionDigits);
  } catch (e) { fmt = { format: function (n) { return CURRENCY + ' ' + Math.round(n).toLocaleString(); } }; }
  function money(cents) { return fmt.format(cents / minor); }

  function toast(text) {
    var t = $('.kt-toast');
    if (!t) return;
    t.textContent = text; t.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(function () { t.hidden = true; }, 2600);
  }

  /* ------------------------------------------------------------- header */
  var head = $('[data-kt-head]');
  function measure() {
    if (!head) return;
    var bar = $('.kt-announce');
    var h = $('.kt-head__row', head).offsetHeight + 1;
    document.documentElement.style.setProperty('--head-h', h + 'px');
    document.documentElement.style.setProperty('--hero-off', (h + (bar ? bar.offsetHeight : 0)) + 'px');
  }
  measure();
  window.addEventListener('resize', measure);

  var menu = $('[data-kt-menu]'), scrim = $('.kt-scrim');
  function setMenu(open) {
    if (!menu) return;
    menu.classList.toggle('is-open', open);
    if (scrim) scrim.hidden = !open;
    $$('.kt-head__burger').forEach(function (b) { b.setAttribute('aria-expanded', String(open)); });
    document.body.style.overflow = open ? 'hidden' : '';
  }
  $$('[data-kt-menu-toggle]').forEach(function (b) { b.addEventListener('click', function () { setMenu(!menu.classList.contains('is-open')); }); });

  var search = $('[data-kt-search]'), searchBtn = $('[data-kt-search-toggle]');
  if (search && searchBtn) {
    searchBtn.addEventListener('click', function () {
      var open = search.hidden;
      search.hidden = !open;
      searchBtn.setAttribute('aria-expanded', String(open));
      if (open) $('input', search).focus();
    });
  }
  document.addEventListener('keydown', function (e) {
    if (e.key !== 'Escape') return;
    if (menu && menu.classList.contains('is-open')) setMenu(false);
    if (search && !search.hidden) { search.hidden = true; if (searchBtn) { searchBtn.setAttribute('aria-expanded', 'false'); searchBtn.focus(); } }
    $$('.kt-pop.is-open').forEach(closePop);
  });

  /* ------------------------------------------------------- colour names */
  var SW = {
    black: '#1b1b1f', white: '#f7f6f2', ivory: '#f1ead9', cream: '#efe6d2', ecru: '#e6dcc6', beige: '#d9c7a8', sand: '#d6c3a1', khaki: '#b4a37a',
    grey: '#9a9aa0', gray: '#9a9aa0', charcoal: '#3b3d42', silver: '#c7c9cc', gold: '#c9a13b', 'rose gold': '#c98f7a', brass: '#b99350', pearl: '#ece6da',
    madder: '#b23a2e', red: '#c0392b', maroon: '#6d1f24', crimson: '#a51c30', rust: '#b5532f', terracotta: '#c0643f', coral: '#e57a62', orange: '#e0782e',
    marigold: '#e7a12b', mustard: '#d9a42a', turmeric: '#e3b43c', yellow: '#efc94c', saffron: '#e8902f',
    olive: '#6b7148', sage: '#9caf88', mint: '#a8d5bf', green: '#3f7a4f', emerald: '#1f7a55', bottle: '#1f4d3a', teal: '#2b6b6b', jade: '#4c8c74',
    sky: '#9cc3e4', 'sky blue': '#9cc3e4', blue: '#3a62a8', indigo: '#24337a', navy: '#1f2a4f', denim: '#4d6a8f', 'dusty blue': '#7f97ad',
    lilac: '#b9a5d6', lavender: '#b8a9d9', purple: '#6a3f8f', plum: '#5e3448', mauve: '#a97c8d', blush: '#e5b5ad', pink: '#e59ab3', rose: '#c98b86', fuchsia: '#c2307e',
    brown: '#6b4a33', chocolate: '#4a2f22', tan: '#b98552', camel: '#c19a6b', mocha: '#7b5a46', natural: '#d2b48c', multicolour: 'conic-gradient(#b23a2e, #e7a12b, #3f7a4f, #24337a, #b23a2e)', multi: 'conic-gradient(#b23a2e, #e7a12b, #3f7a4f, #24337a, #b23a2e)'
  };
  function swatch(name) {
    var n = String(name || '').trim().toLowerCase();
    if (SW[n]) return SW[n];
    var words = n.split(/[\s/-]+/).reverse();
    for (var i = 0; i < words.length; i++) if (SW[words[i]]) return SW[words[i]];
    return null;
  }
  function paint(root) {
    $$('.kt-dot[data-sw]', root).forEach(function (d) { var c = swatch(d.dataset.sw); if (c) d.style.setProperty('--sw', c); });
  }
  paint(document);

  /* ----------------------------------------------------------- wishlist */
  var KEY = 'kantha-wishlist';
  function saved() { try { return JSON.parse(localStorage.getItem(KEY)) || []; } catch (e) { return []; } }
  function store(list) { try { localStorage.setItem(KEY, JSON.stringify(list.slice(0, 80))); } catch (e) { /* private mode */ } }
  function pieceOf(el) { var d = el.dataset; return { h: d.handle, t: d.title, u: d.url, i: d.image, p: d.price }; }
  function syncWish() {
    var list = saved();
    $$('[data-kt-wish-count]').forEach(function (b) { b.textContent = list.length; b.hidden = !list.length; });
    $$('[data-kt-wish-toggle]').forEach(function (btn) {
      var owner = btn.closest('[data-kt-card], [data-kt-product]');
      if (owner) btn.setAttribute('aria-pressed', String(list.some(function (x) { return x.h === owner.dataset.handle; })));
    });
    var ul = $('[data-kt-wish-list]');
    if (!ul) return;
    ul.innerHTML = '';
    list.forEach(function (x) {
      var li = document.createElement('li');
      li.innerHTML = '<a><img alt="" loading="lazy"></a><a><b></b><span></span></a><button type="button" class="kt-icon" aria-label="Remove"><svg class="kt-i" aria-hidden="true"><use href="#k-close"/></svg></button>';
      $$('a', li).forEach(function (a) { a.href = x.u; });
      if (x.i) $('img', li).src = x.i; else $('img', li).remove();
      $('b', li).textContent = x.t; $('span', li).textContent = x.p || '';
      $('button', li).addEventListener('click', function () { store(saved().filter(function (y) { return y.h !== x.h; })); syncWish(); });
      ul.appendChild(li);
    });
  }
  document.addEventListener('click', function (e) {
    var btn = e.target.closest('[data-kt-wish-toggle]');
    if (!btn) return;
    var owner = btn.closest('[data-kt-card], [data-kt-product]');
    if (!owner) return;
    var p = pieceOf(owner), list = saved();
    if (list.some(function (x) { return x.h === p.h; })) { store(list.filter(function (x) { return x.h !== p.h; })); toast('Removed from your wishlist'); }
    else { list.unshift(p); store(list); toast('Added to your wishlist'); }
    syncWish();
  });
  syncWish();
  window.addEventListener('storage', function (e) { if (e.key === KEY) syncWish(); });
  var wish = $('[data-kt-wish]');
  $$('[data-kt-wish-open]').forEach(function (b) { b.addEventListener('click', function () { if (wish && wish.showModal) wish.showModal(); }); });
  $$('dialog').forEach(function (d) { d.addEventListener('click', function (e) { if (e.target === d || e.target.closest('[data-kt-close]')) d.close(); }); });

  /* --------------------------------------------------------- quick view */
  var qv = $('[data-kt-qv]');
  function openQuick(card) {
    if (!qv || !qv.showModal) { location.href = card.dataset.url; return; }
    var d = card.dataset, img = $('[data-qv-img]', qv), thumbs = $('[data-qv-thumbs]', qv);
    img.src = d.image || ''; img.alt = d.title;
    thumbs.innerHTML = '';
    (d.images || '').split('|').filter(Boolean).forEach(function (src, i) {
      var b = document.createElement('button'); b.type = 'button'; b.className = i ? '' : 'on'; b.setAttribute('aria-label', 'Photo ' + (i + 1));
      b.innerHTML = '<img alt="">'; b.firstChild.src = src;
      b.addEventListener('click', function () { img.src = src; $$('button', thumbs).forEach(function (x) { x.classList.toggle('on', x === b); }); });
      thumbs.appendChild(b);
    });
    if (thumbs.children.length < 2) thumbs.innerHTML = '';
    $('[data-qv-type]', qv).textContent = d.type || '';
    $('[data-qv-title]', qv).textContent = d.title;
    $('[data-qv-price]', qv).textContent = d.price;
    $('[data-qv-compare]', qv).textContent = d.compare || '';
    $('[data-qv-excerpt]', qv).textContent = d.excerpt || '';
    var sizes = (d.sizes || '').split('|').filter(Boolean);
    $('[data-qv-sizes]', qv).textContent = sizes.length ? 'Sizes ' + sizes.join(', ') : '';
    var form = $('[data-qv-form]', qv);
    form.hidden = !(d.variant && d.add && d.out !== '1');
    form.action = d.add || '';
    $('[data-qv-variant]', qv).value = d.variant || '';
    var link = $('[data-qv-link]', qv);
    link.href = d.url;
    link.textContent = form.hidden ? (sizes.length ? 'Choose your size' : 'See full details') : 'See full details';
    qv.showModal();
  }
  document.addEventListener('click', function (e) { var b = e.target.closest('[data-kt-quick]'); if (b) openQuick(b.closest('[data-kt-card]')); });

  /* -------------------------------------------------------------- rails */
  $$('[data-kt-rail]').forEach(function (rail) {
    var sec = rail.closest('section'), prev = $('[data-kt-rail-prev]', sec), next = $('[data-kt-rail-next]', sec);
    function step(dir) { rail.scrollBy({ left: dir * rail.clientWidth * 0.9, behavior: 'smooth' }); }
    function ends() { if (prev) prev.disabled = rail.scrollLeft < 4; if (next) next.disabled = rail.scrollLeft + rail.clientWidth > rail.scrollWidth - 4; }
    if (prev) prev.addEventListener('click', function () { step(-1); });
    if (next) next.addEventListener('click', function () { step(1); });
    rail.addEventListener('scroll', ends, { passive: true });
    ends();
  });

  /* tabs: the keyboard part every tab list shares */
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
    return pick;
  }

  /* "New this week": a tab per department, over the same grid */
  $$('[data-kt-newtabs]').forEach(function (sec) {
    var list = $('[role=tablist]', sec), grid = $('[data-kt-newgrid]', sec);
    if (!list || !grid) return;
    var cards = $$('[data-kt-card]', grid);
    function show(dept) {
      var n = 0;
      cards.forEach(function (c) {
        var ok = !dept || (c.dataset.depts || '').split('|').indexOf(dept) > -1;
        ok = ok && n < 8;
        c.hidden = !ok; if (ok) n++;
      });
    }
    // departments with nothing new have no tab
    $$('[role=tab]', list).forEach(function (t) {
      var d = t.dataset.dept;
      if (d && !cards.some(function (c) { return (c.dataset.depts || '').split('|').indexOf(d) > -1; })) t.remove();
    });
    tablist(list, function (t) { show(t.dataset.dept); });
    show('');
  });

  /* the craft band's stitch sews itself once, when it comes into view */
  var craft = $('[data-kt-craft]');
  if (craft && 'IntersectionObserver' in window) {
    var io = new IntersectionObserver(function (es) { es.forEach(function (e) { if (e.isIntersecting) { craft.classList.add('is-in'); io.disconnect(); } }); }, { threshold: 0.4 });
    io.observe(craft);
  } else if (craft) craft.classList.add('is-in');

  /* ------------------------------------------------------------ listing */
  function closePop(p) { p.classList.remove('is-open'); $('.kt-pop__btn', p).setAttribute('aria-expanded', 'false'); }
  document.addEventListener('click', function (e) { $$('.kt-pop.is-open').forEach(function (p) { if (!p.contains(e.target)) closePop(p); }); });

  var cat = $('[data-kt-catalogue]');
  if (cat) listing(cat);

  function listing(root) {
    var grid = $('[data-kt-grid]', root), bar = $('[data-kt-bar]', root);
    if (!grid || !bar) return;
    var filters = $('[data-kt-filters]', bar), typesEl = $('[data-kt-types]', bar), stock = $('[data-kt-instock]', bar);
    var state = { type: '', colors: [], sizes: [], fabric: [], min: null, max: null, instock: false };
    var range = { lo: 0, hi: 0 };
    var wantType = new URLSearchParams(location.search).get('type') || '';

    function cards() { return $$('[data-kt-card]', grid); }
    function vals(c, k) { var v = c.dataset[k] || ''; return (k === 'colors' || k === 'sizes') ? v.split('|').filter(Boolean) : (v ? [v] : []); }
    function cents(c) { return parseInt(c.dataset.cents, 10) || 0; }
    function matches(c, skip) {
      if (skip !== 'type' && state.type && c.dataset.type !== state.type) return false;
      if (skip !== 'price' && state.min != null && cents(c) < state.min) return false;
      if (skip !== 'price' && state.max != null && cents(c) > state.max) return false;
      if (state.instock && c.dataset.out === '1') return false;
      return ['colors', 'sizes', 'fabric'].every(function (k) {
        if (k === skip || !state[k].length) return true;
        var have = vals(c, k);
        return state[k].some(function (v) { return have.indexOf(v) > -1; });
      });
    }

    /* type tabs, with counts under the other filters */
    function buildTypes() {
      var counts = {}, all = 0;
      cards().forEach(function (c) { if (!matches(c, 'type')) return; all++; var t = c.dataset.type; if (t) counts[t] = (counts[t] || 0) + 1; });
      var names = Object.keys(cards().reduce(function (m, c) { if (c.dataset.type) m[c.dataset.type] = 1; return m; }, {})).sort();
      typesEl.hidden = names.length < 2;
      typesEl.innerHTML = '';
      [''].concat(names).forEach(function (t) {
        var b = document.createElement('button');
        b.type = 'button'; b.setAttribute('role', 'tab'); b.className = 'kt-tab'; b.dataset.type = t;
        b.textContent = t || 'All';
        var n = document.createElement('small'); n.textContent = t ? (counts[t] || 0) : all; b.appendChild(n);
        b.setAttribute('aria-selected', String(state.type === t)); b.tabIndex = state.type === t ? 0 : -1;
        typesEl.appendChild(b);
      });
      tablist(typesEl, function (tab) {
        state.type = tab.dataset.type;
        try { var u = new URL(location.href); if (state.type) u.searchParams.set('type', state.type); else u.searchParams.delete('type'); history.replaceState(null, '', u); } catch (e) { /* ignore */ }
        apply();
      });
    }

    /* the pop-overs */
    function facet(key) {
      var pop = $('[data-facet="' + key + '"]', filters), opts = pop && $('[data-opts]', pop);
      if (!opts) return;
      var counts = {};
      cards().forEach(function (c) { if (matches(c, key)) vals(c, key).forEach(function (v) { counts[v] = (counts[v] || 0) + 1; }); });
      var names = Object.keys(cards().reduce(function (m, c) { vals(c, key).forEach(function (v) { m[v] = 1; }); return m; }, {}));
      if (key === 'sizes') {
        var order = ['XXS', 'XS', 'S', 'M', 'L', 'XL', 'XXL', '3XL'];
        names.sort(function (a, b) { var i = order.indexOf(a), j = order.indexOf(b); if (i > -1 && j > -1) return i - j; return a.localeCompare(b, undefined, { numeric: true }); });
      } else names.sort();
      pop.hidden = names.length === 0;
      opts.innerHTML = '';
      names.forEach(function (v) {
        var label = document.createElement('label'), on = state[key].indexOf(v) > -1;
        if (key === 'colors') {
          label.className = 'kt-sw';
          label.innerHTML = '<input type="checkbox"><span></span><span></span>';
          var col = swatch(v); if (col) label.children[1].style.setProperty('--sw', col);
          label.children[2].textContent = v + ' (' + (counts[v] || 0) + ')';
        } else if (key === 'sizes') {
          label.className = 'kt-sz';
          label.innerHTML = '<input type="checkbox"><span></span>';
          label.children[1].textContent = v;
          label.title = (counts[v] || 0) + ' pieces';
        } else {
          label.className = 'kt-check';
          label.innerHTML = '<input type="checkbox"><span></span><small></small>';
          label.children[1].textContent = v; label.children[2].textContent = counts[v] || 0;
        }
        var input = label.firstChild;
        input.checked = on;
        input.addEventListener('change', function () {
          var arr = state[key];
          if (input.checked) arr.push(v); else arr.splice(arr.indexOf(v), 1);
          apply(key);
        });
        opts.appendChild(label);
      });
      mark(pop, state[key].length);
    }
    function mark(pop, n) {
      pop.classList.toggle('is-active', n > 0);
      var badge = $('.kt-pop__n', pop); badge.textContent = n; badge.hidden = !n;
    }
    function priceFacet() {
      var pop = $('[data-facet="price"]', filters), opts = $('[data-opts]', pop);
      var prices = cards().map(cents);
      var lo = Math.min.apply(null, prices), hi = Math.max.apply(null, prices);
      pop.hidden = !(hi > lo);
      if (pop.hidden) return;
      var step = Math.max(minor, Math.pow(10, Math.floor(Math.log10(Math.max(hi - lo, 1))) - 1));
      range.lo = Math.floor(lo / step) * step; range.hi = Math.ceil(hi / step) * step;
      opts.innerHTML = '<div class="kt-range"><div class="kt-range__track"><span class="kt-range__fill"></span><input type="range" aria-label="Lowest price"><input type="range" aria-label="Highest price"></div><p class="kt-range__out"><output></output><output></output></p></div>';
      var ins = $$('input', opts), outs = $$('output', opts), fill = $('.kt-range__fill', opts);
      ins.forEach(function (i) { i.min = range.lo; i.max = range.hi; i.step = step; });
      ins[0].value = state.min == null ? range.lo : state.min;
      ins[1].value = state.max == null ? range.hi : state.max;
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
      mark(pop, state.min != null || state.max != null ? 1 : 0);
    }
    $$('.kt-pop__btn', filters).forEach(function (b) {
      b.addEventListener('click', function (e) {
        e.stopPropagation();
        var pop = b.parentElement, open = !pop.classList.contains('is-open');
        $$('.kt-pop.is-open').forEach(closePop);
        if (open) { pop.classList.add('is-open'); b.setAttribute('aria-expanded', 'true'); }
      });
    });
    if (stock) stock.addEventListener('change', function () { state.instock = stock.checked; apply(); });
    $$('[data-kt-clear]', root).forEach(function (b) {
      b.addEventListener('click', function () {
        state = { type: state.type, colors: [], sizes: [], fabric: [], min: null, max: null, instock: false };
        if (stock) stock.checked = false;
        build(); apply();
      });
    });

    function apply(keep) {
      var shown = 0;
      cards().forEach(function (c) { var ok = matches(c); c.hidden = !ok; if (ok) shown++; });
      $$('[data-kt-shown]', root).forEach(function (s) { s.textContent = shown; });
      $('[data-kt-nomatch]', root).hidden = shown > 0;
      var any = state.colors.length || state.sizes.length || state.fabric.length || state.min != null || state.max != null || state.instock;
      $$('[data-kt-clear]', filters).forEach(function (b) { b.hidden = !any; });
      // the other lists' counts follow; the one being used keeps its place
      ['colors', 'sizes', 'fabric'].forEach(function (k) { if (k !== keep) facet(k); else mark($('[data-facet="' + k + '"]', filters), state[k].length); });
      if (keep === 'price') mark($('[data-facet="price"]', filters), state.min != null || state.max != null ? 1 : 0);
      buildTypes();
    }
    function build() { ['colors', 'sizes', 'fabric'].forEach(facet); priceFacet(); }

    filters.hidden = false;
    if (wantType && cards().some(function (c) { return c.dataset.type === wantType; })) state.type = wantType;
    build(); apply();

    /* Show more: the next page joins this grid */
    var pager = $('[data-kt-pager]', root), next = pager && $('[data-kt-next]', pager);
    if (pager) pager.classList.add('is-js');
    if (next) next.addEventListener('click', function (e) {
      e.preventDefault();
      if (next.getAttribute('aria-busy') === 'true') return;
      next.setAttribute('aria-busy', 'true'); next.textContent = 'Loading…';
      fetch(next.href, { credentials: 'same-origin' }).then(function (r) { return r.text(); }).then(function (html) {
        var doc = new DOMParser().parseFromString(html, 'text/html');
        var incoming = $$('[data-kt-grid] [data-kt-card]', doc);
        incoming.forEach(function (c) { grid.appendChild(document.importNode(c, true)); });
        paint(grid); syncWish();
        var bar2 = $('[data-kt-progress]', pager); if (bar2) bar2.style.setProperty('--p', cards().length);
        var more = $('[data-kt-next]', doc);
        if (more) { next.href = more.href; next.textContent = 'Show more'; next.removeAttribute('aria-busy'); } else next.remove();
        build(); apply();
      }).catch(function () { location.href = next.href; });
    });
  }

  /* ------------------------------------------------------------ product */
  var pdp = $('[data-kt-product]');
  if (pdp) product(pdp);

  function product(root) {
    // colour options as swatches when every value has a colour
    $$('.kt-opt[data-name]', root).forEach(function (fs) {
      var faces = $$('[data-sw]', fs);
      if (!/colou?r|shade|metal/i.test(fs.dataset.name) || !faces.every(function (f) { return swatch(f.dataset.sw); })) return;
      fs.classList.add('kt-opt--swatch');
      faces.forEach(function (f) { f.style.setProperty('--sw', swatch(f.dataset.sw)); f.parentNode.title = f.dataset.sw; });
    });

    var qty = $('[data-kt-qty]', root);
    if (qty) {
      var input = $('input', qty);
      $$('button', qty).forEach(function (b) {
        b.addEventListener('click', function () {
          var max = parseInt(input.max, 10) || 99;
          input.value = Math.min(max, Math.max(1, (parseInt(input.value, 10) || 1) + parseInt(b.dataset.step, 10)));
        });
      });
    }

    // the store's script names the button "Add to cart"; here it is a bag
    var add = $('#vs-add'), buyNow = $('[data-kt-buynow]', root), back = $('[data-kt-back]', root);
    if (add) {
      var bagify = function () { if (/add to cart/i.test(add.textContent)) add.textContent = 'Add to bag'; if (buyNow) buyNow.disabled = add.disabled; };
      new MutationObserver(bagify).observe(add, { childList: true, attributes: true, attributeFilter: ['disabled'] });
      bagify();
      if (back) add.addEventListener('click', function () { back.value = 'product'; });
    }
    if (buyNow && back) buyNow.addEventListener('click', function () { back.value = 'checkout'; });

    var main = $('#vs-main-img'), fig = $('[data-kt-zoom]', root);
    if (fig && main && matchMedia('(hover: hover) and (pointer: fine)').matches) {
      fig.addEventListener('mousemove', function (e) {
        var r = fig.getBoundingClientRect();
        fig.style.setProperty('--zx', ((e.clientX - r.left) / r.width * 100) + '%');
        fig.style.setProperty('--zy', ((e.clientY - r.top) / r.height * 100) + '%');
      });
      fig.addEventListener('mouseenter', function () { fig.classList.add('is-zoom'); });
      fig.addEventListener('mouseleave', function () { fig.classList.remove('is-zoom'); });
    }

    var lb = $('[data-kt-lightbox-box]', root);
    if (lb && lb.showModal) {
      var tpl = $('template[data-kt-lb-list]', lb);
      var srcs = tpl ? $$('i', tpl.content).map(function (i) { return i.dataset.src; }) : [];
      var at = 0, big = $('[data-kt-lb-img]', lb), count = $('[data-kt-lb-count]', lb);
      var showAt = function (i) { if (!srcs.length) return; at = (i + srcs.length) % srcs.length; big.src = srcs[at]; count.textContent = (at + 1) + ' of ' + srcs.length; };
      var current = function () { var i = main ? srcs.indexOf(main.getAttribute('src')) : 0; return i < 0 ? 0 : i; };
      $$('[data-kt-lb-step]', lb).forEach(function (b) { b.hidden = srcs.length < 2; b.addEventListener('click', function () { showAt(at + parseInt(b.dataset.ktLbStep, 10)); }); });
      lb.addEventListener('keydown', function (e) { if (e.key === 'ArrowRight') showAt(at + 1); if (e.key === 'ArrowLeft') showAt(at - 1); });
      $$('[data-kt-lightbox]', root).forEach(function (b) { b.addEventListener('click', function (e) { e.stopPropagation(); showAt(current()); lb.showModal(); }); });
      if (fig) fig.addEventListener('click', function (e) { if (!e.target.closest('button')) { showAt(current()); lb.showModal(); } });
    }

    var guide = $('[data-kt-guide]', root);
    $$('[data-kt-guide-open]', root).forEach(function (b) { b.addEventListener('click', function () { if (guide && guide.showModal) guide.showModal(); }); });

    var share = $('[data-kt-share]', root);
    if (share) share.addEventListener('click', function () {
      var data = { title: root.dataset.title, url: location.href.split('?')[0] };
      if (navigator.share) { navigator.share(data).catch(function () {}); return; }
      if (navigator.clipboard) navigator.clipboard.writeText(data.url).then(function () { toast('Link copied'); });
    });

    var RKEY = 'kantha-recent', recent = [];
    try { recent = JSON.parse(localStorage.getItem(RKEY)) || []; } catch (e) { recent = []; }
    var me = pieceOf(root), others = recent.filter(function (x) { return x.h !== me.h; });
    try { localStorage.setItem(RKEY, JSON.stringify([me].concat(others).slice(0, 12))); } catch (e) { /* ignore */ }
    var rsec = $('[data-kt-recent]', root), rul = $('[data-kt-recent-list]', root);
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
