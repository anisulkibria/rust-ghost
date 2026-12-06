// Tools → Navigations & Menus: the menu rows, edited in place.
//
// Every row button also works without this script — it posts `action=…`
// and the server applies the same edit (navigation.rs, nav_apply_action).
// Here the same edits happen instantly: a row moves with its sub-rows,
// "sub-item" nests a row under the one above, and rows can be dragged by
// their icon. Depth lives in each row's hidden `…_depth` input, which is
// what gets saved; `--nav-depth` only draws the indent.
(function () {
  'use strict';
  // The admin's boost re-runs page scripts after patching a form in place;
  // the listeners below are on `document`, so they must only go on once.
  if (window.__vuuutNavEditor) return;
  window.__vuuutNavEditor = true;
  var MAX = 2;

  function rows(list) { return Array.prototype.slice.call(list.querySelectorAll(':scope > .nav-row')); }
  function depth(row) { return parseInt(row.getAttribute('data-depth') || '0', 10) || 0; }
  function setDepth(row, d) {
    row.setAttribute('data-depth', d);
    row.style.setProperty('--nav-depth', d);
    var input = row.querySelector('[data-nav-depth]');
    if (input) input.value = d;
  }
  function subtree(list, row) {
    var all = rows(list), i = all.indexOf(row), d = depth(row), out = [row];
    for (var j = i + 1; j < all.length && depth(all[j]) > d; j++) out.push(all[j]);
    return out;
  }
  function labelOf(row) {
    var input = row.querySelector('input[name$="_label"]');
    return input ? input.value.trim() || '(no label)' : 'Language switcher';
  }
  // Depths that form a tree, and the "under X" hint on each sub-row.
  function tidy(list) {
    var all = rows(list), prev = -1, stack = [];
    all.forEach(function (row) {
      var d = row.classList.contains('nav-switcher') ? 0 : Math.min(depth(row), prev + 1, MAX);
      setDepth(row, d);
      stack[d] = row;
      stack.length = d + 1;
      prev = d;
      var hint = row.querySelector('.nav-under');
      if (d === 0) { if (hint) hint.remove(); return; }
      if (!hint) {
        hint = document.createElement('span');
        hint.className = 'nav-under';
        var body = row.querySelector('.body');
        body.insertBefore(hint, body.querySelector('[data-nav-depth]'));
      }
      hint.innerHTML = '<svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><path fill="currentColor" d="M19 15l-6 6-1.42-1.42L15.17 16H4V4h2v10h9.17l-3.59-3.58L13 9l6 6z"/></svg> under <b></b>';
      hint.querySelector('b').textContent = labelOf(stack[d - 1]);
    });
    if (!all.length) {
      var empty = document.createElement('div');
      empty.className = 'row';
      empty.innerHTML = '<div class="body"><span class="muted">Nothing here yet — add your first item below.</span></div>';
      if (!list.querySelector(':scope > .row')) list.appendChild(empty);
    }
  }
  function blankRow(from, d) {
    var row = from.cloneNode(true);
    row.querySelectorAll('input:not([data-nav-depth])').forEach(function (i) { i.value = ''; });
    var hint = row.querySelector('.nav-under');
    if (hint) hint.remove();
    setDepth(row, d);
    return row;
  }

  document.addEventListener('click', function (e) {
    var b = e.target.closest('[data-nav-act]');
    if (!b) return;
    var row = b.closest('.nav-row'), list = row && row.closest('[data-nav-list]');
    if (!list) return;
    e.preventDefault();
    var act = b.getAttribute('data-nav-act'), all = rows(list), block = subtree(list, row), d = depth(row);
    var i = all.indexOf(row), end = i + block.length;
    if (act === 'remove') {
      block.forEach(function (r) { r.remove(); });
    } else if (act === 'up') {
      for (var j = i - 1; j >= 0 && depth(all[j]) >= d; j--) {
        if (depth(all[j]) === d) { block.forEach(function (r) { list.insertBefore(r, all[j]); }); break; }
      }
    } else if (act === 'down') {
      if (end < all.length && depth(all[end]) === d) {
        var next = subtree(list, all[end]), after = next[next.length - 1].nextElementSibling;
        block.forEach(function (r) { list.insertBefore(r, after); });
      }
    } else if (act === 'indent') {
      if (i > 0 && d <= depth(all[i - 1]) && block.every(function (r) { return depth(r) < MAX; })) {
        block.forEach(function (r) { setDepth(r, depth(r) + 1); });
      }
    } else if (act === 'outdent') {
      if (d > 0) {
        block.forEach(function (r) { setDepth(r, depth(r) - 1); });
        // Keep the siblings that followed it under their old parent.
        var k = end;
        while (k < all.length && depth(all[k]) > d - 1) k++;
        var before = all[k] || null;
        block.forEach(function (r) { list.insertBefore(r, before); });
      }
    } else if (act === 'sub') {
      if (d < MAX && rows(list).length < 50) {
        var fresh = blankRow(row, d + 1), last = block[block.length - 1];
        list.insertBefore(fresh, last.nextElementSibling);
        var f = fresh.querySelector('input[name$="_label"]');
        if (f) f.focus();
      }
    }
    tidy(list);
  });

  // Live "under X" hints while a parent's label is typed.
  document.addEventListener('input', function (e) {
    if (!e.target.matches('.nav-row input[name$="_label"]')) return;
    var list = e.target.closest('[data-nav-list]');
    if (list) tidy(list);
  });

  // Drag a row by its icon. Dropping on a row puts the dragged row (with
  // its sub-rows) before it at that row's level; dragging right of the
  // drop target's text nests it one deeper.
  var dragging = null;
  document.addEventListener('pointerdown', function (e) {
    var h = e.target.closest('[data-nav-list] .nav-handle');
    if (!h) return;
    var row = h.closest('.nav-row');
    row.setAttribute('draggable', 'true');
  });
  document.addEventListener('dragstart', function (e) {
    var row = e.target.closest && e.target.closest('[data-nav-list] .nav-row[draggable]');
    if (!row) return;
    dragging = { row: row, list: row.closest('[data-nav-list]') };
    dragging.block = subtree(dragging.list, row);
    dragging.block.forEach(function (r) { r.classList.add('nav-dragging'); });
    e.dataTransfer.effectAllowed = 'move';
    try { e.dataTransfer.setData('text/plain', ''); } catch (_) {}
  });
  document.addEventListener('dragover', function (e) {
    if (!dragging) return;
    var over = e.target.closest && e.target.closest('.nav-row');
    if (!over || over.closest('[data-nav-list]') !== dragging.list || dragging.block.indexOf(over) >= 0) return;
    e.preventDefault();
    rows(dragging.list).forEach(function (r) { r.classList.remove('nav-drop-before', 'nav-drop-after', 'nav-drop-in'); });
    var rect = over.getBoundingClientRect();
    var after = e.clientY > rect.top + rect.height / 2;
    var nest = after && e.clientX > rect.left + 120 + depth(over) * 28 && depth(over) < MAX;
    over.classList.add(nest ? 'nav-drop-in' : after ? 'nav-drop-after' : 'nav-drop-before');
  });
  document.addEventListener('drop', function (e) {
    if (!dragging) return;
    var over = e.target.closest && e.target.closest('.nav-row');
    if (!over || dragging.block.indexOf(over) >= 0) return;
    e.preventDefault();
    var list = dragging.list, shift;
    var nest = over.classList.contains('nav-drop-in'), after = nest || over.classList.contains('nav-drop-after');
    var target = depth(over) + (nest ? 1 : 0);
    shift = target - depth(dragging.row);
    if (dragging.block.some(function (r) { return depth(r) + shift > MAX; })) shift = 0;
    var anchor = after ? (nest ? over.nextElementSibling : subtree(list, over).slice(-1)[0].nextElementSibling) : over;
    dragging.block.forEach(function (r) { setDepth(r, Math.max(0, depth(r) + shift)); list.insertBefore(r, anchor); });
    tidy(list);
  });
  document.addEventListener('dragend', function () {
    if (!dragging) return;
    rows(dragging.list).forEach(function (r) {
      r.classList.remove('nav-dragging', 'nav-drop-before', 'nav-drop-after', 'nav-drop-in');
      r.removeAttribute('draggable');
    });
    dragging = null;
  });

  // "Use the default menus" on a language: fold its own menus away.
  document.addEventListener('change', function (e) {
    var box = e.target.closest && e.target.closest('[data-nav-share]');
    if (!box) return;
    var head = box.closest('.nav-lang-head');
    var note = head && head.nextElementSibling;
    var menus = note && note.nextElementSibling;
    if (note && note.classList.contains('nav-shared-note')) note.hidden = !box.checked;
    if (menus && menus.classList.contains('nav-lang-menus')) menus.hidden = box.checked;
  });
})();
