/* The Slider card: puts one of the site's sliders (Tools → Slider &
 * Carousel) into a post or page.
 *
 * Built exactly like the Form card (veditor-forms.js): a node class added
 * through KoenigComposer's `nodes` prop, found in the + and / menus through
 * its static kgMenu, with its base class taken from a built-in card's
 * prototype chain because the bundle exports no Lexical classes.
 *
 * The card stores one thing: the id of a slider. What it writes into the
 * post is an empty placeholder element carrying that id, which the site
 * swaps for the slider every time the page is served — so editing the
 * slider updates every post it is in. The id is checked against the shape of
 * an id before it is written, here and again on the server. Names and
 * headings from the server are React text children, never parsed as markup.
 */
(function () {
  'use strict';

  var TYPE = 'vuuut-slider';
  var ID = /^[0-9a-f]{24}$/;
  var ICON_PATH = 'M2 6h4v11H2V6zm5 13h10V4H7v15zM18 6h4v11h-4V6z';

  function validId(value) { return typeof value === 'string' && ID.test(value) ? value : ''; }
  function validColour(value) { return typeof value === 'string' && /^#[0-9a-f]{3}([0-9a-f]{3})?$/i.test(value) ? value : ''; }
  function validImage(value) { return typeof value === 'string' && /^(https?:\/\/|\/(?!\/))[^"'<>\s\\]*$/i.test(value) ? value : ''; }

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
    var sliders = Array.isArray(config && config.sliders) ? config.sliders : [];
    var base = (config && config.basePath) || '';
    var INSERT_SLIDER = {type: 'INSERT_VUUUT_SLIDER_COMMAND'};

    function Icon(props) {
      return e('svg', Object.assign({viewBox: '0 0 24 24', fill: 'currentColor', 'aria-hidden': 'true'}, props),
        e('path', {d: ICON_PATH}));
    }

    function find(id) {
      for (var i = 0; i < sliders.length; i++) { if (sliders[i].id === id) { return sliders[i]; } }
      return null;
    }

    function link(text, path) {
      return e('a', {href: base + path, target: '_blank', rel: 'noopener'}, text);
    }

    /* A picture of the slider: its first slide's photo or colours, its
     * headline, and three ghost cards behind it so it reads as "slides". */
    function Preview(props) {
      var s = props.slider;
      // A preview needs no 1800px photo; Unsplash resizes on the URL.
      var img = validImage(s.image).replace(/^(https:\/\/images\.unsplash\.com\/[^?]*\?(?:.*&)?w=)\d+/, '$1900');
      var a = validColour(s.bg) || '#334155';
      var b = validColour(s.bg2) || a;
      var style = img ? {} : {background: 'linear-gradient(135deg,' + a + ',' + b + ')'};
      return e('div', {className: 'vsc-preview', 'aria-hidden': 'true'},
        e('div', {className: 'vsc-stage', style: style},
          img ? e('img', {src: img, alt: ''}) : null,
          e('div', {className: 'vsc-shade'}),
          e('div', {className: 'vsc-title'}, s.dynamic ? 'Your latest posts' : (s.heading || s.name)),
          e('div', {className: 'vsc-dots'}, e('i', {className: 'on'}), e('i'), e('i'))),
        e('div', {className: 'vsc-meta'}, s.kind + ' · ' + (s.dynamic ? 'filled from posts' : (s.slides + (s.slides === 1 ? ' slide' : ' slides')))));
    }

    function SliderCard(props) {
      var selected = find(props.sliderId);

      function choose(event) {
        var value = validId(event.target.value);
        var editor = props.editor;
        if (!editor) { return; }
        editor.update(function () {
          var latest = props.node.getLatest();
          if (latest) { latest.getWritable().__sliderId = value; }
        });
      }

      var options = [e('option', {key: '', value: ''}, 'Choose a slider…')].concat(sliders.map(function (s) {
        return e('option', {key: s.id, value: s.id}, s.name + ' — ' + s.kind + (s.active ? '' : ' (draft)'));
      }));
      if (props.sliderId && !selected) {
        options.push(e('option', {key: props.sliderId, value: props.sliderId}, 'Deleted slider'));
      }

      var note;
      if (!sliders.length) {
        note = e('p', {className: 'vfc-note'}, 'There are no sliders yet. ', link('Make one in Slider & Carousel', '/vuuut/sliders/new/'), ', then reload this page.');
      } else if (props.sliderId && !selected) {
        note = e('p', {className: 'vfc-note'}, 'This slider has been deleted, so nothing shows here on the site. Choose another, or remove this card.');
      } else if (selected && !selected.active) {
        note = e('p', {className: 'vfc-note'}, 'This slider is a draft, so it shows nowhere yet. ', link('Open it', '/vuuut/sliders/' + selected.id + '/'), ' and set it live.');
      } else if (selected) {
        note = e('p', {className: 'vfc-note'}, 'Visitors see the slider as it is now — changes to it show here too. ', link('Design this slider', '/vuuut/sliders/' + selected.id + '/'));
      } else {
        note = e('p', {className: 'vfc-note'}, 'Pick the slider to show here. ', link('Make a new one', '/vuuut/sliders/new/'));
      }

      return e('div', {className: 'vfc vsc not-kg-prose', 'data-kg-allow-clickthrough': 'true'},
        e('div', {className: 'vfc-head'}, e(Icon, null), 'Slider',
          selected && !selected.active ? e('span', {className: 'vfc-closed'}, 'draft') : null),
        e('select', {value: props.sliderId || '', onChange: choose, 'aria-label': 'Slider to show'}, options),
        selected ? e(Preview, {slider: selected}) : null,
        note);
    }

    var liveEditor = null;

    class SliderNode extends Base {
      static getType() { return TYPE; }
      static clone(node) { return new SliderNode({sliderId: node.__sliderId}, node.__key); }
      static importJSON(json) { return new SliderNode({sliderId: json && json.sliderId}); }
      static getPropertyDefaults() { return {sliderId: ''}; }
      static get urlTransformMap() { return {}; }

      static importDOM() {
        return {
          div: function (element) {
            var id = element.classList && element.classList.contains('kg-slider-card') && validId(element.getAttribute('data-slider'));
            if (!id) { return null; }
            return {conversion: function () { return {node: new SliderNode({sliderId: id})}; }, priority: 3};
          }
        };
      }

      constructor(dataset, key) {
        super(key);
        this.__sliderId = validId(dataset && dataset.sliderId);
      }

      isKoenigCard() { return true; }
      getIcon() { return Icon; }
      getDataset() { return {sliderId: this.getLatest().__sliderId}; }
      exportJSON() { return {type: TYPE, version: 1, sliderId: this.__sliderId}; }

      // Exactly the element the server looks for (vuuut_core::sliders::
      // placeholder). An unset or malformed id exports nothing.
      exportDOM() {
        var id = validId(this.__sliderId);
        if (!id) { return {element: null}; }
        var element = document.createElement('div');
        element.className = 'kg-card kg-slider-card';
        element.setAttribute('data-slider', id);
        return {element: element};
      }

      createDOM() { return document.createElement('div'); }
      updateDOM() { return false; }
      isInline() { return false; }
      hasDynamicData() { return false; }
      hasEditMode() { return false; }
      isEmpty() { return !this.__sliderId; }
      getTextContent() { return ''; }
      getIsVisibilityActive() { return false; }

      decorate(editor) {
        return e(Koenig.KoenigCardWrapper, {nodeKey: this.getKey(), IndicatorIcon: Icon},
          e(SliderCard, {node: this, sliderId: this.__sliderId, editor: editor || liveEditor}));
      }
    }

    SliderNode.kgMenu = {
      label: 'Slider',
      desc: 'A slider or carousel you designed',
      Icon: Icon,
      insertCommand: INSERT_SLIDER,
      matches: ['slider', 'carousel', 'slideshow', 'gallery', 'ticker', 'testimonials'],
      priority: 18,
      shortcut: '/slider'
    };

    var TAKES_CARD = /^\s*(?:async\s+)?(?:function\s*[\w$]*\s*)?\(\s*\{\s*cardNode\b/;
    function findInsertCard(editor) {
      var found = null;
      if (!editor._commands || typeof editor._commands.forEach !== 'function') { return null; }
      editor._commands.forEach(function (priorities, command) {
        if (found || command === INSERT_SLIDER || (command && /INSERT_VUUUT_/.test(command.type || '')) || !priorities || typeof priorities.forEach !== 'function') { return; }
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
      editor.registerCommand(INSERT_SLIDER, function () {
        insertCard = insertCard || findInsertCard(editor);
        var only = sliders.length === 1 ? sliders[0].id : '';
        var node = new SliderNode({sliderId: only});
        if (insertCard) {
          editor.dispatchCommand(insertCard, {cardNode: node, openInEditMode: false});
          return true;
        }
        return insertAtCursor(editor, node);
      }, 1);
    }

    return {node: SliderNode, register: register, SliderNode: SliderNode};
  }

  window.GhostKoenigSliders = {create: create};
})();
