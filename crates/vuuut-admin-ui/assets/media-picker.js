/* The media library picker: "choose an image you already have".
 *
 *   window.VuuutMedia.open({
 *     type: 'image' | 'video',
 *     unsplash: headers or null,   // offers the Unsplash tab when set
 *     onSelect: function (url, info) {}
 *   });
 *
 * One dialog for every screen that takes a picture (sliders, the page
 * builder). It reads /vuuut/media/pick/ — the same walk of the content
 * folders as Tools → Media — so anything uploaded anywhere is here, and an
 * upload made from inside the picker lands in the library like any other.
 * Names and sizes from the server are set as text, never parsed as markup.
 */
(function () {
  'use strict';

  var dlg = null, opts = null, page = 1, pages = 1, query = '', seq = 0, timer = null;

  function base() { var m = location.pathname.match(/^(.*?)\/(ghost|vuuut)\//); return m ? m[1] : ''; }
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) { e.className = cls; }
    if (text != null) { e.textContent = text; }
    return e;
  }
  function icon(path) {
    var ns = 'http://www.w3.org/2000/svg';
    var s = document.createElementNS(ns, 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('class', 'i');
    s.setAttribute('aria-hidden', 'true');
    var p = document.createElementNS(ns, 'path');
    p.setAttribute('d', path);
    p.setAttribute('fill', 'currentColor');
    s.appendChild(p);
    return s;
  }
  var I = {
    close: 'M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z',
    search: 'M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z',
    upload: 'M5 20h14v-2H5v2zm0-10h4v6h6v-6h4l-7-7-7 7z',
    play: 'M8 5v14l11-7z'
  };

  function build() {
    dlg = el('dialog', 'vmp');
    dlg.setAttribute('aria-label', 'Media library');
    var head = el('header', 'vmp-head');
    var title = el('h3', 'vmp-title', 'Media library');
    var tabs = el('div', 'vmp-tabs');
    var tLib = el('button', 'vmp-tab is-on', 'Media library');
    tLib.type = 'button';
    var tUns = el('button', 'vmp-tab vmp-unsplash', 'Unsplash');
    tUns.type = 'button';
    tabs.appendChild(tLib);
    tabs.appendChild(tUns);
    var close = el('button', 'vmp-close');
    close.type = 'button';
    close.setAttribute('aria-label', 'Close');
    close.appendChild(icon(I.close));
    head.appendChild(title);
    head.appendChild(tabs);
    head.appendChild(close);

    var bar = el('div', 'vmp-bar');
    var sbox = el('label', 'vmp-search');
    sbox.appendChild(icon(I.search));
    var input = el('input');
    input.type = 'search';
    input.placeholder = 'Search by name or description';
    input.setAttribute('aria-label', 'Search the media library');
    sbox.appendChild(input);
    var file = el('input');
    file.type = 'file';
    file.hidden = true;
    var up = el('button', 'btn tonal small vmp-upload');
    up.type = 'button';
    up.appendChild(icon(I.upload));
    up.appendChild(document.createTextNode(' Upload'));
    var state = el('span', 'vmp-state');
    state.setAttribute('aria-live', 'polite');
    bar.appendChild(sbox);
    bar.appendChild(state);
    bar.appendChild(up);
    bar.appendChild(file);

    var grid = el('div', 'vmp-grid');
    var more = el('button', 'btn text vmp-more', 'Show more');
    more.type = 'button';
    var body = el('div', 'vmp-body');
    body.appendChild(grid);
    body.appendChild(more);

    dlg.appendChild(head);
    dlg.appendChild(bar);
    dlg.appendChild(body);
    document.body.appendChild(dlg);

    close.addEventListener('click', function () { dlg.close(); });
    dlg.addEventListener('click', function (e) { if (e.target === dlg) { dlg.close(); } });
    tUns.addEventListener('click', function () {
      var o = opts;
      dlg.close();
      window.GhostUnsplash.open({headers: o.unsplash, onSelect: function (src) { o.onSelect(src, {source: 'unsplash'}); }});
    });
    input.addEventListener('input', function () {
      clearTimeout(timer);
      timer = setTimeout(function () { query = input.value.trim(); load(1); }, 250);
    });
    more.addEventListener('click', function () { if (page < pages) { load(page + 1); } });
    up.addEventListener('click', function () { file.click(); });
    file.addEventListener('change', function () {
      var f = file.files && file.files[0];
      if (!f) { return; }
      up.disabled = true;
      state.textContent = 'Uploading…';
      var data = new FormData();
      data.append('file', f, f.name);
      var kind = opts.type === 'video' ? 'media' : 'images';
      fetch(base() + '/vuuut/api/admin/' + kind + '/upload/', {method: 'POST', body: data, credentials: 'same-origin'})
        .then(function (r) {
          return r.json().catch(function () { return {}; }).then(function (b) {
            if (!r.ok) {
              var msg = b && b.errors && b.errors[0] && b.errors[0].message;
              throw new Error(msg || 'That file could not be uploaded.');
            }
            return b;
          });
        })
        .then(function (b) {
          var u = b && (b.url || (b.images && b.images[0] && b.images[0].url) || (b.media && b.media[0] && b.media[0].url));
          if (!u) { throw new Error('That file could not be uploaded.'); }
          state.textContent = '';
          var o = opts;
          dlg.close();
          o.onSelect(u, {source: 'upload'});
        })
        .catch(function (err) { state.textContent = err.message; })
        .then(function () { up.disabled = false; file.value = ''; });
    });
    dlg._parts = {title: title, grid: grid, more: more, input: input, file: file, tabs: tabs, tUns: tUns, state: state};
  }

  function tile(item) {
    var b = el('button', 'vmp-tile');
    b.type = 'button';
    b.title = item.name;
    var pic = el('span', 'vmp-pic');
    if (item.video) {
      var v = el('video');
      v.src = item.thumb;
      v.muted = true;
      v.preload = 'metadata';
      pic.appendChild(v);
      var badge = el('i', 'vmp-play');
      badge.appendChild(icon(I.play));
      pic.appendChild(badge);
    } else {
      var img = el('img');
      img.src = item.thumb;
      img.alt = '';
      img.loading = 'lazy';
      pic.appendChild(img);
    }
    b.appendChild(pic);
    b.appendChild(el('span', 'vmp-name', item.name));
    b.appendChild(el('span', 'vmp-size', item.size));
    b.addEventListener('click', function () {
      var o = opts;
      dlg.close();
      o.onSelect(item.url, {source: 'library', alt: item.alt || ''});
    });
    return b;
  }

  function load(p) {
    var parts = dlg._parts;
    var mine = ++seq;
    if (p === 1) { parts.grid.textContent = ''; }
    parts.state.textContent = 'Loading…';
    parts.more.hidden = true;
    var url = base() + '/vuuut/media/pick/?type=' + encodeURIComponent(opts.type) + '&page=' + p + '&q=' + encodeURIComponent(query);
    fetch(url, {credentials: 'same-origin', headers: {Accept: 'application/json'}})
      .then(function (r) { if (!r.ok) { throw new Error('load'); } return r.json(); })
      .then(function (b) {
        if (mine !== seq) { return; }
        page = b.page; pages = b.pages;
        (b.items || []).forEach(function (item) { parts.grid.appendChild(tile(item)); });
        if (!parts.grid.children.length) {
          parts.grid.appendChild(el('p', 'vmp-empty', query ? 'Nothing in the library matches “' + query + '”.' : (opts.type === 'video' ? 'No videos in the library yet. Upload one.' : 'No images in the library yet. Upload one.')));
        }
        parts.state.textContent = b.total ? b.total + (b.total === 1 ? ' file' : ' files') : '';
        parts.more.hidden = page >= pages;
      })
      .catch(function () { if (mine === seq) { parts.state.textContent = 'The library could not be loaded.'; } });
  }

  function open(o) {
    opts = {type: o && o.type === 'video' ? 'video' : 'image', unsplash: o && o.unsplash, onSelect: (o && o.onSelect) || function () {}};
    if (!dlg) { build(); }
    var parts = dlg._parts;
    parts.title.textContent = opts.type === 'video' ? 'Choose a video' : 'Choose an image';
    parts.file.accept = opts.type === 'video' ? 'video/mp4,video/webm' : 'image/*';
    parts.tUns.hidden = !(opts.type === 'image' && opts.unsplash && window.GhostUnsplash);
    parts.tabs.hidden = parts.tUns.hidden;
    parts.input.value = '';
    parts.state.textContent = '';
    query = '';
    dlg.showModal();
    load(1);
    parts.input.focus();
  }

  window.VuuutMedia = {open: open};
})();
