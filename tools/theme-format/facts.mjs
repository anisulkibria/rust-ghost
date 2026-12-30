// facts.mjs: what a theme's CSS says about boxes, as far as spaces between tags are concerned.
import fs from 'fs';
import postcss from 'postcss';
import selectorParser from 'postcss-selector-parser';

const words = s => s.split(/\s+/).filter(Boolean);
export const BLOCK = new Set(
  words(`html body address article aside blockquote center dd details dialog dir div dl dt fieldset figcaption figure
  footer form h1 h2 h3 h4 h5 h6 header hgroup hr legend main menu nav ol p pre search section summary ul li table thead
  tbody tfoot tr td th caption colgroup col optgroup option`)
);
const REPLACED = new Set(words('button input select textarea img video audio iframe canvas meter progress object embed'));
const BLOCKY = /^(block|flex|grid|flow-root|list-item|table|table-.*|-webkit-box)$/;

const compound = nodes => {
  const c = { tag: null, classes: [], ids: [], maybe: false, any: [], not: [], attrs: [], has: [] };
  for (const n of nodes) {
    if (n.type === 'tag') c.tag = n.value.toLowerCase();
    else if (n.type === 'class') c.classes.push(n.value);
    else if (n.type === 'id') c.ids.push(n.value);
    else if (n.type === 'attribute') {
      c.maybe = true;
      c.attrs.push(n.attribute.toLowerCase());
    } else if (n.type === 'nesting') c.maybe = true;
    else if (n.type === 'pseudo') {
      if (n.value.startsWith('::') || /^:(before|after|first-letter|first-line)$/.test(n.value)) c.element = true;
      else if (/^:(is|where|matches)$/.test(n.value)) c.any.push(n.nodes.map(split));
      else if (n.value === ':not') c.not.push(...n.nodes.map(split));
      else if (n.value === ':root') c.tag = 'html';
      else {
        c.maybe = true;
        if (n.value === ':has') c.has.push(...n.nodes.map(split));
      }
      if (n.value === ':empty') c.empty = true;
    }
  }
  return c;
};

// [{ c: compound, by: the combinator that joins it to the one on its left }]
const split = sel => {
  const out = [];
  let cur = [];
  let by = null;
  for (const n of sel.nodes) {
    if (n.type === 'combinator') {
      if (cur.length) out.push({ c: compound(cur), by });
      by = n.value.trim() || ' ';
      cur = [];
    } else if (n.type !== 'comment') cur.push(n);
  }
  if (cur.length) out.push({ c: compound(cur), by });
  return out;
};

export class Facts {
  // `base`: facts read before, such as those of the apps' own stylesheets.
  constructor(files, base) {
    const copy = (m, of = r => r) => new Map(m ? [...m].map(([k, v]) => [k, v.map(of)]) : []);
    this.byKey = copy(base && base.byKey);
    // boxes that CSS draws inside an element, by side
    const app = r => ({ ...r, app: true });
    this.drawn = { before: copy(base && base.drawn.before, app), after: copy(base && base.drawn.after, app) };
    // every class the theme's templates write, once they are read
    this.known = null;
    this.empty = base ? base.empty.slice() : [];
    for (const f of files) this.read(fs.readFileSync(f, 'utf8'));
  }

  read(css) {
    postcss.parse(css).walkRules(rule => {
      let cond = false;
      for (let p = rule.parent; p && p.type !== 'root'; p = p.parent) {
        if (p.type === 'atrule' && /keyframes$/.test(p.name)) return;
        if (p.type === 'rule' || p.name !== 'layer') cond = true;
      }
      const facts = {};
      rule.each(d => {
        if (d.type === 'decl' && /^(display|white-space|white-space-collapse|content|position|float)$/.test(d.prop)) facts[d.prop] = d.value.trim();
      });
      if (/:(before|after)/.test(rule.selector)) this.draws(rule, facts, cond);
      const ws = facts['white-space'] || facts['white-space-collapse'];
      const pre = ws && /pre|break-spaces|preserve/.test(ws);
      const empty = rule.selector.includes(':empty');
      if (!facts.display && !pre && !empty) return;
      let ast;
      try {
        ast = selectorParser().astSync(rule.selector);
      } catch {
        return;
      }
      ast.each(s => {
        const sel = split(s);
        if (!sel.length) return;
        if (empty) this.empties(sel);
        const subject = sel[sel.length - 1].c;
        if (subject.element || (!facts.display && !pre)) return;
        const entry = { sel, cond, display: facts.display, pre };
        for (const key of keys(subject)) {
          if (!this.byKey.has(key)) this.byKey.set(key, []);
          this.byKey.get(key).push(entry);
        }
      });
    });
  }

  // A rule about ::before or ::after: does it draw something, and does that stand in the line?
  draws(rule, facts, cond) {
    const draws = facts.content && !/^(none|normal)\b/.test(facts.content);
    const out = /^(absolute|fixed)/.test(facts.position || '') || /^(left|right|inline-)/.test(facts.float || '') || BLOCKY.test((facts.display || '').replace(/\s*!important/, ''));
    if (!draws && !out) return;
    let ast;
    try {
      ast = selectorParser().astSync(rule.selector);
    } catch {
      return;
    }
    ast.each(s => {
      const side = (/::?(before|after)\s*$/.exec(String(s)) || [])[1];
      if (!side) return;
      const sel = split(s);
      if (!sel.length) return;
      const entry = { sel, cond, draws, out };
      for (const key of keys(sel[sel.length - 1].c)) {
        const map = this.drawn[side];
        if (!map.has(key)) map.set(key, []);
        map.get(key).push(entry);
      }
    });
  }

  // Is there something from CSS in the line at this end of the element?
  inLine(el, side) {
    let draws = false;
    let out = false;
    // an app's rule reaches a theme's tag only through classes that the theme writes
    const far = ({ c }) => c.classes.some(x => !this.known.has(x) && !LIVE.test(x) && !/^vb-/.test(x));
    for (const r of this.rules(el, this.drawn[side])) {
      if (r.app && this.known && r.sel.some(far)) continue;
      const m = matches(r.sel, el);
      if (!m) continue;
      if (r.draws && !r.out) draws = true;
      if (r.out && m === 2 && !r.cond) out = true;
    }
    return draws && !out;
  }

  // The elements a rule asks about with :empty; a space would change the answer.
  empties(sel) {
    sel.forEach(({ c }, i) => {
      if (c.empty) this.empty.push(sel.slice(0, i + 1));
      for (const s of [...c.not, ...c.any.flat(), ...c.has]) {
        if (s.length === 1 && s[0].c.empty && !s[0].c.classes.length && !s[0].c.tag && !c.has.includes(s)) this.empty.push(sel.slice(0, i + 1));
        else this.empties(s);
      }
    });
  }

  rules(el, from = this.byKey) {
    const seen = new Set();
    for (const key of ['*', el.name, ...el.classes.map(c => '.' + c)]) for (const r of from.get(key) || []) seen.add(r);
    if (el.patterns.length)
      for (const [key, list] of from)
        if (key[0] === '.' && el.patterns.some(p => p.test(key.slice(1)))) for (const r of list) seen.add(r);
    return seen;
  }

  // Everything the element's `display` could be.
  look(el) {
    if (el.box) return el.box;
    const values = new Set();
    let sure = false;
    let pre = /^(pre|textarea)$/.test(el.name);
    for (const r of this.rules(el)) {
      const m = matches(r.sel, el);
      if (!m) continue;
      if (r.pre) pre = true;
      if (!r.display) continue;
      const v = r.display.replace(/\s*!important/, '');
      if (v === 'none') continue;
      values.add(v);
      if (m === 2 && !r.cond) sure = true;
    }
    if (!sure) values.add(BLOCK.has(el.name) ? 'block' : REPLACED.has(el.name) || el.name === 'svg' ? 'inline-block' : 'inline');
    const all = [...values];
    const box = {
      outer: all.every(v => BLOCKY.test(v)) ? 'B' : 'I',
      flex: all.every(v => /^(inline-)?(flex|grid)$/.test(v)),
      open: all.some(v => /^(inline|contents|inherit|initial|revert.*|unset|var\(.*)$/.test(v)),
      pre,
      before: this.inLine(el, 'before'),
      after: this.inLine(el, 'after'),
      empty: this.empty.some(s => matches(s, el) > 0)
    };
    return (el.box = box);
  }
}

const keys = c => {
  if (c.classes.length) return ['.' + c.classes[c.classes.length - 1]];
  const out = [];
  for (const any of c.any) for (const s of any) if (s.length) out.push(...keys(s[s.length - 1].c));
  if (out.length) return [...new Set(out)];
  return [c.tag || '*'];
};

// Classes that scripts put on and take off.
const LIVE = /^(is-|has-|js|no-js|no-)/;
const PAGES = /-template$|^(home|paged|post|page|tag|author)(-|$)/;
const has = (el, cls) => {
  if (el.classes.includes(cls)) return 2;
  if (el.maybe.includes(cls) || LIVE.test(cls) || (el.name === 'body' && PAGES.test(cls))) return 1;
  return el.patterns.some(p => p.test(cls)) ? 1 : 0;
};

// 2 when the compound fits the element, 1 when it may, 0 when it does not.
const one = (c, el, subject) => {
  if (c.tag && c.tag !== '*' && c.tag !== el.name) return 0;
  let m = c.maybe ? 1 : 2;
  if (c.classes.length) {
    const found = c.classes.map(x => has(el, x));
    if (found.every(x => !x) && !(/^(html|body)$/.test(el.name) && c.tag === el.name)) return 0;
    // a class nobody wrote on the tag says nothing about the tag itself
    if (subject && !c.classes.some(x => el.classes.includes(x) || el.maybe.includes(x) || el.patterns.some(p => p.test(x)))) return 0;
    if (found.some(x => x < 2)) m = 1;
  }
  if (c.ids.length && !c.ids.includes(el.id)) return 0;
  if (c.attrs.some(a => el.attrs && !el.attrs.has(a) && !el.attrs.has('*'))) {
    if (!c.classes.length) return 0;
    m = 1;
  }
  for (const any of c.any) {
    const best = Math.max(0, ...any.map(s => (s.length ? matches(s, el) : 0)));
    if (!best) return 0;
    m = Math.min(m, best);
  }
  for (const s of c.not) if (s.length && matches(s, el) === 2) return 0;
  return m;
};

// The elements that may be around this one; null stands for one nobody knows.
const above = el => (el.up ? [el.up] : el.ups ? el.ups() : [null]);

const upward = (sel, i, el) => {
  if (!i) return 2;
  const by = sel[i].by;
  const want = sel[i - 1].c;
  // the one beside it is not known, but stands under the same tags
  if (by === '+' || by === '~') return Math.min(1, upward(sel, i - 1, el));
  const fit = p => {
    if (!p) return 1;
    const k = one(want, p);
    return k ? Math.min(k, upward(sel, i - 1, p)) : p.loose && by === '>' ? 1 : 0;
  };
  if (by === '>') {
    const got = above(el).map(fit);
    return got.length && got.every(x => x === 2) ? 2 : got.some(Boolean) ? 1 : 0;
  }
  const seen = new Set();
  let level = above(el);
  let single = true;
  let best = 0;
  while (level.length) {
    if (level.length > 1) single = false;
    const next = [];
    for (const p of level) {
      if (seen.has(p)) continue;
      seen.add(p);
      best = Math.max(best, fit(p));
      if (p) next.push(...above(p));
    }
    if (best === 2) return single ? 2 : 1;
    level = next;
  }
  return best;
};

export const matches = (sel, el) => {
  const m = one(sel[sel.length - 1].c, el, true);
  return m ? Math.min(m, upward(sel, sel.length - 1, el)) : 0;
};
