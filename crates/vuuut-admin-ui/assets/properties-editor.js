/* Tools → Properties: the property and agent editors' own script.
 *
 * The Koenig canvas, the photo manager, the search preview and "Unsaved
 * changes" come from ecom-editor.js. What is here:
 *  - sale-only and rent-only fields follow the Purpose select;
 *  - floor-plan and open-house rows: add (from a <template>) and remove;
 *  - uploads into a field: a floor plan's picture, the brochure PDF, an
 *    agent's photo — each with its preview;
 *  - the map preview follows the latitude and longitude, and "Find the
 *    address" looks the pin up from the address on OpenStreetMap when asked.
 * Without it every field is shown and the form still saves; the server
 * rebuilds and re-checks everything.
 */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function $(id) { return document.getElementById(id); }
  function basePath() { var m = location.pathname.match(/^(.*?)\/(ghost|vuuut)\//); return m ? m[1] : ''; }
  function changed(el) { el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); }

  function upload(file, kind) {
    var data = new FormData();
    data.append('file', file, file.name);
    data.append('purpose', kind === 'file' ? 'file' : 'image');
    var endpoint = kind === 'file' ? '/ghost/api/admin/files/upload/' : '/ghost/api/admin/images/upload/';
    return fetch(basePath() + endpoint, { method: 'POST', body: data, credentials: 'same-origin' })
      .then(function (r) { if (!r.ok) { throw new Error('upload'); } return r.json(); })
      .then(function (b) {
        var list = Array.isArray(b) ? b : (b && (b.images || b.files));
        var u = list && list[0] && list[0].url;
        if (!u) { throw new Error('upload'); }
        return u;
      });
  }

  function preview(box, url) {
    if (!box) { return; }
    box.textContent = '';
    if (/^(https?:\/\/|\/(?!\/))/.test(url)) {
      var img = document.createElement('img');
      img.src = url;
      img.alt = '';
      box.appendChild(img);
    }
  }

  ready(function () {
    var form = $('pr-property') || $('pr-agent');
    if (!form) { return; }

    // Sale or rent.
    var purpose = form.querySelector('[name=purpose]');
    function syncPurpose() {
      if (!purpose) { return; }
      form.classList.toggle('pr-purpose-sale', purpose.value !== 'rent');
      form.classList.toggle('pr-purpose-rent', purpose.value === 'rent');
    }
    if (purpose) { purpose.addEventListener('change', syncPurpose); syncPurpose(); }

    // Rows from templates.
    var templates = { 'pr-plans': 'pr-plan-tpl', 'pr-opens': 'pr-open-tpl' };
    document.querySelectorAll('[data-add-row]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var list = $(btn.getAttribute('data-add-row'));
        var tpl = $(templates[btn.getAttribute('data-add-row')]);
        if (!list || !tpl || list.children.length >= 20) { return; }
        var node = tpl.content.firstElementChild.cloneNode(true);
        list.appendChild(node);
        var first = node.querySelector('input');
        if (first) { first.focus(); }
        changed(form);
      });
    });
    form.addEventListener('click', function (e) {
      var b = e.target.closest('[data-remove-row]');
      if (!b) { return; }
      var row = b.closest('[data-row]');
      var list = row.parentNode;
      if (list.children.length > 1) { row.remove(); } else {
        row.querySelectorAll('input').forEach(function (i) { i.value = ''; });
        var pic = row.querySelector('.pr-plan-pic');
        if (pic) { pic.textContent = ''; }
      }
      changed(form);
    });

    // Floor plan pictures typed in.
    form.addEventListener('input', function (e) {
      if (e.target.matches && e.target.matches('.pr-plan-url')) {
        preview(e.target.closest('[data-row]').querySelector('.pr-plan-pic'), e.target.value.trim());
      }
      if (e.target.id === 'pr-photo') { preview($('pr-photo-preview'), e.target.value.trim()); }
    });

    // Uploads into a field.
    document.addEventListener('change', function (e) {
      var input = e.target;
      if (!input.matches || !input.matches('.pr-upload input[type=file]')) { return; }
      var file = input.files && input.files[0];
      if (!file) { return; }
      var label = input.closest('.pr-upload');
      var row = input.closest('[data-row]');
      var target = row ? row.querySelector('.pr-plan-url') : $(label.getAttribute('data-target'));
      if (!target) { return; }
      var isPdf = /pdf$/i.test(file.type) || /\.pdf$/i.test(file.name);
      label.classList.add('is-busy');
      upload(file, isPdf ? 'file' : 'image')
        .then(function (url) {
          target.value = url;
          if (row) { preview(row.querySelector('.pr-plan-pic'), url); }
          if (target.id === 'pr-photo') { preview($('pr-photo-preview'), url); }
          changed(target);
        })
        .catch(function () { window.alert('That file could not be uploaded.'); })
        .then(function () { label.classList.remove('is-busy'); input.value = ''; });
    });

    // The map follows the pin.
    var lat = $('pr-lat'), lng = $('pr-lng'), map = $('pr-map');
    function osm(a, b) {
      var d = 0.006;
      return 'https://www.openstreetmap.org/export/embed.html?bbox=' + (b - d) + '%2C' + (a - d) + '%2C' + (b + d) + '%2C' + (a + d) + '&layer=mapnik&marker=' + a + '%2C' + b;
    }
    function paintMap() {
      if (!lat || !lng || !map) { return; }
      var a = parseFloat(lat.value), b = parseFloat(lng.value);
      if (!isFinite(a) || !isFinite(b) || Math.abs(a) > 90 || Math.abs(b) > 180) { return; }
      var frame = map.querySelector('iframe');
      if (!frame) { map.textContent = ''; frame = document.createElement('iframe'); frame.title = 'Map'; frame.loading = 'lazy'; map.appendChild(frame); }
      frame.src = osm(a, b);
    }
    var timer;
    [lat, lng].forEach(function (el) { if (el) { el.addEventListener('input', function () { clearTimeout(timer); timer = setTimeout(paintMap, 500); }); } });

    // Look the pin up from the address, only when asked.
    var find = $('pr-find-coords');
    if (find && lat && lng && window.fetch) {
      find.addEventListener('click', function (e) {
        var parts = ['address', 'city', 'region', 'postal_code', 'country'].map(function (n) { var el = form.querySelector('[name=' + n + ']'); return el ? el.value.trim() : ''; }).filter(Boolean);
        if (!parts.length) { return; }
        e.preventDefault();
        var was = find.textContent;
        find.textContent = 'Looking it up…';
        fetch('https://nominatim.openstreetmap.org/search?format=json&limit=1&q=' + encodeURIComponent(parts.join(', ')), { headers: { 'Accept': 'application/json' } })
          .then(function (r) { return r.json(); })
          .then(function (list) {
            if (!list || !list[0]) { throw new Error('none'); }
            lat.value = parseFloat(list[0].lat).toFixed(6);
            lng.value = parseFloat(list[0].lon).toFixed(6);
            changed(lat); changed(lng);
            paintMap();
            find.textContent = 'Found it — check the pin';
          })
          .catch(function () { find.textContent = 'Not found — try a shorter address, or open OpenStreetMap'; find.href = 'https://www.openstreetmap.org/search?query=' + encodeURIComponent(parts.join(', ')); })
          .then(function () { setTimeout(function () { find.textContent = was; }, 4000); });
      });
    }
  });
})();
