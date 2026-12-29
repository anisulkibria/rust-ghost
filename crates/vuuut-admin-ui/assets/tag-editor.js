/* The tag screen. Everything it posts is an ordinary field the server drew;
 * this fills those fields in from an upload, Unsplash or the media library,
 * and keeps the previews, the address and the counters showing what is typed.
 */
(function () {
  'use strict';
  var form = document.getElementById('tag-form');
  if (!form) { return; }

  var base = location.pathname.split('/vuuut/')[0];
  var unsplash = JSON.parse(form.dataset.unsplash || 'null');
  function field(name) { return form.elements[name]; }
  function value(name) { return field(name).value.trim(); }
  function changed(input) { input.dispatchEvent(new Event('input', {bubbles: true})); }

  // ------------------------------------------------------------- pictures
  // A stored picture is a path on this site; the page may be served from
  // below a folder, so the path needs that folder to load.
  function src(url) { return /^\/(?!\/)/.test(url) && base && url.indexOf(base + '/') !== 0 ? base + url : url; }

  document.querySelectorAll('[data-image-box]').forEach(function (box) {
    var drop = box.querySelector('[data-image-drop]');
    var file = box.querySelector('[data-image-file]');
    var link = box.querySelector('[data-image-link]');
    var picture = box.querySelector('[data-image-preview]');
    var message = box.querySelector('[data-image-message]');

    function say(text) { message.textContent = text; message.hidden = !text; }
    function set(url) { link.value = url; changed(link); }
    function show() {
      var url = link.value.trim();
      say('');
      drop.classList.toggle('is-set', !!url);
      if (url) { picture.src = src(url); } else { picture.removeAttribute('src'); }
    }
    link.addEventListener('input', show);
    picture.addEventListener('error', function () {
      if (link.value.trim()) { say('That picture could not be loaded. Check the link.'); }
    });

    function upload(chosen) {
      if (!chosen) { return; }
      if (!/^image\//.test(chosen.type)) { say('That is not a picture.'); return; }
      say('');
      drop.classList.add('busy');
      var data = new FormData();
      data.append('file', chosen, chosen.name);
      fetch(base + '/vuuut/api/admin/images/upload/', {method: 'POST', body: data, credentials: 'same-origin'})
        .then(function (response) {
          return response.json().catch(function () { return {}; }).then(function (body) {
            if (!response.ok) { throw new Error(body.errors && body.errors[0] && body.errors[0].message); }
            set(body.images[0].url);
          });
        })
        .catch(function (error) { say(error.message || 'That picture could not be uploaded.'); })
        .then(function () { drop.classList.remove('busy'); file.value = ''; });
    }
    file.addEventListener('change', function () { upload(file.files[0]); });
    ['dragenter', 'dragover'].forEach(function (name) {
      drop.addEventListener(name, function (event) { event.preventDefault(); drop.classList.add('over'); });
    });
    drop.addEventListener('dragleave', function (event) {
      if (!drop.contains(event.relatedTarget)) { drop.classList.remove('over'); }
    });
    drop.addEventListener('drop', function (event) {
      event.preventDefault();
      drop.classList.remove('over');
      upload(event.dataTransfer.files[0]);
    });

    box.querySelectorAll('[data-image-upload]').forEach(function (button) {
      button.addEventListener('click', function () { file.click(); });
    });
    box.querySelectorAll('[data-image-unsplash]').forEach(function (button) {
      button.addEventListener('click', function () { window.GhostUnsplash.open({headers: unsplash, onSelect: set}); });
    });
    box.querySelector('[data-image-library]').addEventListener('click', function () {
      window.VuuutMedia.open({type: 'image', unsplash: unsplash, onSelect: set});
    });
    box.querySelector('[data-image-remove]').addEventListener('click', function () { set(''); });
  });

  // -------------------------------------------------------------- address
  var slug = form.querySelector('[data-slug]');
  var address = form.querySelector('[data-slug-preview]');
  function slugged(text) {
    // As the server makes one: Latin without its accents, other scripts as they
    // are, with their vowel signs.
    return text.toLowerCase().normalize('NFKD').replace(/(\p{Script=Latin})[\u0300-\u036f]+/gu, '$1').normalize('NFC')
      .replace(/['\u2019]/g, '').replace(/[\u200b-\u200f\u2060\ufeff]/g, '')
      .replace(/[^\p{L}\p{M}\p{N}]+/gu, '-').replace(/^-+|-+$/g, '');
  }
  function paintAddress() {
    var made = slugged(slug.value || value('name'));
    var internal = value('name').charAt(0) === '#';
    address.textContent = made && !internal ? address.dataset.pattern.split('{slug}').join(made) : '';
  }

  // --------------------------------------------------------------- colour
  var hex = form.querySelector('[data-colour]');
  var pick = form.querySelector('[data-colour-pick]');
  function paintColour() {
    var typed = hex.value.trim().replace(/^#/, '');
    if (/^[0-9a-f]{3}$/i.test(typed)) { typed = typed.replace(/./g, '$&$&'); }
    var good = /^[0-9a-f]{6}$/i.test(typed);
    if (good) { pick.value = '#' + typed.toLowerCase(); }
    pick.classList.toggle('unset', !good);
  }
  pick.addEventListener('input', function () { hex.value = pick.value; changed(hex); });

  // ------------------------------------------------------------- previews
  function put(name, text) {
    var node = form.querySelector('[data-prev="' + name + '"]');
    if (node) { node.textContent = text; }
  }
  function picture(network, url) {
    var shot = form.querySelector('[data-prev="' + network + '-shot"]');
    var image = shot.querySelector('img');
    if (!url) { shot.classList.add('empty'); shot.textContent = 'No image set'; return; }
    if (!image) { shot.textContent = ''; image = document.createElement('img'); image.alt = ''; shot.appendChild(image); }
    shot.classList.remove('empty');
    if (image.getAttribute('src') !== src(url)) { image.src = src(url); }
  }
  // The same fallbacks the site's own head uses.
  function paintPreviews() {
    var name = value('name');
    var text = value('meta_description') || value('description');
    put('search-title', value('meta_title') || (name ? name + ' - ' + form.dataset.siteTitle : 'Tag name'));
    put('search-description', text);
    ['twitter', 'og'].forEach(function (network) {
      put(network + '-title', value(network + '_title') || value('meta_title') || name || 'Tag name');
      put(network + '-description', value(network + '_description') || text);
      picture(network, value(network + '_image') || value('feature_image'));
    });
  }

  // ------------------------------------------------------------- counters
  form.querySelectorAll('[data-count]').forEach(function (input) {
    var note = document.createElement('small');
    note.className = 'count-note';
    note.hidden = true;
    // beside the label, not in it, or the count becomes part of its name
    var host = input.closest('label') || input;
    host.parentNode.insertBefore(note, host.nextSibling);
    var best = +input.dataset.best || 0;
    function paint() {
      var used = input.value.length;
      note.hidden = !used;
      note.textContent = best ? used + ' of ' + best + ' recommended' : used + ' / ' + input.maxLength;
      note.classList.toggle('near', used > (best || input.maxLength * 0.95));
    }
    input.addEventListener('input', paint);
    paint();
  });

  // ------------------------------------------------- not losing your work
  var dirty = false;
  form.addEventListener('input', function () { dirty = true; paintAddress(); paintColour(); paintPreviews(); });
  form.addEventListener('submit', function () { dirty = false; });
  window.addEventListener('beforeunload', function (event) { if (dirty) { event.preventDefault(); } });
  // saved in place: the server may have tidied the slug or the colour
  document.addEventListener('vuuut:patched', function () { paintAddress(); paintColour(); paintPreviews(); });
  paintAddress();
  paintColour();
})();
