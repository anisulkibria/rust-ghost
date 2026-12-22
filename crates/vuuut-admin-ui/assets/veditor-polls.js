/* The Poll card: puts one of the site's polls (Tools → Polls) into a post
 * or page.
 *
 * Built exactly like the Table card (veditor-tables.js): a node class added
 * through KoenigComposer's `nodes` prop, found in the + and / menus through
 * its static kgMenu, with its base class taken from a built-in card's
 * prototype chain because the bundle exports no Lexical classes.
 *
 * The card stores one thing: the id of a poll. What it writes into the post
 * is an empty placeholder element carrying that id, which the site swaps for
 * the poll every time the page is served — so the poll's schedule, rules and
 * results follow it everywhere. Poll text from the server is React text,
 * never parsed as markup.
 */
(function () {
  'use strict';

  var TYPE = 'vuuut-poll';
  var ID = /^[0-9a-f]{24}$/;
  var ICON_PATH = 'M4 19h4V9H4v10zm6 0h4V4h-4v15zm6 0h4v-7h-4v7z';

  function validId(value) { return typeof value === 'string' && ID.test(value) ? value : ''; }
  function validColour(value) { return typeof value === 'string' && /^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(value) ? value : ''; }
  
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

  function create(Koenig, React, config) {
    var Base = cardBase(Koenig);
    if (!Base || !Koenig.KoenigCardWrapper || !React) { return null; }

    var e = React.createElement;
    var polls = Array.isArray(config && config.polls) ? config.polls : [];
    var base = (config && config.basePath) || '';
    var INSERT_POLL = {type: 'INSERT_VUUUT_POLL_COMMAND'};

    function Icon(props) {
      return e('svg', Object.assign({viewBox: '0 0 24 24', fill: 'currentColor', 'aria-hidden': 'true'}, props),
        e('path', {d: ICON_PATH}));
    }

    function find(id) {
      for (var i = 0; i < polls.length; i++) { if (polls[i].id === id) { return polls[i]; } }
      return null;
    }

    function link(text, path) {
      return e('a', {href: base + path, target: '_blank', rel: 'noopener'}, text);
    }

    /* The poll at a glance: its question, kind, first answers and where it
     * is in its life, in its accent colour. */
    function Preview(props) {
      var p = props.poll;
      var accent = validColour(p.accent) || '';
      var opts = (p.options || []).slice(0, 6).map(function (o, i) {
        return e('li', {key: i}, e('span', {className: 'vpc-dot', style: accent ? {borderColor: accent} : null}), o);
      });
      return e('div', {className: 'vpc-preview', 'aria-hidden': 'true', style: accent ? {'--vpc-accent': accent} : null},
        e('div', {className: 'vpc-kicker'}, p.kind_label),
        e('div', {className: 'vpc-q'}, p.question || p.name),
        opts.length ? e('ul', {className: 'vpc-opts'}, opts) : null,
        e('div', {className: 'vpc-meta'},
          e('span', {className: 'vpc-phase vpc-' + p.phase}, p.phase_label),
          e('span', null, p.votes + (p.votes === 1 ? ' vote' : ' votes')),
          p.schedule ? e('span', null, p.schedule) : null));
    }

    function PollCard(props) {
      var selected = find(props.pollId);

      function choose(event) {
        var value = validId(event.target.value);
        var editor = props.editor;
        if (!editor) { return; }
        editor.update(function () {
          var latest = props.node.getLatest();
          if (latest) { latest.getWritable().__pollId = value; }
        });
      }

      var options = [e('option', {key: '', value: ''}, 'Choose a poll…')].concat(polls.map(function (s) {
        return e('option', {key: s.id, value: s.id}, s.name + (s.phase === 'draft' ? ' (draft)' : ''));
      }));
      if (props.pollId && !selected) {
        options.push(e('option', {key: props.pollId, value: props.pollId}, 'Deleted poll'));
      }

      var note;
      if (!polls.length) {
        note = e('p', {className: 'vfc-note'}, 'There are no polls yet. ', link('Create one in Polls', '/vuuut/polls/new/'), ', then reload this page.');
      } else if (props.pollId && !selected) {
        note = e('p', {className: 'vfc-note'}, 'This poll has been deleted, so nothing shows here on the site. Choose another, or remove this card.');
      } else if (selected && selected.phase === 'draft') {
        note = e('p', {className: 'vfc-note'}, 'This poll is a draft, so it shows nowhere yet. ', link('Open it', '/vuuut/polls/' + selected.id + '/'), ' and set it live.');
      } else if (selected) {
        note = e('p', {className: 'vfc-note'}, 'Visitors see the poll as it is now — its schedule and results follow it. ', link('Edit', '/vuuut/polls/' + selected.id + '/'), ' · ', link('Results', '/vuuut/polls/' + selected.id + '/results/'));
      } else {
        note = e('p', {className: 'vfc-note'}, 'Pick the poll to show here. ', link('Create a new one', '/vuuut/polls/new/'));
      }

      return e('div', {className: 'vfc vpc not-kg-prose', 'data-kg-allow-clickthrough': 'true'},
        e('div', {className: 'vfc-head'}, e(Icon, null), 'Poll',
          selected && selected.phase === 'draft' ? e('span', {className: 'vfc-closed'}, 'draft') : null),
        e('select', {value: props.pollId || '', onChange: choose, 'aria-label': 'Poll to show'}, options),
        selected ? e(Preview, {poll: selected}) : null,
        note);
    }

    var liveEditor = null;

    class PollNode extends Base {
      static getType() { return TYPE; }
      static clone(node) { return new PollNode({pollId: node.__pollId}, node.__key); }
      static importJSON(json) { return new PollNode({pollId: json && json.pollId}); }
      static getPropertyDefaults() { return {pollId: ''}; }
      static get urlTransformMap() { return {}; }

      static importDOM() {
        return {
          div: function (element) {
            var id = element.classList && element.classList.contains('kg-poll-card') && validId(element.getAttribute('data-poll'));
            if (!id) { return null; }
            return {conversion: function () { return {node: new PollNode({pollId: id})}; }, priority: 3};
          }
        };
      }

      constructor(dataset, key) {
        super(key);
        this.__pollId = validId(dataset && dataset.pollId);
      }

      isKoenigCard() { return true; }
      getIcon() { return Icon; }
      getDataset() { return {pollId: this.getLatest().__pollId}; }
      exportJSON() { return {type: TYPE, version: 1, pollId: this.__pollId}; }

      // Exactly the element the server looks for (vuuut_core::polls::
      // placeholder). An unset or malformed id exports nothing.
      exportDOM() {
        var id = validId(this.__pollId);
        if (!id) { return {element: null}; }
        var element = document.createElement('div');
        element.className = 'kg-card kg-poll-card';
        element.setAttribute('data-poll', id);
        return {element: element};
      }

      createDOM() { return document.createElement('div'); }
      updateDOM() { return false; }
      isInline() { return false; }
      hasDynamicData() { return false; }
      hasEditMode() { return false; }
      isEmpty() { return !this.__pollId; }
      getTextContent() { return ''; }
      getIsVisibilityActive() { return false; }

      decorate(editor) {
        return e(Koenig.KoenigCardWrapper, {nodeKey: this.getKey(), IndicatorIcon: Icon},
          e(PollCard, {node: this, pollId: this.__pollId, editor: editor || liveEditor}));
      }
    }

    PollNode.kgMenu = {
      label: 'Poll',
      desc: 'A poll, rating or survey question from Polls',
      Icon: Icon,
      insertCommand: INSERT_POLL,
      matches: ['poll', 'polls', 'vote', 'voting', 'survey', 'quiz', 'rating', 'nps', 'question', 'opinion'],
      priority: 20,
      shortcut: '/poll'
    };

    var TAKES_CARD = /^\s*(?:async\s+)?(?:function\s*[\w$]*\s*)?\(\s*\{\s*cardNode\b/;
    function findInsertCard(editor) {
      var found = null;
      if (!editor._commands || typeof editor._commands.forEach !== 'function') { return null; }
      editor._commands.forEach(function (priorities, command) {
        if (found || command === INSERT_POLL || (command && /INSERT_VUUUT_/.test(command.type || '')) || !priorities || typeof priorities.forEach !== 'function') { return; }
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

    var insertCard = null;
    function register(editor) {
      if (!editor || typeof editor.registerCommand !== 'function') { return; }
      liveEditor = editor;
      editor.registerCommand(INSERT_POLL, function () {
        insertCard = insertCard || findInsertCard(editor);
        var only = polls.length === 1 ? polls[0].id : '';
        var node = new PollNode({pollId: only});
        if (insertCard) {
          editor.dispatchCommand(insertCard, {cardNode: node, openInEditMode: false});
          return true;
        }
        return insertAtCursor(editor, node);
      }, 1);
    }

    return {node: PollNode, register: register, PollNode: PollNode};
  }

  window.GhostKoenigPolls = {create: create};
})();
