/* The affiliate portal's script. The page works without it. What it adds:
 *  - "Copy" for the referral link and for each creative's HTML;
 *  - the link builder: paste any page of this site, get it with your code
 *    (only links to this site are built).
 * Text is placed with textContent. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function copy(text, btn) {
    if (!navigator.clipboard) { return; }
    navigator.clipboard.writeText(text).then(function () {
      var was = btn.textContent;
      btn.textContent = 'Copied';
      setTimeout(function () { btn.textContent = was; }, 1600);
    });
  }
  ready(function () {
    var root = document.querySelector('.va');
    if (!root) { return; }
    root.addEventListener('click', function (e) {
      var b = e.target.closest('[data-copy]');
      if (b) { var src = root.querySelector('[data-copy-src]'); if (src) { src.select(); copy(src.value, b); } return; }
      var p = e.target.closest('[data-copy-prev]');
      if (p) { var t = p.previousElementSibling; if (t) { t.select(); copy(t.value, p); } }
    });
    var builder = root.querySelector('[data-builder]');
    if (builder) {
      var site = builder.getAttribute('data-site'), param = builder.getAttribute('data-param'), code = builder.getAttribute('data-code');
      var input = builder.querySelector('input'), out = builder.querySelector('[data-built]');
      builder.addEventListener('submit', function (e) { e.preventDefault(); });
      input.addEventListener('input', function () {
        var v = input.value.trim();
        out.textContent = '';
        if (!v) { return; }
        var u;
        try { u = new URL(v, site + '/'); } catch (err) { out.textContent = 'That is not an address.'; return; }
        if (u.origin !== new URL(site).origin) { out.textContent = 'Only pages of this site can carry your code.'; return; }
        u.searchParams.set(param, code);
        out.textContent = u.toString();
      });
    }
  });
})();
