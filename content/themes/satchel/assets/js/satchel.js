/* Satchel: header, menus, homepage facts and figures, reveals.
 * Everything here is an enhancement: the pages read and link without it. */
(function () {
  "use strict";
  var doc = document.documentElement;
  doc.classList.add("js");
  var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* ---------- header: a shadow once the page scrolls */
  var head = document.querySelector("[data-head]");
  if (head) {
    var stuck = function () { head.classList.toggle("is-stuck", window.scrollY > 40); };
    stuck();
    window.addEventListener("scroll", stuck, { passive: true });
  }

  /* ---------- the drawer on small screens */
  var burger = document.querySelector("[data-burger]");
  if (burger) {
    burger.addEventListener("click", function () {
      var open = !doc.classList.contains("nav-open");
      doc.classList.toggle("nav-open", open);
      burger.setAttribute("aria-expanded", open ? "true" : "false");
    });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && doc.classList.contains("nav-open")) { doc.classList.remove("nav-open"); burger.setAttribute("aria-expanded", "false"); burger.focus(); }
    });
  }

  /* ---------- dropdowns: hover on desktop, tap anywhere */
  document.querySelectorAll("[data-drop] > a").forEach(function (a) {
    var li = a.parentElement;
    a.addEventListener("click", function (e) {
      var touch = window.matchMedia("(max-width: 1040px), (hover: none)").matches;
      if (!touch && li.classList.contains("is-open")) return;
      if (touch || !li.classList.contains("is-open")) {
        e.preventDefault();
        var on = !li.classList.contains("is-open");
        li.parentElement.querySelectorAll(":scope > .is-open").forEach(function (o) { if (o !== li) { o.classList.remove("is-open"); o.firstElementChild.setAttribute("aria-expanded", "false"); } });
        li.classList.toggle("is-open", on);
        a.setAttribute("aria-expanded", on ? "true" : "false");
      }
    });
  });
  document.addEventListener("click", function (e) {
    document.querySelectorAll("[data-drop].is-open").forEach(function (li) { if (!li.contains(e.target)) { li.classList.remove("is-open"); li.firstElementChild.setAttribute("aria-expanded", "false"); } });
  });

  /* ---------- hero facts: "a; b; c" from the theme setting */
  var facts = document.querySelector("[data-split]");
  if (facts) {
    var parts = facts.getAttribute("data-split").split(";").map(function (s) { return s.trim(); }).filter(Boolean);
    facts.querySelectorAll("li").forEach(function (li, i) {
      if (parts[i]) li.querySelector("span").textContent = parts[i]; else li.classList.add("is-empty");
    });
  }

  /* ---------- figures: "4,200 | Students; 9 | Faculties" */
  var stats = document.querySelector("[data-stats]");
  if (stats) {
    stats.getAttribute("data-stats").split(";").slice(0, 4).forEach(function (pair) {
      var bits = pair.split("|"), n = (bits[0] || "").trim(), l = (bits[1] || "").trim();
      if (!n) return;
      var li = document.createElement("li"), b = document.createElement("b"), s = document.createElement("span");
      b.textContent = n; s.textContent = l; li.appendChild(b); li.appendChild(s); stats.appendChild(li);
    });
  }

  /* ---------- today's date, in the visitor's own time */
  var today = document.querySelector("[data-today]");
  if (today && window.Intl) {
    try { today.textContent = new Intl.DateTimeFormat(document.documentElement.lang || undefined, { weekday: "long", day: "numeric", month: "long" }).format(new Date()); } catch (e) {}
  }

  /* ---------- the classes page: show one stage */
  var cf = document.querySelector("[data-class-filter]");
  if (cf) {
    var groups = document.querySelectorAll("[data-group]");
    cf.addEventListener("click", function (e) {
      var b = e.target.closest("button[data-stage]");
      if (!b) return;
      cf.querySelectorAll("button").forEach(function (x) { x.setAttribute("aria-pressed", x === b ? "true" : "false"); });
      groups.forEach(function (g) { g.hidden = !!b.dataset.stage && g.dataset.group !== b.dataset.stage; });
    });
  }

  /* ---------- count the figures up when they come into view */
  function countUp(b) {
    var raw = b.textContent, m = raw.match(/^([^\d]*)([\d,]+)(.*)$/);
    if (!m || reduce) return;
    var target = parseInt(m[2].replace(/,/g, ""), 10), comma = m[2].indexOf(",") > -1, t0 = null;
    if (!target || target > 1e7 || /^(1[89]|20)\d\d$/.test(m[2])) return; // leave years alone
    function frame(t) {
      if (!t0) t0 = t;
      var p = Math.min(1, (t - t0) / 1400), v = Math.round(target * (1 - Math.pow(1 - p, 3)));
      b.textContent = m[1] + (comma ? v.toLocaleString("en") : v) + m[3];
      if (p < 1) requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  /* ---------- reveals */
  var targets = document.querySelectorAll(".sec-h, .stage, .letter-copy, .letter-art, .stats li, .note, .ruled, .evc, .card, .steps li, .join-copy, .class, .cf-group");
  if ("IntersectionObserver" in window && !reduce) {
    targets.forEach(function (el, i) { el.setAttribute("data-reveal", ""); el.style.transitionDelay = (i % 5) * 70 + "ms"; });
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) {
        if (!en.isIntersecting) return;
        en.target.classList.add("is-in");
        if (en.target.matches(".stats li")) countUp(en.target.querySelector("b"));
        io.unobserve(en.target);
      });
    }, { rootMargin: "0px 0px -8% 0px", threshold: 0.12 });
    targets.forEach(function (el) { io.observe(el); });
  }
})();
