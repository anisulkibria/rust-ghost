/* Slider & Carousel — the public runtime.
 *
 * Every slide is already in the page (vuuut_core::sliders::render), and
 * without this script a slider is a strip that scrolls. This file only adds
 * motion: it marks each slider .is-ready, moves the track or swaps the active
 * slide, and wires arrows, dots, thumbnails, swipe, keyboard, wheel and
 * autoplay. It reads its options from the data-vsl attribute (escaped JSON
 * written by the server) and never writes markup from text.
 *
 * Autoplay stops while the pointer or focus is inside, while the slider is
 * off screen or the tab is hidden, and never starts for anybody who asked
 * their system for reduced motion.
 */
(function () {
  'use strict';

  var reduce = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);

  function ticker(root, o) {
    var track = root.querySelector('.vsl-track');
    if (!track) { return; }
    if (o.pauseHover) { root.classList.add('vsl-ph'); }
    function measure() {
      var half = track.scrollWidth / 2;
      var speed = Math.max(10, Number(o.tickerSpeed) || 60);
      if (half > 0) { root.style.setProperty('--vsl-tick', (half / speed).toFixed(2) + 's'); }
    }
    measure();
    if (window.ResizeObserver) { new ResizeObserver(measure).observe(track); }
    root.classList.add('is-ready');
  }

  function init(root) {
    if (root.__vsl) { return; }
    root.__vsl = true;
    var o = {};
    try { o = JSON.parse(root.getAttribute('data-vsl') || '{}'); } catch (err) { o = {}; }
    if (o.kind === 'ticker') { ticker(root, o); return; }

    var viewport = root.querySelector('.vsl-viewport');
    var track = root.querySelector('.vsl-track');
    if (!viewport || !track) { return; }
    var slides = Array.prototype.slice.call(track.children).filter(function (el) { return el.classList.contains('vsl-slide'); });
    var n = slides.length;
    if (!n) { return; }

    var stacked = o.effect && o.effect !== 'slide';
    var cover = o.kind === 'coverflow';
    var centred = !!o.center || cover;
    /* A centred row that loops goes round in a ring, so both neighbours show
     * at the first and the last slide too. A short row is doubled for it. */
    var ring = centred && !cover && !stacked && !!o.loop && n > 1;
    var cells = slides;
    var spot = 0;
    if (ring) {
      root.classList.add('vsl-ring');
      for (var copies = n < 3 ? 2 : n < 5 ? 1 : 0; copies > 0; copies--) {
        cells = cells.concat(slides.map(function (s) {
          var c = s.cloneNode(true);
          Array.prototype.forEach.call(c.querySelectorAll('[id]'), function (el) { el.removeAttribute('id'); });
          track.appendChild(c);
          return c;
        }));
      }
    }
    function mod(a, b) { return ((a % b) + b) % b; }
    var prev = root.querySelector('.vsl-prev');
    var next = root.querySelector('.vsl-next');
    var dots = Array.prototype.slice.call(root.querySelectorAll('[data-go]'));
    var thumbs = root.querySelector('.vsl-thumbs');
    var now = root.querySelector('.vsl-now');
    var progress = root.querySelector('.vsl-progress');
    var pause = root.querySelector('.vsl-pause');
    var paused = false;
    var index = 0;
    var timer = null;
    var hover = false;
    var focused = false;
    var onScreen = true;

    root.classList.add('is-ready');
    viewport.setAttribute('tabindex', '0');

    function perView() {
      if (stacked) { return 1; }
      var v = parseFloat(getComputedStyle(root).getPropertyValue('--pv'));
      return Math.max(1, Math.round(v || 1));
    }
    function last() { return centred ? n - 1 : Math.max(0, n - perView()); }
    function gap() { return parseFloat(getComputedStyle(track).columnGap) || 0; }

    function place() {
      if (stacked) {
        slides.forEach(function (s, i) {
          var k = (i - index + n) % n;
          s.style.setProperty('--k', String(Math.min(k, 4)));
          s.classList.toggle('is-gone', o.effect === 'stack' && k === n - 1 && n > 2);
          s.classList.toggle('is-deep', k > 3 && k !== n - 1);
        });
        return;
      }
      var w = slides[0].getBoundingClientRect().width;
      var g = gap();
      var x;
      if (ring) {
        var m = cells.length;
        x = (viewport.clientWidth - w) / 2 - spot * (w + g);
        cells.forEach(function (s, i) {
          var rel = mod(i - spot, m);
          if (rel > m / 2) { rel -= m; }
          s.style.transform = 'translateX(' + ((spot + rel - i) * (w + g)).toFixed(2) + 'px)';
        });
      } else if (centred) {
        x = (viewport.clientWidth - w) / 2 - index * (w + g);
      } else {
        var total = n * w + (n - 1) * g;
        x = -index * (w + g);
        x = Math.max(x, Math.min(0, viewport.clientWidth - total));
      }
      track.style.transform = 'translate3d(' + x.toFixed(2) + 'px,0,0)';
      if (cover) {
        slides.forEach(function (s, i) {
          var off = Math.max(-3, Math.min(3, i - index));
          var a = Math.abs(off);
          s.style.transform = 'rotateY(' + (-off * 40) + 'deg) translateZ(' + (-a * 150) + 'px) scale(' + (1 - a * 0.06) + ')';
          s.style.zIndex = String(10 - a);
          s.style.opacity = a > 2 ? '0' : '1';
        });
      }
    }

    /* Slides off to the side never scroll into view, so a lazy photo there
     * would only start loading as it slides in. The ones shown and their
     * neighbours on both sides are fetched now. */
    var near = !window.IntersectionObserver;
    function warm(i, pv) {
      if (!near) { return; }
      var reach = stacked || cover ? 2 : pv + 1;
      var at = ring ? i % n : i;
      var d = Math.min(Math.abs(at - index), n - Math.abs(at - index));
      if (d > reach && !(i >= index && i < index + pv + reach)) { return; }
      Array.prototype.forEach.call(cells[i].querySelectorAll('img[loading="lazy"]'), function (img) { img.loading = 'eager'; });
    }

    function update() {
      var pv = perView();
      cells.forEach(function (s, i) {
        warm(i, pv);
        var here = ring ? i === mod(spot, cells.length) : i === index;
        var shown = (stacked || centred) ? here : (i >= index && i < index + pv);
        s.classList.toggle('is-active', here);
        s.setAttribute('aria-hidden', shown ? 'false' : 'true');
        Array.prototype.forEach.call(s.querySelectorAll('a,button,video,[tabindex]'), function (el) {
          if (shown) { el.removeAttribute('tabindex'); } else { el.setAttribute('tabindex', '-1'); }
        });
        var v = s.querySelector('video');
        if (v) {
          try { if (shown) { v.play(); } else { v.pause(); } } catch (err) { /* autoplay refused */ }
        }
      });
      var max = last();
      dots.forEach(function (d) {
        var i = Number(d.getAttribute('data-go'));
        var on = i === index;
        d.classList.toggle('is-on', on);
        if (on) { d.setAttribute('aria-current', 'true'); } else { d.removeAttribute('aria-current'); }
        // A carousel cannot start at a slide past the last full page.
        d.style.display = !thumbs && !centred && !stacked && i > max ? 'none' : '';
      });
      if (now) { now.textContent = String(index + 1); }
      if (prev) { prev.disabled = !o.loop && index <= 0; }
      if (next) { next.disabled = !o.loop && index >= max; }
      if (thumbs) {
        var t = thumbs.querySelector('.is-on');
        if (t) { thumbs.scrollTo({left: t.offsetLeft - (thumbs.clientWidth - t.clientWidth) / 2, behavior: reduce ? 'auto' : 'smooth'}); }
      }
      place();
    }

    function go(i, byUser) {
      var max = last();
      if (ring) {
        // the short way round
        var step = mod(i - index, n);
        if (step > n / 2 || (step === n / 2 && i < index)) { step -= n; }
        spot += step;
        i = mod(i, n);
      }
      if (i > max) { i = o.loop ? 0 : max; }
      if (i < 0) { i = o.loop ? max : 0; }
      index = i;
      update();
      if (byUser) { schedule(); }
    }

    /* autoplay */
    /* .is-timing runs the line in a dial; the bar has its own class. */
    function stopProgress() { root.classList.remove('is-timing'); if (progress) { progress.classList.remove('is-run'); } }
    function startProgress() {
      stopProgress();
      void root.offsetWidth;
      root.classList.add('is-timing');
      if (progress) { progress.classList.add('is-run'); }
    }
    function schedule() {
      clearTimeout(timer);
      if (!o.autoplay || reduce || n < 2 || last() === 0) { stopProgress(); return; }
      if (paused || (hover && o.pauseHover) || focused || !onScreen || document.hidden) { stopProgress(); return; }
      startProgress();
      timer = setTimeout(function () {
        if (!o.loop && index >= last()) { go(0); } else { go(index + 1); }
        schedule();
      }, Math.max(1000, Number(o.delay) || 6000));
    }

    if (prev) { prev.addEventListener('click', function () { go(index - 1, true); }); }
    if (next) { next.addEventListener('click', function () { go(index + 1, true); }); }
    dots.forEach(function (d) { d.addEventListener('click', function () { go(Number(d.getAttribute('data-go')) || 0, true); }); });

    if (pause) {
      if (!o.autoplay || reduce || last() === 0) {
        pause.hidden = true;
      } else {
        pause.addEventListener('click', function () {
          paused = !paused;
          pause.setAttribute('aria-pressed', paused ? 'true' : 'false');
          pause.setAttribute('aria-label', paused ? 'Play the slides' : 'Pause the slides');
          // Asked to play: the button still has the focus, which would hold it.
          if (!paused) { focused = false; hover = false; }
          schedule();
        });
      }
    }

    root.addEventListener('mouseenter', function () { hover = true; schedule(); });
    root.addEventListener('mouseleave', function () { hover = false; schedule(); });
    root.addEventListener('focusin', function () { focused = true; schedule(); });
    root.addEventListener('focusout', function (e) { if (!root.contains(e.relatedTarget)) { focused = false; schedule(); } });
    document.addEventListener('visibilitychange', schedule);
    if (window.IntersectionObserver) {
      new IntersectionObserver(function (entries) {
        onScreen = entries[0] ? entries[0].isIntersecting : true;
        schedule();
      }, {threshold: 0.25}).observe(root);
      var nearBy = new IntersectionObserver(function (entries) {
        if (entries[0] && entries[0].isIntersecting) { near = true; nearBy.disconnect(); update(); }
      }, {rootMargin: '600px 0px'});
      nearBy.observe(root);
    }

    if (o.keyboard !== false) {
      root.addEventListener('keydown', function (e) {
        if (e.target && /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)) { return; }
        if (e.key === 'ArrowRight') { e.preventDefault(); go(index + 1, true); }
        else if (e.key === 'ArrowLeft') { e.preventDefault(); go(index - 1, true); }
        else if (e.key === 'Home') { e.preventDefault(); go(0, true); }
        else if (e.key === 'End') { e.preventDefault(); go(last(), true); }
      });
    }

    if (o.wheel) {
      var wheelLock = 0;
      viewport.addEventListener('wheel', function (e) {
        var d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : 0;
        if (Math.abs(d) < 12) { return; }
        e.preventDefault();
        var t = Date.now();
        if (t - wheelLock < 450) { return; }
        wheelLock = t;
        go(index + (d > 0 ? 1 : -1), true);
      }, {passive: false});
    }

    /* swipe and drag */
    if (o.drag !== false && n > 1) {
      var startX = 0, startY = 0, dx = 0, base = 0, active = false, moved = false, decided = false, horizontal = false;
      viewport.addEventListener('pointerdown', function (e) {
        if (e.button !== 0 && e.pointerType === 'mouse') { return; }
        active = true; moved = false; decided = false; horizontal = false; dx = 0;
        startX = e.clientX; startY = e.clientY;
        var m = /translate3d\((-?[\d.]+)px/.exec(track.style.transform || '');
        base = m ? parseFloat(m[1]) : 0;
      });
      window.addEventListener('pointermove', function (e) {
        if (!active) { return; }
        dx = e.clientX - startX;
        var dy = e.clientY - startY;
        if (!decided && (Math.abs(dx) > 6 || Math.abs(dy) > 6)) {
          decided = true;
          horizontal = Math.abs(dx) > Math.abs(dy);
          if (horizontal) { root.classList.add('is-dragging'); }
        }
        if (!horizontal) { return; }
        moved = true;
        if (!stacked && !cover) { track.style.transform = 'translate3d(' + (base + dx * 0.9).toFixed(2) + 'px,0,0)'; }
      });
      var end = function () {
        if (!active) { return; }
        active = false;
        root.classList.remove('is-dragging');
        if (!horizontal) { return; }
        var w = slides[0].getBoundingClientRect().width || 1;
        if (Math.abs(dx) > Math.min(70, w * 0.18)) {
          var steps = (stacked || cover) ? 1 : Math.max(1, Math.round(Math.abs(dx) / (w + gap())));
          go(index + (dx < 0 ? steps : -steps), true);
        } else {
          place();
        }
      };
      window.addEventListener('pointerup', end);
      window.addEventListener('pointercancel', end);
      // A drag that ends over a link must not follow it.
      viewport.addEventListener('click', function (e) {
        if (moved) { e.preventDefault(); e.stopPropagation(); moved = false; }
      }, true);
      viewport.addEventListener('dragstart', function (e) { e.preventDefault(); });
    }

    /* The products in a photo stay on their spot when the frame cuts it. */
    function pin(s) {
      var pins = s.querySelectorAll('.vsl-pin');
      var pic = s.querySelector('.vsl-media img, .vsl-media video');
      if (!pins.length || !pic) { return; }
      var nw = pic.naturalWidth || pic.videoWidth;
      var nh = pic.naturalHeight || pic.videoHeight;
      if (!nw) { pic.addEventListener(pic.tagName === 'IMG' ? 'load' : 'loadedmetadata', function () { pin(s); }, {once: true}); return; }
      var box = s.getBoundingClientRect();
      var f = pic.getBoundingClientRect();
      var c = getComputedStyle(pic);
      var at = c.objectPosition.split(' ').map(parseFloat);
      var k = Math[c.objectFit === 'contain' ? 'min' : 'max'](f.width / nw, f.height / nh);
      Array.prototype.forEach.call(pins, function (p) {
        var x = f.left - box.left + (f.width - nw * k) * at[0] / 100 + nw * k * p.dataset.x / 100;
        var y = f.top - box.top + (f.height - nh * k) * (at.length > 1 ? at[1] : 50) / 100 + nh * k * p.dataset.y / 100;
        p.style.left = x.toFixed(1) + 'px';
        p.style.top = y.toFixed(1) + 'px';
        p.hidden = x < 22 || y < 22 || x > box.width - 22 || y > box.height - 22;
        p.classList.toggle('is-end', x > box.width * 0.6);
      });
    }

    if (window.ResizeObserver) {
      var raf = 0;
      new ResizeObserver(function () {
        cancelAnimationFrame(raf);
        raf = requestAnimationFrame(function () { if (index > last()) { index = last(); } update(); cells.forEach(pin); });
      }).observe(viewport);
    }

    update();
    cells.forEach(pin);
    schedule();
  }

  function scan(scope) {
    Array.prototype.forEach.call((scope || document).querySelectorAll('.vsl[data-vsl]'), init);
  }

  // The page width without the vertical scrollbar, for .vsl-w-full/-wide
  // (100vw includes the scrollbar, so a full-bleed slider overflows by it).
  function viewportWidth() {
    var w = document.documentElement.clientWidth;
    if (w > 0) { document.documentElement.style.setProperty('--vsl-vw', w + 'px'); }
  }
  viewportWidth();
  window.addEventListener('resize', viewportWidth);
  if (window.ResizeObserver) { new ResizeObserver(viewportWidth).observe(document.documentElement); }

  window.vuuutSliders = {init: scan};
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function () { scan(); });
  } else {
    scan();
  }
})();
