/* Shortlist: the shortlist itself (saved jobs, kept in this browser and
 * shared between its tabs), the drawer that lists them, the popular-search
 * chips, the phone apply bar on a job, and the header's menu and light/dark
 * switch. Every page works without it; saving is the only thing that needs it.
 * Vuuut's own jobs.js runs the CV drop zone, share and copy on board pages. */
(function () {
  'use strict';
  var KEY = 'vuuut-shortlist';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function $$(sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) { e.className = cls; } if (text != null) { e.textContent = text; } return e; }

  // ---- the store --------------------------------------------------------
  function load() {
    try { var v = JSON.parse(localStorage.getItem(KEY) || '[]'); return Array.isArray(v) ? v.filter(function (j) { return j && typeof j.url === 'string'; }) : []; } catch (e) { return []; }
  }
  function store(list) { try { localStorage.setItem(KEY, JSON.stringify(list.slice(0, 100))); } catch (e) { /* private mode: lasts this page */ } }
  var saved = load();
  function has(url) { return saved.some(function (j) { return j.url === url; }); }
  // Only same-site, path-only addresses are kept, so a saved entry can never
  // become a link somewhere else.
  function safeUrl(u) { return typeof u === 'string' && /^\/(?!\/)/.test(u) ? u : null; }

  ready(function () {
    header();
    popular();
    shortlist();
    applyBar();
    preview();
  });

  // ---- posting a job: the job card, previewed as it's filled in ---------
  // Same colour for a company without a logo as the server picks
  // (vuuut_db::repos::jobs::name_hue).
  function hue(name) {
    var h = 7;
    var bytes = new TextEncoder().encode(name);
    for (var i = 0; i < bytes.length; i++) { h = (Math.imul(h, 31) + bytes[i]) >>> 0; }
    return h % 360;
  }
  function initials(name) {
    return name.split(/\s+/).filter(Boolean).slice(0, 2).map(function (w) { return w.charAt(0).toUpperCase(); }).join('');
  }
  function preview() {
    var box = document.querySelector('[data-preview]'), form = document.querySelector('form.vj-post');
    if (!box || !form) { return; }
    var p = function (k) { return box.querySelector('[data-p="' + k + '"]'); };
    var currency = box.getAttribute('data-currency') || 'USD';
    var per = {year: '/yr', month: '/mo', week: '/wk', day: '/day', hour: '/hr'};
    var symbol = '$';
    try { symbol = (new Intl.NumberFormat('en', {style: 'currency', currency: currency, currencyDisplay: 'narrowSymbol'}).formatToParts(1).filter(function (x) { return x.type === 'currency'; })[0] || {}).value || currency + ' '; } catch (e) { symbol = currency + ' '; }
    function short(v) {
      var n = parseFloat(String(v).replace(/[^0-9.]/g, ''));
      if (!(n > 0)) { return ''; }
      if (n >= 1000) { var k = n / 1000; return symbol + (k >= 100 || k % 1 === 0 ? Math.round(k) : k.toFixed(1).replace(/\.0$/, '')) + 'k'; }
      return symbol + n.toLocaleString('en');
    }
    function val(name) { var f = form.elements[name]; return f ? String(f.value || '').trim() : ''; }
    function set(k, text, fallback) { var n = p(k); if (!n) { return; } n.textContent = text || fallback || ''; n.classList.toggle('is-placeholder', !text && !!fallback); }
    function draw() {
      var company = val('company_name');
      set('title', val('title'), 'Job title');
      set('company', company, 'Your company');
      var where = (form.querySelector('input[name="workplace"]:checked') || {}).value || 'onsite';
      var place = [val('city'), val('region'), val('country')].filter(Boolean).join(', ');
      set('place', where === 'remote' ? 'Remote' + (place ? ' · ' + place : '') : where === 'hybrid' ? 'Hybrid' + (place ? ' · ' + place : '') : place, 'Location');
      var types = p('types');
      while (types.firstChild) { types.removeChild(types.firstChild); }
      Array.prototype.forEach.call(form.querySelectorAll('input[name="job_type"]:checked'), function (c) {
        types.appendChild(el('span', 'tag', (c.parentNode.textContent || '').trim()));
      });
      var lo = short(val('salary_min')), hi = short(val('salary_max')), suffix = per[val('salary_period')] || '';
      set('salary', lo && hi ? lo + '-' + hi.replace(symbol, '') + suffix : (lo || hi) ? (lo ? 'From ' + lo : 'Up to ' + hi) + suffix : '');
      var m = p('mark'), logo = val('company_logo');
      if (/^https:\/\/\S+$/.test(logo)) {
        var img = el('img', 'mark'); img.alt = ''; img.src = logo; img.setAttribute('data-p', 'mark');
        img.addEventListener('error', function () { img.replaceWith(m); });
        m.replaceWith(img);
      } else if (company) {
        var t = el('span', 'mark mark-text', initials(company));
        t.style.setProperty('--h', String(hue(company)));
        t.setAttribute('data-p', 'mark'); t.setAttribute('aria-hidden', 'true');
        m.replaceWith(t);
      }
    }
    form.addEventListener('input', draw);
    form.addEventListener('change', draw);
    draw();
  }

  function header() {
    var hd = document.querySelector('[data-header]');
    if (hd) { var on = function () { hd.classList.toggle('scrolled', window.scrollY > 8); }; window.addEventListener('scroll', on, {passive: true}); on(); }
    var m = document.querySelector('.menu'), nav = document.getElementById('nav');
    if (m && nav) { m.addEventListener('click', function () { var o = nav.classList.toggle('open'); m.setAttribute('aria-expanded', o ? 'true' : 'false'); }); }
    var t = document.querySelector('[data-scheme-toggle]');
    if (t) {
      t.addEventListener('click', function () {
        var r = document.documentElement, now = r.getAttribute('data-scheme');
        var dark = now === 'dark' || (now === 'auto' && window.matchMedia('(prefers-color-scheme: dark)').matches);
        r.setAttribute('data-scheme', dark ? 'light' : 'dark');
        try { localStorage.setItem('vuuut-scheme', dark ? 'light' : 'dark'); } catch (e) { /* private mode */ }
      });
    }
  }

  // "Popular: Designer, Engineer, Remote" from the theme setting.
  function popular() {
    $$('[data-popular]').forEach(function (box) {
      var base = box.getAttribute('data-base') || '/jobs/';
      box.getAttribute('data-popular').split(',').map(function (s) { return s.trim(); }).filter(Boolean).slice(0, 6).forEach(function (term) {
        var a = el('a', '', term);
        a.href = /^remote$/i.test(term) ? base + '?workplace=remote' : base + '?q=' + encodeURIComponent(term);
        box.appendChild(a);
      });
    });
  }

  // ---- saving and the drawer --------------------------------------------
  function shortlist() {
    var drawer = document.querySelector('[data-shortlist]');
    var list = drawer && drawer.querySelector('[data-shortlist-list]');
    var empty = drawer && drawer.querySelector('[data-shortlist-empty]');
    var foot = drawer && drawer.querySelector('[data-shortlist-foot]');

    function mark(j) {
      var logo = j.logo || '';
      if (safeUrl(logo) || /^https:\/\//.test(logo)) { var img = el('img', 'mark'); img.src = logo; img.alt = ''; return img; }
      var m = el('span', 'mark mark-text', j.initials || '•');
      m.style.setProperty('--h', String(parseInt(j.hue, 10) || 150));
      m.setAttribute('aria-hidden', 'true');
      return m;
    }
    function paint() {
      $$('[data-shortlist-count]').forEach(function (c) { c.textContent = String(saved.length); });
      $$('.hd-saved').forEach(function (b) { b.classList.toggle('has-saved', saved.length > 0); b.setAttribute('aria-label', 'Shortlist, ' + saved.length + (saved.length === 1 ? ' saved job' : ' saved jobs')); });
      $$('[data-save]').forEach(function (b) {
        var on = has(b.getAttribute('data-save'));
        b.setAttribute('aria-pressed', on ? 'true' : 'false');
        var t = b.getAttribute('data-title') || 'this job';
        b.setAttribute('aria-label', (on ? 'Remove ' : 'Save ') + t + (on ? ' from' : ' to') + ' your shortlist');
      });
      if (!list) { return; }
      while (list.firstChild) { list.removeChild(list.firstChild); }
      saved.forEach(function (j) {
        var url = safeUrl(j.url);
        if (!url) { return; }
        var row = el('div', 'saved-item');
        var a = el('a', 'saved-link');
        a.href = url;
        a.appendChild(mark(j));
        var text = el('span', 'saved-text');
        text.appendChild(el('b', '', j.title || 'Saved job'));
        var sub = el('span', '', [j.company, j.place].filter(Boolean).join(', '));
        text.appendChild(sub);
        if (j.salary) { text.appendChild(el('span', 'salary', j.salary)); }
        a.appendChild(text);
        row.appendChild(a);
        var rm = el('button', 'ib saved-rm');
        rm.type = 'button';
        rm.setAttribute('aria-label', 'Remove ' + (j.title || 'this job'));
        rm.innerHTML = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18"/></svg>';
        rm.addEventListener('click', function () { saved = saved.filter(function (x) { return x.url !== j.url; }); store(saved); paint(); });
        row.appendChild(rm);
        list.appendChild(row);
      });
      if (empty) { empty.hidden = saved.length > 0; }
      if (foot) { foot.hidden = saved.length === 0; }
    }

    document.addEventListener('click', function (e) {
      var b = e.target.closest('[data-save]');
      if (!b) { return; }
      e.preventDefault();
      var url = b.getAttribute('data-save');
      if (!safeUrl(url)) { return; }
      if (has(url)) {
        saved = saved.filter(function (j) { return j.url !== url; });
      } else {
        saved.unshift({url: url, title: b.getAttribute('data-title'), company: b.getAttribute('data-company'), salary: b.getAttribute('data-salary'),
          place: b.getAttribute('data-place'), logo: b.getAttribute('data-logo'), initials: b.getAttribute('data-initials'), hue: b.getAttribute('data-hue')});
        b.classList.remove('just-saved'); void b.offsetWidth; b.classList.add('just-saved');
      }
      store(saved);
      paint();
    });
    window.addEventListener('storage', function (e) { if (e.key === KEY) { saved = load(); paint(); } });

    if (drawer && typeof drawer.showModal === 'function') {
      $$('[data-shortlist-open]').forEach(function (b) { b.addEventListener('click', function () { paint(); drawer.showModal(); }); });
      $$('[data-shortlist-close]', drawer).forEach(function (b) { b.addEventListener('click', function () { drawer.close(); }); });
      drawer.addEventListener('click', function (e) { if (e.target === drawer) { drawer.close(); } });
      var clear = drawer.querySelector('[data-shortlist-clear]');
      if (clear) { clear.addEventListener('click', function () { saved = []; store(saved); paint(); }); }
    } else {
      $$('[data-shortlist-open]').forEach(function (b) { b.hidden = true; });
    }
    paint();
  }

  // ---- the phone apply bar on a job --------------------------------------
  function applyBar() {
    var bar = document.querySelector('[data-applybar]'), panel = document.querySelector('[data-panel]');
    var form = document.getElementById('apply');
    if (!bar || !panel || !('IntersectionObserver' in window)) { return; }
    var seen = {panel: true, form: false};
    function update() { bar.hidden = seen.panel || seen.form || window.scrollY < 300; }
    new IntersectionObserver(function (es) { es.forEach(function (en) { seen[en.target === panel ? 'panel' : 'form'] = en.isIntersecting; }); update(); }, {threshold: 0.05}).observe(panel);
    if (form) { new IntersectionObserver(function (es) { es.forEach(function (en) { seen.form = en.isIntersecting; }); update(); }, {threshold: 0.05}).observe(form); }
    window.addEventListener('scroll', update, {passive: true});
  }
})();
