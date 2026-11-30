/* The forums' script. Every form posts and works without it; the server
 * checks everything again. What it adds:
 *  - likes and bookmarks without a page load (the form asks for JSON);
 *  - the Markdown toolbar, picture uploads into the post, a preview;
 *  - Quote and Reply, which fill the reply box;
 *  - growing text areas, Ctrl/⌘+Enter to send, a warning before leaving
 *    a half-written post;
 *  - confirmations (data-confirm="Title|Detail"), a reason for a report;
 *  - copying a post's link;
 *  - closing open menus on an outside click.
 * Text is placed with textContent or a textarea's value only; preview HTML
 * comes from the server's own renderer. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }

  function insert(t, before, after, placeholder) {
    var s = t.selectionStart, e = t.selectionEnd, v = t.value;
    var sel = v.slice(s, e) || placeholder || '';
    t.value = v.slice(0, s) + before + sel + after + v.slice(e);
    t.focus();
    t.selectionStart = s + before.length;
    t.selectionEnd = s + before.length + sel.length;
    t.dispatchEvent(new Event('input'));
  }
  function prefixLines(t, prefix) {
    var s = t.selectionStart, e = t.selectionEnd, v = t.value;
    var start = v.lastIndexOf('\n', s - 1) + 1;
    var block = v.slice(start, e) || 'text';
    var out = block.split('\n').map(function (l) { return prefix + l; }).join('\n');
    t.value = v.slice(0, start) + out + v.slice(e);
    t.focus();
    t.selectionStart = start;
    t.selectionEnd = start + out.length;
    t.dispatchEvent(new Event('input'));
  }
  function append(t, text) {
    var v = t.value.replace(/\s+$/, '');
    t.value = (v ? v + '\n\n' : '') + text;
    t.focus();
    t.selectionStart = t.selectionEnd = t.value.length;
    t.dispatchEvent(new Event('input'));
  }

  ready(function () {
    var dirty = false;

    // Likes and bookmarks.
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (!f.matches || !window.fetch) { return; }
      var like = f.matches('form[data-like]'), mark = f.matches('form[data-bookmark]');
      if (!like && !mark) { return; }
      e.preventDefault();
      var btn = f.querySelector('button');
      fetch(f.action, { method: 'POST', credentials: 'same-origin', headers: { 'Accept': 'application/json' } })
        .then(function (r) { if (!r.ok) { throw new Error(); } return r.json(); })
        .then(function (d) {
          if (like) {
            btn.classList.toggle('on', !!d.liked);
            btn.setAttribute('aria-pressed', d.liked ? 'true' : 'false');
            btn.querySelector('.vq-heart').textContent = d.liked ? '♥' : '♡';
            btn.querySelector('[data-n]').textContent = d.count > 0 ? String(d.count) : '';
            if (d.liked) { btn.classList.remove('vq-pop'); void btn.offsetWidth; btn.classList.add('vq-pop'); }
          } else {
            btn.classList.toggle('on', !!d.bookmarked);
            btn.setAttribute('aria-pressed', d.bookmarked ? 'true' : 'false');
            btn.textContent = d.bookmarked ? '★' : '☆';
          }
        })
        .catch(function () { f.submit(); });
    }, true);

    // Confirmations and report reasons.
    document.addEventListener('submit', function (e) {
      var f = e.target;
      if (!f.matches) { return; }
      if (f.matches('form[data-confirm]')) {
        if (!window.confirm(f.getAttribute('data-confirm').split('|').join('\n\n'))) { e.preventDefault(); e.stopImmediatePropagation(); }
      } else if (f.matches('form[data-report]')) {
        var reason = window.prompt('What is wrong with this post? (optional — this goes to the moderators)', '');
        if (reason === null) { e.preventDefault(); e.stopImmediatePropagation(); return; }
        f.querySelector('[name=reason]').value = reason.slice(0, 500);
      } else if (f.matches('.vq-composer-form')) {
        dirty = false;
      }
    }, true);

    // Composers.
    document.querySelectorAll('[data-composer]').forEach(function (box) {
      var t = box.querySelector('textarea[data-md-target]');
      if (!t) { return; }
      var form = t.closest('form');
      function grow() { t.style.height = 'auto'; t.style.height = Math.min(Math.max(t.scrollHeight + 2, 150), 640) + 'px'; }
      t.addEventListener('input', function () { grow(); dirty = t.value.trim().length > 0 && t.value !== t.defaultValue; });
      grow();
      t.addEventListener('keydown', function (e) {
        if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && t.value.trim()) { e.preventDefault(); dirty = false; form.requestSubmit ? form.requestSubmit() : form.submit(); }
      });
      box.querySelectorAll('[data-md]').forEach(function (b) {
        b.addEventListener('click', function () {
          switch (b.getAttribute('data-md')) {
            case 'bold': insert(t, '**', '**', 'bold text'); break;
            case 'italic': insert(t, '_', '_', 'italic text'); break;
            case 'code':
              if (t.value.slice(t.selectionStart, t.selectionEnd).indexOf('\n') >= 0) { insert(t, '```\n', '\n```', ''); } else { insert(t, '`', '`', 'code'); }
              break;
            case 'link':
              var url = window.prompt('Link address (https://…)', 'https://');
              if (url && /^https?:\/\//i.test(url)) { insert(t, '[', '](' + url + ')', 'link text'); }
              break;
            case 'quote': prefixLines(t, '> '); break;
            case 'list': prefixLines(t, '- '); break;
          }
        });
      });
      // Pictures.
      var up = box.querySelector('input[data-upload]');
      if (up && window.fetch && window.FormData) {
        up.addEventListener('change', function () {
          var file = up.files && up.files[0];
          if (!file) { return; }
          var fd = new FormData();
          fd.append('image', file);
          box.classList.add('is-uploading');
          var marker = '![Uploading ' + file.name.replace(/[\[\]]/g, '') + '…]()';
          insert(t, '\n' + marker + '\n', '', '');
          fetch(up.getAttribute('data-upload'), { method: 'POST', credentials: 'same-origin', body: fd, headers: { 'Accept': 'application/json' } })
            .then(function (r) { return r.json().then(function (d) { if (!r.ok) { throw new Error(d.error || 'Upload failed'); } return d; }); })
            .then(function (d) { t.value = t.value.replace(marker, '![' + file.name.replace(/[\[\]]/g, '').replace(/\.[a-z0-9]+$/i, '') + '](' + d.url + ')'); })
            .catch(function (err) { t.value = t.value.replace(marker, ''); window.alert(err.message || 'That picture could not be uploaded.'); })
            .then(function () { box.classList.remove('is-uploading'); up.value = ''; t.dispatchEvent(new Event('input')); });
        });
      }
      // Preview.
      var pb = box.querySelector('[data-preview]');
      var out = box.querySelector('[data-preview-out]');
      if (pb && out && window.fetch) {
        pb.addEventListener('click', function () {
          var showing = !out.hidden;
          if (showing) { out.hidden = true; t.hidden = false; pb.classList.remove('on'); pb.textContent = 'Preview'; t.focus(); return; }
          var body = new URLSearchParams();
          body.set('body', t.value);
          fetch(pb.getAttribute('data-preview'), { method: 'POST', credentials: 'same-origin', headers: { 'Accept': 'application/json', 'Content-Type': 'application/x-www-form-urlencoded' }, body: body.toString() })
            .then(function (r) { return r.json(); })
            .then(function (d) {
              out.innerHTML = d.html || '<p class="vq-muted">Nothing to preview yet.</p>';
              out.hidden = false; t.hidden = true; pb.classList.add('on'); pb.textContent = 'Write';
            });
        });
      }
    });

    // Quote and Reply fill the reply box.
    var replyBox = document.getElementById('reply');
    var replyText = replyBox && replyBox.querySelector('textarea[data-md-target]');
    var replyTo = replyBox && replyBox.querySelector('[data-reply-to]');
    var replying = replyBox && replyBox.querySelector('[data-replying]');
    function target(id, user) {
      if (!replyTo) { return; }
      replyTo.value = id;
      if (replying) {
        replying.hidden = false;
        replying.querySelector('[data-replying-name]').textContent = '@' + user;
      }
    }
    if (replying) {
      replying.querySelector('[data-replying-clear]').addEventListener('click', function () { replyTo.value = ''; replying.hidden = true; });
    }
    document.addEventListener('click', function (e) {
      var q = e.target.closest('[data-quote]');
      var r = e.target.closest('[data-reply]');
      if (!replyText || (!q && !r)) { return; }
      e.preventDefault();
      var id = (q || r).getAttribute(q ? 'data-quote' : 'data-reply');
      var user = (q || r).getAttribute(q ? 'data-quote-user' : 'data-reply-user') || '';
      target(id, user);
      if (q) {
        var raw = document.querySelector('[data-raw="' + id.replace(/[^a-f0-9]/g, '') + '"]');
        var text = window.getSelection && String(window.getSelection()).trim();
        var src = text && raw && raw.closest('.vq-post').contains(window.getSelection().anchorNode) ? text : (raw ? raw.textContent : '');
        var lines = src.split('\n').slice(0, 40).map(function (l) { return '> ' + l; }).join('\n');
        append(replyText, '> **@' + user + '** wrote:\n' + lines + '\n\n');
      }
      replyBox.scrollIntoView({ behavior: 'smooth', block: 'center' });
      replyText.focus();
    });

    // Leaving a half-written post.
    window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });

    // Copy a post's link.
    document.addEventListener('click', function (e) {
      var b = e.target.closest('[data-share]');
      if (!b) { return; }
      var url = b.getAttribute('data-share');
      if (navigator.clipboard) {
        navigator.clipboard.writeText(url).then(function () {
          var was = b.textContent;
          b.textContent = '✓ Copied';
          setTimeout(function () { b.textContent = was; }, 1500);
        });
      } else if (navigator.share) {
        navigator.share({ url: url }).catch(function () {});
      }
    });

    // Picture preview on the preferences page.
    document.querySelectorAll('input[data-preview-into]').forEach(function (input) {
      input.addEventListener('change', function () {
        var file = input.files && input.files[0];
        var tgt = document.querySelector(input.getAttribute('data-preview-into'));
        if (!file || !tgt) { return; }
        var im = document.createElement('img');
        im.className = 'vq-av vq-av-xl';
        im.src = URL.createObjectURL(file);
        im.alt = '';
        tgt.replaceChildren(im);
      });
    });

    // One open menu at a time; an outside click closes them.
    document.addEventListener('click', function (e) {
      document.querySelectorAll('.vq details.vq-menu[open]').forEach(function (d) { if (!d.contains(e.target)) { d.removeAttribute('open'); } });
    });
  });
})();
