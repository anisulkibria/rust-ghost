/* Tools → Calendars on the site: change month or view in place.
 *
 * Every arrow and tab is a real link to the calendar's own page, so the
 * calendar works without this. With it, the block asks
 * /calendars/api/{slug}/ for the new month and swaps itself, keeping its
 * place on the page (an embedded calendar never leaves its post).
 */
(function () {
  'use strict';
  var root = (document.querySelector('link[rel="stylesheet"][href*="/calendars/assets/"]') || {}).href || '';
  var base = root ? root.split('/calendars/assets/')[0] : '';

  function go(block, view, month) {
    var slug = block.getAttribute('data-vcl');
    var title = block.querySelector('.vcl-name') ? '1' : '0';
    var url = base + '/calendars/api/' + encodeURIComponent(slug) + '/?view=' + encodeURIComponent(view) + '&month=' + encodeURIComponent(month) + '&id=' + encodeURIComponent(block.id) + '&title=' + title;
    block.classList.add('is-loading');
    return fetch(url, { credentials: 'same-origin' })
      .then(function (r) { if (!r.ok) { throw new Error(String(r.status)); } return r.text(); })
      .then(function (html) {
        var t = document.createElement('template');
        t.innerHTML = html.trim();
        var fresh = t.content.firstElementChild;
        if (!fresh) { throw new Error('empty'); }
        block.replaceWith(fresh);
        var heading = fresh.querySelector('.vcl-label, .vcl-tab.on');
        if (heading) { heading.setAttribute('tabindex', '-1'); heading.focus({ preventScroll: true }); }
      })
      .catch(function () { block.classList.remove('is-loading'); return Promise.reject(); });
  }

  document.addEventListener('click', function (e) {
    var a = e.target.closest && e.target.closest('.vcl [data-vcl-go]');
    if (!a || e.metaKey || e.ctrlKey || e.shiftKey || e.button) { return; }
    var block = a.closest('.vcl');
    var parts = (a.getAttribute('data-vcl-go') || '').split(':');
    if (!block || parts.length !== 2) { return; }
    e.preventDefault();
    go(block, parts[0], parts[1]).catch(function () { location.href = a.href; });
  });

  // Close the subscribe menu on a click elsewhere.
  document.addEventListener('click', function (e) {
    document.querySelectorAll('.vcl-sub[open]').forEach(function (d) { if (!d.contains(e.target)) { d.open = false; } });
  });
})();
