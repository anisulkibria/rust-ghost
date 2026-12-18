/* Brightside — behaviour only. Every word is already in the page; this adds motion. */
(function () {
    "use strict";
    var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var $ = function (s, r) { return (r || document).querySelector(s); };
    var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };

    /* header: compact with a soft shadow once the page scrolls */
    var header = $("[data-bs-header]");
    var onScroll = function () { if (header) header.classList.toggle("is-stuck", window.scrollY > 40); };
    window.addEventListener("scroll", onScroll, { passive: true }); onScroll();

    /* an #anchor link is a place on a page, never "the current page" */
    $$(".bs-nav .nav-current").forEach(function (li) {
        var a = li.querySelector("a");
        if (a && a.getAttribute("href").indexOf("#") !== -1) li.className = li.className.replace(/\bnav-current\b/, "").trim();
    });

    /* mobile menu; a modal sheet: closes on Escape, on any tap inside it, or when the phone layout is left */
    var burger = $("[data-bs-menu]"), nav = $("[data-bs-nav]");
    var navTop = function () { return (header ? header.getBoundingClientRect().bottom : 76) + "px"; };
    /* where the reader was: recorded on every scroll while the sheet is closed, so no lock-time
       offset reset can defeat the restore when the sheet closes */
    var pageY = window.scrollY, openedAt = 0;
    var setMenu = function (open) {
        burger.setAttribute("aria-expanded", String(open));
        nav.classList.toggle("is-open", open);
        if (open) {
            openedAt = Date.now();
            /* lock the scroller itself: html keeps the scroll position and the sticky header stays put.
               overflow on body would instead make body a scroll container — the sticky header re-anchors
               to the top of the document, and the open panel lands off-screen (a blank white page). */
            document.documentElement.style.overflow = "hidden";
            /* hang the panel from the header's live bottom edge, announcement bar or not */
            nav.style.top = navTop();
        } else {
            document.documentElement.style.overflow = "";
            /* a browser that dropped the offset on lock: put the reader back where they were */
            if (window.scrollY !== pageY) window.scrollTo(0, pageY);
            setTimeout(function () { if (!nav.classList.contains("is-open")) nav.style.top = ""; }, 400);
        }
    };
    if (burger && nav) {
        burger.addEventListener("click", function () { setMenu(burger.getAttribute("aria-expanded") !== "true"); });
        /* everything in the sheet dismisses it: links navigate, empty space just closes */
        nav.addEventListener("click", function () { setMenu(false); });
        document.addEventListener("keydown", function (e) { if (e.key === "Escape" && nav.classList.contains("is-open")) setMenu(false); });
        /* iOS scrolls the page behind overflow: hidden — freeze page touches while the sheet is open */
        document.addEventListener("touchmove", function (e) {
            if (nav.classList.contains("is-open") && !e.target.closest("[data-bs-nav]")) e.preventDefault();
        }, { passive: false });
        /* while closed, keep the reader's place recorded; while open, a page that still scrolls
           behind the sheet is telling us the reader wants the page — close (ignore the lock's settle) */
        window.addEventListener("scroll", function () {
            if (!nav.classList.contains("is-open")) pageY = window.scrollY;
            else if (Date.now() - openedAt > 400) setMenu(false);
        }, { passive: true });
        /* rotation or a changing UI: keep the sheet hanging from the header */
        window.addEventListener("resize", function () { if (nav.classList.contains("is-open")) nav.style.top = navTop(); });
        /* leaving the phone layout puts the nav back in the header row; don't leave the page locked */
        var desk = window.matchMedia("(min-width: 1025px)");
        var onDesk = function (m) { if (m.matches) setMenu(false); };
        if (desk.addEventListener) desk.addEventListener("change", onDesk); else desk.addListener(onDesk);
    }

    /* scroll reveal */
    var items = $$(".bs-reveal");
    if (!("IntersectionObserver" in window) || reduce) items.forEach(function (el) { el.classList.add("is-in"); });
    else {
        var io = new IntersectionObserver(function (entries) {
            entries.forEach(function (en) { if (en.isIntersecting) { en.target.classList.add("is-in"); io.unobserve(en.target); } });
        }, { rootMargin: "0px 0px -8% 0px", threshold: 0.08 });
        items.forEach(function (el) { io.observe(el); });
    }

    /* copy link */
    $$("[data-bs-copy]").forEach(function (b) {
        b.addEventListener("click", function () {
            var done = function () { var t = b.textContent; b.textContent = "Copied"; setTimeout(function () { b.textContent = t; }, 1600); };
            if (navigator.clipboard) navigator.clipboard.writeText(b.getAttribute("data-bs-copy")).then(done); else done();
        });
    });
})();
