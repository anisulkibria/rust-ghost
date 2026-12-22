/* Apps → Docs & Updates: arranging sections and pages by dragging or with the
 * arrows, acting on several pages at once, and asking before a deletion.
 * Every form it touches posts without it. */
(function () {
  function all(sel, root) { return [].slice.call((root || document).querySelectorAll(sel)); }

  document.addEventListener('click', function (e) {
    var ask = e.target.closest && e.target.closest('[data-dc-ask]');
    if (ask && !window.confirm(ask.dataset.dcAsk)) { e.preventDefault(); e.stopPropagation(); }
  }, true);

  function bulk() {
    var bar = document.querySelector('[data-dc-bulk]');
    if (!bar) { return; }
    function show() {
      var n = all('input[name=id][form=dc-bulk]:checked').length;
      bar.hidden = n === 0;
      bar.querySelector('[data-dc-count]').textContent = n + ' selected';
    }
    document.addEventListener('change', function (e) { if (e.target.matches && e.target.matches('input[name=id][form=dc-bulk]')) { show(); } });
    show();
  }

  function arrange() {
    var box = document.querySelector('[data-dc-arrange]');
    if (!box) { return; }
    var said = document.querySelector('[data-dc-saved]'), timer, dragged = null;
    function groups() { return all('[data-dc-section]', box); }
    function tidy() { groups().forEach(function (g) { g.toggleAttribute('data-dc-empty', !g.querySelector('[data-dc-item]')); }); }
    function save() {
      tidy();
      clearTimeout(timer);
      timer = setTimeout(function () {
        var body = {
          space: box.dataset.space,
          sections: groups().map(function (g) { return { id: g.dataset.dcSection, articles: all('[data-dc-item]', g).map(function (r) { return r.dataset.dcItem; }) }; })
        };
        fetch(box.dataset.dcArrange, { method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
          .then(function (r) { said.textContent = r.ok ? 'The new order is saved.' : 'The new order could not be saved. Reload the page and try again.'; })
          .catch(function () { said.textContent = 'The new order could not be saved. Check your connection.'; });
      }, 350);
    }

    box.addEventListener('click', function (e) {
      var b = e.target.closest('[data-dc-up],[data-dc-down],[data-dc-section-up],[data-dc-section-down]');
      if (!b) { return; }
      var up = b.hasAttribute('data-dc-up') || b.hasAttribute('data-dc-section-up');
      var g = b.closest('[data-dc-section]');
      if (b.hasAttribute('data-dc-section-up') || b.hasAttribute('data-dc-section-down')) {
        var to = up ? g.previousElementSibling : g.nextElementSibling;
        // Pages without a section stay above the sections.
        if (to && to.dataset.dcSection) { g.parentNode.insertBefore(up ? g : to, up ? to : g); }
      } else {
        var row = b.closest('[data-dc-item]'), rows = all('[data-dc-item]', g), at = rows.indexOf(row);
        var next = rows[at + (up ? -1 : 1)];
        if (next) { g.insertBefore(up ? row : next, up ? next : row); }
        else {
          var list = groups(), other = list[list.indexOf(g) + (up ? -1 : 1)];
          if (!other) { return; }
          if (up) { other.appendChild(row); } else { other.insertBefore(row, other.querySelector('[data-dc-item]')); }
        }
      }
      b.focus();
      save();
    });

    // A row or a section can be dragged by its handle only, so its words can
    // still be selected and its links dragged.
    box.addEventListener('pointerdown', function (e) {
      var row = e.target.closest('[data-dc-grip]') && e.target.closest('[data-dc-item]');
      var group = e.target.closest('[data-dc-section-grip]') && e.target.closest('[data-dc-section]');
      if (row || group) { (row || group).draggable = true; }
    });
    box.addEventListener('pointerup', function () { all('[draggable=true]', box).forEach(function (x) { x.draggable = false; }); });
    box.addEventListener('dragstart', function (e) {
      if (!e.target.draggable || !e.target.matches('[data-dc-item],[data-dc-section]')) { return; }
      dragged = e.target;
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', '');
      setTimeout(function () { if (dragged) { dragged.classList.add('dc-dragging'); } box.classList.add('dc-moving'); }, 0);
    });
    box.addEventListener('dragover', function (e) {
      if (!dragged) { return; }
      e.preventDefault();
      var g = e.target.closest('[data-dc-section]');
      if (!g) { return; }
      if (dragged.hasAttribute('data-dc-section')) {
        if (g === dragged || !g.dataset.dcSection) { return; }
        var r = g.getBoundingClientRect();
        g.parentNode.insertBefore(dragged, e.clientY < r.top + r.height / 2 ? g : g.nextElementSibling);
        return;
      }
      var row = e.target.closest('[data-dc-item]');
      if (row === dragged) { return; }
      if (row) {
        var q = row.getBoundingClientRect();
        g.insertBefore(dragged, e.clientY < q.top + q.height / 2 ? row : row.nextElementSibling);
      } else if (!g.contains(dragged)) {
        g.appendChild(dragged);
      }
    });
    box.addEventListener('drop', function (e) { if (dragged) { e.preventDefault(); } });
    box.addEventListener('dragend', function () {
      if (!dragged) { return; }
      dragged.classList.remove('dc-dragging');
      dragged.draggable = false;
      dragged = null;
      box.classList.remove('dc-moving');
      save();
    });
  }

  bulk();
  arrange();
})();
