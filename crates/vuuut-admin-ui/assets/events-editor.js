/* Tools → Events: the event editor's own script.
 *
 * The Koenig canvas, the picture manager, the search preview and "Unsaved
 * changes" come from ecom-editor.js; the question builder from
 * booking-editor.js. What is here:
 *  - only the fields that apply are shown: repeat options for a series, the
 *    weekday picker for weekly, venue/address or link by how people attend,
 *    capacity / ticket rows / external link by how they sign up, and no
 *    times for an all-day event;
 *  - ticket-type rows: add (from a <template>) and remove;
 *  - the end date follows the start date until it is changed by hand.
 * Without it every field is shown and the form still saves; the server
 * ignores what does not apply and re-checks everything.
 */
(function () {
  'use strict';
  function ready(fn) { if (document.readyState !== 'loading') { fn(); } else { document.addEventListener('DOMContentLoaded', fn); } }
  function $(id) { return document.getElementById(id); }

  ready(function () {
    var form = $('ev-event');
    if (!form) { return; }
    function val(name) { var el = form.querySelector('[name="' + name + '"]'); return el ? el.value : ''; }
    function show(sel, on) { form.querySelectorAll(sel).forEach(function (el) { el.hidden = !on; }); }

    function sync() {
      var freq = val('repeat');
      show('.ev-rep-more', freq && freq !== 'none');
      show('[data-weekly]', freq === 'weekly');
      var mode = val('mode');
      show('[data-inperson]', mode !== 'online');
      show('[data-online]', mode !== 'in_person');
      var reg = val('registration');
      show('[data-takes]', reg === 'rsvp' || reg === 'tickets');
      show('[data-tickets]', reg === 'tickets');
      show('[data-external]', reg === 'external');
      var allDay = form.querySelector('[name=all_day]');
      form.querySelectorAll('.ev-time').forEach(function (el) { el.hidden = !!(allDay && allDay.checked); });
      var venue = val('venue_id');
      var loc = form.querySelector('[name=location]');
      if (loc) { loc.closest('.field').hidden = !!venue; }
    }
    form.addEventListener('change', sync);
    sync();

    // The end date follows the start date until someone sets it.
    var sd = form.querySelector('[name=start_date]'), ed = form.querySelector('[name=end_date]');
    if (sd && ed) {
      var follow = !ed.value || ed.value === sd.value;
      ed.addEventListener('input', function () { follow = false; });
      sd.addEventListener('change', function () { if (follow) { ed.value = sd.value; } });
    }

    // Ticket rows.
    var list = $('ev-tickets'), tpl = $('ev-ticket-template'), add = $('ev-add-ticket');
    if (list && tpl && add) {
      add.addEventListener('click', function () {
        if (list.children.length >= 20) { return; }
        var node = tpl.content.firstElementChild.cloneNode(true);
        list.appendChild(node);
        var first = node.querySelector('[name=t_name]');
        if (first) { first.focus(); }
        form.dispatchEvent(new Event('change', {bubbles: true}));
      });
      list.addEventListener('click', function (e) {
        var b = e.target.closest('[data-remove-ticket]');
        if (!b) { return; }
        var row = b.closest('.ev-trow');
        if (list.children.length > 1) { row.remove(); } else { row.querySelectorAll('input').forEach(function (i) { i.value = ''; }); }
        form.dispatchEvent(new Event('change', {bubbles: true}));
      });
    }
  });
})();
