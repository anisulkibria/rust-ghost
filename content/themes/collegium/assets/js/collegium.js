/* Collegium: header, menus, hero, finder, programme filter, reveals.
 * Everything here is an enhancement: the pages read and link without it. */
(function () {
  "use strict";
  var doc = document.documentElement;
  doc.classList.add("js");
  var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var mobile = window.matchMedia("(max-width: 980px)");

  /* ---------- sticky bar: show the small crest once the masthead scrolls away */
  var head = document.querySelector("[data-head]");
  var top = document.querySelector(".hd-top");
  if (head && top && "IntersectionObserver" in window) {
    new IntersectionObserver(function (e) { doc.classList.toggle("is-stuck", !e[0].isIntersecting); }, { threshold: 0 }).observe(top);
  }
  /* the class lives on <html> so `.is-stuck .hd-bar` works with display:contents */

  /* ---------- mobile drawer */
  var burger = document.querySelector("[data-burger]");
  if (burger) {
    burger.addEventListener("click", function () {
      var open = !doc.classList.contains("nav-open");
      doc.classList.toggle("nav-open", open);
      burger.setAttribute("aria-expanded", open ? "true" : "false");
    });
  }

  /* ---------- Study panel + dropdowns: hover intent on desktop, tap on phones */
  var items = document.querySelectorAll(".hd-nav [data-mega], .hd-nav [data-drop]");
  function closeAll(except) {
    items.forEach(function (li) {
      if (li !== except && li.classList.contains("is-open")) {
        li.classList.remove("is-open");
        var a = li.querySelector(":scope > a");
        if (a) a.setAttribute("aria-expanded", "false");
      }
    });
  }
  items.forEach(function (li) {
    var link = li.querySelector(":scope > a");
    var timer;
    function open() { clearTimeout(timer); closeAll(li); li.classList.add("is-open"); if (link) link.setAttribute("aria-expanded", "true"); }
    function close() { li.classList.remove("is-open"); if (link) link.setAttribute("aria-expanded", "false"); }
    li.addEventListener("mouseenter", function () { if (!mobile.matches) { clearTimeout(timer); timer = setTimeout(open, 90); } });
    li.addEventListener("mouseleave", function () { if (!mobile.matches) { clearTimeout(timer); timer = setTimeout(close, 160); } });
    li.addEventListener("focusout", function (e) { if (!li.contains(e.relatedTarget)) close(); });
    if (link) {
      link.addEventListener("click", function (e) {
        // first tap opens, the second follows the link
        if (!li.classList.contains("is-open")) { e.preventDefault(); open(); }
      });
      link.addEventListener("keydown", function (e) {
        if (e.key === "ArrowDown") { e.preventDefault(); open(); var f = li.querySelector(".mega a, .nav-sub a"); if (f) f.focus(); }
      });
    }
  });
  document.addEventListener("keydown", function (e) {
    if (e.key !== "Escape") return;
    var openLi = document.querySelector(".hd-nav .is-open");
    closeAll(null);
    if (openLi) { var a = openLi.querySelector(":scope > a"); if (a) a.focus(); }
    if (doc.classList.contains("nav-open") && burger) { burger.click(); burger.focus(); }
  });
  document.addEventListener("click", function (e) { if (!e.target.closest(".hd-nav")) closeAll(null); });

  /* ---------- hero: crossfade stories, tabs with a progress line, pause on hover */
  var hero = document.querySelector("[data-hero]");
  if (hero) {
    var slides = hero.querySelectorAll("[data-slide]");
    var tabs = hero.querySelectorAll("[data-go]");
    var MS = 7000, at = 0, t;
    hero.style.setProperty("--hero-ms", MS + "ms");
    function show(n) {
      at = (n + slides.length) % slides.length;
      slides.forEach(function (s, i) { s.classList.toggle("is-on", i === at); s.setAttribute("aria-hidden", i === at ? "false" : "true"); });
      tabs.forEach(function (b, i) {
        b.classList.remove("is-on"); void b.offsetWidth;
        b.classList.toggle("is-on", i === at); b.setAttribute("aria-selected", i === at ? "true" : "false");
      });
      var img = slides[at].querySelector("img[loading=lazy]");
      if (img) img.loading = "eager";
      schedule();
    }
    function schedule() { clearTimeout(t); if (slides.length > 1 && !reduce && !hero.classList.contains("is-paused")) t = setTimeout(function () { show(at + 1); }, MS); }
    tabs.forEach(function (b) { b.addEventListener("click", function () { show(+b.dataset.go); }); });
    hero.addEventListener("mouseenter", function () { hero.classList.add("is-paused"); clearTimeout(t); });
    hero.addEventListener("mouseleave", function () { hero.classList.remove("is-paused"); show(at); });
    hero.addEventListener("focusin", function () { hero.classList.add("is-paused"); clearTimeout(t); });
    document.addEventListener("visibilitychange", function () { if (document.hidden) clearTimeout(t); else schedule(); });
    var x0 = null;
    hero.addEventListener("touchstart", function (e) { x0 = e.touches[0].clientX; }, { passive: true });
    hero.addEventListener("touchend", function (e) { if (x0 === null) return; var dx = e.changedTouches[0].clientX - x0; if (Math.abs(dx) > 50) show(at + (dx < 0 ? 1 : -1)); x0 = null; });
    if (reduce) tabs.forEach(function (b) { b.classList.remove("is-on"); });
    schedule();
  }

  /* ---------- course finder: programmes or online courses */
  document.querySelectorAll("[data-finder]").forEach(function (form) {
    form.addEventListener("change", function (e) { if (e.target.name === "kind") form.action = e.target.value; });
    form.addEventListener("submit", function () {
      var k = form.querySelector("input[name=kind]:checked");
      if (k) { form.action = k.value; k.disabled = true; setTimeout(function () { k.disabled = false; }, 0); }
    });
  });

  /* ---------- programme list filter (ims/programs.hbs): ?q= and ?level= */
  var pf = document.querySelector("[data-prog-filter]");
  if (pf) {
    var q = pf.querySelector("input[name=q]"), rows = document.querySelectorAll("[data-prog]"), lv = pf.querySelectorAll("[data-level]");
    var none = document.querySelector("[data-prog-none]"), count = document.querySelector("[data-prog-count]");
    var holder = pf.querySelector("[data-levels]"), seen = {};
    rows.forEach(function (r) {
      var l = r.dataset.level; if (!l || seen[l.toLowerCase()]) return; seen[l.toLowerCase()] = 1;
      var b = document.createElement("button"); b.type = "button"; b.dataset.level = l; b.textContent = l; holder.appendChild(b);
    });
    lv = pf.querySelectorAll("[data-level]");
    var params = new URLSearchParams(location.search), level = params.get("level") || "";
    if (q && params.get("q")) q.value = params.get("q");
    function apply() {
      var term = (q ? q.value : "").trim().toLowerCase(), shown = 0;
      rows.forEach(function (r) {
        var ok = (!term || r.dataset.prog.toLowerCase().indexOf(term) > -1) && (!level || r.dataset.level.toLowerCase() === level.toLowerCase());
        r.hidden = !ok; if (ok) shown++;
      });
      document.querySelectorAll("[data-prog-group]").forEach(function (g) { g.hidden = !g.querySelector("[data-prog]:not([hidden])"); });
      lv.forEach(function (b) { b.setAttribute("aria-pressed", (b.dataset.level || "").toLowerCase() === level.toLowerCase() ? "true" : "false"); });
      if (none) none.hidden = shown > 0;
      if (count) count.textContent = shown;
      var u = new URL(location.href);
      term ? u.searchParams.set("q", term) : u.searchParams.delete("q");
      level ? u.searchParams.set("level", level) : u.searchParams.delete("level");
      history.replaceState(null, "", u);
    }
    if (q) q.addEventListener("input", apply);
    pf.addEventListener("submit", function (e) { e.preventDefault(); apply(); });
    lv.forEach(function (b) { b.addEventListener("click", function () { level = b.dataset.level || ""; apply(); }); });
    apply();
  }

  /* ---------- count the figures up once, when they come into view */
  function countUp(el) {
    var end = parseInt(el.dataset.count, 10);
    if (!end || reduce) return;
    var t0 = null, dur = 1400;
    function f(ts) { if (!t0) t0 = ts; var p = Math.min(1, (ts - t0) / dur); el.textContent = Math.round(end * (1 - Math.pow(1 - p, 3))).toLocaleString(); if (p < 1) requestAnimationFrame(f); }
    requestAnimationFrame(f);
  }

  /* ---------- reveal sections as they arrive */
  var targets = [];
  document.querySelectorAll(".sec-h, .news-grid > *, .studies-grid > li, .progs-list > li, .course, .ev, .dates > li, .notices > li, .explore-grid > li, .jobs > li, .paths > *, .glance-stats > div, .leader-in > *, .banner-in > *, .lead").forEach(function (el) {
    var sibs = el.parentElement ? Array.prototype.indexOf.call(el.parentElement.children, el) : 0;
    el.style.setProperty("--i", Math.min(sibs, 8));
    el.setAttribute("data-reveal", "");
    targets.push(el);
  });
  if ("IntersectionObserver" in window && !reduce) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (!e.isIntersecting) return;
        e.target.classList.add("in");
        e.target.querySelectorAll("[data-count]").forEach(countUp);
        io.unobserve(e.target);
      });
    }, { rootMargin: "0px 0px -8% 0px" });
    targets.forEach(function (el) { io.observe(el); });
  } else {
    targets.forEach(function (el) { el.classList.add("in"); });
  }
})();
