/* Wellspring — Copyright (c) 2027 Vuuut. See LICENSE. */
(function () {
    "use strict";

    var nav = document.getElementById("ws-nav");

    /* Menu items that do not fit move into the "more" dropdown. */
    function fitMenu() {
        if (!nav) return;
        var menu = nav.querySelector(".ws-nav-menu");
        var list = menu && menu.querySelector(".nav");
        var more = menu && menu.querySelector(".ws-more");
        var drop = more && more.querySelector(".ws-dropdown");
        if (!list || !more || !drop) { nav.classList.add("is-measured"); return; }

        // Put everything back first, then measure.
        while (drop.firstElementChild) list.appendChild(drop.firstElementChild);
        more.classList.remove("has-items", "is-mega", "is-open");

        if (window.innerWidth < 768) { nav.classList.add("is-measured"); return; }

        // At most nine items on the bar; the rest go under the dots. On
        // narrower screens, also keep 64px of air beside the menu.
        var MAX_ITEMS = 9;
        while (list.children.length > MAX_ITEMS || (list.offsetWidth + 64 > menu.offsetWidth && list.lastElementChild)) {
            drop.insertBefore(list.lastElementChild, drop.firstElementChild);
            more.classList.add("has-items");
        }
        if (drop.children.length >= 10) {
            more.classList.add("is-mega");
            drop.style.gridTemplateRows = "repeat(" + Math.ceil(drop.children.length / 2) + ", 1fr)";
        }
        // Open to the right when the toggle sits near the left edge.
        drop.classList.toggle("is-left", more.getBoundingClientRect().left < window.innerWidth / 2);
        nav.classList.add("is-measured");
    }

    if (nav) {
        /* Masthead: today's date, and only the section bar stays when scrolling. */
        var today = nav.querySelector("[data-ws-today]");
        if (today) {
            var now = new Date();
            today.setAttribute("datetime", now.toISOString().slice(0, 10));
            today.textContent = new Intl.DateTimeFormat(document.documentElement.lang || undefined, { weekday: "long", day: "numeric", month: "long", year: "numeric" }).format(now);
        }
        var sections = nav.querySelector(".ws-sections");
        var stick = 0;
        var measureStick = function () {
            if (!sections) return;
            stick = window.innerWidth < 768 ? 0 : sections.offsetTop;
            nav.style.setProperty("--ws-stick", stick + "px");
        };
        measureStick();
        window.addEventListener("resize", measureStick);
        if (document.fonts && document.fonts.ready) document.fonts.ready.then(measureStick);

        /* The bar tightens and gets a hairline once the page scrolls. */
        var scrolled = function () {
            nav.classList.toggle("is-scrolled", window.scrollY > 8);
            if (sections) nav.classList.toggle("is-stuck", stick > 0 && window.scrollY >= stick);
        };
        window.addEventListener("scroll", scrolled, { passive: true });
        scrolled();

        var more = nav.querySelector(".ws-more");
        var toggle = nav.querySelector(".ws-more-toggle");
        if (toggle) {
            toggle.addEventListener("click", function (e) {
                e.stopPropagation();
                var open = more.classList.toggle("is-open");
                toggle.setAttribute("aria-expanded", open ? "true" : "false");
            });
            document.addEventListener("click", function (e) {
                if (!more.contains(e.target)) {
                    more.classList.remove("is-open");
                    toggle.setAttribute("aria-expanded", "false");
                }
            });
        }

        var burger = nav.querySelector(".ws-burger");
        if (burger) {
            burger.addEventListener("click", function () {
                var open = nav.classList.toggle("is-open");
                document.documentElement.classList.toggle("ws-menu-open", open);
                burger.setAttribute("aria-expanded", open ? "true" : "false");
            });
        }

        var timer;
        window.addEventListener("resize", function () {
            clearTimeout(timer);
            timer = setTimeout(fitMenu, 100);
        });
        if (document.fonts && document.fonts.ready) document.fonts.ready.then(fitMenu);
        fitMenu();
    }

    /* Wide tables scroll sideways instead of breaking the column. */
    document.querySelectorAll(".ws-content > table").forEach(function (table) {
        var wrap = document.createElement("div");
        wrap.className = "ws-table";
        table.parentNode.insertBefore(wrap, table);
        wrap.appendChild(table);
    });

    /* Section fronts: skip stories the homepage already shows above or
       below, then keep three per section, the first one with its picture. */
    var shown = {};
    document.querySelectorAll(".ws-hero .ws-card-title-link, .ws-list .ws-card-title-link").forEach(function (a) {
        shown[a.pathname] = true;
    });
    document.querySelectorAll(".ws-topic").forEach(function (topic) {
        var posts = Array.prototype.slice.call(topic.querySelectorAll(".ws-topic-post"));
        var path = function (post) {
            var link = post.querySelector(".ws-card-title-link");
            return link ? link.pathname : "";
        };
        var keep = posts.filter(function (post) { return !shown[path(post)]; }).slice(0, 3);
        // Everything in this section is already on the page: keep its
        // newest story rather than leave an empty column.
        if (!keep.length) keep = posts.slice(0, 1);
        posts.forEach(function (post) {
            var i = keep.indexOf(post);
            if (i < 0) {
                post.remove();
                return;
            }
            post.classList.toggle("is-lead", i === 0);
            shown[path(post)] = true; // a story with two sections shows once
        });
    });
})();
