/* The job board's script. Every page works without it; the server checks
 * everything again. What it adds:
 *  - the CV drop zone: drag a file on, see its name and size, and a
 *    friendly message before uploading anything that is too big;
 *  - "Send application" shows that it is sending and cannot be pressed
 *    twice;
 *  - filter selects search as soon as they change;
 *  - "Share" (the system sheet where there is one) and "Copy link".
 * Text is placed with textContent. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  var MAX = 5 * 1024 * 1024;

  ready(function () {
    var root = document.querySelector('.vj');
    if (!root) { return; }

    // ---- the CV drop zone --------------------------------------------------
    root.querySelectorAll('[data-drop]').forEach(function (zone) {
      var input = zone.querySelector('input[type=file]');
      var text = zone.querySelector('[data-drop-text]');
      var original = text ? text.cloneNode(true) : null;
      function show() {
        var f = input.files && input.files[0];
        if (!text) { return; }
        text.textContent = '';
        if (!f) {
          zone.classList.remove('has-file');
          if (original) { Array.prototype.forEach.call(original.childNodes, function (n) { text.appendChild(n.cloneNode(true)); }); }
          return;
        }
        var b = document.createElement('b');
        var s = document.createElement('span');
        s.className = 'vj-muted';
        if (f.size > MAX) {
          b.textContent = 'That file is too big';
          s.textContent = f.name + ' is ' + (f.size / 1048576).toFixed(1) + ' MB — CVs can be up to 5 MB.';
          input.value = '';
          zone.classList.remove('has-file');
        } else {
          b.textContent = f.name;
          s.textContent = Math.max(1, Math.round(f.size / 1024)) + ' KB · click to choose another';
          zone.classList.add('has-file');
        }
        text.appendChild(b);
        text.appendChild(s);
      }
      input.addEventListener('change', show);
      ['dragenter', 'dragover'].forEach(function (e) { zone.addEventListener(e, function () { zone.classList.add('is-over'); }); });
      ['dragleave', 'drop'].forEach(function (e) { zone.addEventListener(e, function () { zone.classList.remove('is-over'); }); });
    });

    // ---- sending -------------------------------------------------------------
    root.querySelectorAll('[data-apply]').forEach(function (form) {
      form.addEventListener('submit', function () {
        var b = form.querySelector('[data-submit]');
        if (b) { b.disabled = true; b.textContent = 'Sending…'; }
      });
    });

    // ---- filters search as they change -----------------------------------
    var search = root.querySelector('.vj-search');
    if (search) {
      search.querySelectorAll('.vj-search-filters select').forEach(function (s) {
        s.addEventListener('change', function () { search.submit(); });
      });
    }

    // ---- share and copy ----------------------------------------------------
    root.addEventListener('click', function (e) {
      var share = e.target.closest('[data-share]');
      var copy = e.target.closest('[data-copy]');
      var url = share ? share.getAttribute('data-share') : copy ? copy.getAttribute('data-copy') : null;
      if (!url) { return; }
      e.preventDefault();
      if (share && navigator.share) {
        navigator.share({ title: document.title, url: url }).catch(function () {});
        return;
      }
      var btn = share || copy;
      if (navigator.clipboard) {
        navigator.clipboard.writeText(url).then(function () {
          var was = btn.textContent;
          btn.textContent = 'Link copied';
          setTimeout(function () { btn.textContent = was; }, 1800);
        });
      }
    });
  });
})();
