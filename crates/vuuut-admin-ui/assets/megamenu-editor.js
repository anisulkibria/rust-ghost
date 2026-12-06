/* Tools → Navigations & Menus → Mega menus: the builder.
 *
 * The page carries the menu as one JSON document (#mme-data) and the lists
 * every control offers (data-meta on #mme-panel, from vuuut_core::megamenu).
 * This script draws the controls, edits the document in memory, asks the
 * server for a fresh preview after each change (with the item being edited
 * shown open), and writes the document back into #mme-data on save.
 *
 * It is never the authority: the server passes what is posted through
 * vuuut_core::megamenu::normalise before it saves or previews anything.
 * Text is placed with textContent and .value only.
 */
(function () {
  'use strict';

  var form = document.getElementById('mme-form');
  var panel = document.getElementById('mme-panel');
  var input = document.getElementById('mme-data');
  var frame = document.getElementById('mme-preview');
  if (!form || !panel || !input || !frame) { return; }

  var meta = {}, doc = {};
  try { meta = JSON.parse(panel.getAttribute('data-meta') || '{}'); } catch (e) { meta = {}; }
  try { doc = JSON.parse(input.value || '{}'); } catch (e) { doc = {}; }
  if (!Array.isArray(doc.items)) { doc.items = []; }
  if (!doc.settings || typeof doc.settings !== 'object') { doc.settings = {}; }

  var stateEl = document.getElementById('mme-state');
  var openBar = document.getElementById('mme-openbar');
  var dirty = false, dark = false, rows = [];
  var openItem = -1, openBlock = 0, previewOpen = null;
  (function () {
    for (var i = 0; i < doc.items.length; i++) { if (hasSub(doc.items[i])) { previewOpen = doc.items[i].id; return; } }
  })();

  /* ---------------------------------------------------------------- dom */
  function h(tag, attrs, kids) {
    var el = document.createElement(tag);
    Object.keys(attrs || {}).forEach(function (k) {
      var v = attrs[k];
      if (v == null || v === false) { return; }
      if (k === 'text') { el.textContent = v; }
      else if (k === 'class') { el.className = v; }
      else if (k.slice(0, 2) === 'on') { el.addEventListener(k.slice(2), v); }
      else if (k === 'value') { el.value = v; }
      else if (k === 'checked' || k === 'selected' || k === 'disabled') { el[k] = !!v; }
      else { el.setAttribute(k, v === true ? '' : v); }
    });
    (kids || []).forEach(function (c) { if (c) { el.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); } });
    return el;
  }
  function icon(path, cls) {
    var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('class', cls || 'i');
    var p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', path);
    svg.appendChild(p);
    return svg;
  }
  var I = {
    up: 'M7.4 15.4 12 10.8l4.6 4.6L18 14l-6-6-6 6z',
    down: 'M7.4 8.6 12 13.2l4.6-4.6L18 10l-6 6-6-6z',
    del: 'M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z',
    add: 'M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z',
    copy: 'M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z',
    close: 'M19 6.4 17.6 5 12 10.6 6.4 5 5 6.4 10.6 12 5 17.6 6.4 19 12 13.4 17.6 19 19 17.6 13.4 12z',
    chev: 'M7.4 8.6 12 13.2l4.6-4.6L18 10l-6 6-6-6z',
    sub: 'M19 15l-6 6-1.42-1.42L15.17 16H4V4h2v10h9.17l-3.59-3.58L13 9l6 6z',
    link: 'M3.9 12c0-1.7 1.4-3.1 3.1-3.1h4V7H7c-2.8 0-5 2.2-5 5s2.2 5 5 5h4v-1.9H7c-1.7 0-3.1-1.4-3.1-3.1zM8 13h8v-2H8v2zm9-6h-4v1.9h4c1.7 0 3.1 1.4 3.1 3.1s-1.4 3.1-3.1 3.1h-4V17h4c2.8 0 5-2.2 5-5s-2.2-5-5-5z',
    dropdown: 'M3 4h18v3H3V4zm4 5h10v11H7V9zm2 2v2h6v-2H9zm0 4v2h6v-2H9z',
    mega: 'M3 3h18v4H3V3zm0 6h18v12H3V9zm2 2v4h4v-4H5zm6 0v4h8v-4h-8zm-6 6v2h4v-2H5zm6 0v2h8v-2h-8z',
    upload: 'M5 20h14v-2H5v2zm0-10h4v6h6v-6h4l-7-7-7 7z',
    library: 'M22 16V4c0-1.1-.9-2-2-2H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2zm-11-4l2.03 2.71L16 11l4 5H8l3-4zM2 6v14c0 1.1.9 2 2 2h14v-2H4V6H2z',
    unsplash: 'M7.5 6.75V0h9v6.75h-9zm9 3.75H24V24H0V10.5h7.5v6.75h9V10.5z',
    more: 'M6 10c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm12 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm-6 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z'
  };
  var BLOCK_ICONS = {
    links: 'M3 13h2v-2H3v2zm0 4h2v-2H3v2zm0-8h2V7H3v2zm4 4h14v-2H7v2zm0 4h14v-2H7v2zM7 7v2h14V7H7z',
    posts: 'M4 5h7v6H4V5zm9 0h7v2h-7V5zm0 4h7v2h-7V9zM4 13h16v2H4v-2zm0 4h16v2H4v-2z',
    tags: 'M21.41 11.58l-9-9A2 2 0 0 0 11 2H4c-1.1 0-2 .9-2 2v7c0 .55.22 1.05.59 1.42l9 9c.36.36.86.58 1.41.58s1.05-.22 1.41-.59l7-7c.37-.36.59-.86.59-1.41s-.23-1.06-.59-1.42zM5.5 7C4.67 7 4 6.33 4 5.5S4.67 4 5.5 4 7 4.67 7 5.5 6.33 7 5.5 7z',
    image: 'M21 19V5c0-1.1-.9-2-2-2H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2zM8.5 13.5l2.5 3.01L14.5 12l4.5 6H5l3.5-4.5z',
    cta: 'M12 2 1 21h22L12 2zm1 16h-2v-2h2v2zm0-4h-2v-4h2v4z',
    text: 'M5 4v3h5.5v12h3V7H19V4z',
    search: 'M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z',
    subscribe: 'M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2zm0 4-8 5-8-5V6l8 5 8-5v2z',
    html: 'M9.4 16.6 4.8 12l4.6-4.6L8 6l-6 6 6 6 1.4-1.4zm5.2 0 4.6-4.6-4.6-4.6L16 6l6 6-6 6-1.4-1.4z'
  };
  function basePath() { var m = location.pathname.match(/^(.*?)\/(ghost|vuuut)\//); return m ? m[1] : ''; }
  function uid(p) { return p + Date.now().toString(36).slice(-4) + Math.floor(Math.random() * 36 * 36).toString(36); }
  function hasSub(it) { return (it.kind === 'dropdown' && (it.children || []).length) || (it.kind === 'mega' && it.panel && (it.panel.blocks || []).length); }
  function S() { return doc.settings; }

  /* ------------------------------------------------------------ preview */
  var timer = null, seq = 0;
  function say(t) { if (stateEl) { stateEl.textContent = t; } }
  function changed(redraw) {
    dirty = true;
    input.value = JSON.stringify(doc);
    say('Unsaved changes');
    refreshWhen();
    if (redraw) { draw(); }
    drawOpenBar();
    clearTimeout(timer);
    timer = setTimeout(preview, 300);
  }
  function preview() {
    var mine = ++seq;
    var body = new URLSearchParams();
    body.set('data', JSON.stringify(doc));
    var name = form.querySelector('[name=name]');
    body.set('name', name ? name.value : '');
    body.set('open', previewOpen || '');
    body.set('dark', dark ? '1' : '');
    frame.classList.add('is-loading');
    fetch(meta.previewUrl || (form.getAttribute('action') + 'preview/'), {method: 'POST', body: body, credentials: 'same-origin', headers: {'Content-Type': 'application/x-www-form-urlencoded'}})
      .then(function (r) { if (!r.ok) { throw new Error(String(r.status)); } return r.text(); })
      .then(function (html) { if (mine === seq) { frame.srcdoc = html; say(dirty ? 'Unsaved changes' : ''); } })
      .catch(function () { say('The preview could not be updated.'); })
      .then(function () { if (mine === seq) { frame.classList.remove('is-loading'); } });
  }
  /* The frame is drawn at the device's real width — a desktop menu needs
   * desktop room, or it folds into its mobile form — and scaled to fit the
   * stage. Its height follows whatever is open in it. */
  var device = 1280;
  var wrap = frame.parentElement;
  function fit() {
    var tall = 560;
    try {
      var d = frame.contentDocument;
      if (d) {
        d.querySelectorAll('.vmm-panel, .vmm-drop, header').forEach(function (p) {
          var r = p.getBoundingClientRect();
          if (r.height && r.bottom > tall - 120) { tall = r.bottom + 120; }
        });
      }
    } catch (e) { /* not ours */ }
    tall = Math.round(Math.min(1100, Math.max(device < 600 ? 720 : 520, tall)));
    var scale = Math.min(1, (wrap.clientWidth - 2) / device);
    frame.style.width = device + 'px';
    frame.style.height = tall + 'px';
    frame.style.transform = scale < 1 ? 'scale(' + scale + ')' : '';
    frame.style.transformOrigin = '0 0';
    frame.style.marginLeft = scale < 1 ? '0' : 'auto';
    frame.style.marginRight = scale < 1 ? '0' : 'auto';
    wrap.style.height = Math.round(tall * scale) + 'px';
  }
  frame.addEventListener('load', function () { fit(); setTimeout(fit, 150); setTimeout(fit, 700); });
  window.addEventListener('resize', fit);
  fit();
  document.querySelectorAll('.sle-devices [data-w]').forEach(function (b) {
    b.addEventListener('click', function () {
      document.querySelectorAll('.sle-devices [data-w]').forEach(function (x) { x.classList.toggle('is-on', x === b); });
      device = parseInt(b.getAttribute('data-w'), 10) || 1280;
      fit();
    });
  });
  var darkBtn = document.getElementById('mme-dark');
  if (darkBtn) { darkBtn.addEventListener('click', function () { dark = !dark; darkBtn.classList.toggle('is-on', dark); preview(); }); }
  var siteBtn = document.getElementById('mme-site');
  if (siteBtn) { siteBtn.addEventListener('click', function (e) { if (dirty && !confirm('The site preview shows the menu as last saved. Open it anyway? (Save first to see your changes.)')) { e.preventDefault(); } }); }
  document.querySelectorAll('[data-copy]').forEach(function (el) {
    el.setAttribute('title', 'Copy');
    el.addEventListener('click', function () {
      if (navigator.clipboard) { navigator.clipboard.writeText(el.textContent).then(function () { el.classList.add('is-copied'); setTimeout(function () { el.classList.remove('is-copied'); }, 1200); }); }
    });
  });

  /* Which item the preview shows open. */
  function drawOpenBar() {
    if (!openBar) { return; }
    openBar.textContent = '';
    var subs = doc.items.filter(hasSub);
    if (!subs.length) { return; }
    openBar.appendChild(h('span', {class: 'mme-openbar-l', text: 'Show open:'}));
    var none = h('button', {type: 'button', class: 'chip' + (!previewOpen ? ' is-on' : ''), text: 'None'});
    none.addEventListener('click', function () { previewOpen = null; drawOpenBar(); preview(); });
    openBar.appendChild(none);
    subs.forEach(function (it) {
      var b = h('button', {type: 'button', class: 'chip' + (previewOpen === it.id ? ' is-on' : ''), text: it.label || 'Item'});
      b.addEventListener('click', function () { previewOpen = it.id; drawOpenBar(); preview(); });
      openBar.appendChild(b);
    });
  }

  /* ------------------------------------------------------------- fields */
  function row(label, control, hint, when) {
    var r = h('div', {class: 'sle-row'}, [label ? h('label', {class: 'sle-label', text: label}) : null, control, hint ? h('p', {class: 'sle-hint', text: hint}) : null]);
    if (when) { rows.push({el: r, when: when}); }
    return r;
  }
  function refreshWhen() { rows.forEach(function (x) { x.el.hidden = !x.when(); }); }
  function selectEl(value, options, onchange) {
    var s = h('select', {class: 'sle-select', onchange: function () { onchange(s.value); }});
    (options || []).forEach(function (o) { s.appendChild(h('option', {value: o[0], text: o[1], selected: value === o[0]})); });
    return s;
  }
  function textEl(value, placeholder, onchange, multiline, extra) {
    var el = multiline ? h('textarea', {rows: multiline === true ? '3' : String(multiline), class: 'sle-input' + (extra ? ' ' + extra : ''), placeholder: placeholder || '', spellcheck: extra ? 'false' : null}) : h('input', {type: 'text', class: 'sle-input' + (extra ? ' ' + extra : ''), placeholder: placeholder || ''});
    el.value = value == null ? '' : value;
    el.addEventListener('input', function () { onchange(el.value); });
    return el;
  }
  function toggleEl(label, value, onchange) {
    var box = h('input', {type: 'checkbox', checked: !!value, onchange: function () { onchange(box.checked); }});
    return h('label', {class: 'sle-toggle'}, [h('span', {text: label}), h('span', {class: 'sle-switch'}, [box, h('i')])]);
  }
  function rangeEl(label, value, min, max, step, unit, onchange) {
    var out = h('output', {class: 'sle-out'});
    var v = Number(value); if (isNaN(v)) { v = min; }
    out.textContent = v + (unit || '');
    var r = h('input', {type: 'range', min: min, max: max, step: step || 1, value: v, oninput: function () { out.textContent = r.value + (unit || ''); onchange(Number(r.value)); }});
    return h('div', {class: 'sle-row'}, [h('div', {class: 'sle-label-row'}, [h('label', {class: 'sle-label', text: label}), out]), r]);
  }
  function colourEl(value, onchange) {
    var safe = /^#[0-9a-f]{6}$/i.test(value || '') ? value : '#000000';
    var text = h('input', {type: 'text', class: 'sle-hex', value: value || '', maxlength: '7'});
    var pick = h('input', {type: 'color', value: safe});
    pick.addEventListener('input', function () { text.value = pick.value; onchange(pick.value); });
    text.addEventListener('change', function () {
      var t = text.value.trim();
      if (/^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(t)) { onchange(t.toLowerCase()); if (t.length === 7) { pick.value = t; } } else { text.value = value || ''; }
    });
    return h('div', {class: 'sle-colour'}, [pick, text]);
  }
  function seg(value, options, onchange, iconsFor) {
    var wrap = h('div', {class: 'mme-seg', role: 'radiogroup'});
    options.forEach(function (o) {
      var b = h('button', {type: 'button', class: 'mme-seg-b' + (value === o[0] ? ' is-on' : ''), 'aria-pressed': value === o[0] ? 'true' : 'false'}, [iconsFor && iconsFor[o[0]] ? icon(iconsFor[o[0]]) : null, h('span', {text: o[1]})]);
      b.addEventListener('click', function () { onchange(o[0]); });
      wrap.appendChild(b);
    });
    return wrap;
  }
  function section(title) { return h('div', {class: 'sle-sec', text: title}); }
  function iconBtn(path, title, onclick, cls) {
    var b = h('button', {type: 'button', class: 'mme-ib' + (cls ? ' ' + cls : ''), title: title, 'aria-label': title}, [icon(path)]);
    b.addEventListener('click', function (e) { e.stopPropagation(); onclick(); });
    return b;
  }
  function two(a, b) { return h('div', {class: 'sle-two'}, [a, b]); }
  function labelled(label, control) { return h('label', {class: 'mme-mini'}, [h('span', {text: label}), control]); }

  /* An icon: a built-in glyph or an emoji. */
  function iconPath(name) {
    var hit = (meta.icons || []).filter(function (x) { return x[0] === name; })[0];
    return hit ? hit[1] : null;
  }
  function iconPicker(value, onchange) {
    var face = h('button', {type: 'button', class: 'mme-icon-face', title: 'Choose an icon'});
    function paint() {
      face.textContent = '';
      var p = iconPath(value);
      if (p) { face.appendChild(icon(p)); } else if (value) { face.appendChild(h('span', {text: value})); } else { face.appendChild(h('span', {class: 'mme-icon-none', text: 'None'})); }
    }
    paint();
    var pop = null;
    function close() { if (pop) { pop.remove(); pop = null; document.removeEventListener('click', outside, true); } }
    function outside(e) { if (pop && !pop.contains(e.target) && e.target !== face && !face.contains(e.target)) { close(); } }
    face.addEventListener('click', function (e) {
      e.preventDefault();
      if (pop) { close(); return; }
      pop = h('div', {class: 'mme-icon-pop'});
      var grid = h('div', {class: 'mme-icon-grid'});
      var none = h('button', {type: 'button', class: 'mme-icon-cell' + (!value ? ' is-on' : ''), title: 'No icon'}, [h('span', {text: '∅'})]);
      none.addEventListener('click', function () { value = ''; onchange(''); paint(); close(); });
      grid.appendChild(none);
      (meta.icons || []).forEach(function (ic) {
        var b = h('button', {type: 'button', class: 'mme-icon-cell' + (value === ic[0] ? ' is-on' : ''), title: ic[0]}, [icon(ic[1])]);
        b.addEventListener('click', function () { value = ic[0]; onchange(ic[0]); paint(); close(); });
        grid.appendChild(b);
      });
      var emoji = h('input', {type: 'text', class: 'sle-input', placeholder: 'Or an emoji 🚀', maxlength: '4'});
      emoji.addEventListener('change', function () { value = emoji.value.trim(); onchange(value); paint(); close(); });
      pop.appendChild(grid);
      pop.appendChild(emoji);
      face.parentElement.appendChild(pop);
      setTimeout(function () { document.addEventListener('click', outside, true); }, 0);
    });
    return h('div', {class: 'mme-icon'}, [face]);
  }

  function mediaButtons(onurl) {
    var file = h('input', {type: 'file', accept: 'image/*', hidden: true});
    var up = h('button', {type: 'button', class: 'btn small tonal'}, [icon(I.upload), ' Upload']);
    up.addEventListener('click', function () { file.click(); });
    file.addEventListener('change', function () {
      var f = file.files && file.files[0];
      if (!f) { return; }
      up.disabled = true;
      say('Uploading…');
      var data = new FormData();
      data.append('file', f, f.name);
      fetch(basePath() + '/ghost/api/admin/images/upload/', {method: 'POST', body: data, credentials: 'same-origin'})
        .then(function (r) { return r.json().catch(function () { return {}; }).then(function (b) { if (!r.ok) { throw new Error((b && b.errors && b.errors[0] && b.errors[0].message) || 'That file could not be uploaded.'); } return b; }); })
        .then(function (b) {
          var u = b && (b.url || (b.images && b.images[0] && b.images[0].url));
          if (!u) { throw new Error('That file could not be uploaded.'); }
          onurl(u);
          say('Uploaded');
        })
        .catch(function (err) { say(err.message); })
        .then(function () { up.disabled = false; file.value = ''; });
    });
    var out = [up, file];
    if (window.VuuutMedia) {
      var lib = h('button', {type: 'button', class: 'btn small text'}, [icon(I.library), ' Library']);
      lib.addEventListener('click', function () { window.VuuutMedia.open({type: 'image', unsplash: meta.unsplash, onSelect: onurl}); });
      out.push(lib);
    }
    if (meta.unsplash && window.GhostUnsplash) {
      var uns = h('button', {type: 'button', class: 'btn small text'}, [icon(I.unsplash), ' Unsplash']);
      uns.addEventListener('click', function () { window.GhostUnsplash.open({headers: meta.unsplash, onSelect: onurl}); });
      out.push(uns);
    }
    return h('div', {class: 'sle-media-btns'}, out);
  }
  function imageField(label, obj, key, hint) {
    var inp = textEl(obj[key], 'https://… or upload', function (v) { obj[key] = v; changed(false); });
    return row(label, h('div', {class: 'sle-media'}, [inp, mediaButtons(function (u) { inp.value = u; obj[key] = u; changed(false); })]), hint);
  }

  /* ---- a list of links, optionally with one level of fly-outs ---- */
  function linksEditor(list, opts) {
    var wrap = h('div', {class: 'mme-links'});
    var openIdx = -1;
    function render() {
      wrap.textContent = '';
      list.forEach(function (l, i) {
        if (!Array.isArray(l.children)) { l.children = []; }
        var more = openIdx === i;
        var labelIn = textEl(l.label, 'Label', function (v) { l.label = v; changed(false); });
        var urlIn = textEl(l.url, '/path/ or https://…', function (v) { l.url = v; changed(false); });
        var r = h('div', {class: 'mme-link' + (more ? ' is-open' : '')}, [
          h('div', {class: 'mme-link-main'}, [
            labelIn, urlIn,
            h('div', {class: 'mme-link-acts'}, [
              iconBtn(I.more, 'More: description, picture, icon, badge, class', function () { openIdx = more ? -1 : i; render(); }, more ? 'is-on' : ''),
              iconBtn(I.up, 'Move up', function () { if (i > 0) { list.splice(i - 1, 0, list.splice(i, 1)[0]); changed(false); render(); } }),
              iconBtn(I.down, 'Move down', function () { if (i < list.length - 1) { list.splice(i + 1, 0, list.splice(i, 1)[0]); changed(false); render(); } }),
              iconBtn(I.del, 'Remove', function () { list.splice(i, 1); openIdx = -1; changed(false); render(); }, 'danger')
            ])
          ])
        ]);
        if (more) {
          r.appendChild(h('div', {class: 'mme-link-more'}, [
            opts.desc ? labelled('Description', textEl(l.desc, 'A short line under the label', function (v) { l.desc = v; changed(false); })) : null,
            opts.picture ? imageField('Picture', l, 'image', 'Shown by the Photo tiles style, and on this panel’s image block while the link is pointed at.') : null,
            h('div', {class: 'mme-link-row'}, [
              labelled('Icon', iconPicker(l.icon, function (v) { l.icon = v; changed(false); })),
              labelled('Badge', textEl(l.badge, 'New', function (v) { l.badge = v; changed(false); })),
              labelled('CSS class', textEl(l.class, 'optional', function (v) { l.class = v; changed(false); }, false, 'mme-mono'))
            ]),
            toggleEl('Open in a new tab', l.new_tab, function (v) { l.new_tab = v; changed(false); })
          ]));
        }
        if (opts.children) {
          if (l.children.length) {
            var kids = h('div', {class: 'mme-kids'}, [h('span', {class: 'mme-kids-l'}, [icon(I.sub), ' Fly-out under “' + (l.label || 'this') + '”'])]);
            kids.appendChild(linksEditor(l.children, {desc: true}));
            r.appendChild(kids);
          } else {
            var addKid = h('button', {type: 'button', class: 'btn small text mme-addkid'}, [icon(I.sub), ' Add a fly-out sub-link']);
            addKid.addEventListener('click', function () { l.children.push({label: 'Sub-link', url: '/'}); changed(false); render(); });
            r.appendChild(addKid);
          }
        }
        wrap.appendChild(r);
      });
      var add = h('button', {type: 'button', class: 'btn small tonal mme-add'}, [icon(I.add), ' Add link']);
      add.addEventListener('click', function () { list.push({label: 'New link', url: '/', desc: '', icon: '', image: '', children: []}); openIdx = -1; changed(false); render(); });
      wrap.appendChild(add);
    }
    render();
    return wrap;
  }

  /* ----------------------------------------------------------- the tabs */
  var TABS = [['items', 'Items'], ['design', 'Design'], ['behaviour', 'Behaviour']];
  var tab = 'items';
  var tabBar = h('div', {class: 'sle-tabs', role: 'tablist'});
  var body = h('div', {class: 'sle-body'});
  TABS.forEach(function (t) {
    var b = h('button', {type: 'button', role: 'tab', class: 'sle-tab' + (t[0] === tab ? ' is-on' : ''), text: t[1]});
    b.addEventListener('click', function () {
      tab = t[0];
      Array.prototype.forEach.call(tabBar.children, function (x) { x.classList.toggle('is-on', x === b); });
      draw();
    });
    tabBar.appendChild(b);
  });
  panel.textContent = '';
  panel.appendChild(tabBar);
  panel.appendChild(body);

  function draw() {
    rows = [];
    body.textContent = '';
    ({items: drawItems, design: drawDesign, behaviour: drawBehaviour})[tab]().forEach(function (p) { if (p) { body.appendChild(p); } });
    refreshWhen();
  }

  /* ---- items ---- */
  var KIND_ICONS = {link: I.link, dropdown: I.dropdown, mega: I.mega};
  function newItem() {
    return {id: uid('i'), label: 'New item', url: '/', class: '', icon: '', badge: '', badge_tone: 'accent', kind: 'link', style: 'link', new_tab: false, hide_label: false, children: [], panel: {columns: 4, width: '', image: '', tinted: false, footer_text: '', footer_label: '', footer_url: '', blocks: []}};
  }
  function newBlock(kind) {
    var b = {id: uid('b'), kind: kind, span: 1, title: '', class: '', links: [], list_style: 'list', text: '', image: '', alt: '', url: '', caption: '', heading: '', button: '', tone: 'accent', tag: '', limit: 3, layout: 'cards', show_image: true, show_excerpt: false, show_date: true, placeholder: '', html: ''};
    if (kind === 'links') { b.title = 'Links'; b.links = [{label: 'First link', url: '/'}, {label: 'Second link', url: '/'}]; }
    if (kind === 'posts') { b.title = 'Latest'; b.span = 2; }
    if (kind === 'tags') { b.title = 'Topics'; b.limit = 6; }
    if (kind === 'cta') { b.title = 'New'; b.heading = 'Something worth a click'; b.text = 'One line on why.'; b.button = 'Learn more'; b.url = '/'; }
    if (kind === 'text') { b.title = 'About'; b.text = 'A few words.'; }
    if (kind === 'search') { b.title = 'Search'; }
    if (kind === 'subscribe') { b.title = 'Newsletter'; b.text = 'Get new posts by email.'; }
    if (kind === 'image') { b.title = 'Featured'; }
    return b;
  }
  function drawItems() {
    var out = [];
    out.push(h('p', {class: 'sle-hint mme-lead', text: 'Each item sits on the bar. Make it a plain link, a dropdown with fly-outs, or a mega panel of blocks. Click an item to edit it.'}));
    var list = h('div', {class: 'mme-items'});
    doc.items.forEach(function (it, i) {
      if (!it.panel) { it.panel = newItem().panel; }
      if (!Array.isArray(it.children)) { it.children = []; }
      if (!Array.isArray(it.panel.blocks)) { it.panel.blocks = []; }
      var open = openItem === i;
      var head = h('div', {class: 'mme-item-head', role: 'button', tabindex: '0'}, [
        h('span', {class: 'mme-kind-ic mme-k-' + (it.kind || 'link')}, [icon(KIND_ICONS[it.kind] || I.link)]),
        h('span', {class: 'mme-item-name'}, [h('b', {text: it.label || '(no label)'}), h('small', {text: ((meta.itemKinds || []).filter(function (k) { return k[0] === it.kind; })[0] || ['', 'Link'])[1] + (it.kind === 'mega' ? ' · ' + it.panel.blocks.length + ' blocks' : it.kind === 'dropdown' ? ' · ' + it.children.length + ' links' : (it.style === 'button' ? ' · button' : ''))})]),
        iconBtn(I.up, 'Move left', function () { if (i > 0) { doc.items.splice(i - 1, 0, doc.items.splice(i, 1)[0]); if (openItem === i) { openItem = i - 1; } changed(true); } }),
        iconBtn(I.down, 'Move right', function () { if (i < doc.items.length - 1) { doc.items.splice(i + 1, 0, doc.items.splice(i, 1)[0]); if (openItem === i) { openItem = i + 1; } changed(true); } }),
        iconBtn(I.copy, 'Duplicate', function () { var c = JSON.parse(JSON.stringify(it)); c.id = uid('i'); c.label += ' copy'; doc.items.splice(i + 1, 0, c); changed(true); }),
        iconBtn(I.del, 'Remove', function () { if (confirm('Remove “' + (it.label || 'this item') + '”?')) { doc.items.splice(i, 1); openItem = -1; changed(true); } }, 'danger')
      ]);
      var toggleOpen = function () { openItem = open ? -1 : i; openBlock = 0; if (!open && hasSub(it)) { previewOpen = it.id; preview(); } draw(); drawOpenBar(); };
      head.addEventListener('click', toggleOpen);
      head.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleOpen(); } });
      var card = h('div', {class: 'mme-item' + (open ? ' is-open' : '')}, [head]);
      if (open) { card.appendChild(itemEditor(it)); }
      list.appendChild(card);
    });
    out.push(list);
    var add = h('button', {type: 'button', class: 'btn tonal mme-add-item'}, [icon(I.add), ' Add item']);
    add.addEventListener('click', function () { doc.items.push(newItem()); openItem = doc.items.length - 1; changed(true); });
    out.push(add);
    return out;
  }
  function itemEditor(it) {
    function sv(key, redraw) { return function (v) { it[key] = v; changed(redraw); }; }
    var box = h('div', {class: 'mme-item-body'});
    box.appendChild(row('Type', seg(it.kind || 'link', meta.itemKinds || [], function (v) {
      it.kind = v;
      if (v === 'dropdown' && !it.children.length) { it.children = [{label: 'First link', url: '/'}, {label: 'Second link', url: '/'}]; }
      if (v === 'mega' && !it.panel.blocks.length) { it.panel.blocks = [newBlock('links'), newBlock('links'), newBlock('cta')]; }
      if (v !== 'link') { previewOpen = it.id; }
      changed(true);
    }, KIND_ICONS)));
    box.appendChild(two(labelled('Label', textEl(it.label, 'Products', sv('label'))), labelled('Link', textEl(it.url, it.kind === 'link' ? '/about/' : 'Optional', sv('url')))));
    box.appendChild(h('div', {class: 'mme-link-row'}, [
      labelled('Icon', iconPicker(it.icon, sv('icon', true))),
      labelled('Badge', textEl(it.badge, 'New', sv('badge'))),
      labelled('Badge colour', selectEl(it.badge_tone || 'accent', meta.badgeTones, sv('badge_tone')))
    ]));
    box.appendChild(two(labelled('Show as', selectEl(it.style || 'link', meta.itemStyles, sv('style'))), labelled('CSS class', textEl(it.class, 'optional, e.g. nav-shop', sv('class'), false, 'mme-mono'))));
    box.appendChild(h('div', {class: 'mme-toggles'}, [
      toggleEl('Open in a new tab', it.new_tab, sv('new_tab')),
      it.icon ? toggleEl('Icon only on the bar', it.hide_label, sv('hide_label')) : null
    ]));
    if (it.kind === 'dropdown') {
      box.appendChild(section('Dropdown links'));
      box.appendChild(h('p', {class: 'sle-hint', text: 'Open “More” on a link for a description and icon. A link can have its own fly-out of sub-links.'}));
      box.appendChild(linksEditor(it.children, {desc: true, children: true}));
    }
    if (it.kind === 'mega') { panelEditor(it, box); }
    return box;
  }

  /* ---- a mega panel: the grid, then the selected block ---- */
  function panelEditor(it, box) {
    var p = it.panel;
    box.appendChild(section('Panel'));
    box.appendChild(rangeEl('Columns', p.columns || 4, 1, 6, 1, '', function (v) { p.columns = v; p.blocks.forEach(function (b) { if (b.span > v) { b.span = v; } }); changed(false); drawGrid(); }));
    box.appendChild(two(labelled('Width', selectEl(p.width || '', meta.panelWidths, function (v) { p.width = v; changed(false); })), h('div', {class: 'mme-tog-cell'}, [toggleEl('Tinted background', p.tinted, function (v) { p.tinted = v; changed(false); })])));

    var gridWrap = h('div', {class: 'mme-pgrid-wrap'});
    box.appendChild(section('Blocks'));
    box.appendChild(h('p', {class: 'sle-hint', text: 'Blocks fill the panel left to right, wrapping to new rows. Click one to edit it; widen it to span more columns.'}));
    box.appendChild(gridWrap);
    var blockBox = h('div', {class: 'mme-block-ed'});
    function drawGrid() {
      gridWrap.textContent = '';
      var g = h('div', {class: 'mme-pgrid', style: '--c:' + (p.columns || 4)});
      p.blocks.forEach(function (b, j) {
        var kindName = ((meta.blockKinds || []).filter(function (k) { return k[0] === b.kind; })[0] || ['', b.kind])[1];
        var tile = h('button', {type: 'button', class: 'mme-ptile' + (openBlock === j ? ' is-on' : ''), style: 'grid-column:span ' + Math.min(b.span || 1, p.columns || 4)}, [
          icon(BLOCK_ICONS[b.kind] || BLOCK_ICONS.links),
          h('b', {text: b.title || b.heading || kindName}),
          h('small', {text: kindName + ' · ' + (b.span || 1) + '/' + (p.columns || 4)})
        ]);
        tile.addEventListener('click', function () { openBlock = j; drawGrid(); drawBlock(); });
        g.appendChild(tile);
      });
      gridWrap.appendChild(g);
      var addRow = h('div', {class: 'mme-addblocks'});
      (meta.blockKinds || []).forEach(function (k) {
        var b = h('button', {type: 'button', class: 'mme-addblock', title: k[2]}, [icon(BLOCK_ICONS[k[0]] || BLOCK_ICONS.links), h('span', {text: k[1]})]);
        b.addEventListener('click', function () { p.blocks.push(newBlock(k[0])); openBlock = p.blocks.length - 1; changed(false); drawGrid(); drawBlock(); });
        addRow.appendChild(b);
      });
      gridWrap.appendChild(h('details', {class: 'mme-adddet'}, [h('summary', {}, [icon(I.add), ' Add a block']), addRow]));
    }
    function drawBlock() {
      rows = rows.filter(function (r) { return document.contains(r.el); });
      blockBox.textContent = '';
      var b = p.blocks[openBlock];
      if (!b) { return; }
      blockEditor(it, b, openBlock, blockBox, function () { drawGrid(); drawBlock(); });
      refreshWhen();
    }
    drawGrid();
    box.appendChild(blockBox);
    drawBlock();

    box.appendChild(section('Panel footer & background'));
    box.appendChild(labelled('Footer text', textEl(p.footer_text, 'e.g. Free delivery over $80', function (v) { p.footer_text = v; changed(false); })));
    box.appendChild(two(labelled('Footer link label', textEl(p.footer_label, 'See everything', function (v) { p.footer_label = v; changed(false); })), labelled('Footer link', textEl(p.footer_url, '/shop/', function (v) { p.footer_url = v; changed(false); }))));
    box.appendChild(imageField('Background picture', p, 'image', 'Faded in behind the right side of the panel.'));
  }

  function blockEditor(it, b, j, box, redraw) {
    var p = it.panel;
    function sv(key, again) { return function (v) { b[key] = v; changed(false); if (again) { redraw(); } }; }
    var head = h('div', {class: 'mme-block-head'}, [
      h('b', {text: 'Block ' + (j + 1)}),
      iconBtn(I.up, 'Earlier', function () { if (j > 0) { p.blocks.splice(j - 1, 0, p.blocks.splice(j, 1)[0]); openBlock = j - 1; changed(false); redraw(); } }),
      iconBtn(I.down, 'Later', function () { if (j < p.blocks.length - 1) { p.blocks.splice(j + 1, 0, p.blocks.splice(j, 1)[0]); openBlock = j + 1; changed(false); redraw(); } }),
      iconBtn(I.copy, 'Duplicate', function () { var c = JSON.parse(JSON.stringify(b)); c.id = uid('b'); p.blocks.splice(j + 1, 0, c); openBlock = j + 1; changed(false); redraw(); }),
      iconBtn(I.del, 'Remove block', function () { p.blocks.splice(j, 1); openBlock = Math.max(0, j - 1); changed(false); redraw(); }, 'danger')
    ]);
    box.appendChild(head);
    box.appendChild(two(labelled('Kind', selectEl(b.kind, (meta.blockKinds || []).map(function (k) { return [k[0], k[1]]; }), function (v) {
      var fresh = newBlock(v);
      b.kind = v;
      if (v === 'links' && !(b.links || []).length) { b.links = fresh.links; }
      if (v === 'cta' && !b.heading) { b.heading = fresh.heading; b.button = fresh.button; b.url = fresh.url; }
      changed(false); redraw();
    })), labelled('Width', selectEl(String(b.span || 1), Array.apply(null, Array(p.columns || 4)).map(function (_, k) { return [String(k + 1), (k + 1) + (k ? ' columns' : ' column')]; }), function (v) { b.span = Number(v); changed(false); redraw(); }))));
    var k = b.kind;
    if (k !== 'cta' && k !== 'image') { box.appendChild(labelled('Heading', textEl(b.title, 'Shown small, above the block', sv('title', true)))); }
    if (k === 'links') {
      box.appendChild(labelled('Style', selectEl(b.list_style || 'list', meta.linkStyles, sv('list_style'))));
      if (!Array.isArray(b.links)) { b.links = []; }
      box.appendChild(linksEditor(b.links, {desc: true, picture: true}));
    } else if (k === 'posts') {
      box.appendChild(two(labelled('From tag', selectEl(b.tag || '', [['', 'All posts']].concat(meta.tags || []), sv('tag'))), labelled('Layout', selectEl(b.layout || 'cards', meta.postLayouts, sv('layout')))));
      box.appendChild(rangeEl('How many', b.limit || 3, 1, 12, 1, '', function (v) { b.limit = v; changed(false); }));
      box.appendChild(h('div', {class: 'mme-toggles'}, [
        toggleEl('Feature images', b.show_image, sv('show_image')),
        toggleEl('Dates', b.show_date, sv('show_date')),
        toggleEl('Excerpts', b.show_excerpt, sv('show_excerpt'))
      ]));
    } else if (k === 'tags') {
      box.appendChild(rangeEl('How many', b.limit || 6, 1, 12, 1, ' × 2', function (v) { b.limit = v; changed(false); }));
      box.appendChild(h('p', {class: 'sle-hint', text: 'Your public tags with the most posts.'}));
    } else if (k === 'image') {
      box.appendChild(imageField('Picture', b, 'image'));
      box.appendChild(two(labelled('Title on the picture', textEl(b.title, 'The autumn edit', sv('title', true))), labelled('Caption', textEl(b.caption, 'A line under it', sv('caption')))));
      box.appendChild(two(labelled('Link', textEl(b.url, '/collection/', sv('url'))), labelled('Describe it', textEl(b.alt, 'For screen readers', sv('alt')))));
    } else if (k === 'cta') {
      box.appendChild(labelled('Colour', seg(b.tone || 'accent', meta.ctaTones || [], function (v) { b.tone = v; changed(false); redraw(); })));
      box.appendChild(two(labelled('Eyebrow', textEl(b.title, 'New', sv('title', true))), labelled('Headline', textEl(b.heading, 'Version 4 is here', sv('heading', true)))));
      box.appendChild(labelled('Text', textEl(b.text, 'One or two lines', sv('text'), 2)));
      box.appendChild(two(labelled('Button', textEl(b.button, 'Learn more', sv('button'))), labelled('Button link', textEl(b.url, '/', sv('url')))));
      if (b.tone === 'photo') { box.appendChild(imageField('Photo behind it', b, 'image')); }
    } else if (k === 'text') {
      box.appendChild(labelled('Text', textEl(b.text, 'A blank line starts a new paragraph.', sv('text'), 5)));
    } else if (k === 'search') {
      box.appendChild(labelled('Placeholder', textEl(b.placeholder, 'Search the site…', sv('placeholder'))));
      box.appendChild(labelled('Note under it', textEl(b.text, 'Optional', sv('text'))));
      box.appendChild(h('p', {class: 'sle-hint', text: 'Opens the site search (the same one as the theme’s search button).'}));
    } else if (k === 'subscribe') {
      box.appendChild(labelled('Text', textEl(b.text, 'Get new posts by email.', sv('text'), 2)));
      box.appendChild(two(labelled('Button', textEl(b.button, 'Subscribe', sv('button'))), labelled('Placeholder', textEl(b.placeholder, 'you@example.com', sv('placeholder')))));
      box.appendChild(h('p', {class: 'sle-hint', text: 'Signs readers up as free members, with the usual confirmation email.'}));
    } else if (k === 'html') {
      box.appendChild(labelled('HTML', textEl(b.html, '<p>Anything you like</p>', sv('html'), 8, 'mme-mono')));
      box.appendChild(h('p', {class: 'sle-hint', text: 'Placed exactly as written, like Code injection. Scripts run on every page.'}));
    }
    box.appendChild(labelled('CSS class', textEl(b.class, 'optional', sv('class'), false, 'mme-mono')));
  }

  /* ---- design ---- */
  function setS(key, redraw) { return function (v) { S()[key] = v; changed(redraw); }; }
  function drawDesign() {
    var s = S();
    var custom = function () { return S().colors === 'custom'; };
    return [
      section('Look'),
      row(null, seg(s.look || 'classic', meta.looks || [], setS('look', true)), 'Classic is neutral and fits any theme. Showroom is made for stores and studios: display-face headings, roomy lists, and an image block that shows the picture of the link under the pointer.'),
      section('Colours'),
      row(null, seg(s.colors || 'theme', meta.colorModes || [], setS('colors', true)), 'From the theme: the panels take the background behind the menu, its text colour and your accent colour — in light and dark themes alike.'),
      row('Panel background', colourEl(s.bg || '#ffffff', setS('bg')), null, custom),
      row('Text', colourEl(s.fg || '#15171a', setS('fg')), null, custom),
      row('Accent', colourEl(s.accent || '#ff1a75', setS('accent')), null, custom),
      section('Shape'),
      rangeEl('Corner radius', s.radius == null ? 14 : s.radius, 0, 32, 1, 'px', setS('radius')),
      row('Shadow', selectEl(s.shadow || 'soft', meta.shadows, setS('shadow'))),
      rangeEl('Container width', s.max_width || 1200, 640, 1800, 20, 'px', setS('max_width')),
      section('The bar'),
      row('Hover effect', selectEl(s.top_hover || 'underline', meta.topHovers, setS('top_hover'))),
      row('Text size', selectEl(s.font_size || 'inherit', meta.fontSizes, setS('font_size'))),
      rangeEl('Space between items', s.gap == null ? 4 : s.gap, 0, 40, 1, 'px', setS('gap')),
      row(null, toggleEl('Arrows beside items that open', s.indicator !== false, setS('indicator')))
    ];
  }

  /* ---- behaviour ---- */
  function drawBehaviour() {
    var s = S();
    return [
      section('Opening'),
      row('Opens on', selectEl(s.trigger || 'hover', meta.triggers, setS('trigger', true))),
      rangeEl('Hover delay', s.delay == null ? 120 : s.delay, 0, 800, 10, 'ms', setS('delay')),
      row('Animation', seg(s.animation || 'slide', meta.animations || [], setS('animation', true))),
      row(null, toggleEl('Dim the page behind an open panel', s.overlay, setS('overlay'))),
      section('Panels'),
      row('Width', selectEl(s.width || 'container', meta.widths, setS('width')), 'A panel can override this for itself.'),
      row('Hang from', selectEl(s.align_to || 'header', meta.alignTo, setS('align_to')), 'Under the header looks native in most themes: the panel meets the header’s bottom edge.'),
      section('Phones and tablets'),
      rangeEl('Switch below', s.breakpoint == null ? 900 : s.breakpoint, 0, 1600, 10, 'px', setS('breakpoint')),
      row('Mobile menu', selectEl(s.mobile || 'accordion', meta.mobile, setS('mobile')), 'Most themes already have a menu button: “inside the theme’s menu” puts the items there as an accordion. Choose the drawer for themes without one.')
    ];
  }

  /* -------------------------------------------------------------- saving */
  form.addEventListener('submit', function () { input.value = JSON.stringify(doc); dirty = false; say('Saving…'); });
  var nameInput = form.querySelector('[name=name]');
  if (nameInput) { nameInput.addEventListener('input', function () { dirty = true; say('Unsaved changes'); }); }
  window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });
  document.addEventListener('keydown', function (e) {
    if ((e.metaKey || e.ctrlKey) && e.key === 's') { e.preventDefault(); if (form.requestSubmit) { form.requestSubmit(); } else { form.submit(); } }
  });

  if (doc.items.length) {
    for (var i = 0; i < doc.items.length; i++) { if (doc.items[i].id === previewOpen) { openItem = i; break; } }
  }
  draw();
  drawOpenBar();
})();
