/* Sundial: everything that makes time readable at a glance.
 *
 * - the date rail (homepage): the next fourteen days with a tick per event
 * - agenda rows grouped by day, with Today marked, and calendar filters
 * - live "starts in…" countdowns and the "has taken place" note
 * - the subscribe sheet (also takes over Vuuut's own Subscribe link)
 * - the phone buy bar on an event, shown until the ticket form is in view
 * - header, menu and light/dark
 *
 * Every page works without it: rows are links, forms post, feeds download. */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function $$(sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) { e.className = cls; } if (text != null) { e.textContent = text; } return e; }

  // The site's timezone decides what "today" is; the reader's is the fallback.
  var TZ = document.documentElement.getAttribute('data-tz') || undefined;
  function ymd(date) {
    try { return new Intl.DateTimeFormat('en-CA', {timeZone: TZ, year: 'numeric', month: '2-digit', day: '2-digit'}).format(date); } catch (e) { TZ = undefined; return new Intl.DateTimeFormat('en-CA', {year: 'numeric', month: '2-digit', day: '2-digit'}).format(date); }
  }
  function addDays(key, n) {
    var d = new Date(key + 'T12:00:00Z');
    d.setUTCDate(d.getUTCDate() + n);
    return d.toISOString().slice(0, 10);
  }
  var TODAY = ymd(new Date());
  var TOMORROW = addDays(TODAY, 1);

  ready(function () {
    header();
    agenda();
    slider();
    tiles();
    rail();
    dial();
    chips();
    countdowns();
    subscribe();
    eventPage();
    jumpToDay();
  });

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

  // Rows of one day share a single date; the first carries the day's anchor.
  // Lists that span months (and aren't already split by month) get a month
  // line wherever the month changes, so a lone "2 Sat" is never ambiguous.
  function group(list) {
    var prev = null, prevMonth = null;
    var split = !list.closest('.month-group');
    $$('.agenda-month', list).forEach(function (m) { list.removeChild(m); });
    var thisMonth = new Intl.DateTimeFormat('en-GB', {month: 'long', year: 'numeric', timeZone: 'UTC'}).format(new Date(TODAY + 'T12:00:00Z'));
    $$('.row', list).forEach(function (row) {
      if (row.classList.contains('is-hidden')) { return; }
      var d = row.getAttribute('data-date'), m = row.getAttribute('data-month');
      if (split && m && m !== prevMonth && (prevMonth !== null || m !== thisMonth)) {
        list.insertBefore(el('div', 'agenda-month', m), row);
      }
      row.classList.toggle('same-day', d === prev);
      prev = d; prevMonth = m;
    });
  }
  function agenda() {
    $$('[data-agenda]').forEach(function (list) {
      $$('.row', list).forEach(function (row) {
        var d = row.getAttribute('data-date');
        if (!row.id && !document.getElementById('day-' + d)) { row.id = 'day-' + d; }
        var wd = row.querySelector('.row-date span');
        if (d === TODAY) { row.classList.add('is-today'); if (wd) { wd.textContent = 'Today'; } }
        else if (d === TOMORROW && wd) { wd.textContent = 'Tmrw'; wd.title = 'Tomorrow'; }
      });
      group(list);
    });
  }

  function chips() {
    var box = document.querySelector('[data-chips]');
    var list = document.querySelector('.agenda-sec [data-agenda]');
    if (!box || !list) { return; }
    var empty = document.querySelector('[data-agenda-empty]');
    box.addEventListener('click', function (e) {
      var b = e.target.closest('button[data-filter]');
      if (!b) { return; }
      var f = b.getAttribute('data-filter');
      $$('button', box).forEach(function (x) { var on = x === b; x.classList.toggle('on', on); x.setAttribute('aria-pressed', on ? 'true' : 'false'); });
      var shown = 0;
      $$('.row', list).forEach(function (row) {
        var hide = !!f && row.getAttribute('data-cal') !== f;
        row.classList.toggle('is-hidden', hide);
        if (!hide) { shown++; }
      });
      group(list);
      if (empty) { empty.hidden = shown > 0; }
    });
  }

  function rail() {
    var ol = document.querySelector('[data-rail]');
    var tpl = document.querySelector('template[data-rail-data]');
    if (!ol || !tpl) { return; }
    var byDay = {};
    $$('i', tpl.content).forEach(function (i) {
      var d = i.getAttribute('data-d');
      (byDay[d] = byDay[d] || []).push({tint: i.getAttribute('data-t'), url: i.getAttribute('data-u'), title: i.getAttribute('data-n'), time: i.getAttribute('data-h'), off: i.hasAttribute('data-x'),
        start: Date.parse(i.getAttribute('data-s')), end: Date.parse(i.getAttribute('data-e')), place: (i.getAttribute('data-p') || '').trim(), day: d});
    });
    today(byDay);
    var events = ol.getAttribute('data-events') || '/events/';
    var fmtWd = new Intl.DateTimeFormat(undefined, {weekday: 'short', timeZone: 'UTC'});
    var fmtLong = new Intl.DateTimeFormat(undefined, {weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC'});
    var fmtMon = new Intl.DateTimeFormat(undefined, {month: 'short', timeZone: 'UTC'});
    for (var n = 0; n < 14; n++) {
      var key = addDays(TODAY, n);
      var date = new Date(key + 'T12:00:00Z');
      var dom = date.getUTCDate(), dow = date.getUTCDay();
      var list = byDay[key] || [];
      var li = el('li');
      if (dom === 1 && n > 0) { li.className = 'mon'; }
      var cell = el(list.length ? 'a' : 'div', 'rd' + (key === TODAY ? ' is-today' : '') + (dow === 0 || dow === 6 ? ' is-weekend' : ''));
      if (n === 0 || dom === 1) { cell.appendChild(el('span', 'rd-mon', fmtMon.format(date))); }
      cell.appendChild(el('span', 'rd-wd', key === TODAY ? 'Today' : fmtWd.format(date)));
      cell.appendChild(el('span', 'rd-num', String(dom)));
      var label = fmtLong.format(date) + ': ';
      if (list.length) {
        cell.href = document.getElementById('day-' + key) ? '#day-' + key : events + '#day-' + key;
        var ticks = el('span', 'rd-ticks');
        list.slice(0, 4).forEach(function (ev) { ticks.appendChild(el('i', 'tint-' + ev.tint + (ev.off ? ' x' : ''))); });
        if (list.length > 4) { ticks.appendChild(el('em', '', '+' + (list.length - 4))); }
        cell.appendChild(ticks);
        cell.sundialDay = {label: fmtLong.format(date), events: list};
        cell.setAttribute('aria-label', label + list.length + (list.length === 1 ? ' event, ' + list[0].title : ' events'));
      } else {
        cell.appendChild(el('span', 'rd-none'));
        cell.setAttribute('aria-label', label + 'nothing on');
      }
      li.appendChild(cell);
      li.style.setProperty('--n', String(n));
      ol.appendChild(li);
    }
    ol.hidden = false;
    railTip(ol);
    ol.classList.add('is-drawing');
    setTimeout(function () { ol.classList.remove('is-drawing'); }, 1600);
    ol.addEventListener('click', function (e) {
      var a = e.target.closest('a.rd');
      if (a && a.getAttribute('href').charAt(0) === '#') { flashDay(a.getAttribute('href').slice(1)); }
    });
    var prev = document.querySelector('[data-rail-prev]'), next = document.querySelector('[data-rail-next]');
    function ends() {
      if (prev) { prev.disabled = ol.scrollLeft < 4; }
      if (next) { next.disabled = ol.scrollLeft + ol.clientWidth > ol.scrollWidth - 4; }
      var nav = prev && prev.parentNode;
      if (nav) { nav.hidden = ol.scrollWidth <= ol.clientWidth + 4; }
    }
    if (prev) { prev.addEventListener('click', function () { ol.scrollBy({left: -ol.clientWidth * 0.8, behavior: 'smooth'}); }); }
    if (next) { next.addEventListener('click', function () { ol.scrollBy({left: ol.clientWidth * 0.8, behavior: 'smooth'}); }); }
    ol.addEventListener('scroll', ends, {passive: true});
    window.addEventListener('resize', ends);
    ends();
  }

  // The time at the venue, as hours since midnight (14.5 = 2:30 pm).
  function venueHours() {
    try {
      var parts = new Intl.DateTimeFormat('en-GB', {timeZone: TZ, hour: '2-digit', minute: '2-digit', hourCycle: 'h23'}).formatToParts(new Date());
      var get = function (t) { return parseInt((parts.filter(function (p) { return p.type === t; })[0] || {}).value, 10) || 0; };
      return get('hour') + get('minute') / 60;
    } catch (e) { var d = new Date(); return d.getHours() + d.getMinutes() / 60; }
  }

  // The dial: the sun sits on the arc where it is at the venue — rising on
  // the left at 6am, highest at noon, setting on the right at 6pm — and its
  // light falls on the panel from there. After dark a pale moon takes the
  // same path. The hand from the centre is the gnomon's line.
  function dial() {
    var svg = document.querySelector('.dial'), sun = svg && svg.querySelector('[data-sun]');
    var panel = document.querySelector('.hero-panel');
    if (!svg || !sun || !panel) { return; }
    function place() {
      var h = venueHours(), night = h < 6 || h >= 18;
      var along = ((night ? h - 18 + 24 : h - 6) % 24) / 12;     // 0 at rise, 1 at set
      var a = Math.PI * (1 - Math.min(1, Math.max(0, along)));
      var x = 500 + 440 * Math.cos(a), y = 500 - 440 * Math.sin(a);
      sun.setAttribute('cx', x.toFixed(1));
      sun.setAttribute('cy', y.toFixed(1));
      var hand = svg.querySelector('[data-gnomon]');
      if (hand) { hand.setAttribute('d', 'M500 500L' + x.toFixed(1) + ' ' + y.toFixed(1)); }
      svg.classList.toggle('is-night', night);
      var s = sun.getBoundingClientRect(), p = panel.getBoundingClientRect();
      if (p.width) {
        panel.style.setProperty('--sun-x', ((s.left + s.width / 2 - p.left) / p.width * 100).toFixed(1) + '%');
        panel.style.setProperty('--sun-y', ((s.top + s.height / 2 - p.top) / p.height * 100).toFixed(1) + '%');
      }
    }
    place();
    window.addEventListener('resize', place);
    setInterval(place, 60000);
  }

  // Today: what's on now and later today, or else what's next.
  function today(byDay) {
    var box = document.querySelector('[data-today]');
    if (!box) { return; }
    var list = box.querySelector('[data-today-list]'), clock = box.querySelector('[data-clock]'), label = box.querySelector('[data-today-label]');
    var fmtDay = new Intl.DateTimeFormat(undefined, {weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC'});
    var fmtShort = new Intl.DateTimeFormat(undefined, {weekday: 'short', day: 'numeric', month: 'short', timeZone: 'UTC'});
    var fmtClock;
    try { fmtClock = new Intl.DateTimeFormat(undefined, {hour: 'numeric', minute: '2-digit', timeZone: TZ}); } catch (e) { fmtClock = new Intl.DateTimeFormat(undefined, {hour: 'numeric', minute: '2-digit'}); }
    if (label) { label.textContent = 'Today, ' + fmtDay.format(new Date(TODAY + 'T12:00:00Z')); }
    function item(ev, when, now) {
      var a = el('a', 'today-item');
      a.href = ev.url;
      a.appendChild(el('span', 'today-when' + (now ? ' is-now' : ''), when));
      a.appendChild(el('span', 'today-title', ev.title));
      if (ev.place) { a.appendChild(el('span', 'today-place', ev.place)); }
      return a;
    }
    function draw() {
      var now = Date.now();
      if (clock) { clock.textContent = 'It’s ' + fmtClock.format(new Date()); }
      while (list.firstChild) { list.removeChild(list.firstChild); }
      var all = (byDay[TODAY] || []).filter(function (ev) { return !ev.off; });
      var left = all.filter(function (ev) { return isNaN(ev.end) || ev.end > now; });
      left.slice(0, 3).forEach(function (ev) {
        var on = ev.start <= now && now < ev.end;
        list.appendChild(item(ev, on ? 'Now' : ev.time, on));
      });
      if (!left.length) {
        list.appendChild(el('p', 'today-none', all.length ? 'That’s everything for today.' : 'Nothing on today.'));
        var next = Object.keys(byDay).sort().filter(function (d) { return d > TODAY; }).map(function (d) { return byDay[d].filter(function (ev) { return !ev.off; })[0]; }).filter(Boolean)[0];
        if (next) {
          list.appendChild(el('p', 'today-next', 'Next up'));
          list.appendChild(item(next, fmtShort.format(new Date(next.day + 'T12:00:00Z')) + ', ' + next.time, false));
        }
      } else if (left.length > 3) {
        list.appendChild(el('p', 'today-next', 'and ' + (left.length - 3) + ' more today'));
      }
      box.hidden = false;
    }
    draw();
    setInterval(draw, 30000);
  }

  // The hero slider: featured events (or the next one), one at a time.
  // Each slide card's bar fills while its slide shows and the next follows
  // when it's full; hovering or focusing the hero pauses it, and with
  // reduced motion it never moves on its own. Hidden slides are inert.
  function slider() {
    var hero = document.querySelector('[data-hero]');
    if (!hero) { return; }
    var box = hero.querySelector('[data-slides]');
    var slides = $$('.slide', box).filter(function (s) { return getComputedStyle(s.parentNode).display !== 'none'; });
    box.classList.add('is-ready');
    if (!slides.length) { return; }
    var section = hero.closest('.hero') || hero;
    var nav = hero.querySelector('[data-slide-nav]');
    var buttons = [], at = 0;
    function go(n) {
      at = (n + slides.length) % slides.length;
      slides.forEach(function (s, k) { var on = k === at; s.classList.toggle('is-active', on); s.inert = !on; s.setAttribute('aria-hidden', on ? 'false' : 'true'); });
      buttons.forEach(function (b, k) { b.setAttribute('aria-current', k === at ? 'true' : 'false'); });
    }
    if (nav) { buttons = $$('.sn', nav).slice(0, slides.length); }
    if (slides.length > 1 && buttons.length === slides.length) {
      nav.classList.add('is-ready');
      buttons.forEach(function (b, k) {
        b.addEventListener('click', function (e) { e.preventDefault(); go(k); });
      });
      if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
        section.classList.add('is-playing');
        nav.addEventListener('animationend', function (e) { if (e.target.closest('.sn') === buttons[at]) { go(at + 1); } });
        var pause = function () { section.classList.add('is-paused'); }, play = function () { section.classList.remove('is-paused'); };
        hero.addEventListener('mouseenter', pause);
        hero.addEventListener('mouseleave', play);
        hero.addEventListener('focusin', pause);
        hero.addEventListener('focusout', function (e) { if (!hero.contains(e.relatedTarget)) { play(); } });
        document.addEventListener('visibilitychange', function () { if (document.hidden) { pause(); } else { play(); } });
      }
    }
    go(0);
  }

  // Countdown tiles on hero slides: days, hours, minutes, seconds.
  function tiles() {
    var boxes = $$('[data-count]');
    if (!boxes.length) { return; }
    function pad(n) { return n < 10 ? '0' + n : String(n); }
    function tick() {
      var now = Date.now();
      boxes.forEach(function (box) {
        var s = Date.parse(box.getAttribute('data-count')), e = Date.parse(box.getAttribute('data-end'));
        var live = box.parentNode.querySelector('[data-count-now]');
        if (isNaN(s)) { return; }
        if (now >= (isNaN(e) ? s : e)) { box.hidden = true; if (live) { live.hidden = true; } return; }
        if (now >= s) { box.hidden = true; if (live) { live.hidden = false; } return; }
        var left = Math.floor((s - now) / 1000);
        var units = {d: Math.floor(left / 86400), h: pad(Math.floor(left % 86400 / 3600)), m: pad(Math.floor(left % 3600 / 60)), s: pad(left % 60)};
        $$('[data-unit]', box).forEach(function (b) { b.textContent = units[b.getAttribute('data-unit')]; });
        box.classList.add('is-live');
      });
    }
    tick();
    setInterval(tick, 1000);
  }

  // One tooltip for the whole rail. The rail scrolls sideways inside a
  // panel that clips, so a preview drawn inside a day gets cut off; this one
  // lives on <body>, sits above the day (below it if there's no room) and is
  // kept inside the window. Hover or keyboard focus opens it; leaving,
  // Escape, scrolling or resizing closes it.
  function railTip(ol) {
    var tip = el('div', 'rail-tip');
    tip.id = 'rail-tip';
    tip.setAttribute('role', 'tooltip');
    tip.hidden = true;
    document.body.appendChild(tip);
    var current = null;
    function hide() {
      tip.hidden = true;
      tip.classList.remove('is-below');
      if (current) { current.removeAttribute('aria-describedby'); current = null; }
    }
    function show(cell) {
      var day = cell.sundialDay;
      if (!day) { return; }
      if (current && current !== cell) { current.removeAttribute('aria-describedby'); }
      current = cell;
      while (tip.firstChild) { tip.removeChild(tip.firstChild); }
      tip.appendChild(el('p', 'rail-tip-day', day.label));
      day.events.slice(0, 4).forEach(function (ev) {
        var row = el('p', 'rail-tip-ev' + (ev.off ? ' is-off' : ''));
        row.appendChild(el('span', 'rail-tip-time', ev.off ? 'Cancelled' : ev.time));
        row.appendChild(el('span', 'rail-tip-title', ev.title));
        tip.appendChild(row);
      });
      if (day.events.length > 4) { tip.appendChild(el('p', 'rail-tip-more', 'and ' + (day.events.length - 4) + ' more')); }
      tip.hidden = false;
      cell.setAttribute('aria-describedby', 'rail-tip');
      var r = cell.getBoundingClientRect(), t = tip.getBoundingClientRect(), gap = 10, pad = 12;
      var below = r.top - t.height - gap < pad;
      var top = below ? r.bottom + gap : r.top - t.height - gap;
      var left = Math.min(Math.max(pad, r.left + r.width / 2 - t.width / 2), window.innerWidth - t.width - pad);
      tip.classList.toggle('is-below', below);
      tip.style.top = Math.round(top) + 'px';
      tip.style.left = Math.round(left) + 'px';
      tip.style.setProperty('--arrow-x', Math.round(r.left + r.width / 2 - left) + 'px');
    }
    if (window.matchMedia('(hover: hover)').matches) {
      ol.addEventListener('mouseover', function (e) { var a = e.target.closest('a.rd'); if (a) { show(a); } });
      ol.addEventListener('mouseleave', hide);
    }
    ol.addEventListener('focusin', function (e) { var a = e.target.closest('a.rd'); if (a) { show(a); } });
    ol.addEventListener('focusout', hide);
    ol.addEventListener('scroll', hide, {passive: true});
    window.addEventListener('scroll', hide, {passive: true});
    window.addEventListener('resize', hide);
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape') { hide(); } });
    ol.addEventListener('mouseover', function (e) { if (!e.target.closest('a.rd')) { hide(); } });
  }

  function flashDay(id) {
    var row = document.getElementById(id);
    if (!row) { return; }
    $$('.row[data-date="' + row.getAttribute('data-date') + '"]').forEach(function (r) { r.classList.remove('flash'); void r.offsetWidth; r.classList.add('flash'); });
  }
  function jumpToDay() {
    var h = window.location.hash.slice(1);
    if (!/^day-\d{4}-\d{2}-\d{2}$/.test(h)) { return; }
    var row = document.getElementById(h);
    if (!row) {
      // Nothing on that exact day in this list: go to the next day that has something.
      var want = h.slice(4);
      row = $$('.row[data-date]').filter(function (r) { return r.getAttribute('data-date') >= want; })[0];
      if (row) { row.scrollIntoView({block: 'start'}); }
    }
    if (row) { flashDay(row.id || h); row.classList.add('flash'); }
  }

  // "Starts in 2 days, 4 hours" / "Happening now"; every 30 seconds.
  function plural(n, one, many) { return n + ' ' + (n === 1 ? one : many); }
  function until(start, end) {
    var now = Date.now();
    if (now >= end) { return null; }
    if (now >= start) { return 'Happening now'; }
    var mins = Math.max(1, Math.round((start - now) / 60000));
    if (mins < 60) { return 'Starts in ' + plural(mins, 'minute', 'minutes'); }
    var hours = Math.floor(mins / 60), m = mins % 60;
    if (hours < 24) { return 'Starts in ' + plural(hours, 'hour', 'hours') + (hours < 3 && m ? ', ' + plural(m, 'minute', 'minutes') : ''); }
    var days = Math.floor(hours / 24), h = hours % 24;
    if (days < 7) { return 'Starts in ' + plural(days, 'day', 'days') + (h ? ', ' + plural(h, 'hour', 'hours') : ''); }
    return 'Starts in ' + plural(Math.round(hours / 24), 'day', 'days');
  }
  function countdowns() {
    var items = $$('[data-countdown]');
    if (!items.length) { return; }
    function tick() {
      items.forEach(function (n) {
        var s = Date.parse(n.getAttribute('data-countdown')), e = Date.parse(n.getAttribute('data-end'));
        if (isNaN(s)) { return; }
        var text = until(s, isNaN(e) ? s : e);
        if (text) { n.textContent = text; n.hidden = false; } else if (n.classList.contains('one-count')) { n.hidden = true; }
      });
    }
    tick();
    setInterval(tick, 30000);
  }

  // One sheet for every Subscribe button, including Vuuut's own toolbar link.
  function subscribe() {
    var sheet = document.querySelector('[data-subscribe-sheet]');
    if (!sheet || typeof sheet.showModal !== 'function') { return; }
    var input = sheet.querySelector('[data-feed-input]');
    document.addEventListener('click', function (e) {
      var t = e.target.closest('[data-subscribe]');
      if (!t) { return; }
      e.preventDefault();
      e.stopPropagation();
      var raw = t.getAttribute('data-feed') || (t.tagName === 'A' && t.getAttribute('href')) || sheet.getAttribute('data-feed');
      var feed = new URL(raw, window.location.href).href;
      var webcal = feed.replace(/^https?:/, 'webcal:');
      sheet.querySelector('[data-cal="google"]').href = 'https://calendar.google.com/calendar/r?cid=' + encodeURIComponent(webcal);
      sheet.querySelector('[data-cal="apple"]').href = webcal;
      sheet.querySelector('[data-cal="outlook"]').href = 'https://outlook.live.com/calendar/0/addfromweb?url=' + encodeURIComponent(feed);
      input.value = feed;
      sheet.showModal();
    }, true);
    sheet.addEventListener('click', function (e) { if (e.target === sheet) { sheet.close(); } });
    input.addEventListener('focus', function () { input.select(); });
    var copy = sheet.querySelector('[data-copy]');
    copy.addEventListener('click', function () {
      var done = function () { copy.textContent = 'Copied'; setTimeout(function () { copy.textContent = 'Copy'; }, 1800); };
      if (navigator.clipboard) { navigator.clipboard.writeText(input.value).then(done, function () { input.select(); }); } else { input.select(); }
    });
  }

  function eventPage() {
    // Has it happened?
    var past = document.querySelector('[data-past-note]');
    if (past && Date.parse(past.getAttribute('data-end')) < Date.now() && !document.querySelector('.is-cancelled')) { past.hidden = false; }
    // How full is it?
    $$('.meter i').forEach(function (i) {
      var f = parseFloat(i.getAttribute('data-fill')), of = parseFloat(i.getAttribute('data-of'));
      if (of > 0) { requestAnimationFrame(function () { i.style.width = Math.min(100, f / of * 100) + '%'; }); }
    });
    // Close the add-to-calendar menu on a click elsewhere or Escape.
    $$('details.addcal').forEach(function (d) {
      document.addEventListener('click', function (e) { if (d.open && !d.contains(e.target)) { d.open = false; } });
      d.addEventListener('keydown', function (e) { if (e.key === 'Escape') { d.open = false; d.querySelector('summary').focus(); } });
    });
    // The phone buy bar: there until the form itself is on screen.
    var bar = document.querySelector('[data-buybar]'), panel = document.querySelector('[data-panel]');
    if (bar && panel && 'IntersectionObserver' in window) {
      var seen = false;
      new IntersectionObserver(function (entries) {
        entries.forEach(function (en) { seen = en.isIntersecting || en.boundingClientRect.top < 0; bar.hidden = seen; });
      }, {threshold: 0.05}).observe(panel);
      bar.hidden = false;
    }
  }
})();
