/* Tools → Polls — the poll editor.
 *
 * The form (#pl-form) is ordinary fields the server reads one by one
 * (src/polls.rs `posted`) and normalises again, so nothing here is trusted.
 * This script only:
 *
 *   - switches the tabs (remembered in the address's #hash, so a save lands
 *     back on the same tab);
 *   - shows the fields that belong to the chosen kind (`data-only`,
 *     `data-hide-for`);
 *   - adds, removes and reorders answers, and picks their pictures;
 *   - asks the server for a fresh preview after each change (POST
 *     `data-preview`) — the site's own renderer, styles and script — into a
 *     sandboxed srcdoc frame.
 *
 * Answer text is only ever put into input values, never parsed as markup.
 */
(function () {
  'use strict';

  var form = document.getElementById('pl-form');
  if (!form || form.__pl) { return; }
  form.__pl = true;
  var frame = document.querySelector('.pl-frame');
  var list = form.querySelector('.pl-opts');
  var tpl = document.getElementById('pl-opt-tpl');
  var unsplash = null;
  try { unsplash = JSON.parse(form.getAttribute('data-unsplash') || 'null'); } catch (e) { unsplash = null; }

  function $$(root, sel) { return Array.prototype.slice.call(root.querySelectorAll(sel)); }

  /* ------------------------------------------------------------ tabs */
  var tabs = $$(form, '[data-tab]');
  function showTab(key) {
    var found = false;
    tabs.forEach(function (t) {
      var on = t.getAttribute('data-tab') === key;
      found = found || on;
      t.classList.toggle('on', on);
      t.setAttribute('aria-selected', on ? 'true' : 'false');
    });
    if (!found) { return showTab('content'); }
    $$(form, '[data-panel]').forEach(function (p) { p.hidden = p.getAttribute('data-panel') !== key; });
    var a = form.getAttribute('action').split('#')[0];
    form.setAttribute('action', key === 'content' ? a : a + '#' + key);
  }
  tabs.forEach(function (t) {
    t.addEventListener('click', function () {
      var key = t.getAttribute('data-tab');
      showTab(key);
      if (window.history.replaceState) { window.history.replaceState(window.history.state, '', key === 'content' ? location.pathname + location.search : '#' + key); }
    });
  });
  showTab((location.hash || '#content').slice(1));
  window.addEventListener('hashchange', function () { showTab((location.hash || '#content').slice(1)); });

  /* ------------------------------------------------------------ kind */
  function kind() { var k = form.querySelector('[name=kind]'); return k ? k.value : 'single'; }
  function syncKind() {
    var k = kind();
    var many = form.querySelector('[name=pick_many]');
    var keys = [k];
    if (k === 'image' && many && many.checked) { keys.push('image-many'); }
    form.setAttribute('data-kind', k);
    $$(form, '[data-only]').forEach(function (el) {
      var want = el.getAttribute('data-only').split(/\s+/);
      el.hidden = !want.some(function (w) { return keys.indexOf(w) >= 0; });
    });
    $$(form, '[data-hide-for]').forEach(function (el) {
      el.hidden = el.getAttribute('data-hide-for').split(/\s+/).indexOf(k) >= 0;
    });
    // Yes/no has exactly two answers.
    if (k === 'yesno' && list) {
      var rows = $$(list, '.pl-opt');
      while (rows.length < 2) { addOpt(); rows = $$(list, '.pl-opt'); }
      rows.slice(2).forEach(function (r) { r.remove(); });
    }
    if (list) { $$(list, '[data-remove-opt]').forEach(function (b) { b.hidden = k === 'yesno'; }); }
  }

  /* ------------------------------------------------------------ answers */
  function bindOpt(li) {
    if (li.__pl) { return; }
    li.__pl = true;
    var rm = li.querySelector('[data-remove-opt]');
    if (rm) {
      rm.addEventListener('click', function () {
        if ($$(list, '.pl-opt').length <= 2) { li.querySelector('.pl-opt-label').value = ''; changed(); return; }
        li.remove(); changed();
      });
    }
    var img = li.querySelector('[name=opt_image]');
    var thumb = li.querySelector('.pl-thumb');
    function setThumb() {
      if (!thumb) { return; }
      var v = (img.value || '').trim();
      thumb.style.backgroundImage = /^(https?:\/\/|\/)[^'"()\s]*$/.test(v) ? "url('" + v + "')" : '';
    }
    if (img) { img.addEventListener('input', setThumb); }
    var pick = li.querySelector('[data-pick-image]');
    if (pick) {
      pick.addEventListener('click', function () {
        if (!window.VuuutMedia) { return; }
        window.VuuutMedia.open({type: 'image', unsplash: unsplash, onSelect: function (url) { img.value = url; setThumb(); changed(); }});
      });
    }
    // Drag by the row (not from inside a field).
    li.addEventListener('dragstart', function (e) {
      if (e.target !== li) { return; }
      dragged = li; li.classList.add('pl-dragging');
      try { e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', ''); } catch (err) { /* old browsers */ }
    });
    li.addEventListener('dragend', function () {
      li.classList.remove('pl-dragging');
      $$(list, '.pl-over').forEach(function (x) { x.classList.remove('pl-over'); });
      if (dragged) { dragged = null; changed(); }
    });
    li.addEventListener('dragover', function (e) {
      if (!dragged || dragged === li) { return; }
      e.preventDefault();
      $$(list, '.pl-over').forEach(function (x) { x.classList.remove('pl-over'); });
      li.classList.add('pl-over');
    });
    li.addEventListener('drop', function (e) {
      if (!dragged || dragged === li) { return; }
      e.preventDefault();
      var rows = $$(list, '.pl-opt');
      if (rows.indexOf(dragged) < rows.indexOf(li)) { li.after(dragged); } else { li.before(dragged); }
    });
    // Fields inside a draggable row would start a drag on text selection.
    $$(li, 'input').forEach(function (inp) {
      inp.addEventListener('focus', function () { li.setAttribute('draggable', 'false'); });
      inp.addEventListener('blur', function () { li.setAttribute('draggable', 'true'); });
    });
  }
  var dragged = null;
  function addOpt() {
    if (!list || !tpl) { return null; }
    var max = Number(list.getAttribute('data-max') || 20);
    if ($$(list, '.pl-opt').length >= max) { return null; }
    var li = tpl.content.firstElementChild.cloneNode(true);
    list.appendChild(li);
    bindOpt(li);
    syncKind();
    return li;
  }
  if (list) { $$(list, '.pl-opt').forEach(bindOpt); }
  var add = form.querySelector('[data-add-opt]');
  if (add) {
    add.addEventListener('click', function () {
      var li = addOpt();
      if (li) { var f = li.querySelector('.pl-opt-label'); if (f) { f.focus(); } changed(); }
    });
  }

  /* ------------------------------------------------------------ design bits */
  var range = form.querySelector('[name=s_radius]');
  if (range) {
    range.addEventListener('input', function () { var o = range.parentNode.querySelector('output'); if (o) { o.textContent = range.value + 'px'; } });
  }
  var pickColour = form.querySelector('[name=s_accent_pick]');
  var siteColour = form.querySelector('[name=s_accent_site]');
  if (pickColour && siteColour) {
    pickColour.addEventListener('input', function () { siteColour.checked = false; });
  }

  /* ------------------------------------------------------------ preview */
  var view = 'vote', scheme = 'light', timer = null, seq = 0;
  function preview() {
    if (!frame) { return; }
    var mine = ++seq;
    var body = new URLSearchParams(new FormData(form));
    body.set('_view', view);
    body.set('_scheme', scheme);
    frame.classList.add('is-loading');
    fetch(form.getAttribute('data-preview'), {method: 'POST', body: body, credentials: 'same-origin', headers: {'Content-Type': 'application/x-www-form-urlencoded'}})
      .then(function (r) { if (!r.ok) { throw new Error(String(r.status)); } return r.text(); })
      .then(function (html) { if (mine === seq) { frame.srcdoc = html; } })
      .catch(function () { /* the last preview stays */ })
      .then(function () { if (mine === seq) { frame.classList.remove('is-loading'); } });
  }
  var dirty = false;
  function changed() {
    dirty = true;
    clearTimeout(timer);
    timer = setTimeout(preview, 260);
  }
  form.addEventListener('input', changed);
  form.addEventListener('change', function (e) {
    if (e.target && (e.target.name === 'kind' || e.target.name === 'pick_many')) { syncKind(); }
    changed();
  });
  form.addEventListener('submit', function () { dirty = false; });
  window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });

  $$(document, '[data-view]').forEach(function (b) {
    b.addEventListener('click', function () {
      view = b.getAttribute('data-view');
      $$(document, '[data-view]').forEach(function (x) { x.classList.toggle('on', x === b); });
      preview();
    });
  });
  $$(document, '[data-scheme]').forEach(function (b) {
    b.addEventListener('click', function () {
      scheme = b.getAttribute('data-scheme');
      $$(document, '[data-scheme]').forEach(function (x) { x.classList.toggle('on', x === b); });
      var card = document.querySelector('.pl-preview');
      if (card) { card.classList.toggle('pl-dark', scheme === 'dark'); }
      preview();
    });
  });

  syncKind();
  preview();
})();
