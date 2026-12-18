/* Halyard — behaviour only. Every word is already in the page; this adds motion. */
(function () {
    "use strict";
    var doc = document.documentElement;
    doc.classList.add("js");
    var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var $ = function (s, r) { return (r || document).querySelector(s); };
    var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };

    /* hero photo: shown once decoded, so it fades in whole instead of streaming in */
    $$(".hy-hero-photo img").forEach(function (img) {
        var show = function () { img.classList.add("is-in"); };
        if (img.complete) show(); else { img.addEventListener("load", show); img.addEventListener("error", show); }
    });

    /* header: glass once the page scrolls */
    var header = $("[data-hy-header]");
    var onScroll = function () { if (header) header.classList.toggle("is-stuck", window.scrollY > 8); };
    window.addEventListener("scroll", onScroll, { passive: true }); onScroll();

    /* an #anchor link is a place on a page, never "the current page" */
    $$(".hy-nav .nav-current").forEach(function (li) {
        var a = li.querySelector("a");
        if (a && a.getAttribute("href").indexOf("#") !== -1) li.className = li.className.replace(/\bnav-current\b/, "").trim();
    });

    /* mobile menu */
    var burger = $("[data-hy-menu]"), nav = $("[data-hy-nav]");
    if (burger && nav) burger.addEventListener("click", function () {
        var open = burger.getAttribute("aria-expanded") !== "true";
        burger.setAttribute("aria-expanded", String(open));
        nav.classList.toggle("is-open", open);
    });

    /* light / dark */
    var schemeBtn = $("[data-hy-scheme]");
    if (schemeBtn) schemeBtn.addEventListener("click", function () {
        var cur = doc.dataset.scheme;
        if (cur === "auto") cur = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
        var next = cur === "dark" ? "light" : "dark";
        doc.dataset.scheme = next;
        try { localStorage.setItem("hy-scheme", next); } catch (e) {}
    });

    /* the console straightens as it scrolls into view */
    var consoleEl = $("[data-hy-console]");
    if (consoleEl && !reduce) {
        var tilt = function () {
            var r = consoleEl.getBoundingClientRect(), vh = window.innerHeight;
            var p = Math.min(1, Math.max(0, (vh - r.top) / (vh * 0.75)));
            consoleEl.style.setProperty("--tilt", (14 * (1 - p)).toFixed(2) + "deg");
        };
        window.addEventListener("scroll", tilt, { passive: true }); tilt();
    }

    /* count-up figures */
    var fmt = function (el, v) {
        var target = parseFloat(el.dataset.hyCount), dec = (el.dataset.hyCount.split(".")[1] || "").length;
        var n = dec ? v.toFixed(dec) : Math.round(v).toLocaleString("en-US");
        el.textContent = (el.dataset.pre || "") + n + (el.dataset.suf || "");
        return target;
    };
    $$("[data-hy-count]").forEach(function (el) {
        if (reduce) return;
        var target = parseFloat(el.dataset.hyCount), t0 = null;
        fmt(el, 0);
        var step = function (t) {
            if (!t0) t0 = t;
            var k = Math.min(1, (t - t0) / 1800), e = 1 - Math.pow(1 - k, 4);
            fmt(el, target * e);
            if (k < 1) requestAnimationFrame(step);
        };
        setTimeout(function () { requestAnimationFrame(step); }, 600);
    });

    /* the cursor walks over and approves the drafts, then the scene resets */
    var stage = $("[data-hy-stage]");
    if (stage && !reduce) {
        var cursor = $(".hy-cursor", stage), approve = $("[data-hy-approve]", stage);
        var run = function () {
            if (!cursor || !approve || approve.offsetParent === null) return;
            var s = stage.getBoundingClientRect(), b = approve.getBoundingClientRect(), c = cursor.getBoundingClientRect();
            cursor.classList.add("is-on");
            cursor.style.transform = "translate(" + (b.left + b.width / 2 - c.left + 0) + "px," + (b.top + b.height / 2 - c.top) + "px)";
            setTimeout(function () { approve.classList.add("is-press"); }, 1150);
            setTimeout(function () { approve.classList.remove("is-press"); approve.classList.add("is-done"); approve.textContent = "Approved ✓"; }, 1300);
            setTimeout(function () { cursor.classList.remove("is-on"); cursor.style.transform = ""; }, 2600);
            setTimeout(function () { approve.classList.remove("is-done"); approve.textContent = "Approve"; }, 6200);
            void s;
        };
        setTimeout(run, 3200); setInterval(run, 8000);
    }

    /* platform tour: the step in the middle of the screen picks the screen */
    var steps = $$("[data-hy-steps] .hy-step"), screens = $$("[data-hy-screens] .hy-screen");
    if (steps.length && "IntersectionObserver" in window) {
        var setStep = function (i) {
            steps.forEach(function (s, j) { s.classList.toggle("is-on", j === i); });
            screens.forEach(function (s, j) { s.classList.toggle("is-on", j === i % screens.length); });
        };
        var io = new IntersectionObserver(function (es) {
            es.forEach(function (e) { if (e.isIntersecting) setStep(steps.indexOf(e.target)); });
        }, { rootMargin: "-45% 0px -45% 0px" });
        steps.forEach(function (s) { io.observe(s); });
    }

    /* workflow canvas: hovering a node lights its wires */
    var canvas = $("[data-hy-canvas]");
    if (canvas) $$(".hy-node", canvas).forEach(function (n) {
        var ids = (n.dataset.path || "").split(" ");
        var set = function (on) { ids.forEach(function (id) { var p = document.getElementById("hy-" + id); if (p) p.classList.toggle("is-lit", on); }); };
        n.addEventListener("mouseenter", function () { set(true); });
        n.addEventListener("mouseleave", function () { set(false); });
    });

    /* billing cycle */
    var cycle = $("[data-hy-cycle]");
    if (cycle) cycle.addEventListener("click", function (ev) {
        var btn = ev.target.closest("button"); if (!btn) return;
        var c = btn.dataset.cycle;
        $$("button", cycle).forEach(function (b) { b.classList.toggle("is-on", b === btn); });
        $$("[data-show]").forEach(function (p) { p.hidden = p.dataset.show !== c; });
        $$("[data-monthly]").forEach(function (a) { a.setAttribute("href", a.dataset[c]); });
    });

    /* gentle reveal on scroll */
    if ("IntersectionObserver" in window && !reduce) {
        var groups = [".hy-sec-head", ".hy-tile", ".hy-story", ".hy-plan", ".hy-card", ".hy-stat", ".hy-log", ".hy-qa details", ".hy-node", ".hy-cta-in", ".hy-tl-item"];
        var items = $$(groups.join(",")).filter(function (el) { return !el.closest(".hy-hero"); });
        var ro = new IntersectionObserver(function (es) {
            es.forEach(function (e) { if (e.isIntersecting) { e.target.classList.add("is-in"); ro.unobserve(e.target); } });
        }, { rootMargin: "0px 0px -8% 0px" });
        items.forEach(function (el) {
            var sib = el.parentElement ? Array.prototype.indexOf.call(el.parentElement.children, el) : 0;
            el.style.setProperty("--rd", Math.min(sib, 5) * 70 + "ms");
            el.classList.add("hy-reveal"); ro.observe(el);
        });
    }

    /* article contents from its headings */
    var toc = $("[data-hy-toc]"), prose = $("[data-hy-prose]");
    if (toc && prose) {
        var hs = $$("h2, h3", prose).filter(function (h) { return h.textContent.trim(); });
        if (hs.length > 1) {
            var ol = $("ol", toc);
            hs.forEach(function (h, i) {
                if (!h.id) h.id = "s-" + i + "-" + h.textContent.trim().toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 40);
                var li = document.createElement("li"), a = document.createElement("a");
                a.href = "#" + h.id; a.textContent = h.textContent; if (h.tagName === "H3") a.className = "is-sub";
                li.appendChild(a); ol.appendChild(li);
            });
            toc.classList.add("has-items");
            var links = $$("a", toc);
            var spy = new IntersectionObserver(function (es) {
                es.forEach(function (e) {
                    if (!e.isIntersecting) return;
                    links.forEach(function (a) { a.classList.toggle("is-on", a.getAttribute("href") === "#" + e.target.id); });
                });
            }, { rootMargin: "0px 0px -70% 0px" });
            hs.forEach(function (h) { spy.observe(h); });
        }
    }

    /* copy link */
    $$("[data-hy-copy]").forEach(function (b) {
        b.addEventListener("click", function () {
            if (!navigator.clipboard) return;
            navigator.clipboard.writeText(b.dataset.hyCopy).then(function () {
                var t = b.textContent; b.textContent = "Copied"; setTimeout(function () { b.textContent = t; }, 1600);
            });
        });
    });
})();
