/* The visitor's cart count, on every page of the site. Pages are cached for
   everyone, so the count a page was rendered with can be stale or another
   visitor's empty cart; this asks the store (uncached, with the visitor's
   own cookie) and fills whatever the theme marked:

     <span data-vs-cart-count>2</span>         → "2"; hidden at 0
     <span data-vs-cart-count=" (%)"> (2)</span> → "%" is the count
     <a data-vs-cart-link="Cart">              → aria-label "Cart, 2 items"

   {{ghost_foot}} adds this script while the store is on. */
(function () {
  'use strict';
  var script = document.currentScript;
  var url = script && script.getAttribute('data-count-url');
  if (!url || !window.fetch) { return; }
  var all = function (sel) { return Array.prototype.slice.call(document.querySelectorAll(sel)); };

  var paint = function (n) {
    all('[data-vs-cart-count]').forEach(function (el) {
      var format = el.getAttribute('data-vs-cart-count');
      el.textContent = format && format.indexOf('%') !== -1 ? format.replace('%', n) : String(n);
      el.hidden = n < 1;
    });
    all('[data-vs-cart-link]').forEach(function (a) {
      var label = a.getAttribute('data-vs-cart-link') || 'Cart';
      a.setAttribute('aria-label', n > 0 ? label + ', ' + n + (n === 1 ? ' item' : ' items') : label);
    });
  };

  var load = function () {
    if (!document.querySelector('[data-vs-cart-count], [data-vs-cart-link]')) { return; }
    fetch(url, { credentials: 'same-origin', cache: 'no-store', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (j) { if (j && typeof j.count === 'number') { paint(j.count); } })
      .catch(function () {});
  };

  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', load); } else { load(); }
  /* back/forward restores a page from memory with its old count */
  window.addEventListener('pageshow', function (e) { if (e.persisted) { load(); } });
})();
