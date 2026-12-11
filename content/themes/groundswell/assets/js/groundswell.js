/* Groundswell: the gift translator, cause progress, the appeal bar and the
   menu. Everything works without it; this makes amounts readable, says
   what a gift does as you choose it, and counts the days left. */
(function () {
    'use strict';
    var body = document.body;
    var CUR = body.getAttribute('data-currency') || '';
    var lang = document.documentElement.lang || 'en';
    // South Asian currencies group in lakhs (12,00,000), as their donors read them.
    var locale = /[৳₹]|Rs/.test(CUR) ? 'en-IN' : lang;
    var nf;
    try { nf = new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }); } catch (e) { nf = new Intl.NumberFormat('en', { maximumFractionDigits: 0 }); }
    function num(v) { var n = parseFloat(String(v).replace(/[^\d.]/g, '')); return isFinite(n) ? n : 0; }
    function money(n) { return CUR + nf.format(n); }

    /* Amounts written as plain numbers become grouped: 3200000 → 32,00,000. */
    document.querySelectorAll('[data-money]').forEach(function (el) {
        var n = num(el.getAttribute('data-money'));
        if (n) el.textContent = (el.closest('.gift-pick') ? '' : CUR) + nf.format(n);
    });
    document.querySelectorAll('[data-num]').forEach(function (el) {
        var n = num(el.textContent);
        if (n) el.textContent = nf.format(n);
    });

    /* ---- the gift translator ---------------------------------------- */
    function gifts(form) {
        return Array.prototype.map.call(form.querySelectorAll('input[name="amount"][data-says]'), function (r) {
            return { amount: num(r.value), says: r.getAttribute('data-says') };
        }).filter(function (g) { return g.amount > 0; }).sort(function (a, b) { return a.amount - b.amount; });
    }
    function setupGift(form) {
        var says = form.querySelector('[data-sentence]');
        var go = form.querySelector('[data-go]');
        var otherPick = form.querySelector('[data-other-pick]');
        var otherRadio = form.querySelector('[data-other-radio]');
        var other = form.querySelector('[data-other]');
        var list = gifts(form);
        if (otherPick) otherPick.hidden = false;

        function current() {
            var r = form.querySelector('input[name="amount"]:checked');
            if (!r) return 0;
            return r === otherRadio ? num(other.value) : num(r.value);
        }
        function monthly() {
            var f = form.querySelector('input[name="frequency"]:checked');
            return f && f.value === 'monthly';
        }
        function sentence(amount) {
            var exact = list.filter(function (g) { return g.amount === amount; })[0];
            var every = list.filter(function (g) { return g.amount <= amount; }).pop();
            var b = '<b>' + money(amount) + (monthly() ? ' a month' : '') + '</b> ';
            if (!amount) return 'Choose an amount to see what it does.';
            if (exact) return b + exact.says + (monthly() ? ', every month.' : '.');
            if (every) return b + 'goes a long way. Every ' + money(every.amount) + ' ' + every.says + '.';
            return b + 'goes straight to where it is needed most.';
        }
        function update() {
            var a = current();
            says.innerHTML = sentence(a);
            go.textContent = a ? 'Give ' + money(a) + (monthly() ? ' a month' : '') : 'Give now';
            form.classList.toggle('is-monthly', monthly());
        }
        form.addEventListener('change', update);
        if (other) {
            other.addEventListener('input', function () {
                otherRadio.checked = true;
                otherRadio.value = String(num(other.value) || '');
                update();
            });
            other.addEventListener('focus', function () { otherRadio.checked = true; update(); });
        }

        // Arriving at /donate/ from another page's translator: keep the choice.
        var q = new URLSearchParams(location.search);
        if (q.get('frequency') === 'monthly') { var m = form.querySelector('input[name="frequency"][value="monthly"]'); if (m) m.checked = true; }
        if (q.get('amount')) {
            var want = num(q.get('amount'));
            var match = Array.prototype.filter.call(form.querySelectorAll('input[name="amount"][data-says]'), function (r) { return num(r.value) === want; })[0];
            if (match) match.checked = true; else if (other && want) { other.value = want; otherRadio.checked = true; otherRadio.value = String(want); }
        }

        form.addEventListener('submit', function (e) {
            var a = current();
            if (!a) { e.preventDefault(); (other || says).focus(); says.textContent = 'Choose an amount first.'; return; }
            if (body.hasAttribute('data-pay')) return; // the payment page takes it from here
            var page = form.closest('[data-donate-page]');
            if (!page) return; // to /donate/, which keeps the choice
            e.preventDefault();
            if (body.hasAttribute('data-portal-gifts')) {
                var link = document.createElement('a');
                link.href = '#/portal/support'; link.setAttribute('data-portal', 'support');
                document.body.appendChild(link); link.click(); link.remove();
                return;
            }
            var chosen = page.querySelector('[data-chosen]');
            if (chosen) {
                chosen.hidden = false;
                chosen.innerHTML = 'Thank you. To give <b>' + money(a) + (monthly() ? ' a month' : '') + '</b>, use any of the ways to give on this page.';
            }
            var ways = page.querySelector('#ways');
            if (ways) { ways.scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth', block: 'start' }); ways.focus({ preventScroll: true }); }
        });
        update();
    }
    document.querySelectorAll('[data-gift]').forEach(setupGift);

    /* ---- progress and days left -------------------------------------- */
    var DAY = 864e5;
    function today() { var d = new Date(); d.setHours(0, 0, 0, 0); return d; }
    function daysTo(iso) { var d = new Date(iso + 'T00:00:00'); return isNaN(d) ? null : Math.round((d - today()) / DAY); }
    function leftLabel(n, closed) {
        if (n === null) return '';
        if (n < 0) return closed || 'Closed';
        if (n === 0) return 'Last day';
        return n === 1 ? '1 day left' : n + ' days left';
    }
    document.querySelectorAll('[data-progress]').forEach(function (el) {
        var raised = num(el.getAttribute('data-raised')), goal = num(el.getAttribute('data-goal'));
        var pct = goal ? Math.floor(raised / goal * 100) : 0;
        var p = el.querySelector('[data-pct]');
        if (p) p.textContent = pct >= 100 ? 'Goal reached' : pct + '% funded';
        if (pct >= 100) el.classList.add('is-met');
        var left = el.querySelector('[data-left]'), ends = el.getAttribute('data-ends');
        if (left && ends) {
            var n = daysTo(ends.slice(0, 10));
            left.textContent = leftLabel(n, 'Appeal closed');
            if (n !== null && n >= 0 && n <= 7 && pct < 100) left.classList.add('is-soon');
        }
    });
    // A cause's dock on phones steps aside while its giving panel is on screen.
    var dock = document.querySelector('[data-dock]'), give = document.getElementById('give');
    if (dock && give && 'IntersectionObserver' in window) {
        new IntersectionObserver(function (es) {
            dock.classList.toggle('is-hidden', es[0].isIntersecting);
        }, { threshold: 0.15 }).observe(give);
    }
    // Notice board deadlines: a countdown beside "Closes 14 January".
    document.querySelectorAll('[data-deadline][data-left]').forEach(function (el) {
        var n = daysTo(el.getAttribute('data-deadline'));
        if (n !== null && n >= 0) el.textContent = leftLabel(n);
    });

    /* ---- the appeal bar ----------------------------------------------- */
    var appeal = document.querySelector('[data-appeal]');
    if (appeal) {
        var key = 'gs-appeal-closed';
        var here = location.pathname.replace(/\/$/, '');
        var its = (function () { try { return new URL(appeal.getAttribute('data-appeal-url'), location.href).pathname.replace(/\/$/, ''); } catch (e) { return ''; } })();
        var closed = '';
        try { closed = localStorage.getItem(key) || ''; } catch (e) {}
        if (closed === appeal.getAttribute('data-appeal') || here === its) appeal.remove();
        else appeal.querySelector('[data-appeal-close]').addEventListener('click', function () {
            try { localStorage.setItem(key, appeal.getAttribute('data-appeal')); } catch (e) {}
            appeal.remove();
        });
    }

    /* ---- the menu ------------------------------------------------------- */
    var burger = document.querySelector('[data-burger]'), nav = document.querySelector('[data-nav]');
    if (burger && nav) {
        burger.addEventListener('click', function () {
            var open = burger.getAttribute('aria-expanded') !== 'true';
            burger.setAttribute('aria-expanded', String(open));
            nav.classList.toggle('is-open', open);
            body.classList.toggle('nav-open', open);
        });
        document.addEventListener('keydown', function (e) {
            if (e.key === 'Escape' && nav.classList.contains('is-open')) { burger.click(); burger.focus(); }
        });
    }
    // Sub-menus open on click (and keyboard), close on Escape or a click away.
    document.querySelectorAll('[data-drop] > a').forEach(function (a) {
        a.addEventListener('click', function (e) {
            var li = a.parentElement, open = li.classList.toggle('is-open');
            a.setAttribute('aria-expanded', String(open));
            e.preventDefault();
        });
    });
    document.addEventListener('click', function (e) {
        document.querySelectorAll('[data-drop].is-open').forEach(function (li) {
            if (!li.contains(e.target)) { li.classList.remove('is-open'); li.firstElementChild.setAttribute('aria-expanded', 'false'); }
        });
    });

    /* ---- small things ------------------------------------------------- */
    document.querySelectorAll('[data-print]').forEach(function (b) { b.addEventListener('click', function () { window.print(); }); });
    document.querySelectorAll('[data-copy]').forEach(function (b) {
        b.addEventListener('click', function () {
            var label = b.querySelector('span');
            (navigator.clipboard ? navigator.clipboard.writeText(location.href) : Promise.reject()).then(function () {
                if (label) { label.textContent = 'Link copied'; setTimeout(function () { label.textContent = 'Copy link'; }, 2200); }
            }).catch(function () {});
        });
    });
    document.querySelectorAll('[data-top]').forEach(function (a) {
        a.addEventListener('click', function (e) { e.preventDefault(); window.scrollTo({ top: 0, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); });
    });
})();
