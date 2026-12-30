/* Tools → Slider & Carousel: the designer.
 *
 * The page carries the slider as one JSON document (the hidden #sle-data
 * input) and the lists every dropdown offers (data-meta on #sle-panel, from
 * vuuut_core::sliders). This script draws the settings from those, edits the
 * document in memory, asks the server for a fresh preview after each change,
 * and writes the document back into #sle-data when the form is saved.
 *
 * It is never the authority. The server parses what is posted and passes it
 * through vuuut_core::sliders::normalise, which keeps only values on offer
 * and only ordinary links and media addresses, before it saves or previews
 * anything. Text from the document or the server is placed with textContent
 * and .value only.
 *
 * Without JavaScript the page shows the document in a textarea instead.
 */
(function () {
  'use strict';

  var form = document.getElementById('sle-form');
  var panel = document.getElementById('sle-panel');
  var input = document.getElementById('sle-data');
  var frame = document.getElementById('sle-preview');
  if (!form || !panel || !input || !frame) { return; }

  var meta = {};
  var doc = {};
  try { meta = JSON.parse(panel.getAttribute('data-meta') || '{}'); } catch (err) { meta = {}; }
  try { doc = JSON.parse(input.value || '{}'); } catch (err) { doc = {}; }
  ['source', 'layout', 'motion', 'nav', 'style'].forEach(function (k) { if (!doc[k] || typeof doc[k] !== 'object') { doc[k] = {}; } });
  if (!Array.isArray(doc.slides)) { doc.slides = []; }

  var stateEl = document.getElementById('sle-state');
  var dirty = false;
  var openSlide = doc.slides.length ? 0 : -1;
  var rows = [];
  var dark = false;

  function basePath() { var m = location.pathname.match(/^(.*?)\/(ghost|vuuut)\//); return m ? m[1] : ''; }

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
  function icon(path) {
    var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('class', 'i');
    var p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', path);
    svg.appendChild(p);
    return svg;
  }
  var I = {
    eye: 'M12 4.5C7 4.5 2.7 7.6 1 12c1.7 4.4 6 7.5 11 7.5s9.3-3.1 11-7.5c-1.7-4.4-6-7.5-11-7.5zM12 17a5 5 0 1 1 0-10 5 5 0 0 1 0 10zm0-8a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
    eyeOff: 'M12 7a5 5 0 0 1 5 5c0 .65-.13 1.26-.36 1.83l2.92 2.92A11.8 11.8 0 0 0 23 12c-1.73-4.39-6-7.5-11-7.5-1.4 0-2.74.25-3.98.7l2.16 2.16C10.74 7.13 11.35 7 12 7zM2 4.27l2.28 2.28.46.46A11.8 11.8 0 0 0 1 12c1.73 4.39 6 7.5 11 7.5 1.55 0 3.03-.3 4.38-.84l.42.42L19.73 22 21 20.73 3.27 3 2 4.27zM7.53 9.8l1.55 1.55A2.8 2.8 0 0 0 9 12a3 3 0 0 0 3 3c.22 0 .44-.03.65-.08l1.55 1.55A5 5 0 0 1 7.53 9.8z',
    copy: 'M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z',
    up: 'M7.4 15.4 12 10.8l4.6 4.6L18 14l-6-6-6 6z',
    down: 'M7.4 8.6 12 13.2l4.6-4.6L18 10l-6 6-6-6z',
    del: 'M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z',
    add: 'M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z',
    drag: 'M9 4a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm6 0a2 2 0 1 1 0 4 2 2 0 0 1 0-4zM9 10a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm6 0a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm-6 6a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm6 0a2 2 0 1 1 0 4 2 2 0 0 1 0-4z',
    upload: 'M5 20h14v-2H5v2zm0-10h4v6h6v-6h4l-7-7-7 7z',
    library: 'M22 16V4c0-1.1-.9-2-2-2H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2zm-11-4l2.03 2.71L16 11l4 5H8l3-4zM2 6v14c0 1.1.9 2 2 2h14v-2H4V6H2z',
    unsplash: 'M7.5 6.75V0h9v6.75h-9zm9 3.75H24V24H0V10.5h7.5v6.75h9V10.5z',
    close: 'M19 6.4 17.6 5 12 10.6 6.4 5 5 6.4 10.6 12 5 17.6 6.4 19 12 13.4 17.6 19 19 17.6 13.4 12z'
  };

  /* ------------------------------------------------------------- values */
  function get(path) {
    var parts = path.split('.');
    var v = doc;
    for (var i = 0; i < parts.length; i++) { if (v == null) { return undefined; } v = v[parts[i]]; }
    return v;
  }
  function set(path, value, redraw) {
    var parts = path.split('.');
    var o = doc;
    for (var i = 0; i < parts.length - 1; i++) { if (!o[parts[i]] || typeof o[parts[i]] !== 'object') { o[parts[i]] = {}; } o = o[parts[i]]; }
    o[parts[parts.length - 1]] = value;
    changed(redraw);
  }
  function kind() { return doc.kind || 'slider'; }
  function oneAtATime() { return kind() === 'slider' || kind() === 'gallery'; }
  function manual() { return (doc.source.kind || 'manual') === 'manual'; }

  /* ------------------------------------------------------------ preview */
  var timer = null;
  var seq = 0;
  function say(text) { if (stateEl) { stateEl.textContent = text; } }
  function changed(redraw) {
    dirty = true;
    input.value = JSON.stringify(doc);
    say('Unsaved changes');
    refreshWhen();
    if (redraw) { draw(); }
    clearTimeout(timer);
    timer = setTimeout(preview, 280);
  }
  function previewUrl() {
    var action = form.getAttribute('action') || '';
    return action.replace(/\/?$/, '/') + 'preview/';
  }
  function preview() {
    var mine = ++seq;
    var body = new URLSearchParams();
    body.set('data', JSON.stringify(doc));
    var name = form.querySelector('[name=name]');
    body.set('name', name ? name.value : '');
    frame.classList.add('is-loading');
    fetch(previewUrl(), {method: 'POST', body: body, credentials: 'same-origin', headers: {'Content-Type': 'application/x-www-form-urlencoded'}})
      .then(function (r) { if (!r.ok) { throw new Error(String(r.status)); } return r.text(); })
      .then(function (html) {
        if (mine !== seq) { return; }
        frame.srcdoc = html;
        say(dirty ? 'Unsaved changes' : '');
      })
      .catch(function () { say('The preview could not be updated.'); })
      .then(function () { if (mine === seq) { frame.classList.remove('is-loading'); } });
  }
  /* The frame takes the slider's height, so a short carousel is not lost in
   * an empty box. Measured on load and width change only, never from a
   * resize observer: a full-screen slider is sized by the frame itself, and
   * observing it would grow the two in a loop. The cap keeps that case at
   * the stylesheet's height. */
  function fit() {
    try {
      var main = frame.contentDocument && frame.contentDocument.querySelector('main');
      if (!main) { return; }
      var cap = Math.min(window.innerHeight * 0.78, 820);
      frame.style.height = Math.round(Math.max(260, Math.min(cap, main.offsetHeight + 96))) + 'px';
    } catch (err) { /* not ours */ }
  }
  frame.addEventListener('load', function () {
    try { frame.contentDocument.body.classList.toggle('dark', dark); } catch (err) { /* not ours */ }
    fit();
    setTimeout(fit, 400);
  });

  Array.prototype.forEach.call(document.querySelectorAll('.sle-devices [data-w]'), function (b) {
    b.addEventListener('click', function () {
      Array.prototype.forEach.call(document.querySelectorAll('.sle-devices [data-w]'), function (x) { x.classList.toggle('is-on', x === b); });
      frame.style.width = b.getAttribute('data-w');
      setTimeout(fit, 420);
    });
  });
  var replay = document.getElementById('sle-replay');
  if (replay) { replay.addEventListener('click', function () { var html = frame.srcdoc; frame.srcdoc = ''; frame.srcdoc = html; }); }
  var darkBtn = document.getElementById('sle-dark');
  if (darkBtn) {
    darkBtn.addEventListener('click', function () {
      dark = !dark;
      darkBtn.classList.toggle('is-on', dark);
      try { frame.contentDocument.body.classList.toggle('dark', dark); } catch (err) { /* not ours */ }
    });
  }
  Array.prototype.forEach.call(document.querySelectorAll('[data-copy]'), function (el) {
    el.setAttribute('title', 'Copy');
    el.addEventListener('click', function () {
      var text = el.textContent;
      if (navigator.clipboard) { navigator.clipboard.writeText(text).then(function () { el.classList.add('is-copied'); setTimeout(function () { el.classList.remove('is-copied'); }, 1200); }); }
    });
  });

  /* ------------------------------------------------------------- fields */
  function row(label, control, hint, when) {
    var r = h('div', {class: 'sle-row'}, [label ? h('label', {class: 'sle-label', text: label}) : null, control, hint ? h('p', {class: 'sle-hint', text: hint}) : null]);
    if (when) { rows.push({el: r, when: when}); }
    return r;
  }
  function refreshWhen() {
    rows.forEach(function (x) { x.el.hidden = !x.when(); });
  }
  function selectEl(value, options, onchange, inherit) {
    var s = h('select', {class: 'sle-select', onchange: function () { onchange(s.value); }});
    if (inherit) { s.appendChild(h('option', {value: '', text: inherit, selected: !value})); }
    (options || []).forEach(function (o) { s.appendChild(h('option', {value: o[0], text: o[1], selected: value === o[0]})); });
    return s;
  }
  function select(path, label, options, hint, when, redraw) {
    return row(label, selectEl(get(path), options, function (v) { set(path, v, redraw); }), hint, when);
  }
  function toggle(path, label, hint, when, redraw) {
    var box = h('input', {type: 'checkbox', checked: !!get(path), onchange: function () { set(path, box.checked, redraw); }});
    var r = h('label', {class: 'sle-toggle'}, [h('span', {text: label}), h('span', {class: 'sle-switch'}, [box, h('i')])]);
    return row(null, r, hint, when);
  }
  function range(path, label, min, max, step, unit, when) {
    var out = h('output', {class: 'sle-out'});
    var v = Number(get(path));
    if (isNaN(v)) { v = min; }
    out.textContent = v + (unit || '');
    var r = h('input', {type: 'range', min: min, max: max, step: step || 1, value: v, oninput: function () { out.textContent = r.value + (unit || ''); set(path, Number(r.value)); }});
    var l = h('div', {class: 'sle-label-row'}, [h('label', {class: 'sle-label', text: label}), out]);
    var wrap = h('div', {class: 'sle-row'}, [l, r]);
    if (when) { rows.push({el: wrap, when: when}); }
    return wrap;
  }
  function colourEl(value, onchange, allowEmpty) {
    var safe = /^#[0-9a-f]{6}$/i.test(value || '') ? value : (/^#[0-9a-f]{3}$/i.test(value || '') ? '#' + value.slice(1).split('').map(function (c) { return c + c; }).join('') : '#000000');
    var text = h('input', {type: 'text', class: 'sle-hex', value: value || '', placeholder: allowEmpty ? 'None' : '#000000', maxlength: '7'});
    var pick = h('input', {type: 'color', value: safe});
    pick.addEventListener('input', function () { text.value = pick.value; onchange(pick.value); });
    text.addEventListener('change', function () {
      var t = text.value.trim();
      if (t === '' && allowEmpty) { onchange(''); return; }
      if (/^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(t)) { onchange(t.toLowerCase()); if (t.length === 7) { pick.value = t; } }
      else { text.value = value || ''; }
    });
    var kids = [pick, text];
    if (allowEmpty) { kids.push(h('button', {type: 'button', class: 'sle-icon-btn', title: 'No colour', onclick: function () { text.value = ''; onchange(''); }}, [icon(I.close)])); }
    return h('div', {class: 'sle-colour'}, kids);
  }
  function colour(path, label, when) {
    return row(label, colourEl(get(path), function (v) { set(path, v); }), null, when);
  }
  /* A colour that can also be the site's accent, from Settings → General. */
  function siteColourEl(value, onchange) {
    var wrap = h('div', {class: 'sle-site-colour'});
    function draw(v) {
      var on = v === 'site';
      wrap.textContent = '';
      wrap.appendChild(selectEl(on ? 'site' : 'own', [['site', 'The site’s accent colour'], ['own', 'A colour of its own']], function (k) { v = k === 'site' ? 'site' : (meta.accent || '#1f4e79'); onchange(v); draw(v); }));
      if (!on) { wrap.appendChild(colourEl(v, onchange)); }
    }
    draw(value);
    return wrap;
  }
  function grid9(value, onchange, inherit) {
    var g = h('div', {class: 'sle-grid9', role: 'radiogroup'});
    (meta.positions || []).forEach(function (p) {
      var b = h('button', {type: 'button', class: 'sle-cell' + (value === p[0] ? ' is-on' : ''), title: p[1], 'aria-label': p[1], 'aria-pressed': value === p[0] ? 'true' : 'false'}, [h('i')]);
      b.addEventListener('click', function () {
        Array.prototype.forEach.call(g.children, function (c) { c.classList.remove('is-on'); c.setAttribute('aria-pressed', 'false'); });
        var next = value === p[0] && inherit ? '' : p[0];
        value = next;
        if (next) { b.classList.add('is-on'); b.setAttribute('aria-pressed', 'true'); }
        onchange(next);
      });
      g.appendChild(b);
    });
    return g;
  }
  function textEl(value, placeholder, onchange, multiline) {
    var el = multiline ? h('textarea', {rows: '3', class: 'sle-input', placeholder: placeholder || ''}) : h('input', {type: 'text', class: 'sle-input', placeholder: placeholder || ''});
    el.value = value || '';
    el.addEventListener('input', function () { onchange(el.value); });
    return el;
  }
  function section(title) { return h('div', {class: 'sle-sec', text: title}); }

  /* ----------------------------------------------------------- the tabs */
  var TABS = [['slides', 'Slides'], ['layout', 'Layout'], ['motion', 'Motion'], ['nav', 'Navigation'], ['style', 'Style']];
  var tab = 'slides';
  var tabBar = h('div', {class: 'sle-tabs', role: 'tablist'});
  var body = h('div', {class: 'sle-body'});
  TABS.forEach(function (t) {
    var b = h('button', {type: 'button', role: 'tab', class: 'sle-tab' + (t[0] === tab ? ' is-on' : ''), text: t[1]});
    b.addEventListener('click', function () {
      tab = t[0];
      Array.prototype.forEach.call(tabBar.children, function (x) { x.classList.toggle('is-on', x === b); x.setAttribute('aria-selected', x === b ? 'true' : 'false'); });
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
    var parts = {slides: drawSlides, layout: drawLayout, motion: drawMotion, nav: drawNav, style: drawStyle}[tab]();
    parts.forEach(function (p) { if (p) { body.appendChild(p); } });
    refreshWhen();
  }

  /* ---- kind ---- */
  function kindPicker() {
    var wrap = h('div', {class: 'sle-kinds'});
    (meta.kinds || []).forEach(function (k) {
      var b = h('button', {type: 'button', class: 'sle-kind' + (kind() === k[0] ? ' is-on' : ''), title: k[2]}, [
        h('span', {class: 'sle-kind-pic sle-kp-' + k[0]}, [h('i'), h('i'), h('i')]),
        h('b', {text: k[1]})
      ]);
      b.addEventListener('click', function () { set('kind', k[0], true); });
      wrap.appendChild(b);
    });
    var about = (meta.kinds || []).filter(function (k) { return k[0] === kind(); })[0];
    return h('div', {class: 'sle-row'}, [h('label', {class: 'sle-label', text: 'Kind'}), wrap, about ? h('p', {class: 'sle-hint', text: about[2]}) : null]);
  }

  /* ---- slides ---- */
  function newSlide() {
    var n = doc.slides.length + 1;
    var id = 's' + Date.now().toString(36).slice(-5) + n;
    return {id: id, hidden: false, image: '', alt: '', focus: '', video: '', bg: '#1e293b', bg2: '#475569', eyebrow: '', heading: 'Slide ' + n, figure: '', figure_note: '', text: '', button: '', url: '', button2: '', url2: '', picture2: '', pins: '', link: '', position: '', align: '', tone: '', anim: 'fade-up', new_tab: false};
  }
  function slideThumb(s) {
    var t = h('span', {class: 'sle-sthumb'});
    if (s.image && /^(https?:\/\/|\/(?!\/))/i.test(s.image) && !/\.(mp4|webm|mov)(\?|#|$)/i.test(s.image)) {
      t.appendChild(h('img', {src: s.image, alt: ''}));
    } else if (s.bg || s.bg2) {
      t.style.background = 'linear-gradient(135deg,' + (s.bg || s.bg2) + ',' + (s.bg2 || s.bg) + ')';
    }
    return t;
  }
  function move(i, by) {
    var j = i + by;
    if (j < 0 || j >= doc.slides.length) { return; }
    var s = doc.slides.splice(i, 1)[0];
    doc.slides.splice(j, 0, s);
    if (openSlide === i) { openSlide = j; } else if (openSlide === j) { openSlide = i; }
    changed(true);
  }
  /* Where a picture comes from: a new upload, the media library (anything
   * already uploaded anywhere on the site), or Unsplash when the site has it
   * switched on. An upload lands in the media library like any other. */
  function mediaButtons(type, onurl) {
    var video = type === 'video';
    var file = h('input', {type: 'file', accept: video ? 'video/mp4,video/webm' : 'image/*', hidden: true});
    var up = h('button', {type: 'button', class: 'btn small tonal'}, [icon(I.upload), ' Upload']);
    up.addEventListener('click', function () { file.click(); });
    file.addEventListener('change', function () {
      var f = file.files && file.files[0];
      if (!f) { return; }
      up.disabled = true;
      say('Uploading…');
      var data = new FormData();
      data.append('file', f, f.name);
      fetch(basePath() + '/vuuut/api/admin/' + (video ? 'media' : 'images') + '/upload/', {method: 'POST', body: data, credentials: 'same-origin'})
        .then(function (r) {
          return r.json().catch(function () { return {}; }).then(function (b) {
            if (!r.ok) { throw new Error((b && b.errors && b.errors[0] && b.errors[0].message) || 'That file could not be uploaded.'); }
            return b;
          });
        })
        .then(function (b) {
          var u = b && (b.url || (b.images && b.images[0] && b.images[0].url) || (b.media && b.media[0] && b.media[0].url));
          if (!u) { throw new Error('That file could not be uploaded.'); }
          onurl(u);
          say('Uploaded — it is in the media library too');
        })
        .catch(function (err) { say(err.message); })
        .then(function () { up.disabled = false; file.value = ''; });
    });
    var out = [up, file];
    if (window.VuuutMedia) {
      var lib = h('button', {type: 'button', class: 'btn small text'}, [icon(I.library), ' Media library']);
      lib.addEventListener('click', function () {
        window.VuuutMedia.open({type: video ? 'video' : 'image', unsplash: video ? null : meta.unsplash, onSelect: function (u) { onurl(u); }});
      });
      out.push(lib);
    }
    if (!video && meta.unsplash && window.GhostUnsplash) {
      var uns = h('button', {type: 'button', class: 'btn small text'}, [icon(I.unsplash), ' Unsplash']);
      uns.addEventListener('click', function () {
        window.GhostUnsplash.open({headers: meta.unsplash, onSelect: function (u) { onurl(u); }});
      });
      out.push(uns);
    }
    return h('div', {class: 'sle-media-btns'}, out);
  }
  function slideEditor(s, i) {
    function sv(key) { return function (v) { s[key] = v; changed(false); updateHead(); }; }
    var head = null;
    function updateHead() { if (head) { head.textContent = (s.heading || '').replace('|', '') || 'Slide ' + (i + 1); } }
    var imgInput = textEl(s.image, 'https://… or upload', function (v) { s.image = v; changed(false); });
    var fields = [
      section('Background'),
      row('Photo', h('div', {class: 'sle-media'}, [imgInput, mediaButtons('image', function (u) { imgInput.value = u; s.image = u; changed(true); })])),
      row('Describe the photo', textEl(s.alt, 'For people who cannot see it', sv('alt'))),
      row('Keep in view', selectEl(s.focus, meta.focus, sv('focus'), 'The middle'), 'The part of the photo that stays when a phone cuts its sides.'),
      (function () {
        var vid = textEl(s.video, 'https://…/clip.mp4', sv('video'));
        return row('Video (MP4 or WebM, plays muted)', h('div', {class: 'sle-media'}, [vid, mediaButtons('video', function (u) { vid.value = u; s.video = u; changed(true); })]));
      })(),
      row('Colour', h('div', {class: 'sle-two'}, [colourEl(s.bg, sv('bg'), true), colourEl(s.bg2, sv('bg2'), true)]), 'Shown when there is no photo. Two colours make a gradient.'),
      section('Words'),
      row('Eyebrow', textEl(s.eyebrow, 'A short label above the headline', sv('eyebrow'))),
      row('Headline', textEl(s.heading, 'Made for the |long way round', function (v) { s.heading = v; changed(false); updateHead(); }), 'Put | before the words to show in the accent colour.'),
      row('Large figure', h('div', {class: 'sle-two'}, [textEl(s.figure, '$299', sv('figure')), textEl(s.figure_note, 'a month', sv('figure_note'))]), 'A price, a percentage or a date, with small words under it.'),
      row('Text', textEl(s.text, '', sv('text'), true)),
      section('Buttons and links'),
      row('Button', h('div', {class: 'sle-two'}, [textEl(s.button, 'Label', sv('button')), textEl(s.url, '/page/ or https://…', sv('url'))])),
      row('Second button', h('div', {class: 'sle-two'}, [textEl(s.button2, 'Label', sv('button2')), textEl(s.url2, '/page/ or https://…', sv('url2'))])),
      (function () {
        var small = textEl(s.picture2, 'https://… or upload', sv('picture2'));
        return row('Its picture', h('div', {class: 'sle-media'}, [small, mediaButtons('image', function (u) { small.value = u; s.picture2 = u; changed(true); })]), 'Puts the second button in the corner with a small round picture, such as the product in the photo.');
      })(),
      row('Products in the photo', textEl(s.pins, '44% 24% | Linen shirt | /shop/products/linen-shirt/', sv('pins'), true), 'One per line: the point from the left and from the top, the name and the address. Each becomes a round + on the photo.'),
      row('Whole slide links to', textEl(s.link, 'Optional — /page/ or https://…', sv('link'))),
      (function () {
        var box = h('input', {type: 'checkbox', checked: !!s.new_tab, onchange: function () { s.new_tab = box.checked; changed(false); }});
        return row(null, h('label', {class: 'sle-toggle'}, [h('span', {text: 'Open links in a new tab'}), h('span', {class: 'sle-switch'}, [box, h('i')])]));
      })(),
      section('This slide only'),
      row('Where the words sit', grid9(s.position, function (v) { s.position = v; changed(false); }, true), 'Pick none to use the slider’s setting (Style tab).'),
      row('Text alignment', selectEl(s.align, meta.aligns, sv('align'), 'The slider’s setting')),
      row('Text colour', selectEl(s.tone, meta.tones, sv('tone'), 'The slider’s setting')),
      row('Words appear by', selectEl(s.anim || 'fade-up', meta.anims, sv('anim')), null, oneAtATime)
    ];
    return {fields: fields, setHead: function (el) { head = el; }};
  }
  function drawSlides() {
    var out = [];
    out.push(select('source.kind', 'Slides come from', meta.sources, null, null, true));
    if (!manual()) {
      var tags = [['', 'Any tag']].concat(meta.tags || []);
      if (doc.source.kind !== 'pages') {
        out.push(row('Tagged', selectEl(doc.source.tag || '', tags.slice(1), function (v) { set('source.tag', v); }, 'Any tag')));
      }
      out.push(toggle('source.featured', 'Featured only'));
      out.push(range('source.limit', 'How many', 1, 24, 1, ''));
      out.push(toggle('source.show_excerpt', 'Show the excerpt'));
      out.push(toggle('source.show_meta', 'Show the tag and date'));
      out.push(row('Button on each slide', textEl(doc.source.button, 'Read more', function (v) { set('source.button', v); }), 'Leave empty for none — the whole slide still links to the post.'));
      out.push(h('p', {class: 'sle-note', text: 'Each slide is a published post: its feature image, title, excerpt and link. New posts appear on their own. Layout, motion and style still apply.'}));
      return out;
    }
    var list = h('div', {class: 'sle-slides'});
    var dragFrom = -1;
    doc.slides.forEach(function (s, i) {
      var title = h('span', {class: 'sle-stitle', text: (s.heading || '').replace('|', '') || 'Slide ' + (i + 1)});
      var actions = h('span', {class: 'sle-sactions'}, [
        h('button', {type: 'button', class: 'sle-icon-btn', title: s.hidden ? 'Show this slide' : 'Hide this slide', onclick: function (e) { e.stopPropagation(); s.hidden = !s.hidden; changed(true); }}, [icon(s.hidden ? I.eyeOff : I.eye)]),
        h('button', {type: 'button', class: 'sle-icon-btn', title: 'Move up', disabled: i === 0, onclick: function (e) { e.stopPropagation(); move(i, -1); }}, [icon(I.up)]),
        h('button', {type: 'button', class: 'sle-icon-btn', title: 'Move down', disabled: i === doc.slides.length - 1, onclick: function (e) { e.stopPropagation(); move(i, 1); }}, [icon(I.down)]),
        h('button', {type: 'button', class: 'sle-icon-btn', title: 'Duplicate', onclick: function (e) {
          e.stopPropagation();
          if (doc.slides.length >= (meta.maxSlides || 50)) { return; }
          var c = JSON.parse(JSON.stringify(s));
          c.id = 's' + Date.now().toString(36).slice(-5) + (i + 2);
          doc.slides.splice(i + 1, 0, c);
          openSlide = i + 1;
          changed(true);
        }}, [icon(I.copy)]),
        h('button', {type: 'button', class: 'sle-icon-btn danger', title: 'Delete', onclick: function (e) {
          e.stopPropagation();
          if (!confirm('Delete this slide?')) { return; }
          doc.slides.splice(i, 1);
          openSlide = Math.min(openSlide, doc.slides.length - 1);
          changed(true);
        }}, [icon(I.del)])
      ]);
      var headRow = h('div', {class: 'sle-shead' + (s.hidden ? ' is-hidden' : ''), draggable: 'true', role: 'button', tabindex: '0', 'aria-expanded': openSlide === i ? 'true' : 'false'}, [
        h('span', {class: 'sle-grip', title: 'Drag to reorder'}, [icon(I.drag)]), slideThumb(s), title, actions
      ]);
      function toggleOpen() { openSlide = openSlide === i ? -1 : i; draw(); }
      headRow.addEventListener('click', toggleOpen);
      headRow.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleOpen(); } });
      headRow.addEventListener('dragstart', function (e) { dragFrom = i; e.dataTransfer.effectAllowed = 'move'; try { e.dataTransfer.setData('text/plain', String(i)); } catch (err) { /* old browsers */ } });
      headRow.addEventListener('dragover', function (e) { e.preventDefault(); headRow.classList.add('is-over'); });
      headRow.addEventListener('dragleave', function () { headRow.classList.remove('is-over'); });
      headRow.addEventListener('drop', function (e) {
        e.preventDefault();
        headRow.classList.remove('is-over');
        if (dragFrom < 0 || dragFrom === i) { return; }
        var moved = doc.slides.splice(dragFrom, 1)[0];
        doc.slides.splice(i, 0, moved);
        openSlide = i;
        dragFrom = -1;
        changed(true);
      });
      var item = h('div', {class: 'sle-slide' + (openSlide === i ? ' is-open' : '')}, [headRow]);
      if (openSlide === i) {
        var ed = slideEditor(s, i);
        ed.setHead(title);
        item.appendChild(h('div', {class: 'sle-sbody'}, ed.fields));
      }
      list.appendChild(item);
    });
    out.push(list);
    var full = doc.slides.length >= (meta.maxSlides || 50);
    out.push(h('button', {type: 'button', class: 'btn tonal sle-add', disabled: full, onclick: function () {
      doc.slides.push(newSlide());
      openSlide = doc.slides.length - 1;
      changed(true);
    }}, [icon(I.add), full ? ' Fifty slides is the most' : ' Add a slide']));
    return out;
  }

  /* ---- layout ---- */
  function drawLayout() {
    var multi = function () { return kind() === 'carousel' || kind() === 'ticker'; };
    return [
      kindPicker(),
      select('layout.width', 'Width', meta.widths, 'Full width breaks out of the text column to the edges of the screen.'),
      select('layout.height', 'Height', meta.heights, null, function () { return kind() !== 'ticker'; }),
      select('layout.ratio', 'Shape', meta.ratios, null, function () { return kind() !== 'ticker' && doc.layout.height === 'ratio' || (doc.style.card === 'card' && multi()); }),
      range('layout.height_px', 'Height on larger screens', 160, 1400, 10, 'px', function () { return doc.layout.height === 'fixed' && kind() !== 'ticker'; }),
      range('layout.height_px_m', 'Height on phones', 160, 1400, 10, 'px', function () { return (doc.layout.height === 'fixed' || doc.layout.height === 'ratio') && kind() !== 'ticker'; }),
      section('Slides in view'),
      range('layout.per_view', 'Desktop', 1, 8, 1, '', function () { return multi() || kind() === 'coverflow'; }),
      range('layout.per_view_t', 'Tablet', 1, 6, 1, '', multi),
      range('layout.per_view_m', 'Phone', 1, 4, 1, '', multi),
      h('p', {class: 'sle-note', text: 'A slider and a gallery show one slide at a time.'}),
      range('layout.gap', 'Space between slides', 0, 96, 2, 'px', function () { return kind() !== 'slider' && kind() !== 'gallery'; }),
      range('layout.peek', 'Show a slice of the next slide', 0, 240, 4, 'px', function () { return kind() === 'carousel'; }),
      toggle('layout.center', 'Keep the active slide in the middle', null, function () { return kind() === 'carousel'; }),
      range('layout.radius', 'Rounded corners', 0, 64, 1, 'px')
    ];
  }

  /* ---- motion ---- */
  function drawMotion() {
    return [
      select('motion.effect', 'Transition', meta.effects, 'How one slide gives way to the next.', oneAtATime),
      range('motion.speed', 'Transition length', 150, 4000, 50, ' ms', function () { return kind() !== 'ticker'; }),
      toggle('motion.autoplay', 'Play by itself', null, function () { return kind() !== 'ticker'; }),
      range('motion.delay', 'Time on each slide', 1000, 30000, 500, ' ms', function () { return kind() !== 'ticker' && doc.motion.autoplay; }),
      toggle('motion.pause_hover', 'Pause under the pointer'),
      toggle('motion.loop', 'Go round again after the last slide', null, function () { return kind() !== 'ticker'; }),
      toggle('motion.ken_burns', 'Slow zoom on photos (Ken Burns)', null, oneAtATime),
      range('motion.ticker_speed', 'Speed', 10, 600, 5, ' px/s', function () { return kind() === 'ticker'; }),
      toggle('motion.reverse', 'Scroll the other way', 'The row normally moves towards the left.', function () { return kind() === 'ticker'; }),
      h('p', {class: 'sle-note', text: 'Visitors who ask their device for less motion never see autoplay, zooms or animated words.'})
    ];
  }

  /* ---- navigation ---- */
  function drawNav() {
    return [
      select('nav.arrows', 'Arrows', meta.arrows, null, function () { return kind() !== 'ticker'; }),
      select('nav.arrows_pos', 'Arrows sit', meta.arrowPositions, null, function () { return kind() !== 'ticker' && doc.nav.arrows !== 'none'; }),
      select('nav.dots', 'Below the slides', meta.dots, null, function () { return kind() !== 'ticker' && kind() !== 'gallery'; }),
      h('p', {class: 'sle-note', text: 'A gallery always shows thumbnails; a ticker has no controls.'}),
      toggle('nav.progress', 'A bar that fills while autoplay waits', null, function () { return kind() !== 'ticker' && doc.motion.autoplay; }),
      toggle('nav.pause', 'A pause button', 'Lets visitors stop slides that play by themselves.', function () { return kind() !== 'ticker' && doc.motion.autoplay; }),
      toggle('nav.drag', 'Swipe and drag', null, function () { return kind() !== 'ticker'; }),
      toggle('nav.keyboard', 'Arrow keys', null, function () { return kind() !== 'ticker'; }),
      toggle('nav.wheel', 'Sideways scroll on a trackpad', null, function () { return kind() !== 'ticker'; })
    ];
  }

  /* ---- style ---- */
  function drawStyle() {
    var cards = function () { return !oneAtATime(); };
    var overlayish = function () { return oneAtATime() || doc.style.card === 'overlay'; };
    var round = function () { return oneAtATime() && (doc.style.panel === 'circle' || doc.style.panel === 'dial'); };
    if (!doc.style.panel_size) { doc.style.panel_size = 480; }
    return [
      select('style.card', 'Each slide is', meta.cards, null, cards, true),
      section('Words'),
      select('style.tone', 'Text colour', meta.tones),
      row('Accent — buttons, eyebrows, highlighted words', siteColourEl(get('style.accent'), function (v) { set('style.accent', v); })),
      select('style.font', 'Font', meta.fonts),
      select('style.size', 'Headline size', meta.sizes),
      row('Where the words sit', grid9(doc.style.position, function (v) { set('style.position', v); }, false), null, overlayish),
      select('style.align', 'Text alignment', meta.aligns),
      range('style.content_width', 'Widest the words get', 240, 1400, 10, 'px', function () { return overlayish() && !round(); }),
      row('Behind the words', selectEl(doc.style.panel || 'none', meta.panels, function (v) { set('style.panel', v, true); }), 'The dial’s needle climbs as a slide arrives, and its inner line shows how long the slide stays.', oneAtATime),
      row('Its colour', siteColourEl(doc.style.panel_color || '#0b0f19', function (v) { set('style.panel_color', v); }), null, function () { return oneAtATime() && (doc.style.panel || 'none') !== 'none'; }),
      range('style.panel_size', 'Its size', 280, 760, 10, 'px', round),
      section('Over photos'),
      range('style.overlay', 'Shade', 0, 90, 1, '%', overlayish),
      colour('style.overlay_color', 'Shade colour', overlayish),
      select('style.overlay_kind', 'Shade shape', meta.overlays, null, overlayish),
      section('Cards'),
      colour('style.card_bg', 'Card background', function () { return cards() && (doc.style.card === 'card' || doc.style.card === 'quote'); }),
      toggle('style.shadow', 'Soft shadow')
    ];
  }

  /* --------------------------------------------------------------- save */
  form.addEventListener('submit', function () {
    input.value = JSON.stringify(doc);
    dirty = false;
  });
  var nameInput = form.querySelector('[name=name]');
  if (nameInput) { nameInput.addEventListener('input', function () { dirty = true; say('Unsaved changes'); }); }
  window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });
  document.addEventListener('keydown', function (e) {
    if ((e.metaKey || e.ctrlKey) && e.key === 's') { e.preventDefault(); if (form.requestSubmit) { form.requestSubmit(); } else { form.submit(); } }
  });

  draw();
})();
