// Tools → Maintenance & Coming soon. Without this script the page still
// works: the end time is then read and shown as UTC.
(function () {
  'use strict';
  var root = document.querySelector('.mx');
  if (!root) return;

  // --- live thumbnails: a desktop-sized page, scaled to the card
  var W = 1440, H = 900;
  function fit(box) {
    var f = box.querySelector('iframe');
    if (!f) return;
    var s = box.clientWidth / W;
    f.style.width = W + 'px';
    f.style.height = H + 'px';
    f.style.transform = 'scale(' + s + ')';
    box.style.height = Math.round(H * s) + 'px';
  }
  var shots = root.querySelectorAll('[data-mx-shot]');
  if ('ResizeObserver' in window) {
    var ro = new ResizeObserver(function (es) { es.forEach(function (e) { fit(e.target); }); });
    shots.forEach(function (b) { ro.observe(b); });
  } else {
    shots.forEach(fit);
  }
  shots.forEach(function (b) {
    var f = b.querySelector('iframe');
    if (f) f.addEventListener('load', function () { b.classList.add('loaded'); });
  });

  // --- premade filter
  var tabs = root.querySelectorAll('[data-mx-filter]');
  tabs.forEach(function (t) {
    t.addEventListener('click', function () {
      var want = t.getAttribute('data-mx-filter');
      tabs.forEach(function (o) { o.classList.toggle('on', o === t); });
      root.querySelectorAll('[data-mx-for]').forEach(function (c) {
        c.hidden = want !== 'all' && c.getAttribute('data-mx-for') !== want;
      });
    });
  });

  // --- copy the preview link
  var copy = root.querySelector('[data-mx-copy]');
  var link = root.querySelector('[data-mx-link]');
  if (copy && link) {
    copy.addEventListener('click', function () {
      var done = function () {
        var old = copy.innerHTML;
        copy.textContent = 'Copied';
        setTimeout(function () { copy.innerHTML = old; }, 1600);
      };
      if (navigator.clipboard) navigator.clipboard.writeText(link.value).then(done, function () { link.select(); });
      else { link.select(); document.execCommand('copy'); done(); }
    });
    link.addEventListener('focus', function () { link.select(); });
  }

  // --- the end time, in the browser's own zone
  var input = root.querySelector('input[name="ends_at_local"]');
  var offset = root.querySelector('[data-mx-offset]');
  var zone = root.querySelector('[data-mx-zone]');
  var pad = function (n) { return (n < 10 ? '0' : '') + n; };
  var local = function (d) {
    return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + 'T' + pad(d.getHours()) + ':' + pad(d.getMinutes());
  };
  if (input && offset) {
    var utc = input.getAttribute('data-mx-utc');
    if (utc) {
      var d = new Date(utc + ':00Z');
      if (!isNaN(d)) input.value = local(d);
    }
    try {
      var tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
      if (zone && tz) zone.textContent = '(' + tz.replace(/_/g, ' ') + ')';
    } catch (e) { if (zone) zone.textContent = '(your time)'; }
    var form = input.form;
    form.addEventListener('submit', function () {
      // The offset of the chosen date itself, so a summer-time change
      // between now and then is right.
      var v = input.value ? new Date(input.value) : new Date();
      offset.value = String(isNaN(v) ? new Date().getTimezoneOffset() : v.getTimezoneOffset());
    });
    root.querySelectorAll('[data-mx-add]').forEach(function (b) {
      b.addEventListener('click', function () {
        var base = input.value ? new Date(input.value) : new Date();
        if (isNaN(base) || base < new Date()) base = new Date();
        base = new Date(base.getTime() + Number(b.getAttribute('data-mx-add')) * 60000);
        base.setSeconds(0, 0);
        input.value = local(base);
        input.dispatchEvent(new Event('input', { bubbles: true }));
      });
    });
    var clear = root.querySelector('[data-mx-clear]');
    if (clear) clear.addEventListener('click', function () { input.value = ''; });
  }

  // --- add my IP address
  var addIp = root.querySelector('[data-mx-add-ip]');
  var ips = root.querySelector('textarea[name="allow_ips"]');
  if (addIp && ips) {
    addIp.addEventListener('click', function () {
      var ip = addIp.getAttribute('data-mx-add-ip');
      var lines = ips.value.split(/\n/).map(function (l) { return l.trim(); }).filter(Boolean);
      if (ip && lines.indexOf(ip) < 0) lines.push(ip);
      ips.value = lines.join('\n');
      ips.focus();
    });
  }
})();
