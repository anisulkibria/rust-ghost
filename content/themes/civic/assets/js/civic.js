/* Civic — the small amount of behaviour a public-service site needs.
 *
 * Everything here improves a page that already works without it: the seal
 * and rosettes are drawn, search suggests as you type, office hours become
 * "Open now", deadlines become "in 6 days". Strings are placed with
 * textContent only.
 */
(function () {
  'use strict';

  var doc = document, root = doc.documentElement, body = doc.body;
  var $ = function (s, c) { return (c || doc).querySelector(s); };
  var $$ = function (s, c) { return Array.prototype.slice.call((c || doc).querySelectorAll(s)); };
  var NS = 'http://www.w3.org/2000/svg';

  /* -------------------------------------------------------- guilloché --
   * Security-print rosettes: bands of sine waves, each line a little out of
   * phase with the next, so they cross into ribbons as on a banknote.
   * [inner, outer, waves, lobes, lines, stroke] as fractions of the radius. */
  var ROSETTES = {
    big: { size: 600, bands: [[0.86, 0.99, 72, 0, 14, 0.45], [0.60, 0.83, 48, 12, 18, 0.45], [0.36, 0.58, 32, 8, 18, 0.45], [0.16, 0.33, 24, 0, 14, 0.4]] },
    seal: { size: 120, bands: [[0.62, 0.98, 24, 0, 9, 0.35], [0.12, 0.56, 16, 4, 10, 0.3]] }
  };
  function rosette(el) {
    var spec = ROSETTES[el.getAttribute('data-guilloche')] || ROSETTES.big;
    var size = spec.size, c = size / 2;
    var svg = doc.createElementNS(NS, 'svg');
    svg.setAttribute('viewBox', '0 0 ' + size + ' ' + size);
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    var g = doc.createElementNS(NS, 'g');
    g.setAttribute('fill', 'none');
    g.setAttribute('stroke', 'currentColor');
    spec.bands.forEach(function (b) {
      var r0 = b[0] * c, r1 = b[1] * c, mid = (r0 + r1) / 2, amp = (r1 - r0) / 2, k = b[2], m = b[3], n = b[4];
      var steps = Math.max(240, k * 12);
      for (var i = 0; i < n; i++) {
        var ph = i / n * Math.PI, d = '';
        for (var s = 0; s <= steps; s++) {
          var t = s / steps * 2 * Math.PI;
          var env = m ? 0.55 + 0.45 * Math.cos(m * t) : 1;
          var r = mid + amp * env * Math.sin(k * t + ph) + (m ? amp * 0.25 * (1 - env) : 0);
          d += (s ? 'L' : 'M') + (c + r * Math.cos(t)).toFixed(1) + ' ' + (c + r * Math.sin(t)).toFixed(1);
        }
        var p = doc.createElementNS(NS, 'path');
        p.setAttribute('d', d + 'Z');
        p.setAttribute('stroke-width', b[5]);
        g.appendChild(p);
      }
    });
    svg.appendChild(g);
    el.appendChild(svg);
  }
  // Large rosettes are decoration: draw them when the browser is idle.
  $$('[data-guilloche="seal"]').forEach(rosette);
  var later = window.requestIdleCallback || function (f) { return setTimeout(f, 60); };
  later(function () { $$('[data-guilloche]:not([data-guilloche="seal"])').forEach(rosette); });

  /* ---------------------------------------------------------- toggles -- */
  function setOpen(btn, open) {
    var panel = doc.getElementById(btn.getAttribute('data-toggle'));
    if (!panel) return;
    btn.setAttribute('aria-expanded', open ? 'true' : 'false');
    panel.hidden = !open;
  }
  $$('[data-toggle]').forEach(function (btn) {
    btn.addEventListener('click', function (e) {
      e.stopPropagation();
      setOpen(btn, btn.getAttribute('aria-expanded') !== 'true');
    });
  });
  // The accessibility panel closes on Escape and on a click elsewhere.
  var a11yBtn = $('[data-toggle="a11y-panel"]');
  if (a11yBtn) {
    doc.addEventListener('click', function (e) {
      if (!e.target.closest('[data-a11y]')) setOpen(a11yBtn, false);
    });
    doc.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && a11yBtn.getAttribute('aria-expanded') === 'true') { setOpen(a11yBtn, false); a11yBtn.focus(); }
    });
  }

  /* -------------------------------------------- text size and contrast -- */
  var KEY = 'civic-a11y';
  function prefs() { try { return JSON.parse(localStorage.getItem(KEY) || '{}'); } catch (e) { return {}; } }
  function save(p) { try { localStorage.setItem(KEY, JSON.stringify(p)); } catch (e) {} }
  function sync() {
    var p = prefs();
    $$('[data-size]', $('.a11y-panel') || doc.createElement('div')).forEach(function (b) { b.setAttribute('aria-pressed', (b.getAttribute('data-size') === (p.size || '')) ? 'true' : 'false'); });
    $$('[data-contrast]').forEach(function (b) { b.setAttribute('aria-pressed', (b.getAttribute('data-contrast') === (p.contrast || '')) ? 'true' : 'false'); });
  }
  $$('.a11y-panel [data-size]').forEach(function (b) {
    b.addEventListener('click', function () {
      var p = prefs(); p.size = b.getAttribute('data-size'); save(p);
      if (p.size) root.setAttribute('data-size', p.size); else root.removeAttribute('data-size');
      sync();
    });
  });
  $$('.a11y-panel [data-contrast]').forEach(function (b) {
    b.addEventListener('click', function () {
      var p = prefs(); p.contrast = b.getAttribute('data-contrast'); save(p);
      if (p.contrast) root.setAttribute('data-contrast', 'high'); else root.removeAttribute('data-contrast');
      sync();
    });
  });
  sync();

  /* ------------------------------------------------------------- menu -- */
  var burger = $('[data-burger]'), bar = $('[data-bar]');
  if (burger && bar) {
    burger.addEventListener('click', function () {
      var open = !bar.classList.contains('is-open');
      bar.classList.toggle('is-open', open);
      burger.setAttribute('aria-expanded', open ? 'true' : 'false');
    });
  }
  $$('.bar [data-drop] > a').forEach(function (a) {
    var li = a.parentNode;
    a.addEventListener('click', function (e) {
      // The first press opens the sub-menu; the parent page is in it too.
      if (!li.classList.contains('is-open')) {
        e.preventDefault();
        $$('.bar [data-drop].is-open').forEach(function (x) { if (x !== li) { x.classList.remove('is-open'); x.firstElementChild.setAttribute('aria-expanded', 'false'); } });
        li.classList.add('is-open');
        a.setAttribute('aria-expanded', 'true');
      }
    });
    li.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') { li.classList.remove('is-open'); a.setAttribute('aria-expanded', 'false'); a.focus(); }
    });
  });
  doc.addEventListener('click', function (e) {
    if (!e.target.closest('[data-drop]')) $$('.bar [data-drop].is-open').forEach(function (x) { x.classList.remove('is-open'); x.firstElementChild.setAttribute('aria-expanded', 'false'); });
  });

  /* ------------------------------------------------------------ alert -- */
  var alertBox = $('[data-alert]');
  if (alertBox) {
    var seen = [];
    try { seen = JSON.parse(localStorage.getItem('civic-alerts') || '[]'); } catch (e) {}
    if (seen.indexOf(alertBox.getAttribute('data-alert')) !== -1) alertBox.hidden = true;
    var x = $('[data-alert-close]', alertBox);
    if (x) x.addEventListener('click', function () {
      seen.push(alertBox.getAttribute('data-alert'));
      try { localStorage.setItem('civic-alerts', JSON.stringify(seen.slice(-20))); } catch (e) {}
      alertBox.hidden = true;
    });
  }

  /* --------------------------------------------- time in the site's zone -- */
  var tz = body.getAttribute('data-tz') || undefined;
  var DAYS = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];
  var DAY_NAMES = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
  /** Now in the site's time zone: { day: 0–6, min: minutes since midnight, ymd }. */
  function here() {
    var d = new Date(), parts = {};
    try {
      new Intl.DateTimeFormat('en-GB', { timeZone: tz, weekday: 'short', year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })
        .formatToParts(d).forEach(function (p) { parts[p.type] = p.value; });
    } catch (e) {
      parts = { weekday: d.toDateString().slice(0, 3), year: d.getFullYear(), month: ('0' + (d.getMonth() + 1)).slice(-2), day: ('0' + d.getDate()).slice(-2), hour: d.getHours(), minute: d.getMinutes() };
    }
    return { day: DAYS.indexOf(String(parts.weekday).slice(0, 3).toLowerCase()), min: (+parts.hour % 24) * 60 + (+parts.minute), ymd: parts.year + '-' + parts.month + '-' + parts.day };
  }
  function clock(min) {
    var h = Math.floor(min / 60), m = min % 60;
    var label = ((h + 11) % 12 + 1) + (m ? ':' + ('0' + m).slice(-2) : '') + (h < 12 ? ' am' : ' pm');
    return min === 720 ? 'noon' : label;
  }
  /** "Sun-Thu 09:00-17:00; Sat 10:00-13:00" → { 0: [[540,1020]], … }. */
  function parseHours(text) {
    var week = {};
    (text || '').split(/[;,\n]/).forEach(function (part) {
      var m = part.trim().toLowerCase().match(/^([a-z]{3})[a-z]*(?:\s*[-–]\s*([a-z]{3})[a-z]*)?\s+(\d{1,2})[:.]?(\d{2})?\s*[-–]\s*(\d{1,2})[:.]?(\d{2})?$/);
      if (!m) return;
      var a = DAYS.indexOf(m[1]), b = m[2] ? DAYS.indexOf(m[2]) : a;
      if (a < 0 || b < 0) return;
      var span = [(+m[3]) * 60 + (+(m[4] || 0)), (+m[5]) * 60 + (+(m[6] || 0))];
      for (var i = a, n = 0; n < 7; i = (i + 1) % 7, n++) {
        (week[i] = week[i] || []).push(span);
        if (i === b) break;
      }
    });
    return week;
  }
  /** "Sun-Thu 09:00-17:00" → "Sunday to Thursday, 9 am to 5 pm"; text it cannot read stays as written. */
  function sayHours(text) {
    var out = [];
    (text || '').split(/[;,\n]/).forEach(function (part) {
      var m = part.trim().toLowerCase().match(/^([a-z]{3})[a-z]*(?:\s*[-–]\s*([a-z]{3})[a-z]*)?\s+(\d{1,2})[:.]?(\d{2})?\s*[-–]\s*(\d{1,2})[:.]?(\d{2})?$/);
      if (!m || DAYS.indexOf(m[1]) < 0) { out = null; return; }
      if (!out) return;
      var days = DAY_NAMES[DAYS.indexOf(m[1])] + (m[2] && DAYS.indexOf(m[2]) >= 0 ? ' to ' + DAY_NAMES[DAYS.indexOf(m[2])] : '');
      out.push(days + ', ' + clock((+m[3]) * 60 + (+(m[4] || 0))) + ' to ' + clock((+m[5]) * 60 + (+(m[6] || 0))));
    });
    return out && out.length ? out.join('; ') : null;
  }
  $$('[data-hours-text]').forEach(function (el) {
    var said = sayHours(el.textContent);
    if (said) el.textContent = said;
  });
  var openRow = $('[data-open]');
  if (openRow) {
    var week = parseHours(body.getAttribute('data-hours'));
    if (Object.keys(week).length) {
      var now = here(), state = $('[data-open-state]', openRow), detail = $('[data-open-detail]', openRow);
      var today = week[now.day] || [], open = null;
      today.forEach(function (s) { if (now.min >= s[0] && now.min < s[1]) open = s; });
      if (open) {
        openRow.classList.add('is-open');
        state.textContent = 'Open now';
        detail.textContent = 'Until ' + clock(open[1]) + ' today';
      } else {
        openRow.classList.add('is-closed');
        state.textContent = 'Closed now';
        // the next opening: later today, or the next day with hours
        var next = null;
        today.forEach(function (s) { if (!next && now.min < s[0]) next = { d: 0, s: s }; });
        for (var k = 1; !next && k <= 7; k++) { var w = week[(now.day + k) % 7]; if (w && w.length) next = { d: k, s: w[0] }; }
        if (next) detail.textContent = 'Opens ' + (next.d === 0 ? 'today' : next.d === 1 ? 'tomorrow' : DAY_NAMES[(now.day + next.d) % 7]) + ' at ' + clock(next.s[0]);
      }
    }
  }
  var todayEl = $('[data-today]');
  if (todayEl) {
    try { todayEl.textContent = new Intl.DateTimeFormat(root.lang || 'en-GB', { timeZone: tz, weekday: 'long', day: 'numeric', month: 'long' }).format(new Date()); } catch (e) {}
  }

  /* --------------------------------------------------------- deadlines -- */
  function days(fromYmd, toYmd) { return Math.round((Date.parse(toYmd + 'T00:00:00Z') - Date.parse(fromYmd + 'T00:00:00Z')) / 864e5); }
  var nowYmd = here().ymd;
  $$('[data-deadline]').forEach(function (el) {
    var due = el.getAttribute('data-deadline');
    if (!/^\d{4}-\d{2}-\d{2}$/.test(due)) return;
    var left = days(nowYmd, due);
    if (left < 0) return;
    var words = left === 0 ? 'today' : left === 1 ? 'tomorrow' : 'in ' + left + ' days';
    if (left <= 7) el.classList.add('is-soon');
    if (el.hasAttribute('data-left')) { el.textContent = left === 0 ? 'Last day today' : left + (left === 1 ? ' day' : ' days') + ' left'; return; }
    var target = $('.call-t', el) || el;
    var tag = doc.createElement('span');
    tag.className = 'left';
    tag.textContent = ' (' + words + ')';
    target.appendChild(tag);
    var posted = el.getAttribute('data-posted');
    if (posted && /^\d{4}-\d{2}-\d{2}/.test(posted)) {
      var whole = Math.max(1, days(posted.slice(0, 10), due)), used = Math.min(1, Math.max(0.04, days(posted.slice(0, 10), nowYmd) / whole));
      requestAnimationFrame(function () { el.style.setProperty('--used', (used * 100).toFixed(1) + '%'); });
    }
  });

  /* --------------------------------------------------- search as you type --
   * The homepage's question asks the site's own search (/search/api/) and
   * lists services and pages first. Enter goes to the highlighted result;
   * "Search everything" opens the full search. */
  var ask = $('[data-ask]');
  if (ask) {
    var input = $('input', ask), list = $('.ask-list', ask), status = $('[data-ask-status]', ask);
    var base = (ask.getAttribute('action') || '/').replace(/\/$/, '');
    var timer = null, seq = 0, active = -1, items = [];
    var KIND = { page: 'Page', post: 'News', tag: 'Topic', author: 'Person' };
    // The full search is the site's own overlay; the header's button opens it.
    var openFull = function () {
      var b = $('.hd [data-ghost-search]');
      if (b) b.click(); else location.hash = '#/search';
    };
    var mark = function (text, ranges) {
      var frag = doc.createDocumentFragment(), chars = Array.from(text || ''), at = 0;
      (ranges || []).forEach(function (r) {
        if (r[0] < at || r[1] > chars.length) return;
        if (r[0] > at) frag.appendChild(doc.createTextNode(chars.slice(at, r[0]).join('')));
        var m = doc.createElement('mark'); m.textContent = chars.slice(r[0], r[1]).join(''); frag.appendChild(m);
        at = r[1];
      });
      if (at < chars.length) frag.appendChild(doc.createTextNode(chars.slice(at).join('')));
      return frag;
    };
    var close = function () { list.hidden = true; input.setAttribute('aria-expanded', 'false'); input.removeAttribute('aria-activedescendant'); active = -1; };
    var highlight = function (i) {
      var lis = $$('li[role="option"]', list);
      lis.forEach(function (li, n) { li.setAttribute('aria-selected', n === i ? 'true' : 'false'); });
      active = i;
      if (lis[i]) { input.setAttribute('aria-activedescendant', lis[i].id); lis[i].scrollIntoView({ block: 'nearest' }); }
    };
    var draw = function (q, results) {
      list.textContent = '';
      items = results.slice(0, 7);
      // pages (services) before news
      items.sort(function (a, b) { return (a.kind === 'page' ? 0 : 1) - (b.kind === 'page' ? 0 : 1); });
      items.forEach(function (r, i) {
        var li = doc.createElement('li'), a = doc.createElement('a'), k = doc.createElement('i'), t = doc.createElement('b');
        li.id = 'ask-o' + i; li.setAttribute('role', 'option'); li.setAttribute('aria-selected', 'false');
        a.href = r.url; a.tabIndex = -1;
        k.textContent = KIND[r.kind] || 'Result'; k.className = 'k-' + r.kind;
        t.appendChild(mark(r.title, r.titleMarks));
        a.appendChild(k); a.appendChild(t);
        if (r.excerpt) { var s = doc.createElement('span'); s.appendChild(mark(r.excerpt, r.marks)); a.appendChild(s); }
        li.appendChild(a); list.appendChild(li);
      });
      if (!items.length) {
        var none = doc.createElement('li'); none.className = 'ask-none';
        none.textContent = 'Nothing matches “' + q + '”. Try a shorter word, or call the helpline.';
        list.appendChild(none);
      }
      var all = doc.createElement('li'), aa = doc.createElement('a');
      all.className = 'ask-all'; all.id = 'ask-o' + items.length; all.setAttribute('role', 'option'); all.setAttribute('aria-selected', 'false');
      aa.href = '#/search'; aa.tabIndex = -1; aa.textContent = 'Search everything on the site';
      aa.addEventListener('click', function (e) { e.preventDefault(); close(); openFull(); });
      all.appendChild(aa); list.appendChild(all);
      list.hidden = false; input.setAttribute('aria-expanded', 'true');
      status.textContent = items.length ? items.length + (items.length === 1 ? ' suggestion' : ' suggestions') : 'No suggestions';
      active = -1;
    };
    input.addEventListener('input', function () {
      clearTimeout(timer);
      var q = input.value.trim();
      if (q.length < 2) { close(); return; }
      timer = setTimeout(function () {
        var my = ++seq;
        fetch(base + '/search/api/?q=' + encodeURIComponent(q), { credentials: 'omit' })
          .then(function (r) { return r.ok ? r.json() : { results: [] }; })
          .then(function (j) { if (my === seq) draw(q, j.results || []); })
          .catch(function () { if (my === seq) draw(q, []); });
      }, 160);
    });
    input.addEventListener('keydown', function (e) {
      var n = $$('li[role="option"]', list).length;
      if (e.key === 'ArrowDown' && n) { e.preventDefault(); if (list.hidden) { list.hidden = false; } highlight((active + 1) % n); }
      else if (e.key === 'ArrowUp' && n) { e.preventDefault(); highlight((active - 1 + n) % n); }
      else if (e.key === 'Escape') { close(); }
    });
    ask.addEventListener('submit', function (e) {
      e.preventDefault();
      var lis = $$('li[role="option"] a', list);
      var pick = active >= 0 ? lis[active] : (items.length ? lis[0] : null);
      if (pick && !list.hidden) { pick.click(); if (pick.getAttribute('href') !== '#/search') location.href = pick.href; return; }
      openFull();
    });
    doc.addEventListener('click', function (e) { if (!ask.contains(e.target)) close(); });
  }

  /* ------------------------------------------------------ On this page -- */
  var toc = $('[data-toc]'), src = $('[data-toc-source]');
  if (toc && src) {
    var hs = $$('h2', src);
    if (hs.length >= 2) {
      var ol = $('ol', toc), links = [];
      hs.forEach(function (h, i) {
        if (!h.id) h.id = 'part-' + (i + 1) + '-' + (h.textContent || '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 40);
        var li = doc.createElement('li'), a = doc.createElement('a');
        a.href = '#' + h.id; a.textContent = h.textContent;
        li.appendChild(a); ol.appendChild(li); links.push(a);
      });
      toc.hidden = false;
      if ('IntersectionObserver' in window) {
        var io = new IntersectionObserver(function (es) {
          es.forEach(function (en) {
            if (en.isIntersecting) links.forEach(function (a) { a.classList.toggle('is-here', a.getAttribute('href') === '#' + en.target.id); });
          });
        }, { rootMargin: '0px 0px -70% 0px' });
        hs.forEach(function (h) { io.observe(h); });
      }
    }
  }

  /* ------------------------------------------ narrow the list of services -- */
  var fl = $('[data-filter-list]');
  if (fl) {
    var fi = $('[data-filter-input]', fl), count = $('[data-filter-count]', fl), empty = $('[data-filter-empty]', fl);
    var norm = function (s) { return (s || '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, ''); };
    var all = $$('[data-filter-item]', fl);
    fi.addEventListener('input', function () {
      var words = norm(fi.value).split(/\s+/).filter(Boolean), shown = 0;
      all.forEach(function (li) {
        var text = norm(li.textContent), ok = words.every(function (w) { return text.indexOf(w) !== -1; });
        li.hidden = !ok; if (ok) shown++;
      });
      $$('[data-filter-group]', fl).forEach(function (g) { g.hidden = !$$('[data-filter-item]:not([hidden])', g).length; });
      count.textContent = words.length ? (shown === 1 ? '1 service' : shown + ' services') + ' match' + (shown === 1 ? 'es' : '') : '';
      empty.hidden = shown !== 0;
    });
  }

  /* ------------------------------------------------- print, copy, top -- */
  $$('[data-print]').forEach(function (b) { b.addEventListener('click', function () { window.print(); }); });
  $$('[data-copy]').forEach(function (b) {
    b.addEventListener('click', function () {
      var label = $('span', b) || b;
      var done = function () { label.textContent = 'Link copied'; setTimeout(function () { label.textContent = 'Copy link'; }, 2400); };
      if (navigator.clipboard) navigator.clipboard.writeText(location.href).then(done, function () {}); else done();
    });
  });
  $$('[data-top]').forEach(function (a) {
    a.addEventListener('click', function (e) { e.preventDefault(); window.scrollTo({ top: 0, behavior: 'smooth' }); var s = $('.skip'); if (s) s.focus({ preventScroll: true }); });
  });
})();
