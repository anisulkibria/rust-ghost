/* Tools → Custom fields.
 *
 * Two pages use this file:
 *
 * - the group editor (`form[data-cf-group]`): add, remove and reorder field
 *   rows, suggest a key from the label, show "Choices" only for a Choice
 *   field, and number the inputs in screen order before the form is sent;
 * - the post editor: show a tag-only group's panel when its tag is ticked,
 *   upload an image field's picture, and keep a colour field's swatch and
 *   text in step.
 *
 * Never the authority: the server re-reads and re-checks every value, and
 * both pages work without it (a blank row is always offered; every panel's
 * inputs are plain form fields).
 */
(function () {
  'use strict';

  function $(sel, root) { return (root || document).querySelector(sel); }
  function $$(sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); }

  function keyFromLabel(label) {
    var k = label.toLowerCase().normalize('NFKD').replace(/[\u0300-\u036f]/g, '')
      .replace(/[^a-z0-9]+/g, '_').replace(/^[_0-9]+|_+$/g, '');
    return k.slice(0, 40).replace(/_+$/, '');
  }

  /* ------------------------------------------------------------ group editor */

  function groupEditor(form) {
    var rows = $('#cf-rows', form);
    var template = $('#cf-row-template');
    var add = $('#cf-add', form);
    if (!rows || !template) { return; }

    function wire(row) {
      var label = $('input[name$=".label"]', row);
      var key = $('[data-cf-key]', row);
      if (label && key) {
        key.dataset.auto = key.value ? '' : '1';
        label.addEventListener('input', function () {
          if (key.dataset.auto) { key.value = keyFromLabel(label.value); }
        });
        key.addEventListener('input', function () { key.dataset.auto = key.value ? '' : '1'; });
      }
      var type = $('select[name$=".type"]', row);
      var choices = $('[data-cf-choices]', row);
      if (type && choices) {
        var paint = function () {
          choices.hidden = type.value !== 'select';
          var more = $('.cf-row-more', row);
          if (type.value === 'select' && more) { more.open = true; }
        };
        type.addEventListener('change', paint);
      }
    }

    function renumber() {
      $$('[data-cf-row]', rows).forEach(function (row, i) {
        $$('[name^="f."]', row).forEach(function (input) {
          input.name = input.name.replace(/^f\.[^.]+\./, 'f.' + i + '.');
        });
        var up = $('[data-cf-up]', row);
        var down = $('[data-cf-down]', row);
        if (up) { up.disabled = i === 0; }
        if (down) { down.disabled = !row.nextElementSibling || !row.nextElementSibling.matches('[data-cf-row]'); }
      });
    }

    function addRow(focus) {
      var html = template.innerHTML.replace(/__i__/g, String(Date.now()));
      var holder = document.createElement('div');
      holder.innerHTML = html.trim();
      var row = holder.firstElementChild;
      rows.appendChild(row);
      wire(row);
      renumber();
      row.classList.add('is-new');
      if (focus) { var l = $('input[name$=".label"]', row); if (l) { l.focus(); } }
      return row;
    }

    // The <noscript> blank row is for the script-less page only.
    $$('noscript', rows).forEach(function (n) { n.remove(); });
    $$('[data-cf-row]', rows).forEach(wire);
    if (!$('[data-cf-row]', rows)) { addRow(false); }
    renumber();
    if (add) {
      add.hidden = false;
      add.addEventListener('click', function () { addRow(true); });
    }

    rows.addEventListener('click', function (e) {
      var btn = e.target.closest('button');
      if (!btn) { return; }
      var row = btn.closest('[data-cf-row]');
      if (!row) { return; }
      if (btn.hasAttribute('data-cf-remove')) {
        row.classList.add('is-leaving');
        setTimeout(function () {
          row.remove();
          if (!$('[data-cf-row]', rows)) { addRow(false); }
          renumber();
        }, 160);
      } else if (btn.hasAttribute('data-cf-up') && row.previousElementSibling) {
        rows.insertBefore(row, row.previousElementSibling);
        renumber();
        btn.focus();
      } else if (btn.hasAttribute('data-cf-down') && row.nextElementSibling) {
        rows.insertBefore(row.nextElementSibling, row);
        renumber();
        btn.focus();
      }
    });

    form.addEventListener('submit', renumber);

    // Use with: the theme boxes only matter under "Only these themes";
    // ticking one chooses that mode.
    var use = $('[data-cf-use]', form);
    if (use) {
      var boxes = $('[data-cf-themes]', use);
      var paintUse = function () {
        var some = $('input[name="themes_mode"][value="some"]', use).checked;
        if (some) { boxes.removeAttribute('data-cf-off'); } else { boxes.setAttribute('data-cf-off', ''); }
      };
      use.addEventListener('change', function (e) {
        if (e.target.name === 'themes' && e.target.checked) { $('input[name="themes_mode"][value="some"]', use).checked = true; }
        paintUse();
      });
      paintUse();
    }
  }

  /* -------------------------------------------------------------- the editor */

  function basePath() {
    var mount = document.getElementById('veditor-mount');
    try { return JSON.parse((mount && mount.dataset.config) || '{}').basePath || ''; } catch (e) { return ''; }
  }

  // The settings column saves on `change`; a value set by script has to
  // say so itself.
  function changed(input) {
    input.dispatchEvent(new Event('change', {bubbles: true}));
  }

  function tagPanels() {
    var panels = $$('.cf-panel[data-cf-tag-id]');
    if (!panels.length) { return; }
    function paint() {
      var ticked = $$('input[name="tags"]:checked').map(function (i) { return i.value; });
      panels.forEach(function (p) {
        var id = p.getAttribute('data-cf-tag-id');
        p.hidden = !(id && ticked.indexOf(id) !== -1);
      });
    }
    document.addEventListener('change', function (e) {
      if (e.target && e.target.name === 'tags') { paint(); }
    });
    // Tags made from the editor's "add" box arrive as new chips.
    var chips = document.getElementById('tag-chips');
    if (chips && window.MutationObserver) { new MutationObserver(paint).observe(chips, {childList: true, subtree: true}); }
    paint();
  }

  function images() {
    $$('[data-cf-image]').forEach(function (box) {
      var url = $('[data-cf-url]', box);
      var file = $('[data-cf-file]', box);
      var preview = $('[data-cf-preview]', box);
      function paint() {
        var v = (url.value || '').trim();
        preview.innerHTML = '';
        if (/^(https?:\/\/|\/(?!\/))/.test(v)) {
          var img = document.createElement('img');
          img.src = v;
          img.alt = '';
          preview.appendChild(img);
        }
      }
      url.addEventListener('input', paint);
      file.addEventListener('change', function () {
        var f = file.files[0];
        if (!f) { return; }
        var data = new FormData();
        data.append('file', f, f.name);
        data.append('purpose', 'image');
        box.classList.add('is-busy');
        fetch(basePath() + '/vuuut/api/admin/images/upload/', {method: 'POST', body: data, credentials: 'same-origin'})
          .then(function (r) { return r.json(); })
          .then(function (b) {
            var list = Array.isArray(b) ? b : (b && b.images);
            var u = list && list[0] && list[0].url;
            if (!u) { throw new Error('upload'); }
            url.value = u;
            paint();
            changed(url);
          })
          .catch(function () { box.classList.add('is-error'); })
          .then(function () { box.classList.remove('is-busy'); file.value = ''; });
      });
    });
  }

  function colours() {
    $$('[data-cf-color]').forEach(function (box) {
      var swatch = $('[data-cf-swatch]', box);
      var text = $('input[type="text"]', box);
      swatch.addEventListener('input', function () { text.value = swatch.value; });
      swatch.addEventListener('change', function () { text.value = swatch.value; changed(text); });
      text.addEventListener('input', function () {
        var v = text.value.trim();
        if (/^#?[0-9a-f]{6}$/i.test(v)) { swatch.value = v.charAt(0) === '#' ? v : '#' + v; }
      });
    });
  }

  function start() {
    var group = $('form[data-cf-group]');
    if (group) { groupEditor(group); }
    if ($('.cf-panel')) {
      tagPanels();
      images();
      colours();
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start);
  } else {
    start();
  }
})();
