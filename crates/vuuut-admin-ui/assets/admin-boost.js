/* Admin forms without a page load.
 *
 * Every write in the admin is a POST that answers with a redirect back to a
 * page, carrying the outcome as ?ok= or ?error=. Without a script that is a
 * full page load, with the message left in the address bar. With it, a POST
 * form on an admin page is sent in the background instead, and:
 *
 *   - when the answer is the page we are on (the usual case), the page is
 *     patched in place — only what the server changed changes — the outcome
 *     is shown as a note, and the address stays clean;
 *   - when it is another admin page (a "create" that opens the new editor),
 *     or a page outside the admin shell (signed out), we go there normally;
 *   - when it is a file (an export), it is downloaded.
 *
 * Patching is three-way: each server-drawn node remembers the server's
 * version it came from, and only differences between that and the server's
 * new version are applied. What a page's own script has done since — nodes
 * it built (an editor's grid), classes and styles it set (a thumbnail's
 * "loaded"), values it changed — is left alone.
 *
 * Opt-outs: `data-no-boost` on a form or a button. `data-boost-replace` on
 * an element takes the server's children wholesale (script-built ones go). Nothing here is needed:
 * without scripting every form still posts and redirects as before.
 */
(function () {
  'use strict';
  var loc = window.location;
  var content = document.querySelector('.shell .content');

  function clean(href) {
    var u = new URL(href, loc.href);
    u.searchParams.delete('ok');
    u.searchParams.delete('error');
    u.searchParams.delete('fs'); // the message's signature (src/flash.rs)
    return u.pathname + u.search + u.hash;
  }
  // A message in the address is for the page it was drawn on; it should not
  // come back on a reload or travel with a copied link.
  if (/[?&](ok|error|fs)=/.test(loc.search) && window.history.replaceState) {
    window.history.replaceState(window.history.state, '', clean(loc.href));
  }
  if (!content || !window.fetch || !window.DOMParser || !window.WeakMap || !window.URL) { return; }

  // ---------------------------------------------------------------- notes
  var note = null, noteTimer = null;
  function say(kind, msg) {
    if (!msg) { return; }
    if (!note) {
      note = document.createElement('div');
      note.id = 'boost-note';
      note.setAttribute('role', 'status');
      note.setAttribute('aria-live', 'polite');
      document.body.appendChild(note);
    }
    note.textContent = msg;
    note.className = kind + ' show';
    clearTimeout(noteTimer);
    noteTimer = setTimeout(function () { note.className = kind; }, kind === 'error' ? 6500 : 3400);
  }

  // ------------------------------------------------- what the server drew
  // live node → the server's version of it
  var origin = new WeakMap();
  function remember(live, server) {
    origin.set(live, server);
    var a = live.firstChild, b = server.firstChild;
    while (a && b) { remember(a, b); a = a.nextSibling; b = b.nextSibling; }
  }
  remember(content, content.cloneNode(true));

  // ---------------------------------------------------------------- patch
  function same(a, b) {
    if (a.nodeType !== b.nodeType) { return false; }
    if (a.nodeType !== 1) { return true; }
    if (a.tagName !== b.tagName) { return false; }
    if (a.id || b.id) { return a.id === b.id; }
    var an = a.getAttribute('name'), bn = b.getAttribute('name');
    if (an !== bn && (an || bn)) { return false; }
    return true;
  }
  function tokens(s) { return (s || '').split(/\s+/).filter(Boolean); }

  function patchAttrs(live, was, next) {
    var names = {}, i;
    for (i = 0; i < next.attributes.length; i++) { names[next.attributes[i].name] = 1; }
    if (was) { for (i = 0; i < was.attributes.length; i++) { names[was.attributes[i].name] = 1; } }
    Object.keys(names).forEach(function (n) {
      var nv = next.getAttribute(n), wv = was ? was.getAttribute(n) : null;
      if (was && nv === wv) { return; } // the server did not change it
      if (n === 'class' && was) {
        // token by token, so a script's own classes survive
        var add = tokens(nv).filter(function (t) { return tokens(wv).indexOf(t) < 0; });
        var drop = tokens(wv).filter(function (t) { return tokens(nv).indexOf(t) < 0; });
        add.forEach(function (t) { live.classList.add(t); });
        drop.forEach(function (t) { live.classList.remove(t); });
        return;
      }
      if (nv === null) { live.removeAttribute(n); } else { live.setAttribute(n, nv); }
    });
    // what a form field shows is its property, not its attribute
    var tag = live.tagName;
    if (tag === 'INPUT' && live.type !== 'file') {
      if (!was || next.getAttribute('value') !== was.getAttribute('value')) { live.value = next.getAttribute('value') || ''; }
      if (!was || next.hasAttribute('checked') !== was.hasAttribute('checked')) { live.checked = next.hasAttribute('checked'); }
    } else if (tag === 'TEXTAREA') {
      if (!was || next.textContent !== was.textContent) { live.value = next.textContent; }
    }
  }

  function adopt(server) {
    var node = document.importNode(server, true);
    // The answer was parsed with scripting off, so what is inside a
    // <noscript> came back as real elements: a "Save" button beside a switch,
    // or a style that hides what only a script can use. None of it is for here.
    if (node.nodeType === 1) {
      if (node.tagName === 'NOSCRIPT') { node.textContent = ''; }
      node.querySelectorAll('noscript').forEach(function (n) { n.textContent = ''; });
    }
    remember(node, server);
    return node;
  }

  function patch(live, next) {
    var was = origin.get(live);
    if (live.nodeType === 3 || live.nodeType === 8) {
      if (live.nodeValue !== next.nodeValue && (!was || was.nodeValue !== next.nodeValue)) { live.nodeValue = next.nodeValue; }
      origin.set(live, next);
      return;
    }
    if (live.nodeType !== 1) { return; }
    if (live.hasAttribute('data-boost-keep')) { origin.set(live, next); return; }
    patchAttrs(live, was, next);
    origin.set(live, next);
    if (live.tagName === 'SCRIPT' || live.tagName === 'NOSCRIPT') { return; }
    if (live.tagName === 'TEXTAREA') { return; }
    // `data-boost-replace`: the server's version of the children is the
    // whole truth (rows a script added were posted and come back drawn), so
    // take it as is rather than keeping script-built nodes beside it.
    if (live.hasAttribute('data-boost-replace')) {
      live.replaceChildren.apply(live, [].map.call(next.childNodes, adopt));
      run(live);
      return;
    }

    // children: server-drawn ones are matched in order; ones a script built
    // (no server version) are left where they are
    var serverKids = [];
    for (var c = live.firstChild; c; c = c.nextSibling) { if (origin.has(c)) { serverKids.push(c); } }
    var used = [];
    var cursor = 0;
    var anchor = null; // the last live child placed, to insert after
    for (var n = next.firstChild; n; n = n.nextSibling) {
      var match = null, j;
      // the next unused server child that is the same kind of node
      for (j = cursor; j < serverKids.length; j++) {
        if (used.indexOf(serverKids[j]) < 0 && same(serverKids[j], n)) { match = serverKids[j]; break; }
      }
      if (match && (n.nodeType !== 1 || n.id || j - cursor < 3)) {
        cursor = j + 1;
        used.push(match);
        patch(match, n);
        anchor = match;
      } else {
        var fresh = adopt(n);
        if (anchor) { anchor.after(fresh); } else { live.insertBefore(fresh, live.firstChild); }
        anchor = fresh;
        if (fresh.nodeType === 1) { run(fresh); }
      }
    }
    serverKids.forEach(function (k) { if (used.indexOf(k) < 0) { k.remove(); } });
  }

  // Scripts that arrive in new markup are run once, like a page load would;
  // one already on the page (same src) is not loaded twice.
  function run(root) {
    var list = root.tagName === 'SCRIPT' ? [root] : [].slice.call(root.querySelectorAll('script'));
    list.forEach(function (old) {
      var src = old.getAttribute('src');
      if (src) {
        var already = [].some.call(document.scripts, function (s) { return s !== old && s.getAttribute('src') === src; });
        if (already) { return; }
      }
      var s = document.createElement('script');
      for (var i = 0; i < old.attributes.length; i++) { s.setAttribute(old.attributes[i].name, old.attributes[i].value); }
      s.textContent = old.textContent;
      old.replaceWith(s);
    });
  }

  // --------------------------------------------------------------- submit
  function target(f, btn) {
    if (!(f instanceof HTMLFormElement) || !content.isConnected) { return null; }
    if (!document.querySelector('.shell .content')) { return null; }
    var method = ((btn && btn.getAttribute('formmethod')) || f.getAttribute('method') || 'get').toLowerCase();
    if (method !== 'post') { return null; }
    if (f.hasAttribute('data-no-boost') || (btn && btn.hasAttribute('data-no-boost')) || f.dataset.boostSkip) { return null; }
    var t = (btn && btn.getAttribute('formtarget')) || f.getAttribute('target');
    if (t && t !== '_self') { return null; }
    var action = new URL((btn && btn.getAttribute('formaction')) || f.getAttribute('action') || loc.href, loc.href);
    return action.origin === loc.origin ? action : null;
  }

  function payload(f, btn) {
    var fd;
    try { fd = new FormData(f, btn || undefined); } catch (e) { fd = new FormData(f); }
    if (btn && btn.name && !fd.has(btn.name)) { fd.append(btn.name, btn.value); }
    var enc = ((btn && btn.getAttribute('formenctype')) || f.getAttribute('enctype') || '').toLowerCase();
    if (enc === 'multipart/form-data') { return fd; }
    // the handlers read url-encoded forms; a file field sends its name, as
    // the browser would
    var p = new URLSearchParams();
    fd.forEach(function (v, k) { p.append(k, typeof v === 'string' ? v : (v.name || '')); });
    return p;
  }

  function download(blob, disposition) {
    var m = /filename\*?=(?:UTF-8'')?"?([^";]+)"?/i.exec(disposition || '');
    var a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = m ? decodeURIComponent(m[1]) : 'download';
    document.body.appendChild(a);
    a.click();
    setTimeout(function () { URL.revokeObjectURL(a.href); a.remove(); }, 1000);
  }

  function land(r, html) {
    var next = new URL(r.url || loc.href, loc.href);
    var doc = new DOMParser().parseFromString(html, 'text/html');
    var fresh = doc.querySelector('.shell .content');
    var ok = next.searchParams.get('ok'), err = next.searchParams.get('error');
    if (!fresh) {
      // signed out, or a page outside the shell
      if (r.redirected) { loc.assign(next.href); } else { document.open(); document.write(html); document.close(); }
      return;
    }
    if (r.redirected && next.pathname !== loc.pathname) {
      // another page: its own scripts need a real load
      loc.assign(next.href);
      return;
    }
    patch(content, fresh);
    if (doc.title) { document.title = doc.title; }
    if (r.redirected) { window.history.replaceState(window.history.state, '', clean(next.href)); }
    if (!ok && !err) {
      var b = fresh.querySelector('.banner.ok, .banner.error');
      if (b) { (b.classList.contains('error') ? (err = b.textContent.trim()) : (ok = b.textContent.trim())); }
    }
    if (err) { say('error', err); } else if (ok) { say('ok', ok); } else if (r.status >= 400) { say('error', 'That could not be done (' + r.status + ').'); }
    document.dispatchEvent(new CustomEvent('vuuut:patched', { detail: { url: next.href } }));
  }

  document.addEventListener('submit', function (e) {
    if (e.defaultPrevented) { return; } // the confirm dialog, or a page's own handler
    var f = e.target, btn = e.submitter || null;
    var action = target(f, btn);
    if (!action) { return; }
    e.preventDefault();
    if (f.dataset.boosting) { return; }
    f.dataset.boosting = '1';
    if (btn) { btn.setAttribute('aria-busy', 'true'); }
    document.documentElement.classList.add('boosting');
    var body = payload(f, btn);
    function settle() {
      delete f.dataset.boosting;
      delete f.dataset.confirmed; // the next submit asks again
      if (btn) { btn.removeAttribute('aria-busy'); }
      document.documentElement.classList.remove('boosting');
    }
    fetch(action.href, { method: 'POST', body: body, credentials: 'same-origin', headers: { 'X-Requested-With': 'vuuut-boost' } })
      .then(function (r) {
        var type = r.headers.get('content-type') || '';
        var disposition = r.headers.get('content-disposition') || '';
        if (/attachment/i.test(disposition) || (r.ok && type && !/html/i.test(type))) {
          return r.blob().then(function (b) { download(b, disposition); });
        }
        return r.text().then(function (html) { land(r, html); });
      })
      .then(settle, function () {
        var confirmed = f.dataset.confirmed;
        settle();
        // A redirect off the site (a payment or sign-in provider) cannot be
        // followed from here: send the form the ordinary way instead —
        // without asking a confirmed question twice.
        if (confirmed) { f.dataset.confirmed = confirmed; }
        f.dataset.boostSkip = '1';
        if (f.requestSubmit) { f.requestSubmit(btn || undefined); } else { f.submit(); }
      });
  });
})();
