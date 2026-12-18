/* Overprint — behaviour only. Every word is already in the page; this adds motion. */
(function () {
    "use strict";
    var doc = document.documentElement;
    var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var $ = function (s, r) { return (r || document).querySelector(s); };
    var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };

    /* header: a rule appears once the page scrolls */
    var header = $("[data-op-header]");
    var onScroll = function () { if (header) header.classList.toggle("is-stuck", window.scrollY > 8); };
    window.addEventListener("scroll", onScroll, { passive: true }); onScroll();

    /* an #anchor link is a place on a page, never "the current page" */
    $$(".op-nav .nav-current").forEach(function (li) {
        var a = li.querySelector("a");
        if (a && a.getAttribute("href").indexOf("#") !== -1) li.className = li.className.replace(/\bnav-current\b/, "").trim();
    });

    /* mobile menu; closes when a link is followed */
    var burger = $("[data-op-menu]"), nav = $("[data-op-nav]");
    var setMenu = function (open) {
        burger.setAttribute("aria-expanded", String(open));
        nav.classList.toggle("is-open", open);
        document.body.style.overflow = open ? "hidden" : "";
    };
    if (burger && nav) {
        burger.addEventListener("click", function () { setMenu(burger.getAttribute("aria-expanded") !== "true"); });
        nav.addEventListener("click", function (e) { if (e.target.closest("a")) setMenu(false); });
        document.addEventListener("keydown", function (e) { if (e.key === "Escape" && nav.classList.contains("is-open")) setMenu(false); });
        /* widening past the burger breakpoint with the menu open must not leave the page locked */
        var wide = window.matchMedia("(min-width: 981px)");
        var onWide = function () { if (wide.matches && nav.classList.contains("is-open")) setMenu(false); };
        if (wide.addEventListener) wide.addEventListener("change", onWide); else if (wide.addListener) wide.addListener(onWide);
    }

    /* light / dark, remembered */
    var schemeBtn = $("[data-op-scheme]");
    if (schemeBtn) schemeBtn.addEventListener("click", function () {
        var cur = doc.dataset.scheme;
        if (cur === "auto") cur = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
        var next = cur === "dark" ? "light" : "dark";
        doc.dataset.scheme = next;
        try { localStorage.setItem("op-scheme", next); } catch (e) {}
    });

    /* scroll reveal */
    var items = $$(".op-reveal");
    if (!("IntersectionObserver" in window) || reduce) items.forEach(function (el) { el.classList.add("is-in"); });
    else {
        var io = new IntersectionObserver(function (entries) {
            entries.forEach(function (en) { if (en.isIntersecting) { en.target.classList.add("is-in"); io.unobserve(en.target); } });
        }, { rootMargin: "0px 0px -8% 0px", threshold: 0.08 });
        items.forEach(function (el) { io.observe(el); });
    }

    /* services: the preview print follows the pointer inside its row */
    $$(".op-svc > a").forEach(function (row) {
        row.addEventListener("pointermove", function (e) {
            var r = row.getBoundingClientRect();
            row.style.setProperty("--px", (e.clientX - r.left) + "px");
            row.style.setProperty("--py", (e.clientY - r.top) + "px");
        });
    });

    /* two-ink type nudges away from the pointer, like a loose plate */
    if (!reduce && window.matchMedia("(pointer: fine)").matches) {
        var hero = $(".op-hero");
        if (hero) hero.addEventListener("pointermove", function (e) {
            var r = hero.getBoundingClientRect();
            var x = (e.clientX - r.left) / r.width - 0.5, y = (e.clientY - r.top) / r.height - 0.5;
            $$(".op-h1-b .op-print", hero).forEach(function (el) {
                el.style.setProperty("--mx", (0.05 + x * 0.08).toFixed(3) + "em");
                el.style.setProperty("--my", (-0.035 + y * 0.06).toFixed(3) + "em");
            });
        });
    }

    /* copy link */
    $$("[data-op-copy]").forEach(function (b) {
        b.addEventListener("click", function () {
            var done = function () { var t = b.textContent; b.textContent = "Copied"; setTimeout(function () { b.textContent = t; }, 1600); };
            if (navigator.clipboard) navigator.clipboard.writeText(b.getAttribute("data-op-copy")).then(done); else done();
        });
    });
})();
