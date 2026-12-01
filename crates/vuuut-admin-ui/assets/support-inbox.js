/* Tools → Live Chat & Customer Support: the live inbox.
 *
 * The page works without this: every action is a form. This polls
 * live.json for new messages, the list and the visitor's typing; sends
 * replies without a reload; reports the agent's typing; offers canned
 * replies on "/"; chimes and notifies when a visitor writes. Message and
 * list HTML comes from the server, built from escaped text.
 */
(function () {
  'use strict';

  // Settings page: keep the colour picker and its text box in step.
  var pick = document.querySelector('[data-sp-color]'), text = document.querySelector('[data-sp-color-text]');
  if (pick && text) {
    pick.addEventListener('input', function () { text.value = pick.value; });
    text.addEventListener('input', function () { if (/^#[0-9a-f]{6}$/i.test(text.value)) pick.value = text.value; });
  }

  var root = document.querySelector('.sp-inbox');
  if (!root) return;
  var live = root.getAttribute('data-live');
  var cid = root.getAttribute('data-conversation');
  var after = Number(root.getAttribute('data-after') || 0);
  var query = root.getAttribute('data-query') || '';
  var me = root.getAttribute('data-me') || '';
  var sound = root.getAttribute('data-sound') === '1';
  var list = root.querySelector('[data-sp-list]');
  var msgs = root.querySelector('[data-sp-messages]');
  var typing = root.querySelector('[data-sp-typing]');
  var composer = root.querySelector('[data-sp-composer]');
  var input = root.querySelector('[data-sp-input]');
  var pop = root.querySelector('[data-sp-canned]');
  var canned = [];
  try { canned = JSON.parse((document.getElementById('sp-canned') || {}).textContent || '[]'); } catch (e) { canned = []; }
  var baseTitle = document.title, lastUnread = null, timer = null, busy = false, typingSent = 0, chosenCanned = '';

  function scrollDown(force) {
    if (!msgs) return;
    var near = msgs.scrollHeight - msgs.scrollTop - msgs.clientHeight < 160;
    if (force || near) msgs.scrollTop = msgs.scrollHeight;
  }
  scrollDown(true);

  function chime() {
    if (!sound) return;
    try {
      var A = window.AudioContext || window.webkitAudioContext; if (!A) return;
      var ctx = chime.ctx || (chime.ctx = new A()), o = ctx.createOscillator(), g = ctx.createGain();
      o.frequency.setValueAtTime(660, ctx.currentTime); o.frequency.setValueAtTime(990, ctx.currentTime + 0.1);
      g.gain.setValueAtTime(0.0001, ctx.currentTime); g.gain.exponentialRampToValueAtTime(0.15, ctx.currentTime + 0.02); g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + 0.4);
      o.connect(g); g.connect(ctx.destination); o.start(); o.stop(ctx.currentTime + 0.45);
    } catch (e) { /* silent */ }
  }

  function notify(n) {
    if (!document.hidden || !('Notification' in window) || Notification.permission !== 'granted') return;
    try { new Notification('New chat message', { body: n === 1 ? 'A visitor is waiting for a reply.' : n + ' conversations are waiting.', tag: 'vuuut-support' }); } catch (e) { /* ignore */ }
  }
  // Ask once, on the first click anywhere in the inbox — never on load.
  root.addEventListener('click', function ask() {
    root.removeEventListener('click', ask);
    if ('Notification' in window && Notification.permission === 'default') Notification.requestPermission();
  });

  function badge(n) {
    document.title = (n > 0 ? '(' + n + ') ' : '') + baseTitle;
    document.querySelectorAll('[data-sp-unread]').forEach(function (b) { b.textContent = n; b.hidden = !n; });
  }

  function url() {
    var u = live + (query ? query + '&' : '?') + 'after=' + after;
    if (cid) u += '&c=' + encodeURIComponent(cid) + (document.hidden ? '' : '&focus=1');
    return u;
  }

  function poll() {
    clearTimeout(timer);
    fetch(url(), { credentials: 'same-origin', headers: { Accept: 'application/json' }, cache: 'no-store' })
      .then(function (r) { if (r.status === 401) { throw new Error('signed out'); } return r.json(); })
      .then(function (j) {
        if (list && typeof j.list === 'string' && list.innerHTML !== j.list) {
          var top = list.scrollTop; list.innerHTML = j.list; list.scrollTop = top;
        }
        var c = j.conversation;
        if (c && msgs) {
          if (c.html) {
            var tmp = document.createElement('div'); tmp.innerHTML = c.html;
            Array.prototype.slice.call(tmp.children).forEach(function (el) {
              var seq = Number(el.getAttribute('data-seq') || 0);
              if (seq && !msgs.querySelector('[data-seq="' + seq + '"]')) msgs.insertBefore(el, typing);
            });
            scrollDown(false);
          }
          after = Math.max(after, c.after || 0);
          if (typing) typing.hidden = !c.typing;
          var chip = root.querySelector('[data-sp-status]');
          if (chip && c.status_html && chip.outerHTML !== c.status_html) chip.outerHTML = c.status_html;
        }
        if (lastUnread !== null && j.unread > lastUnread) { chime(); notify(j.unread); }
        else if (c && c.visitor_new && document.hidden) { chime(); }
        lastUnread = j.unread;
        badge(j.unread);
        schedule();
      })
      .catch(function (e) { if (String(e.message) !== 'signed out') schedule(true); });
  }
  function schedule(slow) { timer = setTimeout(poll, slow ? 15000 : (document.hidden ? 12000 : 3000)); }
  document.addEventListener('visibilitychange', function () { if (!document.hidden) poll(); });
  schedule();

  if (!composer) return;

  // Reply / private note.
  function mode() { var n = composer.querySelector('input[name="kind"]:checked'); return n ? n.value : 'reply'; }
  composer.addEventListener('change', function (e) {
    if (e.target.name === 'kind') {
      composer.classList.toggle('note', mode() === 'note');
      input.placeholder = mode() === 'note' ? 'Write a private note — only the team sees it' : input.getAttribute('data-reply-ph');
      input.focus();
    }
  });
  input.setAttribute('data-reply-ph', input.placeholder);

  function send() {
    if (busy) return;
    var body = input.value.trim(); if (!body) return;
    busy = true;
    var data = new URLSearchParams(new FormData(composer));
    if (chosenCanned) data.set('canned', chosenCanned);
    fetch(composer.action, { method: 'POST', credentials: 'same-origin', headers: { Accept: 'application/json' }, body: data })
      .then(function (r) { return r.json().then(function (j) { if (!r.ok) throw new Error(j.error || 'Sending failed.'); return j; }); })
      .then(function () {
        busy = false; chosenCanned = '';
        var resolve = composer.querySelector('input[name="resolve"]');
        input.value = ''; input.style.height = '';
        if (resolve && resolve.checked) { location.reload(); return; }
        poll(); scrollDown(true);
      })
      .catch(function (e) { busy = false; alert(e.message); });
  }
  composer.addEventListener('submit', function (e) { e.preventDefault(); send(); });

  // Canned replies on "/".
  var visitor = (root.querySelector('.sp-thread-title b') || {}).textContent || '';
  var first = /^Visitor #|@/.test(visitor) ? '' : visitor.split(/\s+/)[0];
  var items = [], active = 0;
  function fill(body) {
    return body.replace(/\{name\}/g, first || 'there').replace(/\{agent\}/g, me.split(/\s+/)[0] || me);
  }
  function showPop(filter) {
    var f = (filter || '').toLowerCase();
    items = canned.filter(function (c) { return !f || c.s.indexOf(f) === 0 || c.t.toLowerCase().indexOf(f) !== -1; }).slice(0, 8);
    pop.textContent = '';
    if (!items.length) {
      var empty = document.createElement('div'); empty.className = 'sp-canned-empty';
      empty.textContent = canned.length ? 'No canned reply matches.' : 'No canned replies yet — add them under Canned replies.';
      pop.appendChild(empty);
    }
    items.forEach(function (c, i) {
      var b = document.createElement('button'); b.type = 'button'; b.className = 'sp-canned-item' + (i === active ? ' on' : '');
      var s = document.createElement('code'); s.textContent = '/' + c.s;
      var t = document.createElement('b'); t.textContent = c.t;
      var p = document.createElement('span'); p.textContent = c.b;
      b.appendChild(s); b.appendChild(t); b.appendChild(p);
      b.addEventListener('mousedown', function (e) { e.preventDefault(); choose(i); });
      pop.appendChild(b);
    });
    pop.hidden = false;
  }
  function hidePop() { pop.hidden = true; items = []; active = 0; }
  function slashWord() {
    var v = input.value.slice(0, input.selectionStart), m = v.match(/(^|\s)\/([a-z0-9-]*)$/i);
    return m ? { start: v.length - m[2].length - 1, word: m[2] } : null;
  }
  function choose(i) {
    var c = items[i]; if (!c) return;
    var w = slashWord(), text = fill(c.b);
    if (w) { input.value = input.value.slice(0, w.start) + text + input.value.slice(input.selectionStart); }
    else { input.value = (input.value ? input.value.replace(/\s*$/, ' ') : '') + text; }
    chosenCanned = c.id;
    hidePop(); input.focus(); grow();
  }
  root.querySelector('[data-sp-canned-btn]').addEventListener('click', function () { if (pop.hidden) { active = 0; showPop(''); } else hidePop(); input.focus(); });

  function grow() { input.style.height = 'auto'; input.style.height = Math.min(input.scrollHeight, 220) + 'px'; }
  input.addEventListener('input', function () {
    grow();
    var w = slashWord();
    if (w) { active = 0; showPop(w.word); } else if (!pop.hidden && items.length) hidePop();
    if (cid && mode() === 'reply' && Date.now() - typingSent > 3000) {
      typingSent = Date.now();
      fetch(composer.action.replace(/reply\/$/, 'typing/'), { method: 'POST', credentials: 'same-origin' });
    }
  });
  input.addEventListener('keydown', function (e) {
    if (!pop.hidden && items.length) {
      if (e.key === 'ArrowDown') { e.preventDefault(); active = (active + 1) % items.length; showPop((slashWord() || {}).word); return; }
      if (e.key === 'ArrowUp') { e.preventDefault(); active = (active - 1 + items.length) % items.length; showPop((slashWord() || {}).word); return; }
      if (e.key === 'Enter' || e.key === 'Tab') { e.preventDefault(); choose(active); return; }
      if (e.key === 'Escape') { e.preventDefault(); hidePop(); return; }
    }
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); send(); }
  });
  input.addEventListener('blur', function () { setTimeout(hidePop, 150); });
})();
