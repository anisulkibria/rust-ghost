/* The community's script. Every form posts and works without it; the
 * server checks everything again. What it adds:
 *  - likes without a page load (the form asks for JSON);
 *  - text areas that grow, a character count, Enter to send a message;
 *  - a preview of a picture before it is posted or saved;
 *  - confirmations (data-confirm="Title|Detail"), a reason for a report;
 *  - "Share" copies the post's address (or opens the system share sheet);
 *  - the message list scrolled to the newest.
 * Text is placed with textContent only. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }

  ready(function () {
    // Likes.
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (!f.matches || !f.matches('form[data-like]') || !window.fetch) { return; }
      e.preventDefault();
      var btn = f.querySelector('button');
      fetch(f.action, { method: 'POST', credentials: 'same-origin', headers: { 'Accept': 'application/json' } })
        .then(function (r) { if (!r.ok) { throw new Error(); } return r.json(); })
        .then(function (d) {
          btn.classList.toggle('on', !!d.liked);
          btn.setAttribute('aria-pressed', d.liked ? 'true' : 'false');
          btn.querySelector('.vc-heart').textContent = d.liked ? '♥' : '♡';
          btn.querySelector('[data-n]').textContent = d.count > 0 ? String(d.count) : '';
          if (d.liked) { btn.classList.remove('vc-pop'); void btn.offsetWidth; btn.classList.add('vc-pop'); }
        })
        .catch(function () { f.submit(); });
    }, true);

    // Confirmations and report reasons.
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (!f.matches) { return; }
      if (f.matches('form[data-confirm]')) {
        var parts = f.getAttribute('data-confirm').split('|');
        if (!window.confirm(parts.join('\n\n'))) { e.preventDefault(); e.stopImmediatePropagation(); }
      } else if (f.matches('form[data-report]')) {
        var reason = window.prompt('What is wrong with it? (optional — this goes to the moderators)', '');
        if (reason === null) { e.preventDefault(); e.stopImmediatePropagation(); return; }
        f.querySelector('[name=reason]').value = reason.slice(0, 500);
      }
    }, true);

    // Growing text areas, counts, Enter to send.
    document.querySelectorAll('textarea[data-autogrow]').forEach(function (t) {
      function grow() { t.style.height = 'auto'; t.style.height = Math.min(t.scrollHeight + 2, 420) + 'px'; }
      t.addEventListener('input', grow);
      grow();
      var form = t.closest('form');
      var count = form && form.querySelector('[data-count]');
      var max = parseInt(t.getAttribute('maxlength'), 10) || 0;
      if (count && max) {
        t.addEventListener('input', function () {
          var left = max - t.value.length;
          count.textContent = left < 200 ? String(left) : '';
        });
      }
      if (t.hasAttribute('data-submit-on-enter')) {
        t.addEventListener('keydown', function (e) {
          if (e.key === 'Enter' && !e.shiftKey && !e.isComposing && t.value.trim()) { e.preventDefault(); form.requestSubmit ? form.requestSubmit() : form.submit(); }
        });
      }
    });

    // Picture previews.
    document.querySelectorAll('input[data-image-input]').forEach(function (input) {
      var box = input.closest('form').querySelector('[data-preview]');
      if (!box) { return; }
      var img = box.querySelector('img');
      input.addEventListener('change', function () {
        var file = input.files && input.files[0];
        if (!file) { box.hidden = true; return; }
        img.src = URL.createObjectURL(file);
        box.hidden = false;
      });
      box.querySelector('[data-clear-image]').addEventListener('click', function () { input.value = ''; box.hidden = true; });
    });
    document.querySelectorAll('input[data-preview-into]').forEach(function (input) {
      input.addEventListener('change', function () {
        var file = input.files && input.files[0];
        var target = document.querySelector(input.getAttribute('data-preview-into'));
        if (!file || !target) { return; }
        var url = URL.createObjectURL(file);
        if (target.matches('[data-avatar-preview]')) {
          var im = document.createElement('img');
          im.className = 'vc-av vc-av-xl';
          im.src = url;
          im.alt = '';
          target.replaceChildren(im);
        } else {
          target.style.backgroundImage = 'url("' + url + '")';
        }
      });
    });

    // Share.
    document.addEventListener('click', function (e) {
      var b = e.target.closest('[data-share]');
      if (!b) { return; }
      var url = b.getAttribute('data-share');
      if (navigator.share) { navigator.share({ url: url }).catch(function () {}); return; }
      if (navigator.clipboard) {
        navigator.clipboard.writeText(url).then(function () {
          var was = b.textContent;
          b.textContent = 'Link copied';
          setTimeout(function () { b.textContent = was; }, 1600);
        });
      }
    });

    // Newest message in view.
    document.querySelectorAll('[data-scroll-bottom]').forEach(function (el) { el.scrollTop = el.scrollHeight; });
  });
})();
