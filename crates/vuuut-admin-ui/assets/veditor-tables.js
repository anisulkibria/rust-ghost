/* The Table card: puts one of the site's tables (Tools → Tables) into a
 * post or page.
 *
 * Built exactly like the Slider card (veditor-sliders.js): a node class added
 * through KoenigComposer's `nodes` prop, found in the + and / menus through
 * its static kgMenu, with its base class taken from a built-in card's
 * prototype chain because the bundle exports no Lexical classes.
 *
 * The card stores one thing: the id of a table. What it writes into the
 * post is an empty placeholder element carrying that id, which the site
 * swaps for the table every time the page is served — so editing the table
 * updates every post it is in. The id is checked against the shape of an id
 * before it is written, here and again on the server. Table names and cell
 * text from the server are React text children, never parsed as markup.
 */
(function () {
  'use strict';

  var TYPE = 'vuuut-table';
  var ID = /^[0-9a-f]{24}$/;
  var ICON_PATH = 'M4 3h16a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zm1 2v3h14V5H5zm0 5v4h6v-4H5zm8 0v4h6v-4h-6zm-8 6v3h6v-3H5zm8 0v3h6v-3h-6z';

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
    var tables = Array.isArray(config && config.tables) ? config.tables : [];
    var base = (config && config.basePath) || '';
    var INSERT_TABLE = {type: 'INSERT_VUUUT_TABLE_COMMAND'};

    function Icon(props) {
      return e('svg', Object.assign({viewBox: '0 0 24 24', fill: 'currentColor', 'aria-hidden': 'true'}, props),
        e('path', {d: ICON_PATH}));
    }

    function find(id) {
      for (var i = 0; i < tables.length; i++) { if (tables[i].id === id) { return tables[i]; } }
      return null;
    }

    function link(text, path) {
      return e('a', {href: base + path, target: '_blank', rel: 'noopener'}, text);
    }

    /* A glimpse of the table: its header and first rows as plain text, in
     * its accent colour, so the card says which table it is at a look. */
    function Preview(props) {
      var t = props.table;
      var accent = validColour(t.accent) || '';
      var cols = Math.max(1, (t.header && t.header.length) || (t.body[0] ? t.body[0].length : 1));
      var grid = {gridTemplateColumns: 'repeat(' + cols + ', minmax(0, 1fr))'};
      var rows = [];
      if (t.header && t.header.length) {
        rows.push(e('div', {key: 'h', className: 'vtc-row vtc-head', style: Object.assign({}, grid, accent ? {borderColor: accent, color: accent} : {})},
          t.header.map(function (c, i) { return e('span', {key: i}, c); })));
      }
      (t.body || []).forEach(function (r, ri) {
        rows.push(e('div', {key: 'r' + ri, className: 'vtc-row', style: grid}, r.map(function (c, i) { return e('span', {key: i}, c); })));
      });
      return e('div', {className: 'vtc-preview', 'aria-hidden': 'true'},
        e('div', {className: 'vtc-grid'}, rows),
        e('div', {className: 'vtc-meta'}, t.cols + (t.cols === 1 ? ' column · ' : ' columns · ') + t.rows + (t.rows === 1 ? ' row' : ' rows')));
    }

    function TableCard(props) {
      var selected = find(props.tableId);

      function choose(event) {
        var value = validId(event.target.value);
        var editor = props.editor;
        if (!editor) { return; }
        editor.update(function () {
          var latest = props.node.getLatest();
          if (latest) { latest.getWritable().__tableId = value; }
        });
      }

      var options = [e('option', {key: '', value: ''}, 'Choose a table…')].concat(tables.map(function (s) {
        return e('option', {key: s.id, value: s.id}, s.name + (s.active ? '' : ' (draft)'));
      }));
      if (props.tableId && !selected) {
        options.push(e('option', {key: props.tableId, value: props.tableId}, 'Deleted table'));
      }

      var note;
      if (!tables.length) {
        note = e('p', {className: 'vfc-note'}, 'There are no tables yet. ', link('Build one in Tables', '/vuuut/tables/new/'), ', then reload this page.');
      } else if (props.tableId && !selected) {
        note = e('p', {className: 'vfc-note'}, 'This table has been deleted, so nothing shows here on the site. Choose another, or remove this card.');
      } else if (selected && !selected.active) {
        note = e('p', {className: 'vfc-note'}, 'This table is a draft, so it shows nowhere yet. ', link('Open it', '/vuuut/tables/' + selected.id + '/'), ' and set it live.');
      } else if (selected) {
        note = e('p', {className: 'vfc-note'}, 'Visitors see the table as it is now — changes to it show here too. ', link('Edit this table', '/vuuut/tables/' + selected.id + '/'));
      } else {
        note = e('p', {className: 'vfc-note'}, 'Pick the table to show here. ', link('Build a new one', '/vuuut/tables/new/'));
      }

      return e('div', {className: 'vfc vtc not-kg-prose', 'data-kg-allow-clickthrough': 'true'},
        e('div', {className: 'vfc-head'}, e(Icon, null), 'Table',
          selected && !selected.active ? e('span', {className: 'vfc-closed'}, 'draft') : null),
        e('select', {value: props.tableId || '', onChange: choose, 'aria-label': 'Table to show'}, options),
        selected ? e(Preview, {table: selected}) : null,
        note);
    }

    var liveEditor = null;

    class TableNode extends Base {
      static getType() { return TYPE; }
      static clone(node) { return new TableNode({tableId: node.__tableId}, node.__key); }
      static importJSON(json) { return new TableNode({tableId: json && json.tableId}); }
      static getPropertyDefaults() { return {tableId: ''}; }
      static get urlTransformMap() { return {}; }

      static importDOM() {
        return {
          div: function (element) {
            var id = element.classList && element.classList.contains('kg-table-card') && validId(element.getAttribute('data-table'));
            if (!id) { return null; }
            return {conversion: function () { return {node: new TableNode({tableId: id})}; }, priority: 3};
          }
        };
      }

      constructor(dataset, key) {
        super(key);
        this.__tableId = validId(dataset && dataset.tableId);
      }

      isKoenigCard() { return true; }
      getIcon() { return Icon; }
      getDataset() { return {tableId: this.getLatest().__tableId}; }
      exportJSON() { return {type: TYPE, version: 1, tableId: this.__tableId}; }

      // Exactly the element the server looks for (vuuut_core::tables::
      // placeholder). An unset or malformed id exports nothing.
      exportDOM() {
        var id = validId(this.__tableId);
        if (!id) { return {element: null}; }
        var element = document.createElement('div');
        element.className = 'kg-card kg-table-card';
        element.setAttribute('data-table', id);
        return {element: element};
      }

      createDOM() { return document.createElement('div'); }
      updateDOM() { return false; }
      isInline() { return false; }
      hasDynamicData() { return false; }
      hasEditMode() { return false; }
      isEmpty() { return !this.__tableId; }
      getTextContent() { return ''; }
      getIsVisibilityActive() { return false; }

      decorate(editor) {
        return e(Koenig.KoenigCardWrapper, {nodeKey: this.getKey(), IndicatorIcon: Icon},
          e(TableCard, {node: this, tableId: this.__tableId, editor: editor || liveEditor}));
      }
    }

    TableNode.kgMenu = {
      label: 'Table',
      desc: 'A table you built in Tables',
      Icon: Icon,
      insertCommand: INSERT_TABLE,
      matches: ['table', 'tables', 'tablepress', 'pricing table', 'comparison', 'spreadsheet', 'data'],
      priority: 19,
      shortcut: '/table'
    };

    var TAKES_CARD = /^\s*(?:async\s+)?(?:function\s*[\w$]*\s*)?\(\s*\{\s*cardNode\b/;
    function findInsertCard(editor) {
      var found = null;
      if (!editor._commands || typeof editor._commands.forEach !== 'function') { return null; }
      editor._commands.forEach(function (priorities, command) {
        if (found || command === INSERT_TABLE || (command && /INSERT_VUUUT_/.test(command.type || '')) || !priorities || typeof priorities.forEach !== 'function') { return; }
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
      editor.registerCommand(INSERT_TABLE, function () {
        insertCard = insertCard || findInsertCard(editor);
        var only = tables.length === 1 ? tables[0].id : '';
        var node = new TableNode({tableId: only});
        if (insertCard) {
          editor.dispatchCommand(insertCard, {cardNode: node, openInEditMode: false});
          return true;
        }
        return insertAtCursor(editor, node);
      }, 1);
    }

    return {node: TableNode, register: register, TableNode: TableNode};
  }

  window.GhostKoenigTables = {create: create};
})();
