/*
 * CRM & Marketing Automation — progressive enhancement only.
 *
 * Every screen works without this file: bulk actions are a form, the board
 * has a stage menu on each card, rule rows post as they are. This adds
 * select-all, showing the one value box a rule needs, loading a CSV file
 * into the import box, and dragging deals between stages (which posts the
 * same move the menu posts, asking for JSON; a refusal puts the card back).
 */
(function () {
  'use strict';

  function $(sel, root) { return (root || document).querySelector(sel); }
  function $$(sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); }

  function toast(text, bad) {
    var n = document.createElement('div');
    n.className = 'crm-toast' + (bad ? ' bad' : '');
    n.setAttribute('role', 'status');
    n.textContent = text;
    document.body.appendChild(n);
    setTimeout(function () { n.remove(); }, 3500);
  }

  // ---- contacts: select all + floating bulk bar ------------------------
  var all = $('#crm-all');
  var bulk = $('#crm-bulk');
  if (bulk) {
    // With script the bar floats up only while something is selected;
    // without it, it sits above the list and always works.
    bulk.classList.add('float');
    var boxes = function () { return $$('input[name="ids"][form="crm-bulk"]'); };
    var count = $('#crm-bulk-count');
    var clear = $('#crm-bulk-clear');
    var paint = function () {
      var n = boxes().filter(function (b) { return b.checked; }).length;
      bulk.classList.toggle('on', n > 0);
      if (count) count.textContent = n + ' selected';
      if (all) { all.checked = n > 0 && n === boxes().length; all.indeterminate = n > 0 && n < boxes().length; }
    };
    if (all) all.addEventListener('change', function () { boxes().forEach(function (b) { b.checked = all.checked; }); paint(); });
    document.addEventListener('change', function (e) { if (e.target.name === 'ids') paint(); });
    if (clear) clear.addEventListener('click', function () { boxes().forEach(function (b) { b.checked = false; }); paint(); });
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && bulk.classList.contains('on') && clear) clear.click(); });
    var action = $('#crm-bulk-action');
    var showValue = function () {
      $$('.crm-bulk-v', bulk).forEach(function (el) {
        el.hidden = (el.getAttribute('data-for') || '').split(' ').indexOf(action.value) < 0;
      });
    };
    if (action) { action.addEventListener('change', showValue); showValue(); }
    bulk.addEventListener('submit', function (e) {
      if (action && action.value === 'delete' && !window.confirm(bulk.getAttribute('data-confirm-delete'))) e.preventDefault();
    });
    paint();
  }

  // ---- filters apply as soon as they change ---------------------------
  $$('select[data-autosubmit]').forEach(function (s) {
    s.addEventListener('change', function () {
      if (!s.form) return;
      if (s.form.requestSubmit) s.form.requestSubmit(); else s.form.submit();
    });
  });

  // ---- import: file → textarea ----------------------------------------
  var file = $('#crm-csv-file');
  if (file) {
    file.addEventListener('change', function () {
      var f = file.files && file.files[0];
      if (!f) return;
      if (f.size > 2000000) { toast('That file is larger than 2 MB.', true); return; }
      var r = new FileReader();
      r.onload = function () { $('#crm-csv').value = String(r.result || ''); toast('Loaded ' + f.name); };
      r.readAsText(f);
    });
  }

  // ---- segment rules ---------------------------------------------------
  var KINDS = {
    stage: 'stage', tag: 'tag', score: 'number', source: 'text', email: 'text', name: 'text', company: 'text', country: 'text',
    owner: 'owner', member: 'bool', unsubscribed: 'bool', open_deal: 'bool', created_days: 'days', active_days: 'days',
    inactive_days: 'days', event: 'event'
  };
  var OPS = { number: ['gte', 'lte', 'is'], text: ['contains', 'is', 'is_not'], stage: ['is', 'is_not'], tag: ['is', 'is_not'],
    owner: ['is', 'is_not'], event: ['is', 'is_not'], days: ['lte'], bool: ['is'] };
  function paintRule(row) {
    var field = $('select[name$="field"]', row);
    if (!field) return;
    var kind = KINDS[field.value] || 'text';
    row.setAttribute('data-kind', kind);
    var choice = $('.crm-rule-choice', row), text = $('.crm-rule-text', row), op = $('.crm-rule-op', row);
    var menu = ['stage', 'event', 'owner', 'bool'].indexOf(kind) >= 0;
    choice.hidden = !menu;
    text.hidden = menu;
    text.type = (kind === 'number' || kind === 'days') ? 'number' : 'text';
    text.placeholder = kind === 'days' ? 'days' : 'value';
    $$('optgroup', choice).forEach(function (g) { g.hidden = g.getAttribute('data-kind') !== kind; g.disabled = g.hidden; });
    if (menu) {
      var cur = choice.selectedOptions[0];
      if (!cur || cur.parentNode.getAttribute('data-kind') !== kind) {
        var first = $('optgroup[data-kind="' + kind + '"] option', choice);
        if (first) choice.value = first.value;
      }
    }
    var allowed = OPS[kind] || ['is'];
    $$('option', op).forEach(function (o) { o.hidden = allowed.indexOf(o.value) < 0; o.disabled = o.hidden; });
    if (allowed.indexOf(op.value) < 0) op.value = allowed[0];
    var labels = { days: 'within' };
    if (labels[kind]) { var o = $('option[value="lte"]', op); if (o) o.textContent = 'within'; }
  }
  $$('.crm-rule').forEach(paintRule);
  document.addEventListener('change', function (e) {
    var row = e.target.closest && e.target.closest('.crm-rule');
    if (row && /field$/.test(e.target.name)) paintRule(row);
  });
  var rules = $('#crm-rules');
  if (rules) {
    var add = document.createElement('button');
    add.type = 'button';
    add.className = 'btn text small crm-rule-add';
    add.textContent = '+ Add rule';
    rules.after(add);
    add.addEventListener('click', function () {
      var last = $$('.crm-rule', rules).pop();
      if (!last) return;
      var copy = last.cloneNode(true);
      $('.crm-rule-text', copy).value = '';
      rules.appendChild(copy);
      paintRule(copy);
    });
    rules.addEventListener('click', function (e) {
      var del = e.target.closest && e.target.closest('.crm-rule-del');
      if (!del) return;
      var row = del.closest('.crm-rule');
      if ($$('.crm-rule', rules).length > 1) row.remove();
      else { $('.crm-rule-text', row).value = ''; }
    });
  }

  // ---- journey trigger detail -----------------------------------------
  var trig = $('#crm-trigger-kind');
  if (trig) {
    var paintTrig = function () {
      $$('.crm-trigger-detail [data-for]').forEach(function (el) { el.hidden = el.getAttribute('data-for') !== trig.value; });
      var box = $('.crm-trigger-detail');
      if (box) box.hidden = ['stage_changed', 'tag_added'].indexOf(trig.value) < 0;
    };
    trig.addEventListener('change', paintTrig);
    paintTrig();
  }

  // ---- deal board ------------------------------------------------------
  var board = $('#crm-board');
  if (board) {
    var dragging = null, origin = null, next = null;
    var recount = function (col) {
      var n = $$('.crm-card', col).length;
      var c = $('.crm-count', col);
      if (c) c.textContent = String(n);
      var empty = $('.crm-col-empty', col);
      if (empty) empty.hidden = n > 0;
    };
    board.addEventListener('dragstart', function (e) {
      var card = e.target.closest && e.target.closest('.crm-card');
      if (!card) return;
      dragging = card; origin = card.parentNode; next = card.nextSibling;
      card.classList.add('dragging');
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', card.getAttribute('data-id'));
    });
    board.addEventListener('dragend', function () {
      if (dragging) dragging.classList.remove('dragging');
      $$('.crm-col.over', board).forEach(function (c) { c.classList.remove('over'); });
    });
    board.addEventListener('dragover', function (e) {
      if (!dragging) return;
      var col = e.target.closest && e.target.closest('.crm-col');
      if (!col) return;
      e.preventDefault();
      $$('.crm-col.over', board).forEach(function (c) { if (c !== col) c.classList.remove('over'); });
      col.classList.add('over');
      var body = $('.crm-col-body', col);
      var after = $$('.crm-card:not(.dragging)', body).find(function (c) {
        var r = c.getBoundingClientRect();
        return e.clientY < r.top + r.height / 2;
      });
      if (after) body.insertBefore(dragging, after);
      else body.insertBefore(dragging, $('.crm-col-empty', body));
    });
    board.addEventListener('drop', function (e) {
      if (!dragging) return;
      e.preventDefault();
      var card = dragging, col = card.closest('.crm-col');
      dragging = null;
      card.classList.remove('dragging');
      col.classList.remove('over');
      recount(col); recount(origin.closest('.crm-col'));
      var stage = col.getAttribute('data-stage');
      var before = card.nextElementSibling && card.nextElementSibling.classList.contains('crm-card') ? card.nextElementSibling.getAttribute('data-id') : '';
      var sel = $('select[name="stage"]', card);
      var body = new URLSearchParams({ stage: stage, before: before || '' });
      fetch(location.pathname.split('/vuuut/')[0] + '/vuuut/crm/deals/' + encodeURIComponent(card.getAttribute('data-id')) + '/move/', {
        method: 'POST', credentials: 'same-origin',
        headers: { 'Accept': 'application/json', 'Content-Type': 'application/x-www-form-urlencoded' },
        body: body.toString()
      }).then(function (r) { return r.json().then(function (j) { return { ok: r.ok && j.ok, j: j }; }); })
        .then(function (res) {
          if (!res.ok) throw new Error(res.j.message || 'Could not move the deal.');
          if (sel) sel.value = stage;
          toast(res.j.message);
          // Column totals change; refresh them quietly.
          setTimeout(function () { location.reload(); }, 700);
        })
        .catch(function (err) {
          origin.insertBefore(card, next && next.parentNode === origin ? next : $('.crm-col-empty', origin));
          recount(col); recount(origin.closest('.crm-col'));
          toast(err.message || 'Could not move the deal.', true);
        });
    });
  }
})();
