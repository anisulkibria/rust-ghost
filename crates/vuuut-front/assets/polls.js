/* Tools → Polls: the runtime.
 *
 * The page holds each poll as markup that is the same for everybody (pages
 * are cached). This script asks `/polls/api/{id}/` what is true for this
 * visitor — voted or not, allowed to vote, results visible — and shows the
 * form or the results accordingly. Votes go to `…/vote/` as a form post with
 * `Accept: application/json`; the reply is the same state, so one function
 * draws both.
 *
 * Results HTML comes from the server, which escaped everything in it.
 */
(function () {
  'use strict';

  function $(root, sel) { return root.querySelector(sel); }
  function $$(root, sel) { return Array.prototype.slice.call(root.querySelectorAll(sel)); }

  function shuffle(list) {
    if (!list) { return; }
    var items = Array.prototype.slice.call(list.children).filter(function (el) { return !el.classList.contains('vpl-other'); });
    var other = list.querySelector('.vpl-other');
    for (var i = items.length - 1; i > 0; i--) {
      var j = Math.floor(Math.random() * (i + 1));
      var t = items[i]; items[i] = items[j]; items[j] = t;
    }
    items.forEach(function (el) { list.appendChild(el); });
    if (other) { list.appendChild(other); }
  }

  function renumber(list) {
    $$(list, '.vpl-rank-item').forEach(function (li, i) {
      var pos = $(li, '.vpl-pos');
      if (pos) { pos.textContent = String(i + 1); }
      var sel = $(li, 'select');
      if (sel) { sel.value = String(i + 1); }
    });
  }

  function setupRanking(poll) {
    var list = $(poll, '.vpl-rank');
    if (!list) { return; }
    var dragged = null;
    $$(list, '.vpl-rank-item').forEach(function (li) {
      li.setAttribute('draggable', 'true');
      li.addEventListener('dragstart', function (e) {
        dragged = li; li.classList.add('vpl-dragging');
        try { e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', li.dataset.id); } catch (err) { /* old browsers */ }
      });
      li.addEventListener('dragend', function () {
        li.classList.remove('vpl-dragging');
        $$(list, '.vpl-over').forEach(function (x) { x.classList.remove('vpl-over'); });
        dragged = null; renumber(list);
      });
      li.addEventListener('dragover', function (e) {
        if (!dragged || dragged === li) { return; }
        e.preventDefault();
        $$(list, '.vpl-over').forEach(function (x) { x.classList.remove('vpl-over'); });
        li.classList.add('vpl-over');
      });
      li.addEventListener('drop', function (e) {
        if (!dragged || dragged === li) { return; }
        e.preventDefault();
        var items = $$(list, '.vpl-rank-item');
        if (items.indexOf(dragged) < items.indexOf(li)) { li.after(dragged); } else { li.before(dragged); }
        renumber(list);
      });
      $$(li, '[data-move]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          var dir = Number(btn.getAttribute('data-move'));
          if (dir < 0 && li.previousElementSibling) { li.previousElementSibling.before(li); }
          if (dir > 0 && li.nextElementSibling) { li.nextElementSibling.after(li); }
          renumber(list);
          btn.focus();
        });
      });
    });
    // Touch: drag by the grip with a pointer.
    $$(list, '.vpl-grip').forEach(function (grip) {
      grip.addEventListener('pointerdown', function (e) {
        if (e.pointerType === 'mouse') { return; }
        var li = grip.closest('.vpl-rank-item');
        e.preventDefault();
        li.classList.add('vpl-dragging');
        function move(ev) {
          var over = document.elementFromPoint(ev.clientX, ev.clientY);
          var target = over && over.closest && over.closest('.vpl-rank-item');
          if (target && target !== li && target.parentNode === list) {
            var items = $$(list, '.vpl-rank-item');
            if (items.indexOf(li) < items.indexOf(target)) { target.after(li); } else { target.before(li); }
            renumber(list);
          }
        }
        function up() {
          li.classList.remove('vpl-dragging');
          document.removeEventListener('pointermove', move);
          document.removeEventListener('pointerup', up);
        }
        document.addEventListener('pointermove', move);
        document.addEventListener('pointerup', up);
      });
    });
  }

  function setupMax(poll) {
    var max = Number(poll.getAttribute('data-max') || 0);
    if (!max) { return; }
    var boxes = $$(poll, 'input[type="checkbox"][name="choice"]');
    function sync() {
      var n = boxes.filter(function (b) { return b.checked; }).length;
      boxes.forEach(function (b) {
        b.disabled = !b.checked && n >= max;
        var label = b.closest('label');
        if (label) { label.style.opacity = b.disabled ? '.5' : ''; }
      });
    }
    boxes.forEach(function (b) { b.addEventListener('change', sync); });
  }

  function message(poll, text, isError) {
    var el = $(poll, '.vpl-msg');
    if (!el) { return; }
    el.textContent = text || '';
    el.classList.toggle('vpl-err', !!isError);
  }

  function showResults(poll, html, state) {
    var box = $(poll, '.vpl-results');
    if (!box) { return; }
    box.innerHTML = html;
    box.hidden = false;
    (state && state.mine || []).forEach(function (id) {
      var li = box.querySelector('[data-choice="' + (window.CSS && CSS.escape ? CSS.escape(id) : id) + '"]');
      if (li) { li.classList.add('vpl-mine'); }
    });
    if (state && state.can_change) {
      var foot = $(box, '.vpl-res-foot');
      if (foot) {
        var b = document.createElement('button');
        b.type = 'button'; b.className = 'vpl-change'; b.textContent = 'Change your vote';
        b.addEventListener('click', function () {
          box.hidden = true;
          var form = $(poll, '.vpl-form');
          if (form) { form.hidden = false; message(poll, ''); }
        });
        foot.appendChild(b);
      }
    }
  }

  function apply(poll, state) {
    if (!state || state.on_page === false) { poll.remove(); return; }
    var form = $(poll, '.vpl-form');
    var box = $(poll, '.vpl-results');
    poll.setAttribute('data-phase', state.phase);
    if (state.phase !== 'upcoming') { poll.hidden = false; }
    var over = state.phase === 'ended' || state.phase === 'closed' || state.phase === 'full';

    if (state.results_html && (state.voted || !state.can_vote || over)) {
      if (form) { form.hidden = true; }
      showResults(poll, state.results_html, state);
      return;
    }
    if (box) { box.hidden = true; }
    if (form) {
      form.hidden = over;
      var locked = !state.can_vote;
      $$(form, 'input, select, textarea, button').forEach(function (el) {
        if (el.classList.contains('vpl-peek')) { return; }
        el.disabled = locked;
      });
      message(poll, state.message || '', false);
      var peek = $(form, '.vpl-peek');
      if (peek && state.always_results && state.results_html) {
        peek.hidden = false;
        peek.onclick = function () { form.hidden = true; showResults(poll, state.results_html, state); addBack(poll); };
      }
    }
    if (over && !state.results_html && state.message) {
      message(poll, state.message, false);
    }
  }

  function addBack(poll) {
    var box = $(poll, '.vpl-results');
    var foot = box && $(box, '.vpl-res-foot');
    if (!foot) { return; }
    var b = document.createElement('button');
    b.type = 'button'; b.className = 'vpl-change'; b.textContent = 'Back to the poll';
    b.addEventListener('click', function () { box.hidden = true; $(poll, '.vpl-form').hidden = false; });
    foot.appendChild(b);
  }

  function check(poll, form) {
    var min = Number(poll.getAttribute('data-min') || 0);
    if (min > 1) {
      var n = $$(form, 'input[name="choice"]:checked').length;
      if (n < min) { return 'Choose at least ' + min + ' answers.'; }
    }
    return '';
  }

  function submit(poll, form) {
    var api = poll.getAttribute('data-api');
    if (!api) { return; }
    var problem = check(poll, form);
    if (problem) { message(poll, problem, true); return; }
    var rank = $(form, 'input[name="rank"]');
    if (rank) {
      rank.value = $$(form, '.vpl-rank-item').map(function (li) { return li.dataset.id; }).join(',');
    }
    var data = new URLSearchParams();
    $$(form, 'input, select, textarea').forEach(function (el) {
      if (!el.name || el.disabled) { return; }
      if ((el.type === 'radio' || el.type === 'checkbox') && !el.checked) { return; }
      data.append(el.name, el.value);
    });
    var btn = $(form, '.vpl-vote');
    if (btn) { btn.disabled = true; }
    message(poll, 'Sending…', false);
    fetch(api + 'vote/', {
      method: 'POST',
      credentials: 'same-origin',
      headers: {'Accept': 'application/json', 'Content-Type': 'application/x-www-form-urlencoded'},
      body: data.toString()
    }).then(function (r) {
      return r.json().catch(function () { return {error: 'The vote could not be counted. Please try again.'}; });
    }).then(function (state) {
      if (btn) { btn.disabled = false; }
      if (state && state.error) { message(poll, state.error, true); return; }
      message(poll, '', false);
      apply(poll, state);
      if (!state.results_html && state.message) {
        var f = $(poll, '.vpl-form');
        if (f) {
          f.hidden = false;
          $$(f, 'input, select, textarea, button').forEach(function (el) { el.disabled = true; });
          message(poll, state.message, false);
        }
      }
      try { poll.dispatchEvent(new CustomEvent('vuuut:poll-voted', {bubbles: true, detail: {id: poll.getAttribute('data-poll')}})); } catch (err) { /* old browsers */ }
    }).catch(function () {
      if (btn) { btn.disabled = false; }
      message(poll, 'The vote could not be sent. Check your connection and try again.', true);
    });
  }

  function init(poll) {
    if (poll.__vpl) { return; }
    poll.__vpl = true;
    poll.classList.add('vpl-js');
    var form = $(poll, '.vpl-form');
    if (poll.hasAttribute('data-shuffle')) {
      shuffle($(poll, '.vpl-opts')); shuffle($(poll, '.vpl-pics')); shuffle($(poll, '.vpl-rank'));
      var rl = $(poll, '.vpl-rank'); if (rl) { renumber(rl); }
    }
    setupRanking(poll);
    setupMax(poll);
    if (form) {
      form.addEventListener('submit', function (e) { e.preventDefault(); submit(poll, form); });
      var instant = $(form, '[data-instant]');
      if (instant) {
        instant.addEventListener('change', function () { submit(poll, form); });
      }
      var other = $(form, '.vpl-other input[type="radio"], .vpl-other input[type="checkbox"]');
      if (other) {
        other.addEventListener('change', function () { var t = $(form, '.vpl-other-input'); if (t && other.checked) { t.focus(); } });
      }
    }
    var api = poll.getAttribute('data-api');
    if (!api) { return; }
    fetch(api, {credentials: 'same-origin', headers: {'Accept': 'application/json'}})
      .then(function (r) { return r.json(); })
      .then(function (state) { apply(poll, state); })
      .catch(function () { /* the form still works without the state */ });
  }

  function boot() { $$(document, '.vpl[data-poll]').forEach(init); }
  if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', boot); } else { boot(); }
  window.VuuutPolls = {init: init, boot: boot};
})();
