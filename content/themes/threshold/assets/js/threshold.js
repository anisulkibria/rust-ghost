/* Threshold: the header's line on scroll, the phone menu, light and dark,
 * and on a home's page the phone bar ("Book a viewing") that stays at the
 * bottom until the price card or the enquiry form is on screen. Vuuut's
 * own properties.js runs favourites, compare, the map, the photo viewer,
 * the mortgage calculator and the viewing fields. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }

  ready(function () {
    var hd = document.querySelector('[data-header]');
    if (hd) { var on = function () { hd.classList.toggle('scrolled', window.scrollY > 8); }; window.addEventListener('scroll', on, {passive: true}); on(); }
    var m = document.querySelector('.menu'), nav = document.getElementById('nav');
    if (m && nav) { m.addEventListener('click', function () { var o = nav.classList.toggle('open'); m.setAttribute('aria-expanded', o ? 'true' : 'false'); }); }
    var t = document.querySelector('[data-scheme-toggle]');
    if (t) {
      t.addEventListener('click', function () {
        var r = document.documentElement, now = r.getAttribute('data-scheme');
        var dark = now === 'dark' || (now === 'auto' && window.matchMedia('(prefers-color-scheme: dark)').matches);
        r.setAttribute('data-scheme', dark ? 'light' : 'dark');
        try { localStorage.setItem('vuuut-scheme', dark ? 'light' : 'dark'); } catch (e) { /* private mode */ }
      });
    }

    var bar = document.querySelector('[data-viewbar]'), panel = document.querySelector('[data-panel]'), form = document.getElementById('enquire');
    if (bar && panel && 'IntersectionObserver' in window) {
      var seen = {panel: true, form: false};
      var update = function () { bar.hidden = seen.panel || seen.form || window.scrollY < 400; };
      new IntersectionObserver(function (es) { es.forEach(function (en) { seen.panel = en.isIntersecting; }); update(); }, {threshold: 0.05}).observe(panel);
      if (form) { new IntersectionObserver(function (es) { es.forEach(function (en) { seen.form = en.isIntersecting; }); update(); }, {threshold: 0.05}).observe(form); }
      window.addEventListener('scroll', update, {passive: true});
    }
  });
})();
