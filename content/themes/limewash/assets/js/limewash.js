/* Limewash — dependency-free enhancements. Every one leaves working HTML
   behind if it fails: the form still submits, the photos still show. */
(function () {
    "use strict";
    var $ = function (s, r) { return (r || document).querySelector(s); };
    var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
    var store = {
        get: function (k) { try { return window.localStorage.getItem(k); } catch (e) { return null; } },
        set: function (k, v) { try { window.localStorage.setItem(k, v); } catch (e) {} }
    };

    /* Header, phone menu. */
    var hd = $("[data-header]");
    if (hd) {
        var onScroll = function () { hd.classList.toggle("is-stuck", window.scrollY > 8); };
        onScroll();
        window.addEventListener("scroll", onScroll, { passive: true });
    }
    var menuBtn = $(".ib.menu"), nav = $("#nav");
    if (menuBtn && nav) {
        menuBtn.addEventListener("click", function () {
            var open = nav.classList.toggle("is-open");
            menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
        });
    }

    /* "Homes that feel like you, only calmer": the words after the comma in italics. */
    $$("[data-comma-split]").forEach(function (el) {
        var t = el.textContent.trim(), i = t.indexOf(",");
        if (i < 1) return;
        el.textContent = t.slice(0, i + 1) + " ";
        var em = document.createElement("em");
        em.textContent = t.slice(i + 1).trim();
        el.appendChild(em);
    });

    /* Before & after: only for projects in the "before-after" category, and
       only when there is a second photo to compare. */
    var isTransformation = function (cats) { return (" " + (cats || "") + " ").indexOf(" before-after ") > -1; };
    $$("[data-ba]").forEach(function (ba) {
        var before = $(".ba-before img", ba);
        var ok = isTransformation(ba.getAttribute("data-cats")) && before && before.getAttribute("src");
        if (!ok) { ba.classList.add("is-plain"); return; }
        var range = $(".ba-range", ba);
        var set = function () { ba.style.setProperty("--p", range.value + "%"); };
        range.addEventListener("input", set);
        set();
    });
    $$("[data-ba-flag]").forEach(function (f) { if (isTransformation(f.getAttribute("data-cats"))) f.hidden = false; });
    /* The transformations band keeps only real transformations, and hides itself without any. */
    $$("[data-ba-band]").forEach(function (band) {
        var cards = $$("[data-ba-card]", band).filter(function (c) {
            var keep = isTransformation(c.getAttribute("data-cats"));
            if (!keep) c.hidden = true;
            return keep;
        });
        if (!cards.length) band.hidden = true;
    });

    /* Selected work: hovering or focusing a title shows its room in the arch,
       cross-fading between two layers. Filtering keeps a visible project shown. */
    $$("[data-index]").forEach(function (box) {
        var a = $("[data-index-a]", box), b = $("[data-index-b]", box);
        var title = $("[data-index-title]", box), sub = $("[data-index-sub]", box);
        if (!a || !b) return;
        var front = a, current = null, ticket = 0;
        // Warm the cache so hovering never waits on the network.
        $$(".idx", box).forEach(function (r) { var u = r.getAttribute("data-img"); if (u) { var im = new Image(); im.src = u; } });
        var show = function (row) {
            if (!row || row === current) return;
            if (current) current.classList.remove("is-on");
            current = row;
            row.classList.add("is-on");
            var src = row.getAttribute("data-img");
            if (src) {
                var mine = ++ticket, done = false;
                var back = front === a ? b : a, old = front;
                var reveal = function () {
                    // Once only, and only if no later hover has started since.
                    if (done || mine !== ticket) return;
                    done = true;
                    back.classList.add("is-shown");
                    if (old !== back) old.classList.remove("is-shown");
                    front = back;
                };
                back.onload = reveal;
                back.onerror = function () { done = true; };
                if (back.getAttribute("src") === src && back.complete && back.naturalWidth) reveal();
                else {
                    back.classList.remove("is-shown");
                    back.src = src;
                    if (back.decode) back.decode().then(reveal, function () {}); else if (back.complete && back.naturalWidth) reveal();
                }
            }
            title.textContent = row.getAttribute("data-title") || "";
            sub.textContent = row.getAttribute("data-sub") || "";
        };
        var rows = $$(".idx", box);
        rows.forEach(function (row) {
            row.addEventListener("mouseenter", function () { show(row); });
            row.addEventListener("focusin", function () { show(row); });
        });
        var gone = function (r) { return r.hidden || r.offsetParent === null; };
        var firstVisible = function () { return rows.filter(function (r) { return !gone(r); })[0]; };
        show(rows[0]);
        // When a room filter hides the shown project, move to the first one left.
        if (window.MutationObserver) new MutationObserver(function () {
            if (current && gone(current)) { var f = firstVisible(); current.classList.remove("is-on"); current = null; show(f); }
        }).observe($(".index-list", box), { subtree: true, attributes: true, attributeFilter: ["hidden", "style", "class"] });
    });

    /* Selected work: the room filter. Real buttons that filter the index in
       place — no page change. "Every project" follows the chosen room. */
    $$("[data-room-filter]").forEach(function (bar) {
        var section = bar.closest(".vb-s") || bar.closest("section") || bar.closest("main");
        var list = $("[data-room-list]", section), empty = $("[data-room-empty]", section);
        var more = $("[data-room-more]", section), moreLabel = $("[data-room-more-label]", section);
        if (!list) return;
        var buttons = $$("button[data-room]", bar), rows = $$(":scope > [data-cats]", list);
        var count = $("[data-room-count]", section);
        var setCount = function (n) { if (count) count.textContent = (n < 10 ? "0" : "") + n; };
        setCount(rows.length);
        // Inside {{#get}} the portfolio address renders empty, so borrow the header's Work link.
        var work = $("[data-work-url]");
        var allUrl = (more && more.getAttribute("href")) || (work && work.getAttribute("href")) || "/portfolio/";
        if (more) more.setAttribute("href", allUrl);
        var allBtn = $('button[data-room=""]', bar);
        if (allBtn && !allBtn.getAttribute("data-url")) allBtn.setAttribute("data-url", allUrl);
        buttons.forEach(function (btn) {
            btn.addEventListener("click", function () {
                var room = btn.getAttribute("data-room");
                buttons.forEach(function (b) {
                    var on = b === btn;
                    b.classList.toggle("on", on);
                    b.setAttribute("aria-pressed", on ? "true" : "false");
                });
                var shown = 0;
                rows.forEach(function (row) {
                    var cats = " " + (row.getAttribute("data-cats") || "") + " ";
                    var keep = !room || cats.indexOf(" " + room + " ") > -1;
                    row.classList.remove("is-entering");
                    row.hidden = !keep;
                    if (keep) { row.style.setProperty("--n", shown++); void row.offsetWidth; row.classList.add("is-entering"); }
                });
                if (empty) empty.hidden = shown > 0;
                setCount(shown);
                if (more) {
                    more.setAttribute("href", room ? (btn.getAttribute("data-url") || allUrl) : allUrl);
                    moreLabel.textContent = room ? "All " + btn.firstChild.textContent.trim().toLowerCase() : "Every project";
                }
                // Show the first project of this room in the arch.
                var first = rows.filter(function (r) { return !r.hidden; })[0];
                if (first) first.dispatchEvent(new Event("mouseenter"));
            });
        });
    });

    /* Project plates: a before & after project fades back to its before photo on
       hover. The photo is only fetched once the visitor is near the plate. */
    $$(".plate").forEach(function (plate) {
        var before = $(".plate-before", plate);
        if (!before || !isTransformation(plate.getAttribute("data-cats"))) return;
        plate.classList.add("is-ba");
        var load = function () { if (!before.src) { before.src = before.getAttribute("data-src"); before.hidden = false; } };
        plate.addEventListener("mouseenter", load);
        plate.addEventListener("focusin", load);
        if (window.IntersectionObserver) {
            var io = new IntersectionObserver(function (es) { if (es[0].isIntersecting) { load(); io.disconnect(); } }, { rootMargin: "200px" });
            io.observe(plate);
        }
    });

    /* The material library: one chip per material, crediting every project it was used in. */
    $$("[data-library-list]").forEach(function (list) {
        var seen = {}, order = [];
        $$(".paint", list).forEach(function (chip) {
            var key = chip.getAttribute("data-swatch").trim().toLowerCase();
            var from = chip.getAttribute("data-from");
            if (seen[key]) {
                if (seen[key].uses.indexOf(from) < 0) seen[key].uses.push(from);
                chip.parentNode.removeChild(chip);
                return;
            }
            seen[key] = { chip: chip, uses: [from] };
            order.push(key);
        });
        if (!order.length) { list.closest("[data-library]").hidden = true; return; }
        // Most-used first: the studio's signature materials lead the shelf.
        order.sort(function (x, y) { return seen[y].uses.length - seen[x].uses.length; });
        order.forEach(function (key, i) {
            var c = seen[key];
            list.appendChild(c.chip);
            $(".paint-no", c.chip).textContent = "No. " + (i < 9 ? "0" : "") + (i + 1);
            $("small", c.chip).textContent = c.uses.length > 1 ? "In " + c.uses.length + " projects" : c.uses[0];
        });
    });

    /* The questionnaire's letterhead number: today's date, like a studio job number. */
    $$("[data-lh-no]").forEach(function (el) {
        var d = new Date();
        el.textContent = "No. " + String(d.getFullYear()).slice(2) + ("0" + (d.getMonth() + 1)).slice(-2) + ("0" + d.getDate()).slice(-2);
    });

    /* Material swatches coloured by name. */
    var SWATCH = [
        ["limewash", "#ddd1bd"], ["plaster", "#d8cbb6"], ["clay", "#b98468"], ["linen", "#e6dccb"], ["bouclé", "#eee7db"], ["boucle", "#eee7db"],
        ["wool", "#d6ccbd"], ["mohair", "#c9b59c"], ["velvet", "#4f3d5b"], ["leather", "#7b4a2d"], ["rattan", "#c39a62"], ["cane", "#c8a46e"],
        ["smoked oak", "#5b4636"], ["white oak", "#c9a678"], ["oak", "#b88b5a"], ["walnut", "#5d3e2d"], ["teak", "#8c5a2e"], ["ash", "#d2bb96"],
        ["travertine", "#d9c7a7"], ["marble", "#ebe7e1"], ["quartzite", "#e1ddd4"], ["terrazzo", "#d8d0c4"], ["microcement", "#bcb6ab"], ["concrete", "#a8a39a"],
        ["zellige", "#9fb5a8"], ["tile", "#c9c1b3"], ["brass", "#b48a4a"], ["bronze", "#7e5a38"], ["nickel", "#a9aaa8"], ["steel", "#8d9094"], ["copper", "#b0673f"]
    ];
    $$("[data-swatch]").forEach(function (li) {
        var name = li.getAttribute("data-swatch").toLowerCase(), hit = null;
        for (var i = 0; i < SWATCH.length && !hit; i++) if (name.indexOf(SWATCH[i][0]) > -1) hit = SWATCH[i][1];
        if (!hit) { var h = 0; for (var j = 0; j < name.length; j++) h = (h * 31 + name.charCodeAt(j)) % 360; hit = "hsl(" + (h % 60 + 20) + " 22% 70%)"; }
        li.style.setProperty("--sw", hit);
    });

    /* ------------------------------------------------------------------
       The project brief: Tools → Forms markup turned into a few short steps.
       Each multiple-choice question is its own step; the text questions
       that follow are grouped; contact details come last. Nothing about
       the submission changes — the Forms tool still checks and stores it. */
    var STYLE_KEY = "limewash-style";
    var wizard = function (form) {
        if (form.classList.contains("is-wizard")) return;
        var fields = $$(":scope > .vf-field", form);
        if (fields.length < 4) return;
        // Contact details are their own last step: it starts at the field
        // just before the email address (usually the name).
        var emailAt = -1;
        fields.forEach(function (f, i) { if (emailAt < 0 && $('input[type="email"]', f)) emailAt = i; });
        var contactFrom = emailAt > 0 && !fields[emailAt - 1].matches("fieldset") ? emailAt - 1 : emailAt;
        var steps = [], cur = null;
        fields.forEach(function (f, i) {
            var choice = f.tagName === "FIELDSET";
            if (choice || !cur || cur.choice || i === contactFrom) { cur = { choice: choice, items: [] }; steps.push(cur); }
            cur.items.push(f);
        });
        form.classList.add("is-wizard");
        var top = document.createElement("div"), navEl = document.createElement("div");
        top.className = "wz-top";
        top.innerHTML = '<span class="wz-count"></span><span class="wz-bar"><i></i></span>';
        navEl.className = "wz-nav";
        navEl.innerHTML = '<button type="button" class="wz-back">← Back</button><button type="button" class="wz-next">Next</button>';
        form.insertBefore(top, fields[0]);
        var wraps = steps.map(function (s) {
            var w = document.createElement("div");
            w.className = "wz-step";
            form.insertBefore(w, s.items[0]);
            s.items.forEach(function (it) { w.appendChild(it); });
            return w;
        });
        var actions = $(".vf-actions", form);
        form.insertBefore(navEl, actions);
        var at = 0;
        var show = function (n, focus) {
            at = Math.max(0, Math.min(n, wraps.length - 1));
            wraps.forEach(function (w, i) { w.hidden = i !== at; });
            $(".wz-count", top).textContent = "Step " + (at + 1) + " of " + wraps.length;
            $(".wz-bar i", top).style.setProperty("--w", ((at + 1) / wraps.length * 100) + "%");
            $(".wz-back", navEl).hidden = at === 0;
            form.classList.toggle("on-last", at === wraps.length - 1);
            if (focus) { var f = $("input, textarea, select", wraps[at]); if (f) f.focus({ preventScroll: true }); }
        };
        var valid = function () {
            var ok = true;
            $$("input, textarea, select", wraps[at]).forEach(function (el) { if (ok && !el.checkValidity()) { el.reportValidity(); ok = false; } });
            return ok;
        };
        $(".wz-next", navEl).addEventListener("click", function () { if (valid()) show(at + 1, true); });
        $(".wz-back", navEl).addEventListener("click", function () { show(at - 1, true); });
        // A single-answer question moves on by itself.
        wraps.forEach(function (w, i) {
            var radios = $$('input[type="radio"]', w);
            if (radios.length && w.children.length === 1) {
                radios.forEach(function (r) { r.addEventListener("change", function () { if (i === at && i < wraps.length - 1) setTimeout(function () { show(at + 1, true); }, 260); }); });
            }
        });
        // If the browser blocks submit on a hidden step, go to it.
        form.addEventListener("invalid", function (e) {
            var w = e.target.closest(".wz-step");
            if (w && w.hidden) show(wraps.indexOf(w), false);
        }, true);
        show(0, false);
        return { goTo: show };
    };
    /* Fill in what we already know: a style from the quiz, and a project the visitor liked. */
    var prefill = function (form) {
        var style = store.get(STYLE_KEY);
        if (style) {
            $$('input[type="radio"]', form).forEach(function (r) {
                var legend = r.closest("fieldset") && $("legend", r.closest("fieldset"));
                if (legend && /style/i.test(legend.textContent) && r.value.toLowerCase() === style.toLowerCase()) r.checked = true;
            });
        }
        var ref = new URLSearchParams(window.location.search).get("ref");
        if (ref) {
            var ta = $("textarea", form);
            if (ta && !ta.value) ta.value = "We loved your project “" + ref.replace(/-/g, " ") + "”. ";
        }
    };
    var setupBrief = function () {
        $$("[data-brief] .vf-form, .brief-card .vf-form").forEach(function (form) { prefill(form); wizard(form); });
    };
    setupBrief();
    // The Forms tool may draw its form after load; catch it when it lands.
    $$("[data-brief], .vb-col.brief-card").forEach(function (box) {
        if (window.MutationObserver) new MutationObserver(setupBrief).observe(box, { childList: true, subtree: true });
    });

    /* ------------------------------------------------------------------
       The style quiz: five choices between two rooms, a named style and
       palette, and the result carried into the brief. */
    var Q = "https://images.unsplash.com/photo-";
    var STYLES = {
        "Warm minimal": { text: "Calm, uncluttered rooms with warmth in the materials: limewashed walls, pale oak, linen and one beautiful thing on every surface.", palette: [["#e9e1d3", "Plaster"], ["#c9a678", "Oak"], ["#b4643f", "Clay"], ["#4b463e", "Umber"]] },
        "Modern organic": { text: "Soft curves, natural texture and plants everywhere — rattan, jute, bouclé and the colours of a walk in dry grass.", palette: [["#e6dccb", "Linen"], ["#c39a62", "Rattan"], ["#8a8b63", "Olive"], ["#5d3e2d", "Walnut"]] },
        "Classic & collected": { text: "Rooms that look as if they grew over years: upholstered pieces, panelling, antiques mixed with new, and pattern used with care.", palette: [["#efe8dc", "Ivory"], ["#9c7b5a", "Tobacco"], ["#5f6b5c", "Sage"], ["#2f2a26", "Ink"]] },
        "Bold & eclectic": { text: "Colour, contrast and personality: saturated walls, art that starts conversations, and furniture with a story.", palette: [["#2f5d5a", "Teal"], ["#c98b3a", "Ochre"], ["#7a2f3a", "Oxblood"], ["#e8dfd0", "Bone"]] }
    };
    var ROUNDS = [
        [["1618221195710-dd6b41faaea6", "Warm minimal"], ["1615873968403-89e068629265", "Bold & eclectic"]],
        [["1631679706909-1844bbd07221", "Modern organic"], ["1590490360182-c33d57733427", "Classic & collected"]],
        [["1600607687939-ce8a6c25118c", "Warm minimal"], ["1615874959474-d609969a20ed", "Modern organic"]],
        [["1556912173-3bb406ef7e77", "Classic & collected"], ["1617806118233-18e1de247200", "Bold & eclectic"]],
        [["1615529182904-14819c35db37", "Modern organic"], ["1620626011761-996317b8d101", "Warm minimal"]]
    ];
    $$("[data-quiz]").forEach(function (quiz) {
        var stage = $("[data-quiz-stage]", quiz), result = $("[data-quiz-result]", quiz), stepEl = $("[data-quiz-step]", quiz);
        var picks = $$("[data-quiz-pick]", quiz), round = 0, score = {};
        var paint = function () {
            stepEl.textContent = String(round + 1);
            picks.forEach(function (b, i) {
                var img = $("img", b), r = ROUNDS[round][i];
                img.src = Q + r[0] + "?w=700&h=930&fit=crop&q=75";
                img.alt = "A room in the " + r[1] + " style";
                b.classList.remove("is-picked");
            });
        };
        var finish = function () {
            var best = Object.keys(score).sort(function (a, b) { return score[b] - score[a]; })[0];
            var s = STYLES[best];
            store.set(STYLE_KEY, best);
            stage.hidden = true;
            $(".quiz-progress", quiz).hidden = true;
            $("[data-quiz-name]", result).textContent = best;
            $("[data-quiz-text]", result).textContent = s.text;
            $("[data-quiz-palette]", result).innerHTML = s.palette.map(function (p) { return '<li style="--c:' + p[0] + '">' + p[1] + "</li>"; }).join("");
            result.hidden = false;
            $$("[data-brief] .vf-form, .brief-card .vf-form").forEach(prefill);
            reveal();
        };
        /* Bring "Your style" fully into view, smoothly, so the next step is obvious:
           centred when it fits the screen, else its top just below the header.
           Focus moves to the result too, for keyboard and screen-reader users. */
        var reveal = function () {
            var heading = $("[data-quiz-name]", result);
            heading.setAttribute("tabindex", "-1");
            var still = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
            requestAnimationFrame(function () {
                var hd = $("[data-header]"), top = hd ? hd.getBoundingClientRect().height : 0;
                var r = result.getBoundingClientRect(), room = window.innerHeight - top;
                var y = window.scrollY + r.top - top - (r.height < room ? (room - r.height) / 2 : 24);
                window.scrollTo({ top: Math.max(0, y), behavior: still ? "auto" : "smooth" });
                heading.focus({ preventScroll: true });
                result.classList.remove("is-arrived"); void result.offsetWidth; result.classList.add("is-arrived");
            });
        };
        picks.forEach(function (b, i) {
            b.addEventListener("click", function () {
                var style = ROUNDS[round][i][1];
                score[style] = (score[style] || 0) + 1;
                b.classList.add("is-picked");
                stage.classList.add("is-swapping");
                setTimeout(function () {
                    round++;
                    stage.classList.remove("is-swapping");
                    if (round >= ROUNDS.length) finish(); else paint();
                }, 380);
            });
        });
        $("[data-quiz-again]", quiz).addEventListener("click", function () {
            round = 0; score = {};
            result.hidden = true; stage.hidden = false;
            $(".quiz-progress", quiz).hidden = false;
            paint();
        });
        $("[data-quiz-use]", quiz).addEventListener("click", function () { $$("[data-brief] .vf-form, .brief-card .vf-form").forEach(prefill); });
        paint();
    });
})();
