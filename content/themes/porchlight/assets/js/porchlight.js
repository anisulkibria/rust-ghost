/* Porchlight: the header's line on scroll, the phone menu, and light/dark.
 * Vuuut's community.js runs everything inside the community: likes,
 * comments, the composer's picture preview and counter, menus and sharing. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  /* The footer's wordmark: fit the SVG to the title's own shape, cut low so
   * it sinks into the panel's edge. */
  function fit() {
    var svg = document.querySelector('.ft-mark[data-fit]'); if (!svg) { return; }
    var t = svg.querySelector('text'); if (!t || !t.getBBox) { return; }
    var b = t.getBBox(); if (!b.width) { return; }
    svg.setAttribute('viewBox', [b.x, b.y + b.height * 0.1, b.width, b.height * 0.72].join(' '));
  }
  ready(function () {
    if (document.fonts && document.fonts.ready) { document.fonts.ready.then(fit); } else { fit(); }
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
  });
})();
