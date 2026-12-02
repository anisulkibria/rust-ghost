/* Cozy: the behaviour of the original pages, in one file. The site works
   without it — links, forms and the store's own script stand on their own —
   so this only adds the account menu, the product tabs, the quick view, the
   catalogue's view filters, the countdown and a story's contents list. */
(function () {
  'use strict';
  var $$ = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };
  var ready = function (fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } };

  ready(function () {

    /* account menu */
    $$('.topbar__user-menu').forEach(function (menu) {
      var btn = menu.querySelector('.topbar__user-menu-btn');
      var panel = menu.querySelector('.topbar__user-menu-dropdown');
      if (!btn || !panel) { return; }
      var set = function (open) { btn.setAttribute('aria-expanded', String(open)); panel.classList.toggle('active', open); };
      btn.addEventListener('click', function (e) { e.stopPropagation(); set(btn.getAttribute('aria-expanded') !== 'true'); });
      document.addEventListener('click', function () { set(false); });
      document.addEventListener('keydown', function (e) { if (e.key === 'Escape') { set(false); } });
    });

    /* mobile menu */
    var burger = document.getElementById('hamburger');
    var mobile = document.getElementById('mobileMenu');
    if (burger && mobile) {
      var menu = function (open) {
        burger.setAttribute('aria-expanded', String(open));
        mobile.classList.toggle('active', open);
        document.body.classList.toggle('menu-open', open);
      };
      burger.addEventListener('click', function () { menu(burger.getAttribute('aria-expanded') !== 'true'); });
      mobile.addEventListener('click', function (e) { if (e.target === mobile) { menu(false); } });
      $$('a', mobile).forEach(function (a) { a.addEventListener('click', function () { menu(false); }); });
      document.addEventListener('keydown', function (e) { if (e.key === 'Escape') { menu(false); } });
    }

    /* the catalogue's filter groups open and close */
    $$('.filters__toggle').forEach(function (btn) {
      var group = document.getElementById(btn.getAttribute('aria-controls') || '');
      if (!group) { return; }
      btn.addEventListener('click', function () {
        var open = !group.classList.contains('filters__options--active');
        btn.classList.toggle('filters__toggle--active', open);
        group.classList.toggle('filters__options--active', open);
        btn.setAttribute('aria-expanded', String(open));
      });
    });

    /* the rail's sort buttons lead to the toolbar's own sort */
    $$('[data-cozy-sort]').forEach(function (radio) {
      radio.addEventListener('change', function () {
        var form = document.querySelector('[data-cozy-toolbar]');
        var select = form && form.querySelector('select[name="sort"]');
        if (!select) { return; }
        select.value = radio.value;
        if (form.requestSubmit) { form.requestSubmit(); } else { form.submit(); }
      });
    });

    /* a category ticked in the rail opens that collection */
    $$('[data-cozy-collection]').forEach(function (box) {
      box.addEventListener('change', function () { if (box.checked) { window.location.href = box.getAttribute('data-cozy-collection'); } });
    });

    /* quantity */
    $$('[data-cozy-qty]').forEach(function (box) {
      var input = box.querySelector('input');
      $$('[data-step]', box).forEach(function (b) {
        b.addEventListener('click', function () {
          var max = +input.max || 99;
          input.value = Math.min(max, Math.max(1, (+input.value || 1) + +b.getAttribute('data-step')));
        });
      });
    });

    /* product tabs */
    $$('[data-cozy-tabs]').forEach(function (section) {
      var tabs = $$('[data-tab]', section);
      var show = function (tab) {
        tabs.forEach(function (t) {
          var on = t === tab;
          var panel = document.getElementById(t.getAttribute('aria-controls') || '');
          t.classList.toggle('product-tabs-section__tab--active', on);
          t.setAttribute('aria-selected', String(on));
          if (panel) { panel.classList.toggle('product-tabs-section__content--active', on); }
        });
      };
      tabs.forEach(function (t) { t.addEventListener('click', function () { show(t); }); });
      if (!tabs.some(function (t) { return t.classList.contains('product-tabs-section__tab--active'); }) && tabs[0]) { show(tabs[0]); }
    });

    /* colour names CSS does not know, on swatches and the option picker */
    var tones = {
      black: '#1a1a1a', white: '#f5f5f5', ivory: '#f1ebdd', cream: '#efe6d2', ecru: '#e9e2d0', beige: '#d8c3a5', sand: '#d9bf94',
      natural: '#d9bf94', camel: '#c19a6b', tan: '#c08a5b', cognac: '#9a5b2e', caramel: '#b5793b', brown: '#5e3e2a', chocolate: '#3b2416',
      navy: '#1e2a3a', blue: '#2c4f7c', 'sky blue': '#a9c4de', teal: '#2f6f6a', green: '#3f6b4f', olive: '#6f7442', sage: '#9dae93',
      emerald: '#1f7a5a', mint: '#bfe3cf', burgundy: '#7c2536', wine: '#5c1a27', maroon: '#6b1f2a', red: '#d8432b', crimson: '#a51c30',
      pink: '#e8b4c0', blush: '#e8c4c4', rose: '#b8999a', purple: '#5b3a70', lavender: '#b8a9d9', lilac: '#c9b8e8', violet: '#6f4f9a',
      yellow: '#e9c46a', gold: '#c9a962', mustard: '#c99a2e', ochre: '#b8862e', orange: '#d97b3f', rust: '#b5552d', terracotta: '#c66a3d',
      coral: '#e07862', peach: '#f2c4a8', grey: '#9a9a96', gray: '#9a9a96', charcoal: '#3a3a38', silver: '#c8c8c8', bronze: '#8b7355',
      anthracite: '#2b2b2b', stone: '#b9b0a0', taupe: '#8b7d6b', khaki: '#b7a97a',
      champagne: '#e6d5b0', oatmeal: '#d8cbb3', nude: '#e3c3a8', mocha: '#6f4e37', espresso: '#3c2a21',
      tortoise: '#7a4a26', forest: '#2e4a3a', plum: '#5e2b4a', ink: '#1c2333', pearl: '#ece6da', platinum: '#d9d6cf'
    };
    var tone = function (name) {
      /* the longest name that fits wins, so sky blue is not blue */
      var key = Object.keys(tones).filter(function (k) { return name.indexOf(k) !== -1; }).sort(function (a, b) { return b.length - a.length; })[0];
      return key ? tones[key] : '';
    };
    var paint = function (name) {
      var n = name.toLowerCase();
      var parts = n.split(/\s*(?:&|\/|and|\+)\s*/).filter(Boolean);
      if (parts.length === 2) {
        var a = tone(parts[0]), b = tone(parts[1]);
        if (a && b) { return 'linear-gradient(135deg, ' + a + ' 50%, ' + b + ' 50%)'; }
      }
      return tone(n) || '';
    };
    $$('[data-cozy-color]').forEach(function (dot) {
      var css = paint(dot.getAttribute('data-cozy-color') || '');
      if (css) { dot.style.background = css; }
    });
    $$('.vs-opt.is-color .vs-pill').forEach(function (pill) {
      var input = pill.querySelector('input');
      var swatch = pill.querySelector('.color-swatches__swatch');
      var css = input && swatch ? paint(input.value) : '';
      if (css) { swatch.style.background = css; }
    });

    /* the catalogue's view filters: availability and price narrow the
       pieces on the page; sort and search stay the store's own */
    $$('[data-cozy-filters]').forEach(function (rail) {
      var page = rail.closest('main') || document;
      var grid = page.querySelector('[data-cozy-grid]');
      var cards = grid ? $$('[data-product-card]', grid) : [];
      var boxes = $$('[data-cozy-filter]', rail);
      var count = page.querySelector('[data-cozy-count]');
      var none = page.querySelector('[data-cozy-nomatch]');
      var active = page.querySelector('[data-cozy-active]');
      if (!grid) { return; }

      var bands = { '0-100': [0, 10000], '100-200': [10000, 20000], '200-300': [20000, 30000], '300-500': [30000, 50000], '500-': [50000, Infinity] };
      var noun = (count && count.getAttribute('data-noun')) || 'result';

      /* the price bands in the store's currency */
      var currency = rail.getAttribute('data-currency');
      if (currency && window.Intl) {
        var money;
        try { money = new Intl.NumberFormat(document.documentElement.lang || undefined, { style: 'currency', currency: currency, maximumFractionDigits: 0 }); } catch (e) { money = null; }
        if (money) {
          boxes.filter(function (b) { return b.getAttribute('data-cozy-filter') === 'price'; }).forEach(function (b) {
            var band = bands[b.value];
            var label = b.parentNode.querySelector('span');
            if (!band || !label) { return; }
            var lo = money.format(band[0] / 100), hi = band[1] === Infinity ? '' : money.format(band[1] / 100);
            label.textContent = band[0] === 0 ? 'Under ' + hi : (hi ? lo + ' – ' + hi : lo + '+');
          });
        }
      }

      var chosen = function (group) { return boxes.filter(function (b) { return b.getAttribute('data-cozy-filter') === group && b.checked; }); };

      var apply = function () {
        var stock = chosen('availability').map(function (b) { return b.value; });
        var prices = chosen('price').map(function (b) { return bands[b.value]; });
        var shown = 0;
        cards.forEach(function (card) {
          var ok = true;
          if (stock.length) { ok = stock.indexOf(card.getAttribute('data-sold-out') === 'true' ? 'out' : 'in') !== -1; }
          if (ok && prices.length) {
            var cents = +card.getAttribute('data-price-cents') || 0;
            ok = prices.some(function (band) { return cents >= band[0] && cents < band[1]; });
          }
          card.hidden = !ok;
          if (ok) { shown += 1; }
        });
        if (count) { count.textContent = shown + ' ' + noun + (shown === 1 ? '' : 's'); }
        if (none) { none.hidden = shown !== 0; }
        if (active) {
          var tags = boxes.filter(function (b) {
            var group = b.getAttribute('data-cozy-filter');
            var all = boxes.filter(function (x) { return x.getAttribute('data-cozy-filter') === group; });
            var on = all.filter(function (x) { return x.checked; });
            return b.checked && on.length && on.length < all.length;
          });
          active.hidden = tags.length === 0;
          $$('.search-results__active-filter-tag', active).forEach(function (t) { t.parentNode.removeChild(t); });
          tags.forEach(function (b) {
            var tag = document.createElement('div');
            tag.className = 'search-results__active-filter-tag';
            var label = document.createElement('span');
            label.textContent = b.parentNode.textContent.trim();
            var remove = document.createElement('button');
            remove.type = 'button';
            remove.setAttribute('aria-label', 'Remove filter');
            remove.textContent = '×';
            remove.addEventListener('click', function () { b.checked = false; apply(); });
            tag.appendChild(label);
            tag.appendChild(remove);
            active.appendChild(tag);
          });
        }
      };

      boxes.forEach(function (b) { b.addEventListener('change', apply); });
      var applyBtn = page.querySelector('[data-cozy-apply]');
      if (applyBtn) { applyBtn.addEventListener('click', apply); }
    });

    /* the search page's grid and list views */
    $$('[data-cozy-view]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var grid = btn.closest('main') && btn.closest('main').querySelector('[data-cozy-grid]');
        var list = btn.getAttribute('data-cozy-view') === 'list';
        if (grid) { grid.classList.toggle('is-list-view', list); }
        $$('[data-cozy-view]').forEach(function (b) { b.classList.toggle('search-results__view-btn--active', b === btn); });
      });
    });

    /* quick view: the modal every product card opens, filled from the card */
    var modal = document.getElementById('quickViewModal');
    if (modal) {
      var mainImg = document.getElementById('quickViewMainImage');
      var thumbs = document.getElementById('quickViewThumbs');
      var swap = function (src, alt, thumb) {
        if (!mainImg) { return; }
        mainImg.style.opacity = '0';
        setTimeout(function () { mainImg.src = src; mainImg.alt = alt || ''; mainImg.style.opacity = '1'; }, 200);
        $$('.quickview__thumbnail', thumbs).forEach(function (t) { t.classList.toggle('quickview__thumbnail--active', t === thumb); });
      };
      var opener = null;
      var open = function (card) {
        var d = function (name) { return card.getAttribute('data-qv-' + name) || ''; };
        var images = d('images') ? d('images').split('|') : [];
        var set = function (id, text) { var el = document.getElementById(id); if (el) { el.textContent = text; } };
        var show = function (id, on) { var el = document.getElementById(id); if (el) { el.hidden = !on; } };

        if (thumbs) {
          thumbs.innerHTML = '';
          if (images.length > 1) {
            images.forEach(function (src, i) {
              var t = document.createElement('button');
              t.type = 'button';
              t.className = 'quickview__thumbnail' + (i === 0 ? ' quickview__thumbnail--active' : '');
              t.setAttribute('aria-label', 'View ' + (i + 1));
              var img = document.createElement('img');
              img.className = 'quickview__thumbnail-img';
              img.src = src;
              img.alt = 'View ' + (i + 1);
              img.loading = 'lazy';
              t.appendChild(img);
              t.addEventListener('click', function () { swap(src, d('title'), t); });
              thumbs.appendChild(t);
            });
          }
          thumbs.hidden = images.length < 2;
        }
        if (mainImg) { mainImg.style.opacity = '1'; mainImg.src = d('image'); mainImg.alt = d('title'); }

        var sale = !!d('compare');
        show('quickViewBadge', sale);
        set('quickViewBadge', d('soldout') === 'true' ? 'Sold Out' : 'Sale');
        show('quickViewBadge', sale || d('soldout') === 'true');
        set('quickViewVendor', d('vendor'));
        set('quickview__title', d('title'));
        set('quickViewOriginal', d('compare'));
        show('quickViewOriginal', sale);
        set('quickViewCurrent', d('price'));
        set('quickViewSavings', d('save') ? 'Save ' + d('save') + '%' : '');
        show('quickViewSavings', !!d('save'));
        var desc = document.getElementById('quickViewDescription');
        if (desc) { var p = desc.querySelector('p'); if (p) { p.textContent = d('excerpt'); } desc.hidden = !d('excerpt'); }

        /* one variant, in stock: add it here. Anything to choose: the product page */
        var direct = !!d('variant') && d('soldout') !== 'true';
        var form = document.getElementById('quickViewForm');
        var variant = document.getElementById('quickViewVariantId');
        if (form) { form.action = d('add') || form.action; }
        if (variant) { variant.value = d('variant'); }
        show('quickViewQtyBox', direct);
        show('quickViewAddBtn', direct);
        show('quickViewSelectLink', !direct);
        var link = document.getElementById('quickViewSelectLink');
        if (link) { link.href = d('url'); }
        var full = document.getElementById('quickViewFullLink');
        if (full) { full.href = d('url'); }

        modal.hidden = false;
        modal.classList.add('quickview--active');
        document.body.style.overflow = 'hidden';
        var close = modal.querySelector('.quickview__close');
        if (close) { setTimeout(function () { close.focus(); }, 100); }
      };
      var close = function () {
        modal.classList.remove('quickview--active');
        document.body.style.overflow = '';
        setTimeout(function () { modal.hidden = true; }, 300);
        if (opener) { opener.focus(); opener = null; }
      };
      $$('[data-cozy-quickview]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          var card = btn.closest('[data-product-card]');
          if (!card) { return; }
          opener = btn;
          open(card);
        });
      });
      $$('[data-qv-close]', modal).forEach(function (el) { el.addEventListener('click', close); });
      document.addEventListener('keydown', function (e) {
        if (!modal.classList.contains('quickview--active')) { return; }
        if (e.key === 'Escape') { close(); }
        if (e.key === 'Tab') {
          var focusable = $$('button, [href], input, select, textarea', modal).filter(function (el) { return !el.hidden && el.offsetParent !== null; });
          if (!focusable.length) { return; }
          var first = focusable[0], last = focusable[focusable.length - 1];
          if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
          else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
        }
      });
    }

    /* the private sale's countdown */
    $$('[data-cozy-countdown]').forEach(function (box) {
      var raw = box.getAttribute('data-cozy-countdown').trim();
      var end = new Date(/T/.test(raw) ? raw : raw + 'T23:59:59');
      if (isNaN(end)) { box.hidden = true; return; }
      var pad = function (n) { return (n < 10 ? '0' : '') + n; };
      var tick = function () {
        var s = Math.floor((end - new Date()) / 1000);
        if (s <= 0) { box.hidden = true; return; }
        var d = box.querySelector('[data-d]'), h = box.querySelector('[data-h]'), m = box.querySelector('[data-m]');
        if (d) { d.textContent = pad(Math.floor(s / 86400)); }
        if (h) { h.textContent = pad(Math.floor(s % 86400 / 3600)); }
        if (m) { m.textContent = pad(Math.floor(s % 3600 / 60)); }
        setTimeout(tick, 30000);
      };
      tick();
    });

    /* a story's contents list, from its headings */
    var toc = document.querySelector('[data-cozy-toc]');
    var body = document.querySelector('.article-content__body');
    if (toc && body) {
      var heads = $$('h2, h3', body);
      var list = toc.querySelector('.sidebar-widget__toc-list');
      heads.forEach(function (h) {
        if (!h.id) {
          var base = h.textContent.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'section';
          var id = base, n = 2;
          while (document.getElementById(id)) { id = base + '-' + n; n += 1; } // keep ids apart
          h.id = id;
        }
        var a = document.createElement('a');
        a.href = '#' + h.id;
        a.className = 'sidebar-widget__toc-item';
        a.textContent = h.textContent;
        list.appendChild(a);
      });
      toc.hidden = heads.length < 2;
    }

    /* a writer's links, when they have none */
    $$('.cozy-author-links').forEach(function (row) { if (!row.querySelector('a')) { row.hidden = true; } });
  });
})();
