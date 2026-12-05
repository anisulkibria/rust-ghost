/* Tools → Tables — the table editor.
 *
 * Draws, inside #tbe, a spreadsheet grid for the data and a settings panel
 * (Columns, Features, Style, Small screens, Import & export) beside a live
 * preview. Everything edits one document, `doc`, which is written into the
 * form's hidden `data` field on every change and saved with the form; the
 * server normalises it again (vuuut_core::tables::normalise), so nothing
 * here is trusted.
 *
 * The preview is drawn by the server from the document as it stands
 * (POST previewUrl) — the same renderer the site uses — into a sandboxed
 * srcdoc frame. Cell text is only ever put into textarea values and text
 * nodes here, never parsed as markup.
 */
(function () {
  'use strict';

  var root = document.getElementById('tbe');
  var form = document.getElementById('tbe-form');
  var field = document.getElementById('tbe-data');
  if (!root || !form || !field) { return; }
  var META = JSON.parse(root.getAttribute('data-meta') || '{}');
  var doc;
  try { doc = JSON.parse(field.value || '{}'); } catch (e) { return; }
  doc.columns = doc.columns || [];
  doc.rows = doc.rows || [];
  doc.features = doc.features || {};
  doc.style = doc.style || {};
  doc.responsive = doc.responsive || {};
  doc.source = doc.source || {};

  // ------------------------------------------------------------------ bits
  function h(tag, attrs, kids) {
    var el = document.createElement(tag);
    if (attrs) {
      Object.keys(attrs).forEach(function (k) {
        var v = attrs[k];
        if (v == null || v === false) { return; }
        if (k === 'class') { el.className = v; } else if (k === 'text') { el.textContent = v; } else if (k.slice(0, 2) === 'on') { el.addEventListener(k.slice(2), v); } else if (k === 'value') { el.value = v; } else if (k === 'checked' || k === 'selected' || k === 'disabled' || k === 'hidden') { el[k] = !!v; } else { el.setAttribute(k, v === true ? '' : v); }
      });
    }
    (kids || []).forEach(function (c) { if (c != null && c !== false) { el.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); } });
    return el;
  }
  var ICONS = {
    add: 'M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6z',
    row: 'M3 5h18v2H3zm0 6h18v2H3zm0 6h12v2H3zm16-1h2v3h3v2h-3v3h-2v-3h-3v-2h3z',
    col: 'M4 3h2v18H4zm6 0h2v18h-2zm6 0h2v10h-2zm1 12h2v3h3v2h-3v3h-2v-3h-3v-2h3z',
    undo: 'M12.5 8c-2.65 0-5.05 1-6.9 2.6L2 7v9h9l-3.62-3.62A7.95 7.95 0 0 1 12.5 10c3.54 0 6.55 2.31 7.6 5.5l2.37-.78C21.08 10.53 17.15 8 12.5 8z',
    redo: 'M18.4 10.6A10.4 10.4 0 0 0 11.5 8c-4.65 0-8.58 2.53-9.97 6.72l2.36.78A7.99 7.99 0 0 1 11.5 10c1.95 0 3.73.72 5.12 1.88L13 15.5h9v-9z',
    bold: 'M15.6 10.8c.97-.67 1.65-1.77 1.65-2.8 0-2.26-1.75-4-4-4H7v14h7.04c2.09 0 3.71-1.7 3.71-3.79 0-1.52-.86-2.82-2.15-3.41zM10 6.5h3c.83 0 1.5.67 1.5 1.5s-.67 1.5-1.5 1.5h-3v-3zm3.5 9H10v-3h3.5c.83 0 1.5.67 1.5 1.5s-.67 1.5-1.5 1.5z',
    italic: 'M10 4v3h2.2l-3.4 10H6v3h8v-3h-2.2l3.4-10H18V4z',
    link: 'M3.9 12c0-1.7 1.4-3.1 3.1-3.1h4V7H7a5 5 0 0 0 0 10h4v-1.9H7c-1.7 0-3.1-1.4-3.1-3.1zM8 13h8v-2H8v2zm9-6h-4v1.9h4c1.7 0 3.1 1.4 3.1 3.1s-1.4 3.1-3.1 3.1h-4V17h4a5 5 0 0 0 0-10z',
    button: 'M4 7h16a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2zm0 2v6h16V9H4zm3 2h10v2H7z',
    image: 'M21 19V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2zM8.5 13.5l2.5 3 3.5-4.5 4.5 6H5l3.5-4.5z',
    right: 'M4 11h12.2l-5.6-5.6L12 4l8 8-8 8-1.4-1.4 5.6-5.6H4z',
    down: 'M11 4v12.2l-5.6-5.6L4 12l8 8 8-8-1.4-1.4-5.6 5.6V4z',
    unmerge: 'M3 5h8v6H3zm10 0h8v6h-8zM3 13h8v6H3zm10 0h8v6h-8z',
    more: 'M12 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4zm0 2a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm0 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4z',
    grid: 'M4 3h16a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zm1 2v3h14V5H5zm0 5v4h6v-4H5zm8 0v4h6v-4h-6zm-8 6v3h6v-3H5zm8 0v3h6v-3h-6z',
    eye: 'M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5zM12 17a5 5 0 1 1 0-10 5 5 0 0 1 0 10zm0-8a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
    moon: 'M12 3a9 9 0 1 0 9 9c0-.46-.04-.92-.1-1.36a5.39 5.39 0 0 1-4.4 2.26 5.4 5.4 0 0 1-3.14-9.8c-.44-.06-.9-.1-1.36-.1z',
    upload: 'M9 16h6v-6h4l-7-7-7 7h4zm-4 2h14v2H5z',
    download: 'M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z',
    refresh: 'M17.65 6.35A7.96 7.96 0 0 0 12 4a8 8 0 1 0 7.73 10h-2.08A6 6 0 1 1 12 6c1.66 0 3.14.69 4.22 1.78L13 11h7V4l-2.35 2.35z',
    close: 'M19 6.4 17.6 5 12 10.6 6.4 5 5 6.4 10.6 12 5 17.6 6.4 19 12 13.4 17.6 19 19 17.6 13.4 12z'
  };
  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var s = document.createElementNS(ns, 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('aria-hidden', 'true');
    var p = document.createElementNS(ns, 'path');
    p.setAttribute('d', ICONS[name] || ICONS.grid);
    p.setAttribute('fill', 'currentColor');
    s.appendChild(p);
    return s;
  }
  function label(list, v) { for (var i = 0; i < list.length; i++) { if (list[i][0] === v) { return list[i][1]; } } return v; }
  function select(list, value, onchange, extra) {
    var s = h('select', Object.assign({class: 'tbe-sel', onchange: function () { onchange(s.value); }}, extra || {}));
    list.forEach(function (o) { s.appendChild(h('option', {value: String(o[0]), text: o[1], selected: String(o[0]) === String(value)})); });
    return s;
  }
  function sw(checked, onchange, text, hint) {
    var input = h('input', {type: 'checkbox', checked: checked, onchange: function () { onchange(input.checked); }});
    return h('label', {class: 'tbe-sw'}, [h('span', {class: 'tbe-sw-text'}, [h('b', {text: text}), hint ? h('small', {text: hint}) : null]), h('span', {class: 'switch'}, [input, h('span', {class: 'track'}, [h('span', {class: 'thumb'})])])]);
  }
  function row(labelText, control, hint) {
    return h('div', {class: 'tbe-f'}, [h('label', {class: 'tbe-f-label', text: labelText}), control, hint ? h('small', {class: 'tbe-f-hint', text: hint}) : null]);
  }
  function letter(i) { var s = ''; i++; while (i > 0) { var m = (i - 1) % 26; s = String.fromCharCode(65 + m) + s; i = Math.floor((i - 1) / 26); } return s; }
  var seq = Date.now() % 100000;
  function newId(p) { seq++; return p + seq.toString(36); }
  function blankRow() { return {id: newId('r'), kind: '', cells: doc.columns.map(function () { return ''; })}; }
  function newCol(name) { return {id: newId('c'), name: name || '', kind: 'text', align: 'auto', hide: '', width: 0, sortable: true, prefix: '', suffix: '', highlight: false, nowrap: false}; }

  var toastEl = null, toastTimer = null;
  function toast(text, bad) {
    if (!toastEl) { toastEl = h('div', {class: 'tbe-toast', role: 'status'}); document.body.appendChild(toastEl); }
    toastEl.textContent = text;
    toastEl.className = 'tbe-toast on' + (bad ? ' bad' : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { toastEl.className = 'tbe-toast'; }, bad ? 5200 : 2600);
  }

  // --------------------------------------------------------------- history
  var past = [], future = [], dirty = false;
  function snap() { past.push(JSON.stringify(doc)); if (past.length > 100) { past.shift(); } future = []; syncHistory(); }
  function undo() { if (!past.length) { return; } future.push(JSON.stringify(doc)); doc = JSON.parse(past.pop()); changed(true); }
  function redo() { if (!future.length) { return; } past.push(JSON.stringify(doc)); doc = JSON.parse(future.pop()); changed(true); }
  var undoBtn, redoBtn, stateEl;
  function syncHistory() { if (undoBtn) { undoBtn.disabled = !past.length; redoBtn.disabled = !future.length; } }
  function changed(redraw) {
    dirty = true;
    field.value = JSON.stringify(doc);
    if (stateEl) { stateEl.textContent = 'Unsaved changes'; stateEl.className = 'tbe-state on'; }
    syncHistory();
    if (redraw) { drawSheet(); drawPane(); }
    previewSoon();
  }
  window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });
  form.addEventListener('submit', function () { field.value = JSON.stringify(doc); dirty = false; });
  document.addEventListener('keydown', function (e) {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 's') { e.preventDefault(); field.value = JSON.stringify(doc); dirty = false; form.requestSubmit ? form.requestSubmit() : form.submit(); }
    var typing = /^(INPUT|TEXTAREA|SELECT)$/.test((document.activeElement || {}).tagName || '');
    if (!typing && (e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); if (e.shiftKey) { redo(); } else { undo(); } }
  });

  // ---------------------------------------------------------------- layout
  var tabs = [['data', 'Columns'], ['features', 'Features'], ['style', 'Style'], ['small', 'Small screens'], ['import', 'Import & export']];
  var tab = 'data', view = 'sheet', device = '100%', darkPreview = false;
  var pane = h('div', {class: 'tbe-pane'});
  var tabBar = h('div', {class: 'tbe-tabs', role: 'tablist'});
  tabs.forEach(function (t) {
    tabBar.appendChild(h('button', {type: 'button', role: 'tab', 'data-tab': t[0], text: t[1], onclick: function () { setTab(t[0]); }}));
  });
  var panel = h('aside', {class: 'tbe-panel card'}, [tabBar, pane]);

  var sheetBtn = h('button', {type: 'button', 'data-view': 'sheet', onclick: function () { setView('sheet'); }}, [icon('grid'), 'Data']);
  var previewBtn = h('button', {type: 'button', 'data-view': 'preview', onclick: function () { setView('preview'); }}, [icon('eye'), 'Preview']);
  var devices = h('div', {class: 'seg-bar tbe-devices', role: 'group', 'aria-label': 'Preview width'});
  [['100%', 'Desktop'], ['820px', 'Tablet'], ['390px', 'Phone']].forEach(function (d) {
    devices.appendChild(h('button', {type: 'button', 'data-w': d[0], text: d[1], onclick: function () { device = d[0]; syncView(); }}));
  });
  var darkBtn = h('button', {type: 'button', class: 'btn small text', title: 'Preview on a dark page', onclick: function () { darkPreview = !darkPreview; darkBtn.classList.toggle('on', darkPreview); preview(); }}, [icon('moon')]);
  undoBtn = h('button', {type: 'button', class: 'icon-btn', title: 'Undo (⌘Z)', onclick: undo, disabled: true}, [icon('undo')]);
  redoBtn = h('button', {type: 'button', class: 'icon-btn', title: 'Redo (⇧⌘Z)', onclick: redo, disabled: true}, [icon('redo')]);
  stateEl = h('span', {class: 'tbe-state', 'aria-live': 'polite'});
  var bar = h('div', {class: 'tbe-bar'}, [h('div', {class: 'seg-bar tbe-views', role: 'group'}, [sheetBtn, previewBtn]), devices, h('div', {class: 'tbe-bar-right'}, [darkBtn, undoBtn, redoBtn, stateEl])]);

  var sheetWrap = h('div', {class: 'tbe-sheet-wrap card'});
  var frame = h('iframe', {class: 'tbe-frame', title: 'Table preview', sandbox: 'allow-scripts allow-same-origin'});
  frame.setAttribute('srcdoc', root.getAttribute('data-preview') || '');
  var previewWrap = h('div', {class: 'tbe-preview-wrap', hidden: true}, [h('div', {class: 'tbe-frame-box'}, [frame])]);
  var stage = h('section', {class: 'tbe-stage'}, [bar, sheetWrap, previewWrap]);
  root.appendChild(h('div', {class: 'tbe-layout'}, [panel, stage]));

  function setTab(t) {
    tab = t;
    [].forEach.call(tabBar.children, function (b) { b.setAttribute('aria-selected', b.getAttribute('data-tab') === t ? 'true' : 'false'); });
    drawPane();
    // looking at how it looks: show the preview
    if (t === 'style' || t === 'small' || t === 'features') { setView('preview'); if (t === 'small' && device === '100%') { device = '390px'; syncView(); } } else if (t === 'data' || t === 'import') { setView('sheet'); }
  }
  function setView(v) { view = v; syncView(); if (v === 'preview' && stale) { preview(); } }
  function syncView() {
    sheetWrap.hidden = view !== 'sheet';
    previewWrap.hidden = view !== 'preview';
    devices.style.visibility = view === 'preview' ? 'visible' : 'hidden';
    darkBtn.style.visibility = view === 'preview' ? 'visible' : 'hidden';
    sheetBtn.classList.toggle('is-on', view === 'sheet');
    previewBtn.classList.toggle('is-on', view === 'preview');
    [].forEach.call(devices.children, function (b) { b.classList.toggle('is-on', b.getAttribute('data-w') === device); });
    frame.style.width = device;
  }

  // --------------------------------------------------------------- preview
  var stale = true, previewTimer = null, previewSeq = 0;
  function previewSoon() { stale = true; clearTimeout(previewTimer); if (view === 'preview') { previewTimer = setTimeout(preview, 320); } }
  function preview() {
    stale = false;
    var my = ++previewSeq;
    var body = new URLSearchParams();
    body.set('name', (form.elements.name && form.elements.name.value) || 'Table');
    body.set('data', JSON.stringify(doc));
    body.set('dark', darkPreview ? '1' : '');
    fetch(META.previewUrl, {method: 'POST', credentials: 'same-origin', body: body})
      .then(function (r) { if (!r.ok) { throw new Error('The preview could not be drawn (' + r.status + ').'); } return r.text(); })
      .then(function (html) { if (my === previewSeq) { frame.setAttribute('srcdoc', html); } })
      .catch(function (e) { toast(e.message, true); });
  }

  // ----------------------------------------------------------------- sheet
  var cur = {r: 0, c: 0};
  var sheet, thead, tbody, menu = null;

  function closeMenu() { if (menu) { menu.remove(); menu = null; } }
  document.addEventListener('mousedown', function (e) { if (menu && !menu.contains(e.target)) { closeMenu(); } });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') { closeMenu(); } });
  function openMenu(anchor, items) {
    closeMenu();
    menu = h('div', {class: 'tbe-menu', role: 'menu'});
    items.forEach(function (it) {
      if (it === '-') { menu.appendChild(h('hr')); return; }
      menu.appendChild(h('button', {type: 'button', role: 'menuitem', class: (it.on ? 'on ' : '') + (it.danger ? 'danger' : ''), disabled: it.disabled, text: it.label, onclick: function () { closeMenu(); it.run(); }}));
    });
    document.body.appendChild(menu);
    var r = anchor.getBoundingClientRect();
    var left = Math.min(window.innerWidth - menu.offsetWidth - 12, r.left + window.scrollX);
    menu.style.left = Math.max(8, left) + 'px';
    menu.style.top = (r.bottom + window.scrollY + 4) + 'px';
    var first = menu.querySelector('button:not([disabled])');
    if (first) { first.focus(); }
  }

  function moveItem(list, from, to) { var x = list.splice(from, 1)[0]; list.splice(to, 0, x); }
  function addColumn(at, copyFrom) {
    if (doc.columns.length >= META.maxCols) { toast('A table can have up to ' + META.maxCols + ' columns.', true); return; }
    snap();
    var col = copyFrom != null ? Object.assign({}, doc.columns[copyFrom], {id: newId('c'), name: doc.columns[copyFrom].name + ' copy'}) : newCol('');
    doc.columns.splice(at, 0, col);
    doc.rows.forEach(function (r) { r.cells.splice(at, 0, copyFrom != null ? (r.cells[copyFrom] || '') : ''); });
    cur.c = at;
    changed(true);
    focusName(at);
  }
  function removeColumn(i) {
    if (doc.columns.length <= 1) { toast('A table needs at least one column.', true); return; }
    snap();
    doc.columns.splice(i, 1);
    doc.rows.forEach(function (r) { r.cells.splice(i, 1); });
    cur.c = Math.min(cur.c, doc.columns.length - 1);
    changed(true);
  }
  function moveColumn(i, to) {
    if (to < 0 || to >= doc.columns.length) { return; }
    snap();
    moveItem(doc.columns, i, to);
    doc.rows.forEach(function (r) { moveItem(r.cells, i, to); });
    cur.c = to;
    changed(true);
  }
  function sortRows(i, dir) {
    snap();
    var coll = new Intl.Collator(undefined, {numeric: true, sensitivity: 'base'});
    // within each group, like the site does
    var blocks = [[]];
    doc.rows.forEach(function (r) { if (r.kind === 'group') { blocks.push([r]); } else { blocks[blocks.length - 1].push(r); } });
    doc.rows = [];
    blocks.forEach(function (b) {
      var g = b[0] && b[0].kind === 'group' ? b.shift() : null;
      b.sort(function (x, y) {
        var a = (x.cells[i] || '').trim(), c = (y.cells[i] || '').trim();
        if (!a || !c) { return a === c ? 0 : (a ? -1 : 1); }
        var na = Number(a.replace(/[^0-9.\-]/g, '')), nc = Number(c.replace(/[^0-9.\-]/g, ''));
        var v = (!isNaN(na) && !isNaN(nc) && /\d/.test(a) && /\d/.test(c)) ? na - nc : coll.compare(a, c);
        return dir === 'desc' ? -v : v;
      });
      if (g) { doc.rows.push(g); }
      doc.rows = doc.rows.concat(b);
    });
    changed(true);
  }
  function addRow(at, copyFrom) {
    if (doc.rows.length >= META.maxRows) { toast('A table can have up to ' + META.maxRows + ' rows.', true); return; }
    snap();
    var r = copyFrom != null ? {id: newId('r'), kind: doc.rows[copyFrom].kind === 'group' ? 'group' : '', cells: doc.rows[copyFrom].cells.slice()} : blankRow();
    doc.rows.splice(at, 0, r);
    cur.r = at;
    changed(true);
    focusCell(at, cur.c);
  }
  function removeRow(i) {
    snap();
    doc.rows.splice(i, 1);
    cur.r = Math.max(0, Math.min(cur.r, doc.rows.length - 1));
    changed(true);
  }
  function moveRow(i, to) {
    if (to < 0 || to >= doc.rows.length) { return; }
    snap();
    moveItem(doc.rows, i, to);
    cur.r = to;
    changed(true);
    focusCell(to, cur.c);
  }

  function colMenu(btn, i) {
    var c = doc.columns[i];
    openMenu(btn, [
      {label: 'Insert column left', run: function () { addColumn(i); }},
      {label: 'Insert column right', run: function () { addColumn(i + 1); }},
      {label: 'Duplicate column', run: function () { addColumn(i + 1, i); }},
      '-',
      {label: 'Move left', disabled: i === 0, run: function () { moveColumn(i, i - 1); }},
      {label: 'Move right', disabled: i === doc.columns.length - 1, run: function () { moveColumn(i, i + 1); }},
      {label: 'Sort rows A → Z (by this column)', run: function () { sortRows(i, 'asc'); }},
      {label: 'Sort rows Z → A', run: function () { sortRows(i, 'desc'); }},
      '-',
      {label: 'Column settings…', run: function () { openColumn = c.id; setTab('data'); var el = pane.querySelector('[data-col="' + c.id + '"]'); if (el) { el.scrollIntoView({block: 'nearest'}); } }},
      {label: 'Delete column', danger: true, run: function () { removeColumn(i); }}
    ]);
  }
  function rowMenu(btn, i) {
    var r = doc.rows[i];
    function kind(k) { return function () { snap(); r.kind = r.kind === k ? '' : k; changed(true); }; }
    openMenu(btn, [
      {label: 'Insert row above', run: function () { addRow(i); }},
      {label: 'Insert row below', run: function () { addRow(i + 1); }},
      {label: 'Duplicate row', run: function () { addRow(i + 1, i); }},
      '-',
      {label: 'Move up', disabled: i === 0, run: function () { moveRow(i, i - 1); }},
      {label: 'Move down', disabled: i === doc.rows.length - 1, run: function () { moveRow(i, i + 1); }},
      '-',
      {label: 'Highlight this row', on: r.kind === 'highlight', run: kind('highlight')},
      {label: 'Make it a group heading', on: r.kind === 'group', run: kind('group')},
      {label: 'Hide it from visitors', on: r.kind === 'hidden', run: kind('hidden')},
      '-',
      {label: 'Delete row', danger: true, disabled: doc.rows.length <= 1 && false, run: function () { removeRow(i); }}
    ]);
  }

  function cellEl(r, c) { return tbody ? tbody.querySelector('textarea[data-r="' + r + '"][data-c="' + c + '"]') : null; }
  function focusCell(r, c) {
    setTimeout(function () {
      var el = cellEl(r, c);
      if (el) { el.focus(); var n = el.value.length; try { el.setSelectionRange(n, n); } catch (e) {} }
    }, 0);
  }
  function focusName(c) { setTimeout(function () { var el = thead && thead.querySelector('input[data-name="' + c + '"]'); if (el) { el.focus(); } }, 0); }
  function markCurrent() {
    if (!sheet) { return; }
    [].forEach.call(sheet.querySelectorAll('.cur'), function (e) { e.classList.remove('cur'); });
    var ch = thead.querySelector('th[data-c="' + cur.c + '"]');
    if (ch) { ch.classList.add('cur'); }
    var rh = tbody.querySelector('tr[data-r="' + cur.r + '"] > th');
    if (rh) { rh.classList.add('cur'); }
    syncTools();
  }

  var typingSnap = false;
  var tools = h('div', {class: 'tbe-tools'});
  var fmtButtons = {};
  function toolBtn(name, title, run, text) {
    var b = h('button', {type: 'button', class: text ? 'btn small text' : 'icon-btn', title: title, onmousedown: function (e) { e.preventDefault(); }, onclick: run}, [icon(name), text || null]);
    fmtButtons[name] = b;
    return b;
  }
  function wrapSelection(before, after, fallback) {
    var el = cellEl(cur.r, cur.c);
    if (!el) { toast('Click into a cell first.'); return; }
    var s = el.selectionStart, e = el.selectionEnd, v = el.value;
    var inner = v.slice(s, e) || fallback || '';
    snap();
    el.value = v.slice(0, s) + before + inner + after + v.slice(e);
    doc.rows[cur.r].cells[cur.c] = el.value;
    changed(false);
    el.focus();
    el.setSelectionRange(s + before.length, s + before.length + inner.length);
  }
  function setCell(r, c, v) {
    if (!doc.rows[r]) { return; }
    doc.rows[r].cells[c] = v;
    var el = cellEl(r, c);
    if (el) { el.value = v; el.classList.toggle('merged', v === '#colspan#' || v === '#rowspan#'); }
  }
  tools.appendChild(h('div', {class: 'tbe-tools-group'}, [
    toolBtn('row', 'Add a row at the end', function () { addRow(doc.rows.length); }, 'Row'),
    toolBtn('col', 'Add a column at the end', function () { addColumn(doc.columns.length); }, 'Column')
  ]));
  tools.appendChild(h('div', {class: 'tbe-tools-group'}, [
    toolBtn('bold', 'Bold', function () { wrapSelection('<b>', '</b>', 'bold'); }),
    toolBtn('italic', 'Italic', function () { wrapSelection('<i>', '</i>', 'italic'); }),
    toolBtn('link', 'Link', function () {
      var url = window.prompt('Link to (https://… or /page/):', 'https://');
      if (url && url !== 'https://') { wrapSelection('<a href="' + url.replace(/"/g, '%22') + '">', '</a>', 'link'); }
    }),
    toolBtn('button', 'Button — [[Label | url]]', function () {
      var url = window.prompt('The button goes to (https://… or /page/):', '/');
      if (url) { wrapSelection('[[', ' | ' + url.replace(/[\]|]/g, '') + ']]', 'Buy now'); }
    }),
    toolBtn('image', 'Choose an image for this cell', function () {
      if (!window.VuuutMedia) { toast('The media library is still loading.'); return; }
      var r = cur.r, c = cur.c;
      window.VuuutMedia.open({type: 'image', unsplash: META.unsplash || null, onSelect: function (url) {
        snap();
        setCell(r, c, url);
        if (doc.columns[c].kind !== 'image') { doc.columns[c].kind = 'image'; toast('This column now shows pictures (type: Image).'); drawPane(); }
        changed(true);
      }});
    })
  ]));
  tools.appendChild(h('div', {class: 'tbe-tools-group'}, [
    toolBtn('right', 'Merge with the cell to the right', function () {
      if (cur.c + 1 >= doc.columns.length) { toast('There is no cell to the right.'); return; }
      snap(); setCell(cur.r, cur.c + 1, '#colspan#'); changed(true);
    }, 'Merge'),
    toolBtn('down', 'Merge with the cell below', function () {
      if (cur.r + 1 >= doc.rows.length) { toast('There is no cell below.'); return; }
      snap(); setCell(cur.r + 1, cur.c, '#rowspan#'); changed(true);
    }, 'Merge'),
    toolBtn('unmerge', 'Unmerge the cells around this one', function () {
      snap();
      var r = cur.r, c = cur.c;
      for (var cc = c + 1; cc < doc.columns.length && doc.rows[r].cells[cc] === '#colspan#'; cc++) { doc.rows[r].cells[cc] = ''; }
      for (var rr = r + 1; rr < doc.rows.length && doc.rows[rr].cells[c] === '#rowspan#'; rr++) { doc.rows[rr].cells[c] = ''; }
      if (doc.rows[r].cells[c] === '#colspan#' || doc.rows[r].cells[c] === '#rowspan#') { doc.rows[r].cells[c] = ''; }
      changed(true);
    })
  ]));
  var info = h('span', {class: 'tbe-info'});
  var hint = h('span', {class: 'tbe-hint'});
  tools.appendChild(h('div', {class: 'tbe-tools-end'}, [hint, info]));
  var HINTS = {
    text: 'Text — <b>bold</b>, <i>italic</i>, links; [[Label | /url]] makes a button',
    number: 'Number — sorted by value', currency: 'Money — type the amount; the column adds its symbol', percent: 'Percent — 0 to 100',
    date: 'Date — 2026-12-05 or 5 December 2026', image: 'Image — https://…/photo.jpg | alt text',
    link: 'Link — https://… or Label | https://…', button: 'Button — Label | /url', rating: 'Star rating — 4.5 or 4/5',
    check: 'Yes / no — yes, no or partly (✓ ✗ ~ work too)', badge: 'Badge — text, or text | #colour', progress: 'Progress — a number from 0 to 100'
  };
  function syncTools() {
    var c = doc.columns[cur.c];
    hint.textContent = c ? (letter(cur.c) + ' · ' + (HINTS[c.kind] || '')) : '';
  }

  function drawSheet() {
    closeMenu();
    sheetWrap.textContent = '';
    sheetWrap.appendChild(tools);
    var visible = doc.rows.filter(function (r) { return r.kind !== 'hidden' && r.kind !== 'group'; }).length;
    info.textContent = doc.columns.length + ' × ' + visible + (doc.rows.length !== visible ? ' (' + (doc.rows.length - visible) + ' more)' : '');
    sheet = h('table', {class: 'tbe-sheet'});
    thead = h('thead');
    var top = h('tr', null, [h('th', {class: 'tbe-corner', title: doc.features.header === false ? 'The header row is switched off (Features)' : 'Column headings'}, [doc.features.header === false ? '—' : 'H'])]);
    doc.columns.forEach(function (c, i) {
      var more = h('button', {type: 'button', class: 'tbe-menu-btn', title: 'Column ' + letter(i) + ' options', tabindex: '-1', onclick: function () { colMenu(more, i); }}, [icon('more')]);
      var kind = h('button', {type: 'button', class: 'tbe-kind k-' + c.kind, tabindex: '-1', title: 'Column type — click to change', text: label(META.kinds, c.kind), onclick: function () { openColumn = c.id; setTab('data'); var el = pane.querySelector('[data-col="' + c.id + '"] select'); if (el) { el.focus(); } }});
      var name = h('input', {type: 'text', class: 'tbe-name', value: c.name, placeholder: 'Heading', 'data-name': i, maxlength: '200', 'aria-label': 'Column ' + letter(i) + ' heading'});
      name.addEventListener('focus', function () { cur.c = i; typingSnap = false; markCurrent(); });
      name.addEventListener('input', function () { if (!typingSnap) { snap(); typingSnap = true; } c.name = name.value; changed(false); var t = pane.querySelector('[data-col="' + c.id + '"] .tbe-col-title'); if (t) { t.textContent = c.name || 'Column ' + letter(i); } });
      name.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === 'ArrowDown') { e.preventDefault(); focusCell(0, i); } });
      var th = h('th', {class: 'tbe-colh' + (c.highlight ? ' hl' : ''), 'data-c': i, style: c.width ? 'min-width:' + Math.max(120, c.width) + 'px' : null}, [
        h('div', {class: 'tbe-colh-top'}, [h('span', {class: 'tbe-letter', text: letter(i)}), kind, more]), name
      ]);
      top.appendChild(th);
    });
    top.appendChild(h('th', {class: 'tbe-addcol'}, [h('button', {type: 'button', class: 'icon-btn', title: 'Add a column', tabindex: '-1', onclick: function () { addColumn(doc.columns.length); }}, [icon('add')])]));
    thead.appendChild(top);
    sheet.appendChild(thead);
    tbody = h('tbody');
    var frag = document.createDocumentFragment();
    doc.rows.forEach(function (r, ri) {
      var more = h('button', {type: 'button', class: 'tbe-menu-btn', title: 'Row ' + (ri + 1) + ' options', tabindex: '-1'}, [icon('more')]);
      more.addEventListener('click', function () { rowMenu(more, ri); });
      var tr = h('tr', {class: 'tbe-r k-' + (r.kind || 'normal'), 'data-r': ri}, [h('th', {class: 'tbe-rowh'}, [h('span', {text: String(ri + 1)}), more])]);
      doc.columns.forEach(function (c, ci) {
        if (r.kind === 'group' && ci > 0) { return; }
        var v = r.cells[ci] || '';
        var ta = h('textarea', {rows: '1', class: 'tbe-cell' + (v === '#colspan#' || v === '#rowspan#' ? ' merged' : ''), 'data-r': ri, 'data-c': ci, spellcheck: 'true', 'aria-label': (c.name || letter(ci)) + ', row ' + (ri + 1), placeholder: r.kind === 'group' ? 'Group heading' : ''});
        ta.value = v;
        var td = h('td', r.kind === 'group' ? {colspan: String(doc.columns.length)} : null, [ta]);
        tr.appendChild(td);
      });
      tr.appendChild(h('td', {class: 'tbe-pad'}));
      frag.appendChild(tr);
    });
    tbody.appendChild(frag);
    sheet.appendChild(tbody);
    var foot = h('div', {class: 'tbe-addrow'}, [h('button', {type: 'button', class: 'btn small text', onclick: function () { addRow(doc.rows.length); }}, [icon('add'), 'Add a row'])]);
    sheetWrap.appendChild(h('div', {class: 'tbe-grid-scroll'}, [sheet]));
    sheetWrap.appendChild(foot);
    markCurrent();
  }

  // typing, moving and pasting in the grid
  sheetWrap.addEventListener('focusin', function (e) {
    var t = e.target;
    if (t.tagName === 'TEXTAREA' && t.hasAttribute('data-r')) { cur.r = +t.getAttribute('data-r'); cur.c = +t.getAttribute('data-c'); typingSnap = false; markCurrent(); }
  });
  sheetWrap.addEventListener('input', function (e) {
    var t = e.target;
    if (t.tagName !== 'TEXTAREA' || !t.hasAttribute('data-r')) { return; }
    if (!typingSnap) { snap(); typingSnap = true; }
    var r = +t.getAttribute('data-r'), c = +t.getAttribute('data-c');
    doc.rows[r].cells[c] = t.value;
    t.classList.toggle('merged', t.value === '#colspan#' || t.value === '#rowspan#');
    changed(false);
  });
  sheetWrap.addEventListener('keydown', function (e) {
    var t = e.target;
    if (t.tagName !== 'TEXTAREA' || !t.hasAttribute('data-r')) { return; }
    var r = +t.getAttribute('data-r'), c = +t.getAttribute('data-c');
    var start = t.selectionStart, end = t.selectionEnd, v = t.value;
    var group = doc.rows[r] && doc.rows[r].kind === 'group';
    function go(nr, nc) {
      if (nr < 0 || nc < 0 || nc >= doc.columns.length) { return; }
      if (nr >= doc.rows.length) { addRow(doc.rows.length); return; }
      if (doc.rows[nr].kind === 'group') { nc = 0; }
      e.preventDefault();
      focusCell(nr, nc);
    }
    if (e.key === 'Enter' && !e.shiftKey && !e.altKey && !e.metaKey && !e.ctrlKey) { go(r + 1, c); return; }
    if (e.key === 'ArrowUp' && v.lastIndexOf('\n', start - 1) < 0) { go(r - 1, c); return; }
    if (e.key === 'ArrowDown' && v.indexOf('\n', end) < 0) { go(r + 1, c); return; }
    if (e.key === 'ArrowLeft' && start === 0 && end === 0) { go(r, group ? 0 : c - 1); return; }
    if (e.key === 'ArrowRight' && start === v.length && !group) { go(r, c + 1); }
  });
  /* A paste of several cells — from Excel, Numbers, Google Sheets or a web
   * page's table — arrives as tab-separated text. It is spread across the
   * grid from the cell being typed in, growing the table as needed. */
  function parseTsv(text) {
    var rows = [], rowA = [], cell = '', q = false;
    text = text.replace(/\r\n?/g, '\n');
    if (text.slice(-1) === '\n') { text = text.slice(0, -1); }
    for (var i = 0; i < text.length; i++) {
      var ch = text[i];
      if (q) { if (ch === '"') { if (text[i + 1] === '"') { cell += '"'; i++; } else { q = false; } } else { cell += ch; } continue; }
      if (ch === '"' && cell === '') { q = true; } else if (ch === '\t') { rowA.push(cell); cell = ''; } else if (ch === '\n') { rowA.push(cell); rows.push(rowA); rowA = []; cell = ''; } else { cell += ch; }
    }
    rowA.push(cell);
    rows.push(rowA);
    return rows;
  }
  sheetWrap.addEventListener('paste', function (e) {
    var t = e.target;
    if (t.tagName !== 'TEXTAREA' || !t.hasAttribute('data-r')) { return; }
    var text = (e.clipboardData || window.clipboardData).getData('text/plain');
    if (!text || (text.indexOf('\t') < 0 && text.replace(/\r?\n$/, '').indexOf('\n') < 0)) { return; }
    e.preventDefault();
    var grid = parseTsv(text);
    var r0 = +t.getAttribute('data-r'), c0 = +t.getAttribute('data-c');
    snap();
    var width = Math.max.apply(null, grid.map(function (x) { return x.length; }));
    while (doc.columns.length < Math.min(META.maxCols, c0 + width)) { doc.columns.push(newCol('')); doc.rows.forEach(function (rr) { rr.cells.push(''); }); }
    var cut = false;
    grid.forEach(function (cells, i) {
      var r = r0 + i;
      if (r >= META.maxRows) { cut = true; return; }
      while (doc.rows.length <= r) { doc.rows.push(blankRow()); }
      cells.forEach(function (v, j) { var c = c0 + j; if (c < doc.columns.length) { doc.rows[r].cells[c] = v; } else { cut = true; } });
    });
    changed(true);
    focusCell(r0, c0);
    toast('Pasted ' + grid.length + (grid.length === 1 ? ' row' : ' rows') + ' × ' + width + (width === 1 ? ' column.' : ' columns.') + (cut ? ' Some cells did not fit.' : ''));
  });

  // ----------------------------------------------------------------- panes
  var openColumn = null;
  function fset(obj, key, v, redraw) { snap(); obj[key] = v; changed(!!redraw); }

  function colourField(key, text) {
    var s = doc.style;
    var val = s[key] || '';
    var picker = h('input', {type: 'color', value: /^#[0-9a-f]{6}$/i.test(val) ? val : '#888888', 'aria-label': text});
    var input = h('input', {type: 'text', class: 'tbe-hex', value: val, placeholder: 'Theme', maxlength: '9', spellcheck: 'false'});
    var clear = h('button', {type: 'button', class: 'icon-btn', title: 'Use the theme colour', onclick: function () { input.value = ''; fset(s, key, ''); sync(); }}, [icon('close')]);
    function sync() { var v = input.value.trim(); clear.hidden = !v; wrap.classList.toggle('auto', !v); }
    picker.addEventListener('input', function () { input.value = picker.value; s[key] = picker.value; changed(false); sync(); });
    picker.addEventListener('change', function () { snap(); });
    input.addEventListener('change', function () { var v = input.value.trim(); if (v && !/^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(v)) { toast('Colours are written like #1f6feb.', true); input.value = s[key] || ''; return; } fset(s, key, v.toLowerCase()); if (/^#[0-9a-f]{6}$/i.test(v)) { picker.value = v; } sync(); });
    var wrap = h('div', {class: 'tbe-colour'}, [picker, input, clear]);
    sync();
    return row(text, wrap);
  }

  function paneColumns() {
    var out = [h('p', {class: 'tbe-lead', text: 'What each column holds decides how its cells look, line up and sort. Type into the grid; set the columns here.'})];
    doc.columns.forEach(function (c, i) {
      var open = openColumn === c.id;
      var numeric = c.kind === 'number' || c.kind === 'currency' || c.kind === 'percent';
      var body = h('div', {class: 'tbe-col-body'}, [
        row('Heading', h('input', {type: 'text', value: c.name, maxlength: '200', oninput: function (e) { c.name = e.target.value; changed(false); var n = thead.querySelector('input[data-name="' + i + '"]'); if (n) { n.value = c.name; } title.textContent = c.name || 'Column ' + letter(i); }, onfocus: function () { snap(); }})),
        row('Type', select(META.kinds, c.kind, function (v) { fset(c, 'kind', v, true); openColumn = c.id; }), HINTS[c.kind]),
        h('div', {class: 'tbe-two'}, [
          row('Alignment', select(META.aligns, c.align, function (v) { fset(c, 'align', v); })),
          row('Width', h('input', {type: 'number', min: '0', max: '900', step: '10', value: c.width || '', placeholder: 'Auto', onchange: function (e) { fset(c, 'width', parseInt(e.target.value, 10) || 0); }}), 'Pixels; blank fits the content')
        ]),
        numeric || c.kind === 'date' || c.kind === 'text' ? h('div', {class: 'tbe-two'}, [
          row('Before each value', h('input', {type: 'text', value: c.prefix, maxlength: '12', placeholder: c.kind === 'currency' ? '$' : '', onchange: function (e) { fset(c, 'prefix', e.target.value); }})),
          row('After each value', h('input', {type: 'text', value: c.suffix, maxlength: '12', placeholder: c.kind === 'percent' ? '%' : '', onchange: function (e) { fset(c, 'suffix', e.target.value); }}))
        ]) : null,
        row('On small screens', select(META.hides, c.hide, function (v) { fset(c, 'hide', v); })),
        sw(c.sortable !== false, function (v) { fset(c, 'sortable', v); }, 'Visitors can sort by it'),
        sw(!!c.highlight, function (v) { fset(c, 'highlight', v, true); openColumn = c.id; }, 'Pick it out', 'The recommended plan, the winner, today'),
        sw(!!c.nowrap, function (v) { fset(c, 'nowrap', v); }, 'Keep on one line'),
        h('div', {class: 'tbe-col-actions'}, [
          h('button', {type: 'button', class: 'btn small text', disabled: i === 0, onclick: function () { openColumn = c.id; moveColumn(i, i - 1); }, text: '← Move'}),
          h('button', {type: 'button', class: 'btn small text', disabled: i === doc.columns.length - 1, onclick: function () { openColumn = c.id; moveColumn(i, i + 1); }, text: 'Move →'}),
          h('button', {type: 'button', class: 'btn small text danger', onclick: function () { if (window.confirm('Delete column ' + letter(i) + (c.name ? ' (' + c.name + ')' : '') + ' and its cells?')) { removeColumn(i); } }, text: 'Delete'})
        ])
      ]);
      var title = h('span', {class: 'tbe-col-title', text: c.name || 'Column ' + letter(i)});
      var details = h('details', {class: 'tbe-col', 'data-col': c.id, open: open}, [
        h('summary', null, [h('span', {class: 'tbe-letter', text: letter(i)}), title, h('span', {class: 'tbe-kind k-' + c.kind, text: label(META.kinds, c.kind)})]),
        body
      ]);
      details.addEventListener('toggle', function () { if (details.open) { openColumn = c.id; cur.c = i; markCurrent(); } else if (openColumn === c.id) { openColumn = null; } });
      out.push(details);
    });
    out.push(h('button', {type: 'button', class: 'btn tonal small tbe-addcol-btn', onclick: function () { addColumn(doc.columns.length); openColumn = doc.columns[doc.columns.length - 1].id; drawPane(); }}, [icon('add'), 'Add a column']));
    return out;
  }

  function paneFeatures() {
    var f = doc.features;
    var colOpts = [['', 'As typed']].concat(doc.columns.map(function (c, i) { return [c.id, (c.name || 'Column ' + letter(i))]; }));
    var merged = doc.rows.some(function (r) { return r.kind !== 'hidden' && r.cells.some(function (v) { return v === '#colspan#' || v === '#rowspan#'; }); });
    return [
      h('div', {class: 'section'}, ['Structure']),
      sw(f.header !== false, function (v) { fset(f, 'header', v, true); }, 'Header row', 'The column headings above the rows'),
      sw(!!f.footer, function (v) { fset(f, 'footer', v); }, 'Repeat the headings at the bottom', 'Handy for long tables'),
      sw(!!f.row_header, function (v) { fset(f, 'row_header', v); }, 'First column labels each row', 'Read aloud as the row’s heading'),
      row('Title above the table', h('input', {type: 'text', value: f.caption || '', maxlength: '300', placeholder: 'Optional', onchange: function (e) { fset(f, 'caption', e.target.value); }})),
      row('Note below the table', h('textarea', {rows: '2', maxlength: '1000', placeholder: 'Sources, footnotes… (optional)', onchange: function (e) { fset(f, 'note', e.target.value); }}, []), null),
      h('div', {class: 'section'}, ['What visitors can do']),
      sw(f.sort !== false, function (v) { fset(f, 'sort', v, true); }, 'Sort by clicking a heading', merged ? 'Off while cells are merged — sorting cannot keep merged cells together' : 'Numbers and dates sort by value'),
      h('div', {class: 'tbe-two'}, [
        row('Sorted at first by', select(colOpts, f.default_sort || '', function (v) { fset(f, 'default_sort', v); })),
        row('Order', select([['asc', 'Low to high, A → Z'], ['desc', 'High to low, Z → A']], f.default_dir || 'asc', function (v) { fset(f, 'default_dir', v); }))
      ]),
      sw(!!f.search, function (v) { fset(f, 'search', v, true); }, 'Search box', 'Filters the rows as people type'),
      f.search ? row('Search placeholder', h('input', {type: 'text', value: f.search_placeholder || '', maxlength: '80', placeholder: 'Search…', onchange: function (e) { fset(f, 'search_placeholder', e.target.value); }})) : null,
      row('Rows per page', select(META.pageSizes.map(function (n) { return [n, n ? n + ' rows' : 'All on one page']; }), f.page_size || 0, function (v) { fset(f, 'page_size', parseInt(v, 10) || 0); })),
      sw(!!f.download, function (v) { fset(f, 'download', v); }, 'Let visitors download it', 'A CSV button above the table'),
      h('div', {class: 'section'}, ['While scrolling']),
      sw(f.hover !== false, function (v) { fset(f, 'hover', v); }, 'Light up the row under the pointer'),
      sw(!!f.sticky_header, function (v) { fset(f, 'sticky_header', v, true); }, 'Keep the headings in view', 'The table scrolls inside its own box'),
      f.sticky_header ? row('Box height', h('input', {type: 'number', min: '200', max: '2000', step: '20', value: f.max_height || '', placeholder: '70% of the screen', onchange: function (e) { fset(f, 'max_height', parseInt(e.target.value, 10) || 0); }}), 'Pixels') : null,
      sw(!!f.sticky_first, function (v) { fset(f, 'sticky_first', v); }, 'Keep the first column in view', 'When the table scrolls sideways')
    ].map(function (x) { if (x && x.tagName === 'DIV' && x.querySelector && x.querySelector('textarea') && !x.querySelector('textarea').value) { x.querySelector('textarea').value = f.note || ''; } return x; });
  }

  function paneStyle() {
    var s = doc.style;
    var themes = h('div', {class: 'tbe-themes'});
    META.themes.forEach(function (t) {
      var on = (s.theme || 'clean') === t[0];
      themes.appendChild(h('button', {type: 'button', class: 'tbe-theme th-' + t[0] + (on ? ' on' : ''), 'aria-pressed': on ? 'true' : 'false', style: s.accent ? '--th-accent:' + s.accent : null, onclick: function () { fset(s, 'theme', t[0], true); }}, [
        h('span', {class: 'tbe-theme-pic'}, [h('i'), h('i'), h('i'), h('i')]), h('span', {class: 'tbe-theme-name', text: t[1]})
      ]));
    });
    return [
      themes,
      h('div', {class: 'section'}, ['Colours']),
      colourField('accent', 'Accent'),
      colourField('header_bg', 'Header background'),
      colourField('header_fg', 'Header text'),
      colourField('stripe', 'Stripes'),
      colourField('border', 'Lines'),
      colourField('text', 'Text'),
      colourField('bg', 'Background'),
      h('div', {class: 'section'}, ['Type and spacing']),
      h('div', {class: 'tbe-two'}, [
        row('Text size', select(META.sizes, s.size || 'm', function (v) { fset(s, 'size', v); })),
        row('Spacing', select(META.densities, s.density || 'normal', function (v) { fset(s, 'density', v); }))
      ]),
      row('Font', select(META.fonts, s.font || 'inherit', function (v) { fset(s, 'font', v); })),
      sw(!!s.caps, function (v) { fset(s, 'caps', v); }, 'Headings in small capitals'),
      h('div', {class: 'section'}, ['Shape']),
      row('Corner rounding', h('input', {type: 'range', min: '0', max: '28', value: s.radius == null ? 12 : s.radius, onchange: function (e) { fset(s, 'radius', parseInt(e.target.value, 10) || 0); }})),
      h('div', {class: 'tbe-two'}, [
        row('Width', select(META.widths, s.width || 'full', function (v) { fset(s, 'width', v); })),
        row('Position', select(META.positions, s.position || 'center', function (v) { fset(s, 'position', v); }), 'When narrower than the page')
      ]),
      sw(!!s.shadow, function (v) { fset(s, 'shadow', v); }, 'Soft shadow')
    ];
  }

  var MODE_PICS = {
    scroll: [['', '', '', '', ''], ['', '', '', '', '']],
    stack: [['', ''], ['', '']],
    collapse: [['+', '', ''], ['+', '', '']],
    none: [['', '', '', ''], ['', '', '', '']]
  };
  function paneSmall() {
    var r = doc.responsive;
    var modes = h('div', {class: 'tbe-modes'});
    var ABOUT = {
      scroll: 'The table keeps its shape and slides sideways. Best for many columns of numbers.',
      stack: 'Each row becomes a card, every value with its heading. Best for specs, directories and lists.',
      collapse: 'Columns you mark below fold away; a + on each row shows them.',
      none: 'Everything squeezes into the width. Fine for two or three short columns.'
    };
    META.modes.forEach(function (m) {
      var on = (r.mode || 'scroll') === m[0];
      var pic = h('span', {class: 'tbe-mode-pic mp-' + m[0]});
      MODE_PICS[m[0]].forEach(function (cells) { pic.appendChild(h('span', {class: 'mp-row'}, cells.map(function (x) { return h('i', {text: x}); }))); });
      modes.appendChild(h('button', {type: 'button', class: 'tbe-mode' + (on ? ' on' : ''), 'aria-pressed': on ? 'true' : 'false', onclick: function () { fset(r, 'mode', m[0], true); }}, [pic, h('b', {text: m[1]}), h('small', {text: ABOUT[m[0]]})]));
    });
    var cols = h('div', {class: 'tbe-hide-list'});
    doc.columns.forEach(function (c, i) {
      cols.appendChild(h('div', {class: 'tbe-hide-row'}, [h('span', {class: 'tbe-letter', text: letter(i)}), h('span', {class: 'tbe-hide-name', text: c.name || 'Column ' + letter(i)}), select(META.hides, c.hide || '', function (v) { fset(c, 'hide', v); })]));
    });
    return [
      h('p', {class: 'tbe-lead', text: 'How the table behaves where it has little room — on a phone, or in a narrow column of a page.'}),
      modes,
      r.mode === 'stack' ? row('Stack the rows', select(META.breaks, r.at || 'phone', function (v) { fset(r, 'at', v); })) : null,
      h('div', {class: 'section'}, ['Columns to leave out on small screens']),
      cols
    ];
  }

  function paneImport() {
    var header = h('input', {type: 'checkbox', checked: true});
    var mode = 'replace';
    var modeSel = select([['replace', 'Replace the table’s rows and columns'], ['append', 'Add the rows below the ones here']], mode, function (v) { mode = v; });
    var status = h('p', {class: 'tbe-import-status', 'aria-live': 'polite'});
    function send(fd, what) {
      fd.set('header', header.checked ? '1' : '');
      status.textContent = 'Reading ' + what + '…';
      status.className = 'tbe-import-status busy';
      return fetch(META.importUrl, {method: 'POST', credentials: 'same-origin', body: fd})
        .then(function (r) { return r.json().then(function (j) { if (!r.ok) { throw new Error(j.error || 'That could not be read.'); } return j; }); })
        .then(function (j) { apply(j); status.textContent = ''; status.className = 'tbe-import-status'; })
        .catch(function (e) { status.textContent = e.message; status.className = 'tbe-import-status bad'; });
    }
    function apply(j) {
      snap();
      if (j.table) {
        doc = j.table;
        changed(true);
        toast('Imported the whole table, settings and all.');
        return;
      }
      var rows = (j.rows || []).map(function (cells) { return {id: newId('r'), kind: '', cells: cells}; });
      if (mode === 'append' && doc.columns.length) {
        rows.forEach(function (r) { r.cells = doc.columns.map(function (_, i) { return r.cells[i] || ''; }); });
        var room = META.maxRows - doc.rows.length;
        doc.rows = doc.rows.concat(rows.slice(0, Math.max(0, room)));
        toast('Added ' + Math.min(rows.length, room) + ' rows.' + (rows.length > room ? ' The rest did not fit.' : ''));
      } else {
        // keep each column's settings where the heading matches
        var old = {};
        doc.columns.forEach(function (c) { if (c.name) { old[c.name.toLowerCase()] = c; } });
        doc.columns = (j.columns || []).map(function (c) {
          var was = c.name && old[c.name.toLowerCase()];
          return was ? Object.assign({}, was, {name: c.name}) : c;
        });
        doc.rows = rows;
        doc.features.header = header.checked || doc.columns.some(function (c) { return c.name; });
        toast('Imported ' + rows.length + ' rows × ' + doc.columns.length + ' columns. Check the column types.');
      }
      if (j.source) { doc.source = {url: j.source, imported_at: j.importedAt || ''}; }
      changed(true);
      setView('sheet');
    }
    var file = h('input', {type: 'file', accept: '.xlsx,.csv,.tsv,.txt,.json', class: 'tbe-file-input'});
    var drop = h('label', {class: 'tbe-drop'}, [icon('upload'), h('b', {text: 'Choose a file or drop it here'}), h('small', {text: 'Excel .xlsx (first sheet), .csv, .tsv, or a .json exported from vuuut'}), file]);
    file.addEventListener('change', function () { if (file.files[0]) { var fd = new FormData(); fd.append('file', file.files[0]); send(fd, file.files[0].name); file.value = ''; } });
    ['dragenter', 'dragover'].forEach(function (ev) { drop.addEventListener(ev, function (e) { e.preventDefault(); drop.classList.add('over'); }); });
    ['dragleave', 'drop'].forEach(function (ev) { drop.addEventListener(ev, function () { drop.classList.remove('over'); }); });
    drop.addEventListener('drop', function (e) { e.preventDefault(); var f = e.dataTransfer.files[0]; if (f) { var fd = new FormData(); fd.append('file', f); send(fd, f.name); } });
    var paste = h('textarea', {rows: '5', placeholder: 'Paste rows from Excel, Google Sheets, Numbers or a CSV file…', class: 'tbe-paste'});
    var url = h('input', {type: 'url', placeholder: 'https://docs.google.com/spreadsheets/d/…', value: doc.source && doc.source.url ? doc.source.url : ''});
    var out = [
      h('p', {class: 'tbe-lead', text: 'Bring rows in from a spreadsheet. Column types are guessed from the values — check them afterwards.'}),
      h('div', {class: 'tbe-two'}, [row('', modeSel)]),
      h('label', {class: 'tbe-check'}, [header, ' The first row holds the headings']),
      drop,
      row('Or paste', paste),
      h('button', {type: 'button', class: 'btn small tonal', onclick: function () { if (!paste.value.trim()) { toast('Paste some rows first.'); return; } var fd = new FormData(); fd.append('text', paste.value); send(fd, 'the pasted rows').then(function () { paste.value = ''; }); }}, ['Use the pasted rows']),
      row('Or fetch from an address', url, 'A Google Sheet shared with “anyone with the link”, a “Publish to web” CSV link, or any https:// address of a .csv or .xlsx file.'),
      h('div', {class: 'tbe-row-btns'}, [
        h('button', {type: 'button', class: 'btn small tonal', onclick: function () { if (!url.value.trim()) { toast('Give an address first.'); return; } var fd = new FormData(); fd.append('url', url.value.trim()); send(fd, 'the address'); }}, [icon('download'), 'Fetch']),
        doc.source && doc.source.url ? h('button', {type: 'button', class: 'btn small text', title: 'Fetch ' + doc.source.url + ' again and replace the rows', onclick: function () { mode = 'replace'; modeSel.value = 'replace'; var fd = new FormData(); fd.append('url', doc.source.url); send(fd, 'the address'); }}, [icon('refresh'), 'Refresh from the source']) : null
      ]),
      status,
      h('div', {class: 'section'}, ['Export']),
      h('p', {class: 'tbe-lead', text: 'The saved table, as it is now. Save first to include changes.'}),
      h('div', {class: 'tbe-row-btns'}, [
        h('a', {class: 'btn small tonal', href: META.exportCsv}, [icon('download'), 'CSV']),
        h('a', {class: 'btn small text', href: META.exportJson}, [icon('download'), 'JSON with settings'])
      ])
    ];
    return out;
  }

  function drawPane() {
    pane.textContent = '';
    var parts = tab === 'features' ? paneFeatures() : tab === 'style' ? paneStyle() : tab === 'small' ? paneSmall() : tab === 'import' ? paneImport() : paneColumns();
    parts.forEach(function (p) { if (p) { pane.appendChild(p); } });
    [].forEach.call(tabBar.children, function (b) { b.setAttribute('aria-selected', b.getAttribute('data-tab') === tab ? 'true' : 'false'); });
  }

  // the theme line copies on click
  document.addEventListener('click', function (e) {
    var c = e.target.closest && e.target.closest('[data-copy]');
    if (!c) { return; }
    if (navigator.clipboard) { navigator.clipboard.writeText(c.textContent.trim()).then(function () { toast('Copied.'); }); }
  });

  drawSheet();
  setTab('data');
  syncView();
})();
