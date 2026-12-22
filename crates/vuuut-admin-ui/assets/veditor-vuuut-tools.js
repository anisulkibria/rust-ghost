/* The Reviews, Calendar and Map cards: put a block of reviews (Tools →
 * Reviews), a calendar (Tools → Calendars) or a saved map (Tools → Maps)
 * into a post or page.
 *
 * Built like the Poll card (veditor-polls.js): node classes added through
 * KoenigComposer's `nodes` prop, found in the + and / menus through their
 * static kgMenu, with the base class taken from a built-in card's prototype
 * chain because the bundle exports no Lexical classes.
 *
 * Each card stores only its choices. What it writes into the post is an
 * empty placeholder element the site swaps for the live block every time the
 * page is served (vuuut_core::{reviews,calendars,maps}::placeholder — the
 * spellings below must match those exactly). Names from the server are React
 * text, never parsed as markup.
 */
(function () {
  'use strict';

  var ID = /^[0-9a-f]{24}$/;
  var TARGET = /^(site|all|featured|[a-z]+|[a-z]+:[0-9a-f]{24})$/;
  var LAYOUTS = [['grid', 'Cards'], ['list', 'List'], ['carousel', 'Carousel'], ['quote', 'Spotlight'], ['badge', 'Badge only']];
  var VIEWS = [['default', 'The calendar’s own view'], ['month', 'Month'], ['list', 'List'], ['agenda', 'Coming up']];
  var ICONS = {
    reviews: 'M12 17.27 18.18 21l-1.64-7.03L22 9.24l-7.19-.61L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21z',
    calendar: 'M19 4h-1V2h-2v2H8V2H6v2H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2zm0 16H5V10h14v10zM7 12h5v5H7z',
    map: 'M20.5 3l-.16.03L15 5.1 9 3 3.36 4.9c-.21.07-.36.25-.36.48V20.5c0 .28.22.5.5.5l.16-.03L9 18.9l6 2.1 5.64-1.9c.21-.07.36-.25.36-.48V3.5c0-.28-.22-.5-.5-.5zM15 19l-6-2.11V5l6 2.11V19z'
  };

  function validId(v) { return typeof v === 'string' && ID.test(v) ? v : ''; }
  function oneOf(list, v, d) {
    for (var i = 0; i < list.length; i++) { if (list[i][0] === v) { return v; } }
    return d;
  }
  function clampInt(v, lo, hi, d) {
    var n = parseInt(v, 10);
    return isNaN(n) ? d : Math.max(lo, Math.min(hi, n));
  }

  function cardBase(Koenig) {
    var nodes = Koenig && Koenig.DEFAULT_NODES;
    if (!Array.isArray(nodes)) { return null; }
    var start = null;
    for (var i = 0; i < nodes.length; i++) {
      var node = nodes[i];
      if (typeof node === 'function' && typeof node.getType === 'function' && node.getType() === 'html') { start = node; break; }
    }
    for (var cls = start; cls && cls.prototype; cls = Object.getPrototypeOf(cls)) {
      if (Object.prototype.hasOwnProperty.call(cls.prototype, 'isKoenigCard')) {
        var parent = Object.getPrototypeOf(cls);
        return parent && parent.prototype && typeof parent.prototype.decorate === 'function' ? parent : null;
      }
    }
    return null;
  }

  var TAKES_CARD = /^\s*(?:async\s+)?(?:function\s*[\w$]*\s*)?\(\s*\{\s*cardNode\b/;
  function findInsertCard(editor) {
    var found = null;
    if (!editor._commands || typeof editor._commands.forEach !== 'function') { return null; }
    editor._commands.forEach(function (priorities, command) {
      if (found || (command && /INSERT_VUUUT_/.test(command.type || '')) || !priorities || typeof priorities.forEach !== 'function') { return; }
      priorities.forEach(function (listeners) {
        if (found || !listeners || typeof listeners.forEach !== 'function') { return; }
        listeners.forEach(function (listener) {
          var source = '';
          try { source = Function.prototype.toString.call(listener); } catch (err) { source = ''; }
          if (TAKES_CARD.test(source)) { found = command; }
        });
      });
    });
    return found;
  }

  function insertAtCursor(editor, node) {
    var state = editor._pendingEditorState || editor.getEditorState();
    var selection = state && state._selection;
    var at = null;
    if (selection && selection.anchor && typeof selection.anchor.getNode === 'function') {
      at = selection.anchor.getNode();
    } else if (selection && typeof selection.getNodes === 'function') {
      at = selection.getNodes()[0] || null;
    }
    var block = at && typeof at.getTopLevelElement === 'function' ? (at.getTopLevelElement() || at) : at;
    if (!block || typeof block.insertAfter !== 'function') { return false; }
    if (block.getType() === 'paragraph' && block.getTextContent() === '') {
      block.insertBefore(node);
    } else {
      block.insertAfter(node);
    }
    return true;
  }

  function create(Koenig, React, config) {
    var Base = cardBase(Koenig);
    if (!Base || !Koenig.KoenigCardWrapper || !React) { return null; }
    var e = React.createElement;
    var base = (config && config.basePath) || '';
    var targets = Array.isArray(config && config.reviewTargets) ? config.reviewTargets : [];
    var calendars = Array.isArray(config && config.calendars) ? config.calendars : [];
    var maps = Array.isArray(config && config.maps) ? config.maps : [];
    var liveEditor = null;

    function icon(kind) {
      return function Icon(props) {
        return e('svg', Object.assign({viewBox: '0 0 24 24', fill: 'currentColor', 'aria-hidden': 'true'}, props), e('path', {d: ICONS[kind]}));
      };
    }
    function link(text, path) { return e('a', {href: base + path, target: '_blank', rel: 'noopener'}, text); }
    function find(list, id) {
      for (var i = 0; i < list.length; i++) { if (list[i].id === id || list[i].value === id) { return list[i]; } }
      return null;
    }
    function update(props, patch) {
      var editor = props.editor || liveEditor;
      if (!editor) { return; }
      editor.update(function () {
        var latest = props.node.getLatest();
        if (!latest) { return; }
        var w = latest.getWritable();
        Object.keys(patch).forEach(function (k) { w['__' + k] = patch[k]; });
      });
    }
    function field(label, control) {
      return e('label', {className: 'vtc-field'}, e('span', null, label), control);
    }
    function select(value, options, onChange, aria) {
      return e('select', {value: value, onChange: onChange, 'aria-label': aria}, options.map(function (o) {
        return e('option', {key: o[0], value: o[0]}, o[1]);
      }));
    }

    /* One card kind: `spec` gives its type, menu, fields and placeholder. */
    function makeNode(spec) {
      var Icon = icon(spec.icon);
      var INSERT = {type: 'INSERT_VUUUT_' + spec.icon.toUpperCase() + '_COMMAND'};

      function Card(props) {
        return e('div', {className: 'vfc vtc not-kg-prose', 'data-kg-allow-clickthrough': 'true'},
          e('div', {className: 'vfc-head'}, e(Icon, null), spec.label),
          spec.body(props));
      }

      class Node extends Base {
        static getType() { return spec.type; }
        static clone(node) { return new Node(node.__data(), node.__key); }
        static importJSON(json) { return new Node(json || {}); }
        static getPropertyDefaults() { return spec.defaults(); }
        static get urlTransformMap() { return {}; }
        static importDOM() {
          return {
            div: function (element) {
              if (!element.classList || !element.classList.contains(spec.cls)) { return null; }
              var data = spec.fromDOM(element);
              if (!data) { return null; }
              return {conversion: function () { return {node: new Node(data)}; }, priority: 3};
            }
          };
        }
        constructor(data, key) {
          super(key);
          var clean = spec.clean(data || {});
          var self = this;
          Object.keys(clean).forEach(function (k) { self['__' + k] = clean[k]; });
        }
        __data() {
          var self = this;
          var out = {};
          Object.keys(spec.defaults()).forEach(function (k) { out[k] = self['__' + k]; });
          return out;
        }
        isKoenigCard() { return true; }
        getIcon() { return Icon; }
        getDataset() { return this.getLatest().__data(); }
        exportJSON() { return Object.assign({type: spec.type, version: 1}, this.__data()); }
        exportDOM() {
          var attrs = spec.toDOM(this.__data());
          if (!attrs) { return {element: null}; }
          var element = document.createElement('div');
          element.className = 'kg-card ' + spec.cls;
          attrs.forEach(function (a) { element.setAttribute(a[0], a[1]); });
          return {element: element};
        }
        createDOM() { return document.createElement('div'); }
        updateDOM() { return false; }
        isInline() { return false; }
        hasDynamicData() { return false; }
        hasEditMode() { return false; }
        isEmpty() { return !spec.toDOM(this.__data()); }
        getTextContent() { return ''; }
        getIsVisibilityActive() { return false; }
        decorate(editor) {
          var data = this.__data();
          return e(Koenig.KoenigCardWrapper, {nodeKey: this.getKey(), IndicatorIcon: Icon},
            e(Card, Object.assign({node: this, editor: editor || liveEditor}, data)));
        }
      }

      Node.kgMenu = {label: spec.label, desc: spec.desc, Icon: Icon, insertCommand: INSERT, matches: spec.matches, priority: 20, shortcut: '/' + spec.icon};

      var insertCard = null;
      function register(editor) {
        if (!editor || typeof editor.registerCommand !== 'function') { return; }
        liveEditor = editor;
        editor.registerCommand(INSERT, function () {
          insertCard = insertCard || findInsertCard(editor);
          var node = new Node(spec.first());
          if (insertCard) {
            editor.dispatchCommand(insertCard, {cardNode: node, openInEditMode: false});
            return true;
          }
          return insertAtCursor(editor, node);
        }, 1);
      }
      return {Node: Node, register: register};
    }

    // --- Reviews ----------------------------------------------------------
    var reviews = makeNode({
      type: 'vuuut-reviews', cls: 'kg-reviews-card', icon: 'reviews', label: 'Reviews',
      desc: 'Reviews and testimonials, with a star summary and a form',
      matches: ['review', 'reviews', 'testimonial', 'testimonials', 'rating', 'stars', 'quote', 'social proof'],
      defaults: function () { return {of: 'site', layout: 'grid', limit: 6, min: 0, summary: true, form: false}; },
      first: function () { return {}; },
      clean: function (d) {
        return {
          of: typeof d.of === 'string' && TARGET.test(d.of) ? d.of : 'site',
          layout: oneOf(LAYOUTS, d.layout, 'grid'),
          limit: clampInt(d.limit, 1, 50, 6),
          min: clampInt(d.min, 0, 5, 0),
          summary: d.summary !== false && d.summary !== 'false',
          form: d.form === true || d.form === 'true'
        };
      },
      fromDOM: function (el) {
        var show = (el.getAttribute('data-show') || '').split(' ');
        return {of: el.getAttribute('data-reviews'), layout: el.getAttribute('data-layout'), limit: el.getAttribute('data-limit'), min: el.getAttribute('data-min'),
          summary: show.indexOf('summary') >= 0, form: show.indexOf('form') >= 0};
      },
      toDOM: function (d) {
        var show = d.summary && d.form ? 'summary form' : d.summary ? 'summary' : d.form ? 'form' : 'none';
        return [['data-reviews', d.of], ['data-layout', d.layout], ['data-limit', String(d.limit)], ['data-min', String(d.min)], ['data-show', show]];
      },
      body: function (p) {
        var opts = targets.map(function (t) { return [t.value, t.label]; });
        if (!find(targets, p.of)) { opts.push([p.of, 'Removed item']); }
        var t = find(targets, p.of);
        var single = t && t.single;
        return e('div', {className: 'vtc-grid'},
          field('Which reviews', select(p.of, opts, function (ev) { update(p, {of: ev.target.value}); }, 'Which reviews')),
          field('Layout', select(p.layout, LAYOUTS, function (ev) { update(p, {layout: ev.target.value}); }, 'Layout')),
          field('How many', e('input', {type: 'number', min: 1, max: 50, value: p.limit, onChange: function (ev) { update(p, {limit: clampInt(ev.target.value, 1, 50, 6)}); }})),
          field('Lowest stars', select(String(p.min), [['0', 'All, quotes too'], ['3', '3 and up'], ['4', '4 and up'], ['5', 'Only 5']], function (ev) { update(p, {min: clampInt(ev.target.value, 0, 5, 0)}); }, 'Lowest stars')),
          e('label', {className: 'vtc-check'}, e('input', {type: 'checkbox', checked: p.summary, onChange: function (ev) { update(p, {summary: ev.target.checked}); }}), 'Show the star summary'),
          single ? e('label', {className: 'vtc-check'}, e('input', {type: 'checkbox', checked: p.form, onChange: function (ev) { update(p, {form: ev.target.checked}); }}), 'Let visitors write one') : null,
          e('p', {className: 'vfc-note'}, (t && t.count != null ? t.count + ' published. ' : ''), link('Open Reviews', '/vuuut/reviews/'), ' · ', link('Add a review', '/vuuut/reviews/new/')));
      }
    });

    // --- Calendar ---------------------------------------------------------
    var calendar = makeNode({
      type: 'vuuut-calendar', cls: 'kg-calendar-card', icon: 'calendar', label: 'Calendar',
      desc: 'A calendar from Calendars — month, list or coming up',
      matches: ['calendar', 'calendars', 'holiday', 'holidays', 'dates', 'term dates', 'schedule', 'agenda', 'opening hours'],
      defaults: function () { return {calendarId: '', view: 'default'}; },
      first: function () { return {calendarId: calendars.length === 1 ? calendars[0].id : ''}; },
      clean: function (d) { return {calendarId: validId(d.calendarId), view: oneOf(VIEWS, d.view, 'default')}; },
      fromDOM: function (el) {
        var id = validId(el.getAttribute('data-calendar'));
        return id ? {calendarId: id, view: el.getAttribute('data-view')} : null;
      },
      toDOM: function (d) { return d.calendarId ? [['data-calendar', d.calendarId], ['data-view', d.view]] : null; },
      body: function (p) {
        var sel = find(calendars, p.calendarId);
        var opts = [['', 'Choose a calendar…']].concat(calendars.map(function (c) { return [c.id, c.name + (c.public ? '' : ' (private)')]; }));
        if (p.calendarId && !sel) { opts.push([p.calendarId, 'Deleted calendar']); }
        var note = !calendars.length
          ? e('p', {className: 'vfc-note'}, 'There are no calendars yet. ', link('Create one in Calendars', '/vuuut/calendars/'), ', then reload this page.')
          : sel ? e('p', {className: 'vfc-note'}, sel.entries + (sel.entries === 1 ? ' date' : ' dates') + (sel.public ? '' : ' — private, so it shows nowhere') + '. ', link('Edit its dates', '/vuuut/calendars/' + sel.id + '/'))
            : e('p', {className: 'vfc-note'}, 'Pick the calendar to show here.');
        return e('div', {className: 'vtc-grid'},
          field('Calendar', select(p.calendarId || '', opts, function (ev) { update(p, {calendarId: validId(ev.target.value)}); }, 'Calendar')),
          field('Opens on', select(p.view, VIEWS, function (ev) { update(p, {view: ev.target.value}); }, 'View')),
          note);
      }
    });

    // --- Map --------------------------------------------------------------
    var map = makeNode({
      type: 'vuuut-map', cls: 'kg-map-card', icon: 'map', label: 'Map',
      desc: 'A map with pins from Maps',
      matches: ['map', 'maps', 'location', 'locations', 'find us', 'directions', 'store locator', 'address'],
      defaults: function () { return {mapId: ''}; },
      first: function () { return {mapId: maps.length === 1 ? maps[0].id : ''}; },
      clean: function (d) { return {mapId: validId(d.mapId)}; },
      fromDOM: function (el) {
        var id = validId(el.getAttribute('data-map'));
        return id ? {mapId: id} : null;
      },
      toDOM: function (d) { return d.mapId ? [['data-map', d.mapId]] : null; },
      body: function (p) {
        var sel = find(maps, p.mapId);
        var opts = [['', 'Choose a map…']].concat(maps.map(function (m) { return [m.id, m.name + (m.active ? '' : ' (draft)')]; }));
        if (p.mapId && !sel) { opts.push([p.mapId, 'Deleted map']); }
        var note = !maps.length
          ? e('p', {className: 'vfc-note'}, 'There are no maps yet. ', link('Create one in Maps', '/vuuut/maps/'), ', then reload this page.')
          : sel ? e('p', {className: 'vfc-note'}, sel.detail + '. ', link('Edit the map', '/vuuut/maps/' + sel.id + '/'))
            : e('p', {className: 'vfc-note'}, 'Pick the map to show here.');
        return e('div', {className: 'vtc-grid'}, field('Map', select(p.mapId || '', opts, function (ev) { update(p, {mapId: validId(ev.target.value)}); }, 'Map')), note);
      }
    });

    var all = [reviews, calendar, map];
    return {
      nodes: all.map(function (c) { return c.Node; }),
      register: function (editor) { all.forEach(function (c) { c.register(editor); }); }
    };
  }

  window.GhostKoenigVuuutTools = {create: create};
})();
