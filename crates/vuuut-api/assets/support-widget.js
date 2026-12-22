/* Tools → Live Chat & Customer Support: the visitor's chat widget.
 *
 * Lives in a shadow root so a theme's CSS cannot reach it (or it the
 * theme). It decides nothing: what to show comes from /support/api/widget,
 * messages arrive as HTML the server built from escaped text, and every
 * name is written with textContent. Open it from anywhere with
 * window.vuuutChat.open(), a link to #chat, or any [data-vuuut-chat].
 */
(function () {
  'use strict';
  if (window.vuuutChat) return;
  var me = document.currentScript;
  var base = (me && me.getAttribute('data-support')) || '';
  var cssUrl = me && me.getAttribute('data-css');
  var api = base + '/support/api/';
  var cfg = null, convo = null, lastSeq = 0, open = false, view = 'home', unread = 0;
  var pollTimer = null, typingSent = 0, sending = false;
  var root, shadow, els = {};

  function h(tag, attrs, kids) {
    var n = document.createElement(tag);
    if (attrs) for (var k in attrs) {
      if (k === 'text') n.textContent = attrs[k];
      else if (k === 'html') n.innerHTML = attrs[k];
      else if (k.slice(0, 2) === 'on') n.addEventListener(k.slice(2), attrs[k]);
      else n.setAttribute(k, attrs[k]);
    }
    (kids || []).forEach(function (c) { if (c) n.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
    return n;
  }
  function icon(path, size) {
    var s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('width', size || 24); s.setAttribute('height', size || 24);
    s.setAttribute('fill', 'currentColor'); s.setAttribute('aria-hidden', 'true');
    var p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); p.setAttribute('d', path); s.appendChild(p);
    return s;
  }
  var I = {
    chat: 'M20 2H4c-1.1 0-2 .9-2 2v18l4-4h14c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zM6 9h12v2H6V9zm8 5H6v-2h8v2zm4-6H6V6h12v2z',
    close: 'M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z',
    down: 'M7.41 8.59 12 13.17l4.59-4.58L18 10l-6 6-6-6 1.41-1.41z',
    send: 'M3.4 20.4 20.85 12.92a1 1 0 0 0 0-1.84L3.4 3.6a.993.993 0 0 0-1.39.91L2 9.12c0 .5.37.93.87.99L17 12 2.87 13.88c-.5.07-.87.5-.87 1l.01 4.61c0 .71.73 1.2 1.39.91z',
    back: 'M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z',
    search: 'M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z',
    doc: 'M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z',
    chev: 'M10 6 8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z',
    up: 'M1 21h4V9H1v12zm22-11c0-1.1-.9-2-2-2h-6.31l.95-4.57.03-.32c0-.41-.17-.79-.44-1.06L14.17 1 7.59 7.59C7.22 7.95 7 8.45 7 9v10c0 1.1.9 2 2 2h9c.83 0 1.54-.5 1.84-1.22l3.02-7.05c.09-.23.14-.47.14-.73v-2z',
    dn: 'M15 3H6c-.83 0-1.54.5-1.84 1.22l-3.02 7.05c-.09.23-.14.47-.14.73v2c0 1.1.9 2 2 2h6.31l-.95 4.57-.03.32c0 .41.17.79.44 1.06L9.83 23l6.59-6.59c.36-.36.58-.86.58-1.41V5c0-1.1-.9-2-2-2zm4 0v12h4V3h-4z'
  };

  function req(method, path, body) {
    var o = { method: method, credentials: 'same-origin', headers: { 'Accept': 'application/json' } };
    if (body !== undefined) { o.headers['Content-Type'] = 'application/json'; o.body = JSON.stringify(body); }
    return fetch(api + path, o).then(function (r) {
      if (r.status === 204) return {};
      return r.json().catch(function () { return {}; }).then(function (j) { if (!r.ok) { j.ok = false; j.error = j.error || 'Something went wrong.'; } return j; });
    });
  }

  function ping() {
    if (!cfg || !cfg.sound) return;
    try {
      var A = window.AudioContext || window.webkitAudioContext; if (!A) return;
      var ctx = ping.ctx || (ping.ctx = new A()), o = ctx.createOscillator(), g = ctx.createGain();
      o.type = 'sine'; o.frequency.setValueAtTime(880, ctx.currentTime); o.frequency.setValueAtTime(1320, ctx.currentTime + 0.09);
      g.gain.setValueAtTime(0.0001, ctx.currentTime); g.gain.exponentialRampToValueAtTime(0.12, ctx.currentTime + 0.02); g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + 0.35);
      o.connect(g); g.connect(ctx.destination); o.start(); o.stop(ctx.currentTime + 0.4);
    } catch (e) { /* no sound is fine */ }
  }

  function when(iso) {
    var d = new Date(iso); if (isNaN(d)) return '';
    return d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  }

  // ------------------------------------------------------------------ build

  function build() {
    root = h('div', { id: 'vuuut-chat-root' });
    root.style.cssText = 'position:fixed;z-index:2147483000;bottom:0;' + (cfg.position === 'left' ? 'left:0' : 'right:0');
    // Portal's account button lives in the same corner; the chat sits above it.
    if (cfg.position !== 'left') {
      // --vsc-lift tells the panel how much room that costs it (support-widget.css).
      document.head.appendChild(h('style', {}, ['body:has(iframe.gh-portal-triggerbtn-iframe) #vuuut-chat-root{bottom:76px!important;right:8px!important;--vsc-lift:76px}']));
    }
    // On a phone the cookie question is as wide as the screen: it goes first.
    document.head.appendChild(h('style', {}, ['@media(max-width:640px){body:has(.vc-banner.vc-in) #vuuut-chat-root{visibility:hidden}}']));
    shadow = root.attachShadow ? root.attachShadow({ mode: 'open' }) : root;
    if (cssUrl) shadow.appendChild(h('link', { rel: 'stylesheet', href: cssUrl }));
    var wrap = h('div', { class: 'vsc ' + (cfg.position === 'left' ? 'left' : 'right') });
    wrap.style.setProperty('--vsc', cfg.color);

    els.badge = h('span', { class: 'badge', hidden: '' });
    els.nudge = h('button', { class: 'nudge', type: 'button', hidden: '', onclick: function () { show(true); } });
    els.launcher = h('button', { class: 'launcher', type: 'button', 'aria-label': cfg.title, 'aria-expanded': 'false', onclick: function () { show(!open); } }, [
      h('span', { class: 'ico ico-chat' }, [icon(I.chat, 28)]), h('span', { class: 'ico ico-close' }, [icon(I.down, 30)]), els.badge
    ]);

    // The panel is as tall as what it shows; a conversation gets a set height.
    els.panel = h('div', { class: 'panel', role: 'dialog', 'aria-label': cfg.title, hidden: '' });
    els.head = h('div', { class: 'head' });
    els.body = h('div', { class: 'body' });
    els.panel.appendChild(els.head);
    els.panel.appendChild(els.body);
    els.panel.appendChild(h('div', { class: 'foot' }, [h('span', { text: 'Live chat on ' + (cfg.site || 'this site') })]));
    wrap.appendChild(els.panel);
    wrap.appendChild(els.nudge);
    wrap.appendChild(els.launcher);
    shadow.appendChild(wrap);
    document.body.appendChild(root);
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && open) show(false); });
  }

  function avatars() {
    var row = h('div', { class: 'agents' });
    (cfg.agents || []).forEach(function (a) {
      var av = h('span', { class: 'av', title: a.name });
      if (a.avatar) av.appendChild(h('img', { src: a.avatar, alt: '' })); else av.textContent = a.initials;
      row.appendChild(av);
    });
    if (!row.childNodes.length) row.appendChild(h('span', { class: 'av' }, [icon(I.chat, 18)]));
    return row;
  }

  function status() {
    return h('div', { class: 'status' + (cfg.online ? ' on' : '') }, [h('i'), h('span', { text: cfg.online ? cfg.reply_time : 'Away — we\'ll reply by email' })]);
  }

  function header(withBack) {
    els.head.textContent = '';
    els.head.className = 'head' + (withBack ? ' compact' : '');
    var close = h('button', { class: 'hbtn', type: 'button', 'aria-label': 'Close', onclick: function () { show(false); } }, [icon(I.close, 20)]);
    if (withBack) {
      var back = h('button', { class: 'hbtn', type: 'button', 'aria-label': 'Back', onclick: function () { go('home'); } }, [icon(I.back, 20)]);
      els.head.appendChild(h('div', { class: 'bar' }, [back, h('div', { class: 'who' }, [avatars(), h('div', {}, [h('b', { text: cfg.title }), status()])]), close]));
    } else {
      els.head.appendChild(h('div', { class: 'bar' }, [avatars(), close]));
      els.head.appendChild(h('h2', { text: cfg.title }));
      els.head.appendChild(h('p', { class: 'greet', text: cfg.greeting }));
    }
  }

  // ------------------------------------------------------------------ views

  function go(v) {
    view = v;
    els.body.textContent = '';
    els.body.className = 'body view-' + v;
    els.panel.classList.toggle('is-chat', v === 'chat');
    if (v === 'home') return homeView();
    if (v === 'chat') return chatView();
  }

  function homeView() {
    header(false);
    var card = h('div', { class: 'card start' });
    var active = convo && convo.status !== 'resolved' && convo.messages.length;
    if (active) {
      var last = convo.messages[convo.messages.length - 1];
      var tmp = h('div', { html: last.html });
      card.appendChild(h('div', { class: 'label', text: 'Continue the conversation' }));
      card.appendChild(h('button', { class: 'recent', type: 'button', onclick: function () { go('chat'); } }, [
        h('span', { class: 'av sm' }, [icon(I.chat, 16)]),
        h('span', { class: 'rbody' }, [h('b', { text: last.author === 'agent' ? (last.name || cfg.title) : 'You' }), h('span', { text: tmp.textContent })]),
        icon(I.chev, 20)
      ]));
    } else {
      card.appendChild(h('b', { text: cfg.online ? 'Send us a message' : 'Leave us a message' }));
      card.appendChild(status());
      card.appendChild(h('button', { class: 'primary', type: 'button', onclick: function () { convo = convo && convo.status === 'resolved' ? null : convo; go('chat'); } }, [h('span', { text: cfg.online ? 'Start a conversation' : 'Leave a message' }), icon(I.send, 18)]));
    }
    els.body.appendChild(card);
    if (cfg.articles) els.body.appendChild(helpCard());
  }

  function helpCard() {
    var list = h('div', { class: 'arts' });
    var input = h('input', { type: 'search', placeholder: 'Search for help', 'aria-label': 'Search for help' });
    var t = null;
    function load() {
      req('GET', 'articles/?q=' + encodeURIComponent(input.value)).then(function (j) {
        list.textContent = '';
        (j.articles || []).forEach(function (a) {
          list.appendChild(h('button', { class: 'art', type: 'button', onclick: function () { articleView(a.id); } }, [
            h('span', { class: 'aico' }, [icon(I.doc, 18)]), h('span', { class: 'abody' }, [h('b', { text: a.title }), h('span', { text: a.excerpt })]), icon(I.chev, 20)
          ]));
        });
        if (!list.childNodes.length) list.appendChild(h('p', { class: 'muted', text: 'Nothing found. Send us a message instead.' }));
      });
    }
    input.addEventListener('input', function () { clearTimeout(t); t = setTimeout(load, 220); });
    load();
    return h('div', { class: 'card help' }, [h('label', { class: 'search' }, [icon(I.search, 20), input]), list]);
  }

  function articleView(id) {
    view = 'article';
    header(true);
    els.body.textContent = '';
    els.body.className = 'body view-article';
    els.panel.classList.remove('is-chat');
    req('GET', 'articles/' + encodeURIComponent(id) + '/').then(function (a) {
      if (!a.id) { go('home'); return; }
      var thanks = h('p', { class: 'muted', hidden: '', text: 'Thanks for letting us know.' });
      function vote(yes) { req('POST', 'articles/' + encodeURIComponent(a.id) + '/vote/', { helpful: yes }); votes.hidden = true; thanks.hidden = false; }
      var votes = h('div', { class: 'votes' }, [h('span', { text: 'Did this answer your question?' }),
        h('button', { type: 'button', class: 'vote', 'aria-label': 'Yes', onclick: function () { vote(true); } }, [icon(I.up, 18)]),
        h('button', { type: 'button', class: 'vote', 'aria-label': 'No', onclick: function () { vote(false); } }, [icon(I.dn, 18)])]);
      els.body.appendChild(h('article', { class: 'article' }, [
        a.category ? h('div', { class: 'label', text: a.category }) : null,
        h('h3', { text: a.title }), h('div', { class: 'prose', html: a.html }), votes, thanks,
        h('button', { class: 'primary ghost', type: 'button', onclick: function () { go('chat'); } }, [h('span', { text: 'Still need help? Message us' })])
      ]));
    });
  }

  function needsDetails() {
    if (convo && convo.status !== 'resolved') return false;
    if (cfg.visitor && cfg.visitor.known) return false;
    if (!cfg.online) return 'required';
    return cfg.prechat === 'none' ? false : cfg.prechat;
  }

  function chatView() {
    header(true);
    els.log = h('div', { class: 'log', 'aria-live': 'polite' });
    els.typing = h('div', { class: 'typing', hidden: '' }, [h('i'), h('i'), h('i')]);
    els.err = h('div', { class: 'err', hidden: '' });
    els.log.appendChild(h('div', { class: 'msg agent intro' }, [h('div', { class: 'bubble', text: cfg.online ? cfg.greeting : cfg.away })]));
    // The typing dots go in first: every message is inserted before them.
    els.log.appendChild(els.typing);
    lastSeq = 0;
    if (convo && convo.status !== 'resolved') (convo.messages || []).forEach(addMessage);
    else if (convo) { convo = null; }
    els.body.appendChild(els.log);

    var need = needsDetails();
    els.details = null;
    if (need) {
      var must = need === 'required';
      els.name = h('input', { type: 'text', autocomplete: 'name', maxlength: '80', placeholder: 'Your name' + (must ? '' : ' (optional)'), value: (cfg.visitor && cfg.visitor.name) || '' });
      els.email = h('input', { type: 'email', autocomplete: 'email', maxlength: '191', placeholder: 'Email' + (must ? '' : ' (optional)'), value: (cfg.visitor && cfg.visitor.email) || '' });
      if (must) { els.name.required = true; els.email.required = true; }
      els.details = h('div', { class: 'details' }, [h('p', { text: cfg.online ? 'So we can follow up if you leave:' : 'We\'ll reply to this address:' }), els.name, els.email]);
      els.body.appendChild(els.details);
    }
    els.input = h('textarea', { rows: '1', maxlength: '2000', placeholder: cfg.online ? 'Write a message…' : 'Write your message…', 'aria-label': 'Message' });
    els.send = h('button', { class: 'sendbtn', type: 'submit', 'aria-label': 'Send' }, [icon(I.send, 20)]);
    var form = h('form', { class: 'composer', onsubmit: function (e) { e.preventDefault(); submit(); } }, [els.input, els.send]);
    els.input.addEventListener('keydown', function (e) { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); submit(); } });
    els.input.addEventListener('input', function () {
      els.input.style.height = 'auto'; els.input.style.height = Math.min(els.input.scrollHeight, 120) + 'px';
      if (convo && Date.now() - typingSent > 3000) { typingSent = Date.now(); req2('typing/'); }
    });
    els.body.appendChild(els.err);
    els.body.appendChild(form);
    if (convo && convo.status === 'resolved') resolvedCard();
    scroll();
    setTimeout(function () { (els.details && !els.email.value ? els.name : els.input).focus(); }, 50);
    schedule();
  }
  function req2(p) { req('POST', p, {}); }

  function addMessage(m) {
    if (m.seq <= lastSeq) return;
    lastSeq = m.seq;
    if (!els.log) return;
    var row;
    if (m.author === 'system') {
      row = h('div', { class: 'msg system' }, [h('div', { class: 'bubble', html: m.html })]);
    } else {
      var mine = m.author === 'visitor';
      row = h('div', { class: 'msg ' + (mine ? 'me' : 'agent') }, [
        !mine && m.name ? h('div', { class: 'name', text: m.name }) : null,
        h('div', { class: 'bubble', html: m.html }),
        h('div', { class: 'at', text: when(m.at) })
      ]);
    }
    if (els.typing && els.typing.parentNode === els.log) els.log.insertBefore(row, els.typing); else els.log.appendChild(row);
  }

  function resolvedCard() {
    if (!els.log || els.log.querySelector('.resolved')) return;
    var box = h('div', { class: 'resolved' }, [h('b', { text: 'This conversation has ended' })]);
    if (cfg.rating && !convo.rated) {
      var comment = h('input', { type: 'text', maxlength: '500', placeholder: 'Tell us more (optional)' });
      var thanks = h('p', { class: 'muted', text: 'Thanks for your feedback!', hidden: '' });
      var btns = h('div', { class: 'rate' }, [h('span', { text: 'How did we do?' }),
        h('button', { type: 'button', class: 'vote', 'aria-label': 'Good', onclick: function () { send(1); } }, [icon(I.up, 20)]),
        h('button', { type: 'button', class: 'vote', 'aria-label': 'Bad', onclick: function () { send(-1); } }, [icon(I.dn, 20)])]);
      function send(r) { req('POST', 'rate/', { rating: r, comment: comment.value }).then(function () { btns.hidden = true; comment.hidden = true; thanks.hidden = false; convo.rated = true; }); }
      box.appendChild(btns); box.appendChild(comment); box.appendChild(thanks);
    }
    box.appendChild(h('button', { class: 'primary', type: 'button', onclick: function () { convo = null; go('chat'); } }, [h('span', { text: 'Start a new conversation' })]));
    els.log.insertBefore(box, els.typing);
    scroll();
  }

  function scroll() { if (els.log) els.log.scrollTop = els.log.scrollHeight; }

  function submit() {
    if (sending) return;
    var text = els.input.value.trim();
    if (!text) return;
    var body = { body: text, page: location.pathname, referrer: document.referrer || '' };
    if (els.details) {
      body.name = els.name.value.trim(); body.email = els.email.value.trim();
      if (needsDetails() === 'required' && (!body.name || !body.email)) { error('Please add your name and email first.'); (body.name ? els.email : els.name).focus(); return; }
    }
    sending = true; els.send.disabled = true; error('');
    req('POST', 'messages/', body).then(function (j) {
      sending = false; els.send.disabled = false;
      if (!j.ok) { error(j.error); return; }
      var got = j.conversation, fresh = got.messages || [];
      if (!convo) { convo = { number: got.number, messages: [] }; lastSeq = 0; }
      convo.status = got.status; convo.rated = got.rated;
      fresh.forEach(function (m) { if (m.seq > lastSeq) { convo.messages.push(m); addMessage(m); } });
      els.input.value = ''; els.input.style.height = '';
      if (els.details) { cfg.visitor = { known: !!body.email, name: body.name, email: body.email }; els.details.remove(); els.details = null; }
      scroll(); schedule();
    }, function () { sending = false; els.send.disabled = false; error('You seem to be offline. Try again.'); });
  }

  function error(t) { if (!els.err) return; els.err.textContent = t || ''; els.err.hidden = !t; }

  // ------------------------------------------------------------------ live

  // No conversation yet: nothing to poll, but the team's status can change
  // while the panel is open, so check it now and then.
  function refreshStatus() {
    req('GET', 'widget/?path=' + encodeURIComponent(location.pathname)).then(function (j) {
      if (!j || !j.enabled || convo) return;
      var changed = j.online !== cfg.online;
      cfg.online = j.online; cfg.agents = j.agents;
      if (changed && open && view === 'home') go('home');
      schedule();
    }, schedule);
  }

  function schedule() {
    clearTimeout(pollTimer);
    if (!convo) { if (open && !document.hidden) pollTimer = setTimeout(refreshStatus, 30000); return; }
    pollTimer = setTimeout(poll, open && view === 'chat' ? 2500 : (document.hidden ? 30000 : 12000));
  }

  function poll() {
    var watching = open && view === 'chat' && !document.hidden;
    req('GET', 'poll/?after=' + lastSeq + (watching ? '&open=1' : '')).then(function (j) {
      var c = j.conversation;
      if (!c) { schedule(); return; }
      var before = lastSeq, fromTeam = 0;
      convo.status = c.status; convo.rated = c.rated; convo.agent = c.agent;
      if (typeof c.online === 'boolean' && c.online !== cfg.online) { cfg.online = c.online; }
      (c.messages || []).forEach(function (m) {
        if (m.seq > before && m.author !== 'visitor') fromTeam++;
        convo.messages.push(m);
        if (open && view === 'chat') addMessage(m); else lastSeq = Math.max(lastSeq, m.seq);
      });
      if (els.typing) { els.typing.hidden = !c.typing || !(open && view === 'chat'); }
      if (fromTeam) {
        ping();
        if (!watching) { unread += fromTeam; badge(); nudge(c.messages[c.messages.length - 1]); }
        scroll();
      }
      if (open && view === 'chat' && c.status === 'resolved') resolvedCard();
      schedule();
    }, schedule);
  }

  function badge() {
    els.badge.hidden = !unread; els.badge.textContent = unread > 9 ? '9+' : String(unread);
  }

  function nudge(m) {
    if (open || !m || m.author === 'system') return;
    els.nudge.textContent = '';
    var tmp = h('div', { html: m.html });
    els.nudge.appendChild(h('b', { text: m.name || cfg.title }));
    els.nudge.appendChild(h('span', { text: tmp.textContent }));
    els.nudge.hidden = false;
  }

  function show(on) {
    open = on;
    els.panel.hidden = !on;
    els.launcher.classList.toggle('open', on);
    els.launcher.setAttribute('aria-expanded', on ? 'true' : 'false');
    els.nudge.hidden = true;
    if (on) {
      unread = 0; badge();
      go(convo && convo.status !== 'resolved' && convo.messages.length ? 'chat' : view === 'chat' ? 'chat' : 'home');
    }
    schedule();
  }

  function start() {
    req('GET', 'widget/?path=' + encodeURIComponent(location.pathname)).then(function (j) {
      if (!j || !j.enabled) return;
      cfg = j; convo = j.conversation || null;
      if (convo) { convo.messages = convo.messages || []; convo.messages.forEach(function (m) { lastSeq = Math.max(lastSeq, m.seq); }); }
      build();
      if (location.hash === '#chat' || /[?&]chat=open\b/.test(location.search)) show(true);
      schedule();
    }).catch(function () {});
  }

  window.vuuutChat = { open: function () { if (els.panel) show(true); }, close: function () { if (els.panel) show(false); } };
  document.addEventListener('click', function (e) {
    var t = e.target && e.target.closest && e.target.closest('[data-vuuut-chat], a[href="#chat"]');
    if (t && els.panel) { e.preventDefault(); show(true); }
  });
  document.addEventListener('visibilitychange', function () { if (!document.hidden && cfg) schedule(); });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
})();
