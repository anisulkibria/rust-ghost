/* Whereas — small, dependency-free enhancements. Every one of them leaves
   working HTML behind if it fails: links still book, lists still read. */
(function () {
    "use strict";
    var $ = function (s, r) { return (r || document).querySelector(s); };
    var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };

    /* Header shadow once the page scrolls, and the phone menu. */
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
        document.addEventListener("keydown", function (e) {
            if (e.key === "Escape" && nav.classList.contains("is-open")) { nav.classList.remove("is-open"); menuBtn.setAttribute("aria-expanded", "false"); menuBtn.focus(); }
        });
    }

    /* "Gentle dentistry, booked in a minute": the words after the comma in colour. */
    $$("[data-comma-split]").forEach(function (el) {
        var t = el.textContent.trim(), i = t.indexOf(",");
        if (i < 1) return;
        el.textContent = "";
        el.appendChild(document.createTextNode(t.slice(0, i + 1) + " "));
        var em = document.createElement("em");
        em.textContent = t.slice(i + 1).trim();
        el.appendChild(em);
    });

    /* "a, b, c" settings → list items. */
    var ICONS = {
        access: '<svg class="ic" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="4.6" r="1.6"/><path d="M6 8.5l6 1 6-1M12 9.5v5M9 21l3-6.5 3 6.5"/></svg>'
    };
    $$("[data-split-list]").forEach(function (ul) {
        var parts = ul.textContent.split(ul.getAttribute("data-split-list")).map(function (s) { return s.trim(); }).filter(Boolean);
        ul.textContent = "";
        if (!parts.length) { ul.hidden = true; return; }
        parts.forEach(function (p) {
            var li = document.createElement("li");
            var icon = ICONS[ul.getAttribute("data-icon")];
            if (icon) li.innerHTML = icon;
            li.appendChild(document.createTextNode(p));
            ul.appendChild(li);
        });
    });

    /* Opening hours: "Mon 08:00-17:00; Sat 09:00-13:00". */
    var DAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    var DAY_NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    function parseHours(str) {
        var week = [[], [], [], [], [], [], []];
        (str || "").split(";").forEach(function (entry) {
            var m = entry.trim().match(/^([A-Za-z]{3})[a-z]*\s+(.+)$/);
            if (!m) return;
            var d = DAYS.indexOf(m[1].toLowerCase());
            if (d < 0) return;
            m[2].split(",").forEach(function (r) {
                var t = r.trim().match(/^(\d{1,2}):?(\d{2})?\s*[-–]\s*(\d{1,2}):?(\d{2})?$/);
                if (t) week[d].push([+t[1] * 60 + +(t[2] || 0), +t[3] * 60 + +(t[4] || 0)]);
            });
        });
        return week;
    }
    function clock(min) {
        var h = Math.floor(min / 60), m = min % 60, ap = h >= 12 ? "pm" : "am", h12 = h % 12 || 12;
        return h12 + (m ? ":" + (m < 10 ? "0" : "") + m : "") + " " + ap;
    }
    /* Day (0 = Monday) and minute of the day at the practice. */
    function practiceNow(tz) {
        var now = new Date();
        try {
            var parts = new Intl.DateTimeFormat("en-GB", { timeZone: tz || undefined, weekday: "short", hour: "2-digit", minute: "2-digit", hour12: false }).formatToParts(now);
            var get = function (t) { var p = parts.filter(function (x) { return x.type === t; })[0]; return p ? p.value : ""; };
            return { day: DAYS.indexOf(get("weekday").slice(0, 3).toLowerCase()), min: (+get("hour") % 24) * 60 + +get("minute") };
        } catch (e) {
            return { day: (now.getDay() + 6) % 7, min: now.getHours() * 60 + now.getMinutes() };
        }
    }
    $$("[data-open-now]").forEach(function (el) {
        var week = parseHours(el.getAttribute("data-hours"));
        if (!week.some(function (d) { return d.length; })) { el.hidden = true; return; }
        var now = practiceNow(el.getAttribute("data-tz"));
        var label = el.querySelector("span");
        var today = week[now.day] || [];
        var open = today.filter(function (r) { return now.min >= r[0] && now.min < r[1]; })[0];
        if (open) {
            el.classList.add("is-open");
            label.textContent = "Open now · until " + clock(open[1]);
            return;
        }
        el.classList.add("is-closed");
        var later = today.filter(function (r) { return r[0] > now.min; })[0];
        if (later) { label.textContent = "Closed · opens " + clock(later[0]); return; }
        for (var i = 1; i <= 7; i++) {
            var d = (now.day + i) % 7;
            if (week[d].length) { label.textContent = "Closed · opens " + (i === 1 ? "tomorrow" : DAY_NAMES[d]) + " " + clock(week[d][0][0]); return; }
        }
    });
    $$("[data-hours-list]").forEach(function (ul) {
        var week = parseHours(ul.getAttribute("data-hours"));
        if (!week.some(function (d) { return d.length; })) { ul.hidden = true; return; }
        var today = practiceNow(($("[data-open-now]") || ul).getAttribute("data-tz")).day;
        week.forEach(function (ranges, d) {
            var li = document.createElement("li");
            if (d === today) li.className = "today";
            var a = document.createElement("span"), b = document.createElement("span");
            a.textContent = DAY_NAMES[d];
            b.textContent = ranges.length ? ranges.map(function (r) { return clock(r[0]) + " – " + clock(r[1]); }).join(", ") : "Closed";
            if (!ranges.length) b.className = "closed";
            li.appendChild(a); li.appendChild(b);
            ul.appendChild(li);
        });
    });

    /* The next free urgent appointment, read from the booking picker itself. */
    var slotBoxes = $$("[data-next-slot]");
    if (slotBoxes.length && window.fetch && window.DOMParser) {
        var base = slotBoxes[0].getAttribute("data-next-slot");
        var setAll = function (fn) { slotBoxes.forEach(fn); };
        /* "Today" means today at the practice, not wherever the visitor is. */
        var tzEl = $("[data-open-now]"), tz = tzEl && tzEl.getAttribute("data-tz");
        var practiceToday = function () {
            try { return new Intl.DateTimeFormat("en-CA", { timeZone: tz || undefined, year: "numeric", month: "2-digit", day: "2-digit" }).format(new Date()); }
            catch (e) { var n = new Date(); return n.getFullYear() + "-" + ("0" + (n.getMonth() + 1)).slice(-2) + "-" + ("0" + n.getDate()).slice(-2); }
        };
        var dayWord = function (iso) {
            var d = new Date(iso + "T12:00:00Z"), t = new Date(practiceToday() + "T12:00:00Z");
            var diff = Math.round((d - t) / 864e5);
            if (diff === 0) return "Today";
            if (diff === 1) return "Tomorrow";
            return d.toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "short", timeZone: "UTC" });
        };
        var none = function () {
            setAll(function (box) {
                var l = box.querySelector("[data-slot-label]"), d = box.querySelector("[data-slot-day]"), t = box.querySelector("[data-slot-time]");
                if (l) l.textContent = "Call us — we'll fit you in";
                if (d) d.textContent = "Call us";
                if (t) t.textContent = "We'll find a way to see you.";
            });
        };
        var read = function (html, tries) {
            var doc = new DOMParser().parseFromString(html, "text/html");
            var day = doc.querySelector(".vk-day.on");
            var dateInput = doc.querySelector('input[name="date"]');
            var first = doc.querySelector('.vk-time input[name="at"]');
            if (day && dateInput && first) {
                var iso = dateInput.value, word = dayWord(iso);
                var time = first.parentNode.querySelector("span").firstChild.textContent.trim();
                var href = base + "?date=" + encodeURIComponent(iso) + "&at=" + encodeURIComponent(first.value);
                setAll(function (box) {
                    box.classList.remove("is-loading");
                    var l = box.querySelector("[data-slot-label]"), d = box.querySelector("[data-slot-day]"), t = box.querySelector("[data-slot-time]"), a = box.querySelector("[data-slot-link]");
                    if (l) l.textContent = word + " · " + time;
                    if (d) d.textContent = word;
                    if (t) t.textContent = "at " + time;
                    if (a) a.href = href;
                    if (box.tagName === "A") box.href = href;
                });
                return;
            }
            var next = doc.querySelector('.vk-cal-head a[aria-label="Next month"]');
            var m = next && (next.getAttribute("href") || "").match(/month=(\d{4}-\d{2})/);
            if (m && tries < 2) return load("?month=" + m[1], tries + 1);
            none();
        };
        var load = function (q, tries) {
            return fetch(base + "picker/" + q, { credentials: "same-origin" })
                .then(function (r) { if (!r.ok) throw new Error(r.status); return r.text(); })
                .then(function (h) { read(h, tries); })
                .catch(none);
        };
        setAll(function (box) { box.classList.add("is-loading"); });
        load("", 0);
    }

    /* The hero's appointment bar: straight to the chosen treatment's picker,
       with the dentist preselected. Dentists who don't offer that treatment
       are hidden. Without JavaScript the form still lands on the booking page. */
    $$("[data-quick-book]").forEach(function (form) {
        var svc = $("[data-qb-service]", form), staff = $("[data-qb-staff]", form);
        if (!svc) return;
        var sync = function () {
            if (!staff) return;
            var url = svc.value;
            $$("option", staff).forEach(function (o) {
                if (!o.value) return;
                var offers = (" " + (o.getAttribute("data-services") || "") + " ").indexOf(" " + url + " ") > -1;
                o.hidden = !offers;
                o.disabled = !offers;
                if (!offers && o.selected) staff.value = "";
            });
        };
        svc.addEventListener("change", sync);
        sync();
        form.addEventListener("submit", function (e) {
            e.preventDefault();
            var url = svc.value;
            if (staff && staff.value) url += (url.indexOf("?") > -1 ? "&" : "?") + "staff=" + encodeURIComponent(staff.value);
            window.location.href = url;
        });
    });

    /* "15+ | years of care; Same day | urgent appointments" → the stats strip.
       A trailing + or % is set in the accent colour. */
    $$("[data-stats]").forEach(function (dl) {
        var items = dl.getAttribute("data-stats").split(";").map(function (s) { return s.split("|"); })
            .filter(function (p) { return p.length > 1 && p[0].trim(); }).slice(0, 4);
        dl.style.setProperty("--n", items.length || 1);
        items.forEach(function (p) {
            var box = document.createElement("div"), dt = document.createElement("dt"), dd = document.createElement("dd");
            box.className = "hero-stat";
            var fig = p[0].trim(), last = fig.slice(-1);
            if (fig.length > 1 && (last === "+" || last === "%")) {
                dt.textContent = fig.slice(0, -1);
                var sp = document.createElement("span");
                sp.textContent = last;
                dt.appendChild(sp);
            } else {
                dt.textContent = fig;
            }
            dd.textContent = p.slice(1).join("|").trim();
            box.appendChild(dt);
            box.appendChild(dd);
            dl.appendChild(box);
        });
    });

    /* The caption's case number: today's date, like a docket. */
    $$("[data-case-no]").forEach(function (el) {
        var d = new Date();
        el.textContent = d.getFullYear() + "-" + ("0" + (d.getMonth() + 1)).slice(-2) + ("0" + d.getDate()).slice(-2);
    });

    /* The "results" page: every H3 and what follows it becomes a ledger
       entry. The homepage shows the first four. */
    $$("[data-results]").forEach(function (box) {
        var keep = box.closest(".results-band") ? 4 : Infinity;
        $$("h2, h3", box).forEach(function (h, i) {
            var art = document.createElement("article"), body = document.createElement("div");
            var no = document.createElement("span"), t = document.createElement("h3");
            art.className = "result";
            no.className = "result-no";
            no.textContent = "No. " + ("0" + (i + 1)).slice(-2);
            t.textContent = h.textContent;
            body.className = "result-body";
            var n = h.nextElementSibling;
            while (n && !/^H[23]$/.test(n.tagName)) { var next = n.nextElementSibling; body.appendChild(n); n = next; }
            art.appendChild(no);
            art.appendChild(t);
            art.appendChild(body);
            if (i < keep) h.replaceWith(art); else h.parentNode.removeChild(h);
        });
        if (keep !== Infinity) $$(":scope > :not(.result)", box).forEach(function (p) { p.hidden = true; });
    });

    /* The "questions" page: every H3 and what follows it becomes a <details>. */
    $$("[data-faq]").forEach(function (box) {
        var heads = $$("h2, h3", box);
        heads.forEach(function (h, i) {
            var d = document.createElement("details"), s = document.createElement("summary"), a = document.createElement("div");
            a.className = "faq-a";
            s.textContent = h.textContent;
            d.appendChild(s); d.appendChild(a);
            var n = h.nextElementSibling;
            while (n && !/^H[23]$/.test(n.tagName)) { var next = n.nextElementSibling; a.appendChild(n); n = next; }
            if (i === 0) d.open = true;
            h.replaceWith(d);
        });
    });

    /* Reviews: the homepage shows the first six. */
    $$(".reviews[data-reviews]").forEach(function (box) {
        $$("blockquote", box).forEach(function (q, i) { if (i >= 6) q.remove(); });
    });
})();
