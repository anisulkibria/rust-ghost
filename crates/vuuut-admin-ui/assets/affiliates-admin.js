/* Tools → Affiliates: copy a cloaked link or a referral link to the
 * clipboard. Every page works without it. */
(function () {
  'use strict';
  document.addEventListener('click', function (e) {
    var b = e.target.closest('[data-copy-text]');
    if (!b || !navigator.clipboard) { return; }
    e.preventDefault();
    navigator.clipboard.writeText(b.getAttribute('data-copy-text')).then(function () {
      var was = b.textContent;
      b.textContent = 'Copied';
      setTimeout(function () { b.textContent = was; }, 1500);
    });
  });
})();
