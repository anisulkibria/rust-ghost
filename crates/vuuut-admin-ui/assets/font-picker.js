/* Settings → General → Typography: choosing the heading and body font.
 *
 * Each font is an ordinary <select> of the fonts a device already has. Here
 * a press on it opens a list instead, with every family on Google Fonts in
 * it: searchable, filtered by kind and language, each name written in its own
 * typeface. Choosing one adds it to the <select>, so the form posts the same
 * CSS stack with or without this script.
 *
 * The list is `google-fonts.txt` beside this file (vuuut_core::fonts::GOOGLE):
 * Name|kind|styles|scripts, most popular first.
 */
(function () {
  'use strict';
  if (window.VuuutFonts) { window.VuuutFonts.start(); return; }

  var here = document.currentScript && document.currentScript.src;
  var KINDS = { n: 'Sans serif', s: 'Serif', d: 'Display', e: 'Display', h: 'Handwriting', m: 'Monospace' };
  var GENERIC = { n: 'sans-serif', s: 'serif', d: 'sans-serif', e: 'serif', h: 'cursive', m: 'monospace' };
  var FILTERS = [['', 'All'], ['n', 'Sans serif'], ['s', 'Serif'], ['d', 'Display'], ['h', 'Handwriting'], ['m', 'Monospace']];
  // A line in the script somebody filtered by, since a Latin name says
  // nothing about how the font draws Bengali.
  var SAMPLES = {
    arabic: 'الخط العربي', bengali: 'বাংলা হরফ', cyrillic: 'Кириллица', devanagari: 'देवनागरी लिपि', greek: 'Ελληνικά',
    gujarati: 'ગુજરાતી', gurmukhi: 'ਗੁਰਮੁਖੀ', hebrew: 'אותיות עבריות', japanese: '日本語の書体', kannada: 'ಕನ್ನಡ', khmer: 'អក្សរខ្មែរ',
    korean: '한글 글꼴', malayalam: 'മലയാളം', sinhala: 'සිංහල', tamil: 'தமிழ்', telugu: 'తెలుగు', thai: 'ตัวอักษรไทย',
    vietnamese: 'Chữ Việt', 'chinese-simplified': '简体中文', 'chinese-traditional': '繁體中文', 'chinese-hongkong': '香港繁體'
  };
  var PAGE = 40;

  var families = null, dlg = null, ui = {}, select = null, shown = [], drawn = 0, kind = '', loaded = {};

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) { e.className = cls; }
    if (text != null) { e.textContent = text; }
    return e;
  }
  function icon(path) {
    var ns = 'http://www.w3.org/2000/svg', s = document.createElementNS(ns, 'svg'), p = document.createElementNS(ns, 'path');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('class', 'i');
    s.setAttribute('aria-hidden', 'true');
    p.setAttribute('d', path);
    p.setAttribute('fill', 'currentColor');
    s.appendChild(p);
    return s;
  }

  function list() {
    if (!families) {
      families = fetch(here.replace(/[^\/]*$/, 'google-fonts.txt')).then(function (r) {
        if (!r.ok) { throw new Error(r.status); }
        return r.text();
      }).then(function (text) {
        return text.trim().split('\n').map(function (line) {
          var c = line.split('|');
          return { name: c[0], kind: c[1], styles: c[2].split(','), scripts: c[3] ? c[3].split(',') : [],
            stack: "'" + c[0] + "', " + GENERIC[c[1]], key: c[0].toLowerCase() };
        });
      });
      families.catch(function () { families = null; });
    }
    return families;
  }

  // Google's stylesheet for one family; with `text`, only those letters. The
  // family goes by a name of ours here: the admin's own typefaces are on
  // Google Fonts too, and a handful of letters under their real name would
  // replace them all over the page.
  function alias(stack) { return stack.replace(/^'/, "'Preview "); }
  function load(f, text) {
    var id = f.name + '|' + (text || '');
    if (loaded[id]) { return; }
    loaded[id] = true;
    var up = f.styles.filter(function (s) { return s[0] !== 'i'; });
    var regular = up.filter(function (s) { return s === '400' || s.indexOf('..') > 0; });
    if (text) { up = regular.length ? regular : up.slice(0, 1); }
    var axes = up.length ? ':wght@' + up.join(';') : ':ital,wght@1,' + f.styles[0].slice(1);
    fetch('https://fonts.googleapis.com/css2?family=' + f.name.replace(/ /g, '+') + axes + '&display=swap' +
      (text ? '&text=' + encodeURIComponent(text) : '')).then(function (r) {
      if (!r.ok) { throw new Error(r.status); }
      return r.text();
    }).then(function (css) {
      document.head.appendChild(el('style', null, css.replace(/font-family: *'/g, "font-family: 'Preview ")));
    }).catch(function () { loaded[id] = false; });
  }

  // ------------------------------------------------------------- the dialog
  function build() {
    dlg = el('dialog', 'fp');
    var head = el('header', 'fp-head');
    ui.title = el('h3');
    ui.title.id = 'fp-title';
    dlg.setAttribute('aria-labelledby', 'fp-title');
    var close = el('button', 'icon-btn');
    close.type = 'button';
    close.setAttribute('aria-label', 'Close');
    close.appendChild(icon('M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z'));
    close.addEventListener('click', function () { dlg.close(); });
    head.append(ui.title, close);

    var bar = el('div', 'fp-bar');
    var box = el('label', 'fp-search');
    box.appendChild(icon('M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z'));
    ui.search = el('input');
    ui.search.type = 'search';
    ui.search.placeholder = 'Search Google Fonts';
    ui.search.setAttribute('aria-label', 'Search fonts');
    ui.search.autocomplete = 'off';
    ui.search.spellcheck = false;
    ui.search.addEventListener('input', draw);
    box.appendChild(ui.search);
    ui.script = el('select', 'fp-script');
    ui.script.setAttribute('aria-label', 'Language');
    ui.script.addEventListener('change', draw);
    bar.append(box, ui.script);

    ui.kinds = el('div', 'fp-kinds');
    ui.kinds.setAttribute('role', 'group');
    ui.kinds.setAttribute('aria-label', 'Kind of font');
    FILTERS.forEach(function (f) {
      var b = el('button', null, f[1]);
      b.type = 'button';
      b.setAttribute('aria-pressed', String(f[0] === ''));
      b.addEventListener('click', function () {
        kind = f[0];
        [].forEach.call(ui.kinds.children, function (c) { c.setAttribute('aria-pressed', String(c === b)); });
        draw();
      });
      ui.kinds.appendChild(b);
    });

    ui.list = el('div', 'fp-list');
    ui.state = el('p', 'fp-state');
    ui.state.setAttribute('role', 'status');
    dlg.append(head, bar, ui.kinds, ui.state, ui.list);
    // A click on the backdrop lands on the dialog itself.
    dlg.addEventListener('click', function (e) { if (e.target === dlg) { dlg.close(); } });
    dlg.addEventListener('keydown', arrows);
    dlg.addEventListener('close', function () { if (select) { trigger(select).focus(); } });
    ui.list.addEventListener('scroll', function () {
      if (ui.list.scrollTop + ui.list.clientHeight > ui.list.scrollHeight - 500) { more(); }
    });
    document.body.appendChild(dlg);
  }

  function arrows(e) {
    // In a search field the browser spends the first Escape on emptying it.
    if (e.key === 'Escape') { e.preventDefault(); dlg.close(); return; }
    if (e.key === 'Enter' && e.target === ui.search) {
      e.preventDefault();
      var first = ui.list.querySelector('.fp-row');
      if (first && ui.search.value.trim()) { first.click(); }
      return;
    }
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') { return; }
    if (e.target !== ui.search && !e.target.classList.contains('fp-row')) { return; }
    e.preventDefault();
    var rows = [].slice.call(ui.list.querySelectorAll('.fp-row'));
    var at = rows.indexOf(e.target) + (e.key === 'ArrowDown' ? 1 : -1);
    if (at < 0) { ui.search.focus(); } else if (rows[at]) { rows[at].focus(); }
  }

  var seen = 'IntersectionObserver' in window ? new IntersectionObserver(function (entries) {
    entries.forEach(function (e) {
      if (!e.isIntersecting) { return; }
      seen.unobserve(e.target);
      load(e.target.vuuutFont, e.target.textContent);
    });
  }, { rootMargin: '200px' }) : null;

  function row(label, stack, family) {
    var b = el('button', 'fp-row');
    b.type = 'button';
    if (select.value === stack) { b.setAttribute('aria-current', 'true'); }
    var name = el('span', 'fp-name', label);
    name.style.fontFamily = family;
    b.appendChild(name);
    b.addEventListener('click', function () { choose(stack, label); });
    return { button: b, name: name };
  }

  function draw() {
    var q = ui.search.value.trim().toLowerCase(), script = ui.script.value;
    ui.list.textContent = '';
    ui.list.scrollTop = 0;
    drawn = 0;
    // The device's own fonts, unless somebody is looking for something else.
    if (!kind && !script) {
      var own = [].filter.call(select.options, function (o) {
        return !o.hasAttribute('data-google') && o.text.toLowerCase().indexOf(q) >= 0;
      });
      if (own.length) {
        ui.list.appendChild(el('h4', null, 'Built in'));
        own.forEach(function (o) { ui.list.appendChild(row(o.text, o.value, o.value).button); });
      }
    }
    list().then(function (all) {
      if (ui.search.value.trim().toLowerCase() !== q || ui.script.value !== script) { return; }
      shown = all.filter(function (f) {
        return (!kind || KINDS[f.kind] === KINDS[kind]) && (!script || f.scripts.indexOf(script) >= 0) && f.key.indexOf(q) >= 0;
      });
      // A name that starts with what was typed goes before one that has it inside.
      if (q) { shown.sort(function (a, b) { return (a.key.indexOf(q) > 0) - (b.key.indexOf(q) > 0); }); }
      ui.state.textContent = shown.length === 0 ? 'No Google font matches.' :
        shown.length.toLocaleString() + (shown.length === 1 ? ' Google font' : ' Google fonts');
      if (shown.length) { ui.list.appendChild(el('h4', null, 'Google Fonts')); }
      more();
    }, function () { ui.state.textContent = 'The list of Google fonts could not be loaded. Reload the page to try again.'; });
  }

  function more() {
    var sample = SAMPLES[ui.script.value];
    shown.slice(drawn, drawn + PAGE).forEach(function (f) {
      var r = row(f.name, f.stack, alias(f.stack));
      r.button.appendChild(el('span', 'fp-kind', KINDS[f.kind]));
      if (sample) { r.name.appendChild(el('span', 'fp-sample', sample)); }
      ui.list.appendChild(r.button);
      r.name.vuuutFont = f;
      if (seen) { seen.observe(r.name); } else { load(f, r.name.textContent); }
    });
    drawn = Math.min(drawn + PAGE, shown.length);
  }

  function languages(all) {
    if (ui.script.options.length) { return; }
    var count = {};
    all.forEach(function (f) { f.scripts.forEach(function (s) { count[s] = (count[s] || 0) + 1; }); });
    ui.script.add(new Option('Any language', ''));
    Object.keys(count).filter(function (s) { return !/-ext$/.test(s); }).sort().forEach(function (s) {
      var label = s.replace(/-/g, ' ').replace(/^./, function (c) { return c.toUpperCase(); });
      ui.script.add(new Option(label + ' (' + count[s] + ')', s));
    });
  }

  function open(s) {
    if (!dlg) { build(); }
    select = s;
    ui.title.textContent = s.getAttribute('data-font-pick');
    ui.search.value = '';
    dlg.showModal();
    draw();
    ui.search.focus();
    list().then(languages, function () {});
  }

  function choose(stack, label) {
    var o = [].filter.call(select.options, function (x) { return x.value === stack; })[0];
    if (!o) {
      o = new Option(label, stack);
      o.setAttribute('data-google', '');
      select.add(o);
    }
    select.value = stack;
    select.dispatchEvent(new Event('change', { bubbles: true }));
    dlg.close();
  }

  // ----------------------------------------------- the two fields and preview
  // The button lies over the <select>: that keeps the field looking like
  // every other one, and works where a select cannot be stopped from opening.
  function trigger(s) { return s.parentNode.querySelector('.fp-open'); }

  function show(s) {
    var o = s.options[s.selectedIndex], google = o && o.hasAttribute('data-google');
    var face = google ? alias(s.value) : s.value;
    s.style.fontFamily = face;
    trigger(s).setAttribute('aria-label', s.getAttribute('data-font-pick') + ': ' + (o ? o.text : '') + '. Change');
    var sample = document.querySelector('[data-font-sample="' + s.name + '"]');
    if (sample) { sample.style.fontFamily = face; }
    if (google) {
      list().then(function (all) {
        var f = all.filter(function (x) { return x.stack === s.value; })[0];
        if (f) { load(f); }
      }, function () {});
    }
  }

  function start() {
    [].forEach.call(document.querySelectorAll('select[data-font-pick]'), function (s) {
      if (!trigger(s)) {
        var b = el('button', 'fp-open');
        b.type = 'button';
        b.setAttribute('aria-haspopup', 'dialog');
        b.addEventListener('click', function (e) { e.preventDefault(); open(s); });
        s.after(b);
        s.tabIndex = -1;
        s.setAttribute('aria-hidden', 'true');
        s.addEventListener('change', function () { show(s); });
      }
      show(s);
    });
  }

  window.VuuutFonts = { start: start };
  document.addEventListener('vuuut:patched', start);
  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', start); } else { start(); }
})();
