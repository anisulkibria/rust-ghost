/* The property catalogue's script. Every page works without it; the server
 * checks everything again. What it adds:
 *  - saved homes: a member's are stored with their account (the heart asks
 *    for JSON); a visitor's are kept in this browser, and brought into the
 *    account when they sign in;
 *  - compare: tick up to four homes, then compare them side by side;
 *  - the map: Leaflet with OpenStreetMap tiles, a price pin per home;
 *  - the photo gallery, full screen with arrows and the keyboard;
 *  - the mortgage calculator, as the numbers change;
 *  - the enquiry form: viewing fields only for a viewing;
 *  - "Share", and confirmations (data-confirm="Title|Detail").
 * Text is placed with textContent; popups are built from DOM nodes. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function store(key, fallback) { try { return JSON.parse(localStorage.getItem(key)) || fallback; } catch (e) { return fallback; } }
  function keep(key, v) { try { localStorage.setItem(key, JSON.stringify(v)); } catch (e) { /* private mode */ } }
  function el(tag, cls, text) { var n = document.createElement(tag); if (cls) { n.className = cls; } if (text != null) { n.textContent = text; } return n; }

  ready(function () {
    var root = document.querySelector('.vh');
    if (!root) { return; }
    var base = root.getAttribute('data-base') || '/properties/';
    var member = root.getAttribute('data-member') === '1';

    // ---- saved homes -----------------------------------------------------
    var FAV = 'vh-favs';
    function paintHearts(ids) {
      document.querySelectorAll('[data-fav]').forEach(function (f) {
        var on = ids.indexOf(f.getAttribute('data-fav')) >= 0;
        var b = f.querySelector('button');
        b.classList.toggle('on', on);
        b.setAttribute('aria-pressed', on ? 'true' : 'false');
        b.textContent = on ? '♥' : '♡';
      });
      var c = document.querySelector('[data-saved-count]');
      if (c && !member) { c.textContent = ids.length ? String(ids.length) : ''; }
    }
    if (!member) { paintHearts(store(FAV, [])); }
    if (member && store(FAV, []).length && window.fetch) {
      var body = new URLSearchParams(); body.set('ids', store(FAV, []).join(','));
      fetch(base + 'saved/merge/', { method: 'POST', credentials: 'same-origin', body: body, headers: { 'Accept': 'application/json' } })
        .then(function (r) { if (r.ok) { keep(FAV, []); } });
    }
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (!f.matches || !f.matches('form[data-fav]') || !window.fetch) { return; }
      e.preventDefault();
      var id = f.getAttribute('data-fav');
      var b = f.querySelector('button');
      function local() {
        var ids = store(FAV, []);
        var i = ids.indexOf(id);
        if (i >= 0) { ids.splice(i, 1); } else { ids.unshift(id); }
        keep(FAV, ids.slice(0, 100));
        paintHearts(ids);
      }
      if (!member) { local(); return; }
      fetch(f.action, { method: 'POST', credentials: 'same-origin', headers: { 'Accept': 'application/json' } })
        .then(function (r) { if (r.status === 401) { member = false; local(); return null; } if (!r.ok) { throw new Error(); } return r.json(); })
        .then(function (d) {
          if (!d) { return; }
          document.querySelectorAll('[data-fav="' + id + '"] button').forEach(function (x) { x.classList.toggle('on', d.saved); x.textContent = d.saved ? '♥' : '♡'; x.setAttribute('aria-pressed', d.saved ? 'true' : 'false'); });
          var c = document.querySelector('[data-saved-count]'); if (c) { c.textContent = d.count ? String(d.count) : ''; }
        })
        .catch(function () { f.submit(); });
      b.blur();
    }, true);
    // The saved page for a visitor lists what this browser kept.
    var grid = document.querySelector('[data-saved-grid][data-guest="1"]');
    if (grid && !/[?&]ids=/.test(location.search)) {
      var ids = store(FAV, []);
      if (ids.length) { location.replace(location.pathname + '?ids=' + encodeURIComponent(ids.join(','))); }
    }

    // ---- compare ---------------------------------------------------------
    var CMP = 'vh-compare';
    var bar = document.querySelector('[data-compare-bar]');
    function paintCompare() {
      var ids = store(CMP, []);
      document.querySelectorAll('[data-compare]').forEach(function (cb) { cb.checked = ids.indexOf(cb.getAttribute('data-compare')) >= 0; });
      if (!bar) { return; }
      bar.hidden = ids.length === 0;
      bar.querySelector('[data-compare-count]').textContent = ids.length + (ids.length === 1 ? ' home' : ' homes') + ' to compare';
      var go = bar.querySelector('[data-compare-go]');
      go.href = base + 'compare/?ids=' + ids.join(',');
      go.classList.toggle('is-disabled', ids.length < 2);
    }
    document.addEventListener('change', function (e) {
      var cb = e.target;
      if (!cb.matches || !cb.matches('[data-compare]')) { return; }
      var ids = store(CMP, []);
      var id = cb.getAttribute('data-compare');
      var i = ids.indexOf(id);
      if (cb.checked && i < 0) {
        if (ids.length >= 4) { cb.checked = false; window.alert('You can compare up to four homes.'); return; }
        ids.push(id);
      } else if (!cb.checked && i >= 0) { ids.splice(i, 1); }
      keep(CMP, ids);
      paintCompare();
    });
    if (bar) { bar.querySelector('[data-compare-clear]').addEventListener('click', function () { keep(CMP, []); paintCompare(); }); }
    paintCompare();

    // ---- the map ---------------------------------------------------------
    var results = document.querySelector('[data-results]');
    var mapBox = document.querySelector('[data-map]');
    var map = null;
    function money(s) { return s; }
    // Leaflet comes from the Tools → Maps runtime, in the site's map style.
    function loadMap() {
      if (map || !mapBox || !window.VuuutMaps) { return; }
      window.VuuutMaps.load().then(function (L) { if (!map) { drawMap(L); } });
    }
    function drawMap(L) {
      map = L.map(mapBox, { scrollWheelZoom: false });
      L.tileLayer(mapBox.getAttribute('data-tiles') || 'https://tile.openstreetmap.org/{z}/{x}/{y}.png', { maxZoom: 19, maxNativeZoom: +mapBox.getAttribute('data-max') || 19, subdomains: 'abcd', attribution: mapBox.getAttribute('data-attribution') || '&copy; OpenStreetMap contributors' }).addTo(map);
      fetch(results.getAttribute('data-map-src'), { credentials: 'same-origin', headers: { 'Accept': 'application/json' } })
        .then(function (r) { return r.json(); })
        .then(function (d) {
          var pins = d.pins || [];
          if (!pins.length) { map.setView([20, 0], 2); return; }
          var bounds = [];
          pins.forEach(function (p) {
            var label = el('span', 'vh-pin vh-pin-' + p.market, money(p.short));
            var icon = L.divIcon({ className: 'vh-pin-wrap', html: label.outerHTML, iconSize: null });
            var pop = el('a', 'vh-pop-card'); pop.href = p.url;
            if (p.image) { var im = el('img'); im.src = p.image; im.alt = ''; pop.appendChild(im); }
            pop.appendChild(el('b', null, p.price));
            pop.appendChild(el('span', null, p.title));
            var specs = [p.beds ? p.beds + ' bd' : '', p.baths ? p.baths + ' ba' : ''].filter(Boolean).join(' · ');
            if (specs) { pop.appendChild(el('small', null, specs)); }
            L.marker([p.lat, p.lng], { icon: icon, title: p.title }).addTo(map).bindPopup(pop, { maxWidth: 240 });
            bounds.push([p.lat, p.lng]);
          });
          map.fitBounds(bounds, { padding: [30, 30], maxZoom: 15 });
        });
    }
    document.querySelectorAll('[data-view]').forEach(function (b) {
      b.addEventListener('click', function () {
        var split = b.getAttribute('data-view') === 'split';
        document.querySelectorAll('[data-view]').forEach(function (x) { x.classList.toggle('on', x === b); });
        results.classList.toggle('is-split', split);
        mapBox.hidden = !split;
        try { localStorage.setItem('vh-view', split ? 'split' : 'list'); } catch (e) { /* ignore */ }
        if (split) { setTimeout(function () { loadMap(); if (map) { map.invalidateSize(); } }, 30); }
      });
    });
    try { if (localStorage.getItem('vh-view') === 'split' && mapBox) { var sb = document.querySelector('[data-view="split"]'); if (sb) { window.addEventListener('load', function () { sb.click(); }); } } } catch (e) { /* ignore */ }

    // ---- gallery ---------------------------------------------------------
    var photosNode = document.querySelector('[data-photos]');
    var photos = [];
    try { photos = photosNode ? JSON.parse(photosNode.textContent) : []; } catch (e) { photos = []; }
    var box = null, at = 0;
    function show(i) {
      at = (i + photos.length) % photos.length;
      box.querySelector('img').src = photos[at];
      box.querySelector('.vh-lb-count').textContent = (at + 1) + ' / ' + photos.length;
    }
    function openBox(i) {
      if (!photos.length) { return; }
      if (!box) {
        box = el('div', 'vh-lightbox');
        box.setAttribute('role', 'dialog');
        box.setAttribute('aria-label', 'Photos');
        var img = el('img'); img.alt = '';
        var prev = el('button', 'vh-lb-prev', '‹'), next = el('button', 'vh-lb-next', '›'), close = el('button', 'vh-lb-close', '×');
        [prev, next, close].forEach(function (x) { x.type = 'button'; });
        prev.setAttribute('aria-label', 'Previous photo'); next.setAttribute('aria-label', 'Next photo'); close.setAttribute('aria-label', 'Close');
        box.appendChild(img); box.appendChild(prev); box.appendChild(next); box.appendChild(close); box.appendChild(el('span', 'vh-lb-count'));
        prev.addEventListener('click', function () { show(at - 1); });
        next.addEventListener('click', function () { show(at + 1); });
        close.addEventListener('click', function () { box.hidden = true; document.body.style.overflow = ''; });
        box.addEventListener('click', function (e) { if (e.target === box) { close.click(); } });
        document.addEventListener('keydown', function (e) {
          if (!box || box.hidden) { return; }
          if (e.key === 'Escape') { close.click(); } else if (e.key === 'ArrowLeft') { show(at - 1); } else if (e.key === 'ArrowRight') { show(at + 1); }
        });
        document.body.appendChild(box);
      }
      box.hidden = false;
      document.body.style.overflow = 'hidden';
      show(i);
    }
    document.addEventListener('click', function (e) {
      var item = e.target.closest('.vh-gal-item');
      if (item && photos.length) { e.preventDefault(); openBox(parseInt(item.getAttribute('data-index'), 10) || 0); return; }
      if (e.target.closest('[data-gallery-open]')) { openBox(0); }
    });

    // ---- mortgage --------------------------------------------------------
    var mort = document.querySelector('[data-mortgage]');
    if (mort) {
      var cur = mort.getAttribute('data-currency') || 'USD';
      var fmt;
      try { fmt = new Intl.NumberFormat(undefined, { style: 'currency', currency: cur, maximumFractionDigits: 0 }); } catch (e) { fmt = { format: function (n) { return Math.round(n).toLocaleString(); } }; }
      var out = mort.querySelector('[data-mort-out]');
      var num = function (n) { return parseFloat(String(mort.querySelector('[name=' + n + ']').value).replace(/[^0-9.]/g, '')) || 0; };
      mort.addEventListener('input', function () {
        var price = num('m_price'), dep = Math.min(num('m_dep'), 100), rate = num('m_rate'), years = num('m_years');
        var p = price * (1 - dep / 100), n = years * 12, r = rate / 100 / 12;
        if (!p || !n) { out.textContent = '—'; return; }
        var m = r === 0 ? p / n : p * r / (1 - Math.pow(1 + r, -n));
        out.textContent = fmt.format(m);
      });
    }

    // ---- enquiry ---------------------------------------------------------
    var enq = document.querySelector('[data-enquire]');
    if (enq) {
      var viewing = enq.querySelector('[data-viewing]');
      enq.addEventListener('change', function () {
        var k = enq.querySelector('[name=kind]:checked');
        viewing.hidden = !(k && k.value === 'viewing');
      });
    }

    // ---- share and confirm -----------------------------------------------
    document.addEventListener('click', function (e) {
      var b = e.target.closest('[data-share]');
      if (!b) { return; }
      var url = b.getAttribute('data-share');
      if (navigator.share) { navigator.share({ url: url, title: document.title }).catch(function () {}); return; }
      if (navigator.clipboard) { navigator.clipboard.writeText(url).then(function () { var was = b.textContent; b.textContent = 'Link copied'; setTimeout(function () { b.textContent = was; }, 1500); }); }
    });
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (f.matches && f.matches('form[data-confirm]') && !window.confirm(f.getAttribute('data-confirm').split('|').join('\n\n'))) { e.preventDefault(); }
    });
    document.addEventListener('click', function (e) {
      document.querySelectorAll('.vh details[open]').forEach(function (d) { if (!d.contains(e.target) && d.classList.contains('vh-save-search')) { d.removeAttribute('open'); } });
    });
  });
})();
