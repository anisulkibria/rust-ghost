/* Tools → Maps on the site.
 *
 * Every map is a .vmp block carrying its pins as JSON in data-vmp, with a
 * plain list of places beside it for people without this script. Leaflet
 * (pinned, with its integrity hash) is loaded only when the first map comes
 * near the screen.
 *
 * Apps draw through the same code: window.VuuutMaps.mount(element, config)
 * resolves to { map, markers } — the Properties catalogue uses it for its
 * price pins. config: { tiles, attribution, maxZoom, zoom, center, scroll,
 * pin, pins: [{ lat, lng, title, address, text, url, phone, image, label,
 * tint, dir, popup (a DOM node, used instead of the built card) }] }.
 */
(function () {
  'use strict';
  var me = document.currentScript || document.querySelector('script[src*="/maps/assets/"]');
  var LEAFLET = {
    css: (me && me.getAttribute('data-leaflet-css')) || 'https://unpkg.com/leaflet@1.9.4/dist/leaflet.css',
    cssSri: (me && me.getAttribute('data-leaflet-css-sri')) || '',
    js: (me && me.getAttribute('data-leaflet-js')) || 'https://unpkg.com/leaflet@1.9.4/dist/leaflet.js',
    jsSri: (me && me.getAttribute('data-leaflet-js-sri')) || ''
  };
  var loading = null;

  function load() {
    if (window.L && window.L.map) { return Promise.resolve(window.L); }
    if (loading) { return loading; }
    loading = new Promise(function (resolve, reject) {
      if (!document.querySelector('link[href="' + LEAFLET.css + '"]')) {
        var l = document.createElement('link');
        l.rel = 'stylesheet';
        l.href = LEAFLET.css;
        if (LEAFLET.cssSri) { l.integrity = LEAFLET.cssSri; }
        l.crossOrigin = '';
        document.head.appendChild(l);
      }
      var s = document.createElement('script');
      s.src = LEAFLET.js;
      if (LEAFLET.jsSri) { s.integrity = LEAFLET.jsSri; }
      s.crossOrigin = '';
      s.onload = function () { resolve(window.L); };
      s.onerror = function () { loading = null; reject(new Error('Leaflet did not load')); };
      document.head.appendChild(s);
    });
    return loading;
  }

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) { e.className = cls; }
    if (text != null) { e.textContent = text; }
    return e;
  }

  function pinIcon(L, colour, label) {
    var wrap = el('span');
    if (label) {
      var tag = el('span', 'vmp-tag', label);
      tag.style.setProperty('--vmp-pin', colour);
      wrap.appendChild(tag);
      return L.divIcon({ className: 'vmp-icon', html: wrap.innerHTML, iconSize: null, iconAnchor: [0, 0], popupAnchor: [0, -30] });
    }
    var svg = '<svg viewBox="0 0 30 40" aria-hidden="true"><path d="M15 0C6.7 0 0 6.6 0 14.8 0 25.9 15 40 15 40s15-14.1 15-25.2C30 6.6 23.3 0 15 0z" fill="' + colour.replace(/[^#a-zA-Z0-9(),. %]/g, '') + '"/><circle cx="15" cy="14.5" r="5.5" fill="#fff"/></svg>';
    return L.divIcon({ className: 'vmp-icon', html: '<span class="vmp-pin">' + svg + '</span>', iconSize: [30, 40], iconAnchor: [15, 40], popupAnchor: [0, -36] });
  }

  function card(p) {
    if (p.popup) { return p.popup; }
    var c = el('div', 'vmp-pop');
    if (p.image) { var im = el('img'); im.src = p.image; im.alt = ''; im.loading = 'lazy'; c.appendChild(im); }
    c.appendChild(el('b', null, p.title || ''));
    if (p.address) { c.appendChild(el('span', null, p.address)); }
    if (p.text) { c.appendChild(el('span', null, p.text)); }
    var nav = el('nav');
    if (p.dir) { var d = el('a', null, 'Directions'); d.href = p.dir; d.target = '_blank'; d.rel = 'noopener'; nav.appendChild(d); }
    if (p.phone) { var t = el('a', null, 'Call'); t.href = 'tel:' + p.phone.replace(/\s/g, ''); nav.appendChild(t); }
    if (p.url) { var u = el('a', null, 'More'); u.href = p.url; nav.appendChild(u); }
    if (nav.childNodes.length) { c.appendChild(nav); }
    return c;
  }

  function mount(box, cfg) {
    return load().then(function (L) {
      var canvas = box.classList.contains('vmp-canvas') || !box.querySelector('.vmp-canvas') ? box : box.querySelector('.vmp-canvas');
      var map = L.map(canvas, { scrollWheelZoom: !!cfg.scroll, zoomControl: true, attributionControl: true });
      L.tileLayer(cfg.tiles, { maxZoom: 19, maxNativeZoom: cfg.maxZoom || 19, attribution: cfg.attribution || '', subdomains: 'abcd' }).addTo(map);
      var pins = cfg.pins || [];
      var markers = pins.map(function (p) {
        var m = L.marker([p.lat, p.lng], { icon: pinIcon(L, p.tint || cfg.pin || '#e5484d', p.label), title: p.title || '', alt: p.title || '', riseOnHover: true });
        m.bindPopup(card(p), { maxWidth: 260 });
        return m.addTo(map);
      });
      if (cfg.center && cfg.zoom) {
        map.setView(cfg.center, cfg.zoom);
      } else if (pins.length === 1) {
        map.setView([pins[0].lat, pins[0].lng], cfg.zoom || 15);
      } else if (pins.length) {
        map.fitBounds(pins.map(function (p) { return [p.lat, p.lng]; }), { padding: [36, 36], maxZoom: cfg.zoom || 15 });
      } else if (cfg.center) {
        map.setView(cfg.center, cfg.zoom || 12);
      } else {
        map.setView([20, 0], 2);
      }
      if (!cfg.scroll) {
        // Scrolling the page over a map should scroll the page.
        var hint = el('div', 'vmp-hint', /Mac/.test(navigator.platform) ? 'Use ⌘ + scroll to zoom the map' : 'Use Ctrl + scroll to zoom the map');
        canvas.appendChild(hint);
        var timer = null;
        canvas.addEventListener('wheel', function (e) {
          if (e.ctrlKey || e.metaKey) {
            e.preventDefault();
            map.setZoom(map.getZoom() + (e.deltaY < 0 ? 1 : -1));
            return;
          }
          hint.classList.add('is-on');
          clearTimeout(timer);
          timer = setTimeout(function () { hint.classList.remove('is-on'); }, 900);
        }, { passive: false });
      }
      box.classList.add('is-ready');
      var outer = box.closest('.vmp');
      if (outer) { outer.classList.add('is-ready'); }
      return { map: map, markers: markers };
    });
  }

  function wireList(block, drawn) {
    var items = Array.prototype.slice.call(block.querySelectorAll('.vmp-place'));
    function mark(i) { items.forEach(function (x) { x.classList.toggle('is-on', Number(x.getAttribute('data-i')) === i); }); }
    items.forEach(function (li) {
      var i = Number(li.getAttribute('data-i'));
      var m = drawn.markers[i];
      if (!m) { return; }
      li.querySelector('.vmp-go').addEventListener('click', function () {
        drawn.map.flyTo(m.getLatLng(), Math.max(drawn.map.getZoom(), 15), { duration: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 0.6 });
        m.openPopup();
        mark(i);
      });
      m.on('click', function () { mark(i); li.scrollIntoView({ block: 'nearest' }); });
    });
    var search = block.querySelector('[data-vmp-search]');
    var none = block.querySelector('.vmp-none');
    if (search) {
      search.addEventListener('input', function () {
        var q = search.value.trim().toLowerCase();
        var shown = 0;
        items.forEach(function (li) {
          var hit = !q || li.textContent.toLowerCase().indexOf(q) >= 0;
          li.hidden = !hit;
          var m = drawn.markers[Number(li.getAttribute('data-i'))];
          if (m) { if (hit) { m.addTo(drawn.map); } else { m.remove(); } }
          if (hit) { shown++; }
        });
        if (none) { none.hidden = shown > 0; }
      });
    }
  }

  function start(block) {
    if (block.getAttribute('data-vmp-started')) { return; }
    block.setAttribute('data-vmp-started', '1');
    var cfg;
    try { cfg = JSON.parse(block.getAttribute('data-vmp')); } catch (e) { return; }
    var canvas = block.querySelector('.vmp-canvas');
    if (!canvas) { return; }
    block.style.setProperty('--vmp-pin', cfg.pin || '#e5484d');
    block.style.setProperty('--vmp-h', canvas.style.height);
    mount(canvas, cfg).then(function (drawn) { wireList(block, drawn); }).catch(function () {
      var p = canvas.querySelector('.vmp-loading');
      if (p) { p.textContent = 'The map could not load.'; }
    });
  }

  function init() {
    var blocks = Array.prototype.slice.call(document.querySelectorAll('.vmp[data-vmp]'));
    if (!blocks.length) { return; }
    if (!('IntersectionObserver' in window)) { blocks.forEach(start); return; }
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) { if (e.isIntersecting) { io.unobserve(e.target); start(e.target); } });
    }, { rootMargin: '300px 0px' });
    blocks.forEach(function (b) { io.observe(b); });
  }

  window.VuuutMaps = { mount: mount, load: load };
  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', init); } else { init(); }
})();
