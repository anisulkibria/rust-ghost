/* Tools → Tables — the visitor runtime.
 *
 * The table is complete without this: every row is in the page, drawn by
 * the server. This adds what needs a script — sorting by a column (numbers
 * and dates by value, words by the reader's language), search, pages, the +
 * that shows columns hidden on a small screen, and the fade at an edge that
 * says "scroll for more". Nothing here builds markup from table content: a
 * collapsed row's details are clones of the server's own cells.
 *
 *   window.vuuutTables.init(root)   — sets up every table in root, once.
 */
(function () {
  'use strict';

  function fold(s) {
    s = String(s || '').toLowerCase();
    try { s = s.normalize('NFD').replace(/[\u0300-\u036f]/g, ''); } catch (e) {}
    return s;
  }

  function opaque(c) {
    if (!c || c === 'transparent') { return false; }
    var m = c.match(/rgba?\(([^)]+)\)/);
    if (!m) { return true; }
    var p = m[1].split(/[\s,\/]+/).filter(Boolean);
    return p.length < 4 || parseFloat(p[3]) > 0.9;
  }

  /* The colour behind the table, for sticky cells that must hide what
   * scrolls beneath them. */
  function surface(fig) {
    var el = fig.querySelector('.vtb-scroll') || fig;
    for (; el && el.nodeType === 1; el = el.parentElement) {
      var bg = getComputedStyle(el).backgroundColor;
      if (opaque(bg)) { fig.style.setProperty('--vtb-surface', bg); return; }
    }
    var body = getComputedStyle(document.body).backgroundColor;
    fig.style.setProperty('--vtb-surface', opaque(body) ? body : '#ffffff');
  }

  var collator = (window.Intl && Intl.Collator) ? new Intl.Collator(document.documentElement.lang || undefined, {numeric: true, sensitivity: 'base'}) : null;

  function keyOf(cell) {
    if (!cell) { return ''; }
    var k = cell.getAttribute('data-sort');
    return k != null ? k : cell.textContent.trim();
  }

  function compare(a, b) {
    var ea = a === '', eb = b === '';
    if (ea || eb) { return ea === eb ? 0 : (ea ? 1 : -1); }
    var na = Number(a), nb = Number(b);
    if (a.trim() !== '' && b.trim() !== '' && !isNaN(na) && !isNaN(nb)) { return na - nb; }
    return collator ? collator.compare(a, b) : (a < b ? -1 : a > b ? 1 : 0);
  }

  function setup(fig) {
    if (fig.hasAttribute('data-vtb-on')) { return; }
    fig.setAttribute('data-vtb-on', '');
    var table = fig.querySelector('.vtb-table');
    var scroll = fig.querySelector('.vtb-scroll');
    if (!table || !table.tBodies[0]) { return; }
    var tbody = table.tBodies[0];
    var heads = table.tHead && table.tHead.rows[0] ? [].slice.call(table.tHead.rows[0].cells) : [];
    var all = [].slice.call(tbody.rows);
    all.forEach(function (r, i) { r._vtbIndex = i; });
    var size = parseInt(fig.getAttribute('data-page-size'), 10) || 0;
    var st = {col: -1, dir: 'asc', q: '', page: 1};
    var input = fig.querySelector('.vtb-search input');
    var pager = null, empty = null;

    surface(fig);

    // blocks of rows under each group heading, so sorting keeps them apart
    function blocks() {
      var out = [{group: null, rows: []}];
      all.forEach(function (r) {
        if (r.classList.contains('vtb-group')) { out.push({group: r, rows: []}); } else { out[out.length - 1].rows.push(r); }
      });
      return out.filter(function (b) { return b.group || b.rows.length; });
    }

    function ordered() {
      var bs = blocks();
      if (st.col >= 0 && st.dir !== 'none') {
        bs.forEach(function (b) {
          b.rows.sort(function (x, y) {
            var c = compare(keyOf(x.cells[st.col]), keyOf(y.cells[st.col]));
            if (st.dir === 'desc') { c = -c; }
            return c || x._vtbIndex - y._vtbIndex;
          });
        });
      } else {
        bs.forEach(function (b) { b.rows.sort(function (x, y) { return x._vtbIndex - y._vtbIndex; }); });
      }
      return bs;
    }

    function closeDetails() {
      [].slice.call(tbody.querySelectorAll('tr.vtb-detail')).forEach(function (d) { d.remove(); });
      [].slice.call(tbody.querySelectorAll('.vtb-more[aria-expanded="true"]')).forEach(function (b) { b.setAttribute('aria-expanded', 'false'); });
    }

    function draw() {
      closeDetails();
      var bs = ordered();
      var q = fold(st.q.trim());
      var matching = [];
      bs.forEach(function (b) {
        b.match = b.rows.filter(function (r) { return !q || fold(r.textContent).indexOf(q) >= 0; });
        matching = matching.concat(b.match);
      });
      var pages = size ? Math.max(1, Math.ceil(matching.length / size)) : 1;
      if (st.page > pages) { st.page = pages; }
      var shown = size ? matching.slice((st.page - 1) * size, st.page * size) : matching;
      var on = typeof Set === 'function' ? new Set(shown) : null;
      var frag = document.createDocumentFragment();
      bs.forEach(function (b) {
        var any = b.match.some(function (r) { return on ? on.has(r) : shown.indexOf(r) >= 0; });
        if (b.group) { b.group.hidden = !any || (!!q && !b.match.length); frag.appendChild(b.group); }
        b.rows.forEach(function (r) { r.hidden = on ? !on.has(r) : shown.indexOf(r) < 0; frag.appendChild(r); });
      });
      tbody.appendChild(frag);
      if (!matching.length && q) {
        if (!empty) {
          empty = document.createElement('tr');
          empty.className = 'vtb-empty';
          var td = document.createElement('td');
          td.colSpan = Math.max(1, heads.length || (all[0] ? all[0].cells.length : 1));
          empty.appendChild(td);
        }
        empty.firstChild.textContent = 'No rows match “' + st.q.trim() + '”.';
        tbody.appendChild(empty);
      } else if (empty && empty.parentNode) {
        empty.remove();
      }
      drawPager(matching.length, pages);
      collapse();
      edges();
    }

    function drawPager(total, pages) {
      if (!size) { return; }
      if (!pager) {
        pager = document.createElement('nav');
        pager.className = 'vtb-pager';
        pager.setAttribute('aria-label', 'Table pages');
        var note = fig.querySelector('.vtb-note');
        fig.insertBefore(pager, note || null);
      }
      pager.textContent = '';
      var info = document.createElement('span');
      info.className = 'vtb-info';
      var from = total ? (st.page - 1) * size + 1 : 0;
      var to = Math.min(total, st.page * size);
      info.textContent = total ? (from + '–' + to + ' of ' + total) : '0 rows';
      pager.appendChild(info);
      if (pages < 2) { return; }
      var wrap = document.createElement('div');
      wrap.className = 'vtb-pages';
      function btn(label, page, aria, current, disabled) {
        var b = document.createElement('button');
        b.type = 'button';
        b.textContent = label;
        if (aria) { b.setAttribute('aria-label', aria); }
        if (current) { b.setAttribute('aria-current', 'page'); }
        b.disabled = !!disabled;
        b.addEventListener('click', function () { st.page = page; draw(); (scroll || fig).scrollIntoView({block: 'nearest'}); });
        wrap.appendChild(b);
      }
      btn('‹', st.page - 1, 'Previous page', false, st.page === 1);
      var list = [];
      for (var p = 1; p <= pages; p++) {
        if (p === 1 || p === pages || Math.abs(p - st.page) <= 1) { list.push(p); } else if (list[list.length - 1] !== '…') { list.push('…'); }
      }
      list.forEach(function (p) {
        if (p === '…') { var s = document.createElement('span'); s.textContent = '…'; s.style.padding = '6px 4px'; wrap.appendChild(s); } else { btn(String(p), p, 'Page ' + p, p === st.page); }
      });
      btn('›', st.page + 1, 'Next page', false, st.page === pages);
      pager.appendChild(wrap);
    }

    // sorting
    if (fig.getAttribute('data-sort') === '1') {
      heads.forEach(function (th, i) {
        var b = th.querySelector('.vtb-sort');
        if (!b) { return; }
        b.addEventListener('click', function () {
          if (st.col !== i) { st.col = i; st.dir = 'asc'; } else { st.dir = st.dir === 'asc' ? 'desc' : st.dir === 'desc' ? 'none' : 'asc'; }
          heads.forEach(function (h) { h.removeAttribute('aria-sort'); });
          if (st.dir !== 'none') { th.setAttribute('aria-sort', st.dir === 'asc' ? 'ascending' : 'descending'); }
          st.page = 1;
          draw();
        });
      });
      var ds = fig.getAttribute('data-default-sort');
      if (ds != null && ds !== '') { st.col = parseInt(ds, 10); st.dir = fig.getAttribute('data-default-dir') === 'desc' ? 'desc' : 'asc'; }
    }

    // search
    if (input) {
      var t = null;
      input.addEventListener('input', function () {
        clearTimeout(t);
        t = setTimeout(function () { st.q = input.value; st.page = 1; draw(); }, 120);
      });
    }

    // the + for columns hidden at this width
    var collapsing = fig.classList.contains('vtb-r-collapse');
    function hiddenCols() {
      if (!heads.length) {
        var first = all.filter(function (r) { return !r.classList.contains('vtb-group'); })[0];
        if (!first) { return []; }
        return [].slice.call(first.cells).map(function (c, i) { return getComputedStyle(c).display === 'none' ? i : -1; }).filter(function (i) { return i >= 0; });
      }
      return heads.map(function (h, i) { return getComputedStyle(h).display === 'none' ? i : -1; }).filter(function (i) { return i >= 0; });
    }
    function collapse() {
      if (!collapsing) { return; }
      var hidden = hiddenCols();
      all.forEach(function (r) {
        if (r.classList.contains('vtb-group')) { return; }
        var has = r.querySelector('.vtb-more');
        if (!hidden.length) { if (has) { has.remove(); } return; }
        if (has) { return; }
        var cell = [].slice.call(r.cells).filter(function (c) { return getComputedStyle(c).display !== 'none'; })[0];
        if (!cell) { return; }
        var b = document.createElement('button');
        b.type = 'button';
        b.className = 'vtb-more';
        b.textContent = '+';
        b.setAttribute('aria-expanded', 'false');
        b.setAttribute('aria-label', 'Show more');
        b.addEventListener('click', function () {
          var open = b.getAttribute('aria-expanded') === 'true';
          var next = r.nextElementSibling;
          if (open) { if (next && next.classList.contains('vtb-detail')) { next.remove(); } b.setAttribute('aria-expanded', 'false'); return; }
          var cols = hiddenCols();
          if (!cols.length) { return; }
          var tr = document.createElement('tr');
          tr.className = 'vtb-detail';
          var td = document.createElement('td');
          td.colSpan = Math.max(1, (heads.length || r.cells.length) - cols.length);
          var dl = document.createElement('dl');
          cols.forEach(function (i) {
            var c = r.cells[i];
            if (!c) { return; }
            var dt = document.createElement('dt');
            dt.textContent = c.getAttribute('data-label') || (heads[i] ? heads[i].textContent.trim() : '');
            var dd = document.createElement('dd');
            [].slice.call(c.childNodes).forEach(function (n) { dd.appendChild(n.cloneNode(true)); });
            dl.appendChild(dt);
            dl.appendChild(dd);
          });
          td.appendChild(dl);
          tr.appendChild(td);
          r.parentNode.insertBefore(tr, r.nextSibling);
          b.setAttribute('aria-expanded', 'true');
        });
        cell.insertBefore(b, cell.firstChild);
      });
      if (!hidden.length) { closeDetails(); }
    }

    // the fade that says there is more to scroll to
    function edges() {
      if (!scroll) { return; }
      var max = scroll.scrollWidth - scroll.clientWidth;
      fig.classList.toggle('vtb-edge-l', scroll.scrollLeft > 2);
      fig.classList.toggle('vtb-edge-r', max > 2 && scroll.scrollLeft < max - 2);
    }
    if (scroll) { scroll.addEventListener('scroll', edges, {passive: true}); }

    var last = 0;
    function resized() {
      var w = fig.clientWidth;
      if (w === last) { return; }
      last = w;
      collapse();
      edges();
    }
    if ('ResizeObserver' in window) { new ResizeObserver(resized).observe(fig); } else { window.addEventListener('resize', resized); }

    draw();
  }

  function init(root) {
    [].slice.call((root || document).querySelectorAll('[data-vtb]')).forEach(function (fig) {
      try { setup(fig); } catch (e) { if (window.console) { console.error('vuuut tables:', e); } }
    });
  }

  window.vuuutTables = {init: init};
  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', function () { init(); }); } else { init(); }
})();
