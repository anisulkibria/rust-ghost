/* Apps → Docs & Updates: the public pages work without this. It adds results
 * under the search box as you type, sends "Was this helpful?" without leaving
 * the page, marks the heading you are reading, and folds the contents on a
 * phone. Nothing is stored in the browser. */
(function () {
  function esc(s) { var d = document.createElement('div'); d.textContent = s == null ? '' : String(s); return d.innerHTML.replace(/"/g, '&quot;'); }
  function start() {
    document.querySelectorAll('.dh').forEach(function (el) { el.classList.add('dh-js'); });
    document.querySelectorAll('[data-dh-search]').forEach(search);
    document.querySelectorAll('[data-dh-feedback]').forEach(feedback);
    document.querySelectorAll('[data-dh-side]').forEach(side);
    document.querySelectorAll('[data-dh-toc]').forEach(toc);
  }

  function search(form) {
    var input = form.querySelector('input[type=search]');
    var box = form.querySelector('[data-dh-quick]');
    if (!input || !box) { return; }
    var timer, logTimer, on = -1, last = '';
    function close() { box.hidden = true; on = -1; }
    function get(q, log) { return fetch(form.dataset.dhSearch + '?q=' + encodeURIComponent(q) + (log ? '&log=1' : ''), { credentials: 'same-origin' }).then(function (r) { return r.ok ? r.json() : null; }); }
    function run() {
      var q = input.value.trim();
      last = q;
      if (q.length < 2) { return close(); }
      get(q, false).then(function (r) {
        if (!r || last !== q) { return; }
        on = -1;
        box.innerHTML = r.results.length
          ? r.results.map(function (x) { return '<a href="' + esc(x.url) + '"><b>' + esc(x.title) + '</b><span>' + esc(x.text) + '</span></a>'; }).join('') + (r.total > r.results.length ? '<a href="' + esc(r.all) + '"><b>All ' + r.total + ' results</b></a>' : '')
          : '<p>Nothing here matches. Try fewer or other words.</p>';
        box.hidden = false;
      }).catch(function () {});
    }
    input.addEventListener('input', function () {
      clearTimeout(timer); clearTimeout(logTimer);
      timer = setTimeout(run, 140);
      logTimer = setTimeout(function () { var q = input.value.trim(); if (q.length > 2) { get(q, true).catch(function () {}); } }, 1800);
    });
    form.addEventListener('submit', function (e) { clearTimeout(logTimer); if (!input.value.trim()) { e.preventDefault(); } });
    input.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') { return close(); }
      if (box.hidden || (e.key !== 'ArrowDown' && e.key !== 'ArrowUp' && e.key !== 'Enter')) { return; }
      var links = box.querySelectorAll('a');
      if (e.key === 'Enter') { if (links[on]) { e.preventDefault(); location.href = links[on].href; } return; }
      e.preventDefault();
      if (links[on]) { links[on].classList.remove('on'); }
      on = (on + (e.key === 'ArrowDown' ? 1 : -1) + links.length) % Math.max(links.length, 1);
      if (links[on]) { links[on].classList.add('on'); links[on].scrollIntoView({ block: 'nearest' }); }
    });
    document.addEventListener('click', function (e) { if (!form.contains(e.target)) { close(); } });
  }

  function feedback(form) {
    var more = form.querySelector('[data-dh-more]'), said = form.querySelector('[data-dh-said]'), counted = false;
    if (/[?&]thanks=/.test(location.search)) { said.textContent = 'Thank you. That helps us improve this page.'; }
    function send(data) {
      return fetch(form.action, { method: 'POST', credentials: 'same-origin', headers: { Accept: 'application/json', 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams(data).toString() });
    }
    form.addEventListener('change', function (e) {
      if (e.target.name !== 'helpful') { return; }
      more.classList.add('on');
      if (counted) { return; }
      counted = true;
      send({ helpful: e.target.value }).catch(function () { counted = false; });
      said.textContent = 'Thank you.';
    });
    form.addEventListener('submit', function (e) {
      e.preventDefault();
      var data = new FormData(form);
      if (!String(data.get('comment') || '').trim()) { said.textContent = 'Write a few words first.'; return; }
      if (counted) { data.append('counted', '1'); }
      send(data).then(function (r) {
        if (!r.ok) { return r.text().then(function (t) { said.textContent = t || 'That could not be sent. Please try again.'; }); }
        form.innerHTML = '<p>Thank you. Your message has been sent.</p>';
      }).catch(function () { said.textContent = 'That could not be sent. Please try again.'; });
    });
  }

  function side(nav) {
    var button = nav.querySelector('[data-dh-menu]');
    button.addEventListener('click', function () { button.setAttribute('aria-expanded', String(nav.classList.toggle('on'))); });
    var here = nav.querySelector('[aria-current]'), box = nav.querySelector('.dh-side-in');
    if (here && box.scrollHeight > box.clientHeight) { box.scrollTop = here.offsetTop - box.clientHeight / 3; }
  }

  function toc(nav) {
    var links = [].slice.call(nav.querySelectorAll('a'));
    var heads = links.map(function (a) { return document.getElementById(decodeURIComponent(a.hash.slice(1))); });
    var waiting = false;
    function mark() {
      waiting = false;
      var at = -1;
      heads.forEach(function (h, i) { if (h && h.getBoundingClientRect().top < 130) { at = i; } });
      links.forEach(function (a, i) { a.classList.toggle('on', i === Math.max(at, 0)); });
    }
    addEventListener('scroll', function () { if (!waiting) { waiting = true; requestAnimationFrame(mark); } }, { passive: true });
    mark();
  }

  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', start); } else { start(); }
})();
