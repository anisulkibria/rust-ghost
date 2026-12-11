/* Vuuut mega menu runtime — Tools → Navigations & Menus.
 *
 * Decides nothing about content: every panel is already in the page, and
 * without this script panels still open on hover and keyboard focus. This
 * adds what CSS cannot do:
 *   - colours from the theme (background behind the menu, its text colour,
 *     the site accent), unless the menu has custom colours;
 *   - panel placement: under the header or the bar, container / full / fit
 *     width, kept inside the viewport;
 *   - hover intent with a delay, click, touch, Escape, arrow keys, click
 *     outside, and one panel open at a time;
 *   - the mobile form below the menu's breakpoint: an accordion, or a
 *     drawer with its own button;
 *   - the stage: a panel's image block shows the picture of the link under
 *     the pointer (links with a picture carry data-img), with its label as
 *     the caption, and goes back when the pointer leaves the panel.
 */
(function () {
  'use strict';

  // Any CSS colour — rgb(), color(srgb …), oklch(), a name — as {r,g,b,a},
  // by letting a 1×1 canvas paint it. Themes use all of these.
  var ctx2d = null;
  function rgba(c) {
    if (!c || c === 'transparent') return { r: 0, g: 0, b: 0, a: 0 };
    try {
      if (!ctx2d) { var cv = document.createElement('canvas'); cv.width = cv.height = 1; ctx2d = cv.getContext('2d', { willReadFrequently: true }); }
      ctx2d.clearRect(0, 0, 1, 1);
      ctx2d.fillStyle = '#000';
      ctx2d.fillStyle = c;
      ctx2d.fillRect(0, 0, 1, 1);
      var d = ctx2d.getImageData(0, 0, 1, 1).data;
      return { r: d[0], g: d[1], b: d[2], a: d[3] / 255 };
    } catch (e) { return null; }
  }
  function lum(c) {
    var f = function (v) { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
    return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
  }
  // The first background behind `el` that is solid enough to read on.
  function backdrop(el) {
    for (var e = el; e && e.nodeType === 1; e = e.parentElement) {
      var c = rgba(getComputedStyle(e).backgroundColor);
      if (c && c.a > 0.6) return c;
    }
    var html = rgba(getComputedStyle(document.documentElement).backgroundColor);
    return html && html.a > 0.6 ? html : { r: 255, g: 255, b: 255, a: 1 };
  }
  function css(c) { return 'rgb(' + Math.round(c.r) + ',' + Math.round(c.g) + ',' + Math.round(c.b) + ')'; }

  // The theme's own call-to-action colour: a solid button in its header
  // (Book now, Subscribe…). Truer to the design than the site setting, which
  // many themes ignore.
  function themeAccent(nav, bg) {
    var head = nav.closest('header, .gh-head, .site-header, [class*="header"]') || nav.parentElement;
    if (!head) return null;
    var cands = head.querySelectorAll('a, button');
    for (var i = 0; i < cands.length; i++) {
      var el = cands[i];
      if (nav.contains(el) || !el.offsetWidth) continue;
      var c = rgba(getComputedStyle(el).backgroundColor);
      if (c && c.a > 0.85 && Math.abs(lum(c) - lum(bg)) > 0.2) return c;
    }
    return null;
  }

  function adoptColours(nav) {
    if (nav.classList.contains('vmm-custom')) {
      var bgc = rgba(getComputedStyle(nav).getPropertyValue('--vmm-bg').trim());
      nav.classList.toggle('vmm-dark', !!bgc && lum(bgc) < 0.18);
      return;
    }
    var bg = backdrop(nav.parentElement || nav);
    var fg = rgba(getComputedStyle(nav).color) || { r: 21, g: 23, b: 26, a: 1 };
    // Menu text on a dark header but the panel on a light page (or the
    // reverse) would be unreadable: keep the text that reads on the panel.
    var dark = lum(bg) < 0.18;
    if (Math.abs(lum(bg) - lum(fg)) < 0.3) fg = dark ? { r: 240, g: 242, b: 245, a: 1 } : { r: 21, g: 23, b: 26, a: 1 };
    nav.style.setProperty('--vmm-bg', css(bg));
    nav.style.setProperty('--vmm-fg', css(fg));
    var a = themeAccent(nav, bg);
    if (!a) {
      var root = (getComputedStyle(document.documentElement).getPropertyValue('--ghost-accent-color') || '').trim();
      a = root ? rgba(root) : null;
    }
    // An accent that barely shows on this background reads as the text colour.
    if (!a || a.a < 0.5 || Math.abs(lum(a) - lum(bg)) < 0.08) a = fg;
    nav.style.setProperty('--vmm-accent', css(a));
    nav.style.setProperty('--vmm-on-accent', lum(a) > 0.45 ? '#111' : '#fff');
    nav.classList.toggle('vmm-dark', dark);
    // The theme's display face, for headlines inside panels.
    var hd = document.querySelector('main h1, main h2, article h1, h1, h2');
    if (hd) nav.style.setProperty('--vmm-heading', getComputedStyle(hd).fontFamily);
  }

  function setup(nav) {
    if (nav.__vmm) return;
    nav.__vmm = true;
    nav.classList.add('vmm-js');
    var trigger = nav.getAttribute('data-trigger') || 'hover';
    var delay = parseInt(nav.getAttribute('data-delay') || '120', 10);
    var bp = parseInt(nav.getAttribute('data-bp') || '900', 10);
    var alignTo = nav.getAttribute('data-align') || 'header';
    var pinned = nav.getAttribute('data-open');
    var scrim = nav.querySelector('.vmm-scrim');
    var overlay = nav.classList.contains('vmm-overlay');
    var open = null, openTimer = 0, closeTimer = 0;
    var mq = bp > 0 ? window.matchMedia('(max-width: ' + (bp - 1) + 'px)') : null;
    var mobile = function () { return nav.classList.contains('vmm-mobile'); };
    var hoverable = window.matchMedia('(hover: hover) and (pointer: fine)');

    adoptColours(nav);

    function items() { return Array.prototype.slice.call(nav.querySelectorAll('.vmm-item.vmm-has-sub')); }
    function controls(item) { return item.querySelectorAll(':scope > .vmm-caret, :scope > .vmm-top-btn'); }
    function sub(item) { return item.querySelector(':scope > .vmm-panel, :scope > .vmm-drop'); }

    // A theme that clips its nav (overflow: hidden/auto for a scrolling
    // bar) would cut the panel off. Then the panels go position: fixed,
    // placed in viewport coordinates, which escapes the clip.
    function clipped() {
      for (var e = nav.parentElement; e && e !== document.body; e = e.parentElement) {
        var c = getComputedStyle(e);
        if (c.overflowX !== 'visible' || c.overflowY !== 'visible') return true;
      }
      return false;
    }

    function place(item) {
      var panel = sub(item);
      if (!panel || mobile()) return;
      var vw = document.documentElement.clientWidth;
      var fixed = clipped();
      nav.classList.toggle('vmm-fixed', fixed);
      var navRect = nav.getBoundingClientRect();
      // In fixed mode offsets are from the viewport, not the nav.
      var ox = fixed ? 0 : navRect.left, oy = fixed ? -navRect.top : 0;
      if (panel.classList.contains('vmm-drop')) {
        panel.classList.remove('vmm-flip-x');
        if (fixed) {
          var dr = item.getBoundingClientRect();
          panel.style.top = dr.bottom + 'px';
          var dl = dr.left - 8;
          if (dl + panel.offsetWidth > vw - 8) dl = Math.max(8, dr.right + 8 - panel.offsetWidth);
          panel.style.left = dl + 'px';
        } else {
          panel.style.top = panel.style.left = '';
        }
        var r = panel.getBoundingClientRect();
        if (!fixed && r.right > vw - 8) panel.classList.add('vmm-flip-x');
        panel.querySelectorAll('.vmm-fly').forEach(function (f) {
          f.classList.remove('vmm-flip');
          var fr = item.getBoundingClientRect();
          if (fr.right + 2 * f.offsetWidth > vw - 8) f.classList.add('vmm-flip');
        });
        return;
      }
      // Vertically: flush under the theme's header, else under the bar.
      var top = navRect.height, bridge = 14;
      if (alignTo === 'header') {
        var head = nav.closest('header, .gh-head, .site-header, [class*="header"]');
        if (head) {
          var hr = head.getBoundingClientRect();
          if (hr.bottom > navRect.bottom && hr.bottom - navRect.bottom < 160) {
            top = hr.bottom - navRect.top;
            bridge = Math.max(14, hr.bottom - navRect.bottom + 8);
          }
        }
      }
      panel.style.top = (top - oy + (alignTo === 'bar' ? 8 : 0)) + 'px';
      panel.style.setProperty('--vmm-bridge', bridge + 'px');
      // Horizontally.
      var width = panel.getAttribute('data-width') || 'container';
      var maxw = parseInt(getComputedStyle(nav).getPropertyValue('--vmm-maxw'), 10) || 1200;
      if (width === 'full') {
        panel.style.width = vw + 'px';
        panel.style.left = (-ox) + 'px';
      } else if (width === 'container') {
        var w = Math.min(maxw, vw - 32);
        panel.style.width = w + 'px';
        panel.style.left = ((vw - w) / 2 - ox) + 'px';
      } else {
        panel.style.width = '';
        var ir = item.getBoundingClientRect();
        var pw = panel.offsetWidth;
        var left = ir.left + ir.width / 2 - pw / 2;
        left = Math.max(16, Math.min(left, vw - pw - 16));
        panel.style.left = (left - ox) + 'px';
      }
    }

    function setOpen(item, on) {
      item.classList.toggle('is-open', on);
      controls(item).forEach(function (b) { b.setAttribute('aria-expanded', on ? 'true' : 'false'); });
      if (!on) item.querySelectorAll('.vmm-dl.is-open').forEach(function (d) { d.classList.remove('is-open'); });
    }
    function show(item) {
      clearTimeout(closeTimer);
      if (open && open !== item) setOpen(open, false);
      open = item;
      place(item);
      setOpen(item, true);
      if (overlay && scrim && !mobile() && item.querySelector(':scope > .vmm-panel')) {
        dimFrom(item);
        scrim.hidden = false;
        requestAnimationFrame(function () { scrim.classList.add('on'); });
      }
    }
    function hide(item) {
      if (!item) return;
      if (pinned && item.getAttribute('data-id') === pinned && !mobile()) return;
      setOpen(item, false);
      if (open === item) open = null;
      if (scrim && !nav.classList.contains('vmm-open')) {
        scrim.classList.remove('on');
        setTimeout(function () { if (!scrim.classList.contains('on')) scrim.hidden = true; }, 250);
      }
    }
    // The page dims from the panel's top edge down, so the header the
    // menu lives in stays as it is.
    function dimFrom(item) {
      var panel = scrim && sub(item);
      if (!panel) return;
      scrim.style.top = Math.max(0, Math.round(panel.getBoundingClientRect().top)) + 'px';
    }
    function toggle(item) { item.classList.contains('is-open') ? hide(item) : show(item); }

    // Whether the pointer's last move went down (> 0) rather than flat along
    // the bar: panels span the width under the bar, so any real downward
    // drift is toward one.
    var lastX = null, lastY = null, heading = 0;
    nav.addEventListener('mousemove', function (e) {
      if (lastY !== null) {
        var dx = e.clientX - lastX, dy = e.clientY - lastY;
        if (dx || dy) heading = dy > 0 && dy >= Math.abs(dx) * 0.15 ? 1 : 0;
      }
      lastX = e.clientX; lastY = e.clientY;
    }, { passive: true });

    items().forEach(function (item) {
      controls(item).forEach(function (b) {
        b.addEventListener('click', function (e) { e.preventDefault(); e.stopPropagation(); toggle(item); });
      });
      if (trigger === 'click') return;
      item.addEventListener('mouseenter', function () {
        if (mobile() || !hoverable.matches) return;
        clearTimeout(closeTimer);
        clearTimeout(openTimer);
        // Moving between items of an open menu switches at once, unless
        // the pointer is heading down into the open panel: then a short
        // wait, so cutting diagonally across a neighbour to reach the panel
        // does not swap it (entering the panel cancels the wait).
        if (open && open !== item) {
          if (heading > 0) { openTimer = setTimeout(function () { show(item); }, 180); return; }
          return show(item);
        }
        openTimer = setTimeout(function () { show(item); }, delay);
      });
      item.addEventListener('mouseleave', function () {
        if (mobile() || !hoverable.matches) return;
        clearTimeout(openTimer);
        closeTimer = setTimeout(function () { hide(item); }, 220);
      });
    });
    // A top link whose item opens something: on touch, the first tap opens.
    nav.querySelectorAll('.vmm-has-sub > a.vmm-top').forEach(function (a) {
      a.addEventListener('click', function (e) {
        var item = a.parentElement;
        if (mobile()) return;
        if (!hoverable.matches && !item.classList.contains('is-open')) { e.preventDefault(); show(item); }
        else if (trigger === 'click' && !item.classList.contains('is-open') && a.getAttribute('href') === '#') { e.preventDefault(); show(item); }
      });
    });
    // Fly-outs inside dropdowns.
    nav.querySelectorAll('.vmm-fly-caret').forEach(function (b) {
      b.addEventListener('click', function (e) {
        e.preventDefault(); e.stopPropagation();
        var li = b.parentElement, on = !li.classList.contains('is-open');
        li.parentElement.querySelectorAll(':scope > .vmm-dl.is-open').forEach(function (x) { x.classList.remove('is-open'); });
        li.classList.toggle('is-open', on);
        b.setAttribute('aria-expanded', on ? 'true' : 'false');
      });
    });

    document.addEventListener('click', function (e) {
      if (!nav.contains(e.target) && open && !mobile()) hide(open);
    });
    document.addEventListener('keydown', function (e) {
      if (e.key !== 'Escape') return;
      if (nav.classList.contains('vmm-open')) { drawer(false); return; }
      if (open) {
        var back = controls(open)[0] || open.querySelector('.vmm-top');
        hide(open);
        if (back) back.focus();
      }
    });
    // Left/right along the bar, down into a panel.
    nav.addEventListener('keydown', function (e) {
      if (mobile()) return;
      var tops = Array.prototype.slice.call(nav.querySelectorAll('.vmm-bar > .vmm-item > .vmm-top'));
      var i = tops.indexOf(document.activeElement);
      if (i < 0) return;
      if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
        e.preventDefault();
        tops[(i + (e.key === 'ArrowRight' ? 1 : tops.length - 1)) % tops.length].focus();
      } else if (e.key === 'ArrowDown') {
        var item = tops[i].parentElement;
        if (!item.classList.contains('vmm-has-sub')) return;
        e.preventDefault();
        show(item);
        var first = sub(item).querySelector('a, button, input');
        if (first) setTimeout(function () { first.focus(); }, 30);
      }
    });
    nav.addEventListener('focusout', function (e) {
      if (open && !nav.contains(e.relatedTarget) && !mobile() && e.relatedTarget) hide(open);
    });

    // The drawer.
    var toggleBtn = nav.querySelector('.vmm-toggle');
    function drawer(on) {
      nav.classList.toggle('vmm-open', on);
      if (toggleBtn) toggleBtn.setAttribute('aria-expanded', on ? 'true' : 'false');
      if (scrim) {
        if (on) { scrim.hidden = false; requestAnimationFrame(function () { scrim.classList.add('on'); }); }
        else { scrim.classList.remove('on'); setTimeout(function () { scrim.hidden = true; }, 250); }
      }
      document.documentElement.style.overflow = on ? 'hidden' : '';
    }
    if (toggleBtn) toggleBtn.addEventListener('click', function () { drawer(!nav.classList.contains('vmm-open')); });
    if (scrim) scrim.addEventListener('click', function () { if (nav.classList.contains('vmm-open')) drawer(false); else if (open) hide(open); });

    function layout() {
      var m = !!(mq && mq.matches);
      if (m !== mobile()) {
        nav.classList.toggle('vmm-mobile', m);
        if (open) hide(open);
        if (!m) drawer(false);
        nav.querySelectorAll('.vmm-panel, .vmm-drop').forEach(function (p) { p.style.left = ''; p.style.top = ''; p.style.width = ''; });
      }
      placeAll();
    }
    // Closed panels are only invisible: they still count towards the page's
    // scrollable width. Left at their CSS spot (left: 0 of the nav, up to
    // --vmm-maxw wide) they reach past the right edge whenever the nav sits
    // to the right, and the whole page scrolls sideways. So every panel is
    // placed inside the viewport up front and again on resize, not just the
    // open one.
    function placeAll() { if (!mobile()) items().forEach(place); }
    var resizeFrame = 0;
    if (mq) (mq.addEventListener ? mq.addEventListener('change', layout) : mq.addListener(layout));
    window.addEventListener('resize', function () {
      cancelAnimationFrame(resizeFrame);
      resizeFrame = requestAnimationFrame(placeAll);
    }, { passive: true });
    window.addEventListener('scroll', function () { if (open && !mobile()) { place(open); if (overlay) dimFrom(open); } }, { passive: true });
    nav.querySelectorAll('.vmm-panel').forEach(stage);
    layout();

    // The theme may restyle itself after load — a light/dark switch, a
    // sticky header that turns solid: read the colours again once its
    // transition has settled.
    var redo = 0;
    var again = function () { clearTimeout(redo); redo = setTimeout(function () { adoptColours(nav); }, 60); setTimeout(function () { adoptColours(nav); }, 450); };
    if (window.MutationObserver) {
      new MutationObserver(again).observe(document.documentElement, { attributes: true });
      new MutationObserver(again).observe(document.body, { attributes: true });
    }
    var scheme = window.matchMedia('(prefers-color-scheme: dark)');
    if (scheme.addEventListener) scheme.addEventListener('change', again);
    if (pinned) {
      var it = nav.querySelector('.vmm-item[data-id="' + pinned.replace(/"/g, '') + '"]');
      if (it && it.classList.contains('vmm-has-sub')) { setTimeout(function () { show(it); }, 60); }
    }
  }

  // A panel's image block as a stage for its links' pictures. Two layers
  // over the block's own picture take turns, so moving from link to link
  // crossfades instead of flashing back to the original.
  function stage(panel) {
    var fig = panel.querySelector('.vmm-b-image .vmm-img');
    var links = panel.querySelectorAll('a[data-img]');
    if (!fig || !links.length || !fig.querySelector('img')) return;
    var cap = fig.querySelector('.vmm-img-cap');
    var b = cap && cap.querySelector('b'), sm = cap && cap.querySelector('small');
    var orig = { b: b ? b.textContent : '', s: sm ? sm.textContent : '', href: fig.getAttribute('href') };
    var layers = [0, 1].map(function () {
      var im = document.createElement('img');
      im.className = 'vmm-img-next'; im.alt = ''; im.setAttribute('aria-hidden', 'true'); im.decoding = 'async';
      fig.insertBefore(im, cap || null);
      return im;
    });
    var cur = null, top = 0, warmed = false;
    function warm() {
      if (warmed) return;
      warmed = true;
      links.forEach(function (a) { var i = new Image(); i.src = a.getAttribute('data-img'); });
    }
    function words(a) {
      var l = a.querySelector('.vmm-l-label'), d = a.querySelector('.vmm-l-text small');
      if (b) b.textContent = l ? l.textContent : a.textContent;
      if (sm) sm.textContent = d ? d.textContent : '';
    }
    function to(a) {
      if (a === cur) return;
      cur = a;
      if (!a) {
        layers.forEach(function (im) { im.classList.remove('is-on'); });
        if (b) b.textContent = orig.b;
        if (sm) sm.textContent = orig.s;
        if (orig.href) fig.setAttribute('href', orig.href);
        return;
      }
      var next = layers[1 - top], prev = layers[top];
      var show = function () {
        if (cur !== a) return;
        next.classList.add('is-on'); prev.classList.remove('is-on');
        // the newest picture always on top
        fig.insertBefore(next, cap || null);
        top = 1 - top;
      };
      next.onload = show;
      next.src = a.getAttribute('data-img');
      if (next.complete && next.naturalWidth) show();
      words(a);
      if (fig.tagName === 'A') fig.setAttribute('href', a.getAttribute('href'));
    }
    panel.addEventListener('mouseenter', warm);
    panel.addEventListener('focusin', warm);
    links.forEach(function (a) {
      a.addEventListener('mouseenter', function () { to(a); });
      a.addEventListener('focus', function () { to(a); });
    });
    panel.addEventListener('mouseleave', function () { to(null); });
    panel.addEventListener('focusout', function (e) { if (!panel.contains(e.relatedTarget)) to(null); });
  }

  function init() { document.querySelectorAll('[data-vmm]').forEach(setup); }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init); else init();
  window.addEventListener('load', function () { document.querySelectorAll('[data-vmm]').forEach(adoptColours); });
})();
