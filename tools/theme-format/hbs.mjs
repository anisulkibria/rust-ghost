// hbs.mjs: lays out Handlebars templates without changing what they draw.
//
// A line break is a space to the browser. So a break goes only where a space
// stands already, or where the theme's own CSS makes it invisible: next to a
// block, or inside a flex or grid box. After printing, the file is read again
// and both versions are compared, spaces that show included.
import fs from 'fs';
import path from 'path';
import { BLOCK } from './facts.mjs';

export const WIDTH = 120;
const VOID = new Set('area base br col embed hr img input link meta param source track wbr'.split(' '));
const NOTHING = new Set('script style template link meta base source track title head'.split(' '));
const RAW = new Set(['script', 'style', 'textarea', 'pre']);
const LOOPS = /^\{\{~?#\s*(foreach|each|split|range)\b/;
const WS = /[ \t\r\n\f]/;
const WSRUN = /[ \t\r\n\f]+/;

// ---------------------------------------------------------------- reading

const mustacheEnd = (s, i) => {
  if (s.startsWith('{{!--', i)) {
    const m = /--~?\}\}/g;
    m.lastIndex = i + 5;
    const r = m.exec(s);
    if (!r) throw Error('an open comment');
    return r.index + r[0].length;
  }
  if (/^\{\{~?!/.test(s.slice(i, i + 4))) return s.indexOf('}}', i) + 2;
  const close = s.startsWith('{{{', i) ? '}}}' : '}}';
  let k = i + close.length;
  while (k < s.length) {
    const c = s[k];
    if (c === '"' || c === "'") {
      k = s.indexOf(c, k + 1);
      if (k < 0) throw Error('an open string near ' + s.slice(i, i + 60));
      k++;
    } else if (s.startsWith(close, k)) return k + close.length;
    else k++;
  }
  throw Error('an open mustache');
};

const kindOf = v => {
  const b = v.replace(/^\{\{\{?~?\s*/, '');
  if (b[0] === '!') return 'note';
  if (b[0] === '#') return 'open';
  if (b[0] === '/') return 'close';
  if (b[0] === '>') return 'partial';
  if (/^(else\b|\^\s*~?\}\})/.test(b)) return 'else';
  if (b[0] === '^') return 'open';
  return 'expr';
};

// The inside of a mustache as parts that belong on one line each.
const parts = v => {
  const m = /^(\{\{\{?~?)\s*([#^/>&]?)\s*([\s\S]*?)\s*(~?\}\}\}?)$/.exec(v);
  const out = [];
  let cur = '';
  let depth = 0;
  const s = m[3];
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (c === '"' || c === "'") {
      const e = s.indexOf(c, i + 1);
      cur += s.slice(i, e + 1);
      i = e;
    } else if (WS.test(c)) {
      if (depth) {
        if (!/\s$/.test(cur)) cur += ' ';
      } else if (cur) {
        out.push(cur);
        cur = '';
      }
    } else {
      if (c === '(') depth++;
      if (c === ')') {
        depth--;
        cur = cur.replace(/ $/, '');
      }
      cur += c;
      if (c === '(') while (WS.test(s[i + 1] || '')) i++;
    }
  }
  if (cur) out.push(cur);
  const as = out.indexOf('as');
  if (as > 0 && (out[as + 1] || '').startsWith('|')) out.splice(as, out.length, out.slice(as).join(' '));
  if (m[2] === '>' && out.length) out[0] = '> ' + out[0];
  else if (out.length) out[0] = m[2] + out[0];
  if (/^#?>? ?(else)$/.test(out[0]) && out.length > 1) out.splice(0, 2, out[0] + ' ' + out[1]);
  return { open: m[1], list: out, close: m[4] };
};

const mustache = v => {
  if (kindOf(v) === 'note') return { t: 'note', v };
  const p = parts(v);
  return { t: kindOf(v), p, v: p.open + p.list.join(' ') + p.close };
};

const lex = s => {
  const out = [];
  let i = 0;
  const push = (t, e) => {
    t.at = i;
    t.end = e;
    out.push(t);
    i = e;
  };
  while (i < s.length) {
    if (s.startsWith('{{', i)) {
      const e = mustacheEnd(s, i);
      push(mustache(s.slice(i, e)), e);
    } else if (s.startsWith('<!--', i)) {
      const e = s.indexOf('-->', i) + 3;
      push({ t: 'note', v: s.slice(i, e) }, e);
    } else if (/^<![a-z]/i.test(s.slice(i, i + 3))) {
      const e = s.indexOf('>', i) + 1;
      push({ t: 'doctype', v: s.slice(i, e) }, e);
    } else if (/^<\/[a-z]/i.test(s.slice(i, i + 3))) {
      const e = s.indexOf('>', i) + 1;
      push({ t: 'end', name: s.slice(i + 2, e - 1).trim().toLowerCase(), v: s.slice(i, e).replace(/\s+>$/, '>') }, e);
    } else if (/^<[a-z]/i.test(s.slice(i, i + 2))) {
      const [t, e] = tag(s, i);
      push(t, e);
      if (RAW.has(t.name) && !t.closed) {
        const re = new RegExp(`</${t.name}\\s*>`, 'gi');
        re.lastIndex = i;
        const m = re.exec(s);
        if (!m) throw Error(`an open <${t.name}>`);
        t.t = 'raw';
        t.body = s.slice(i, m.index);
        t.tail = m[0];
        i = t.end = m.index + m[0].length;
      }
    } else {
      let e = i + 1;
      while (e < s.length && !s.startsWith('{{', e) && !/^<(!--|\/?[a-z])/i.test(s.slice(e, e + 4))) e++;
      push({ t: 'text', v: s.slice(i, e) }, e);
    }
  }
  return out;
};

const tag = (s, at) => {
  const name = /^<([a-z][\w:-]*)/i.exec(s.slice(at, at + 60))[1];
  let i = at + 1 + name.length;
  const units = [];
  let cur = '';
  let depth = 0;
  let glued = !WS.test(s[i] || ' ');
  const flush = () => {
    if (cur) units.push({ v: cur.replace(/\s+$/, ''), glued });
    cur = '';
    glued = false;
  };
  let closed = false;
  for (;;) {
    if (i >= s.length) throw Error(`an open tag <${name}`);
    const c = s[i];
    if (s.startsWith('{{', i)) {
      const e = mustacheEnd(s, i);
      const m = mustache(s.slice(i, e));
      if (m.t === 'open') depth++;
      if (m.t === 'close') depth--;
      cur += m.v;
      i = e;
    } else if ((c === '"' || c === "'") && cur.endsWith('=')) {
      let e = i + 1;
      while (s[e] !== c) {
        if (e >= s.length) throw Error('an open attribute');
        e = s.startsWith('{{', e) ? mustacheEnd(s, e) : e + 1;
      }
      cur += s.slice(i, e + 1);
      i = e + 1;
    } else if (WS.test(c)) {
      if (depth) {
        if (!/\s$/.test(cur)) cur += ' ';
      } else flush();
      i++;
    } else if (c === '>' && !depth) {
      flush();
      i++;
      break;
    } else if (c === '/' && s[i + 1] === '>' && !depth) {
      flush();
      closed = true;
      i += 2;
      break;
    } else {
      cur += c;
      i++;
    }
  }
  const t = { t: 'tag', name: name.toLowerCase(), raw: name, units, closed };
  look(t);
  return [t, i];
};

// Classes the tag has for certain, and the ones it may have.
const look = t => {
  t.classes = [];
  t.maybe = [];
  t.patterns = [];
  t.id = null;
  t.attrs = new Set();
  for (const u of t.units) {
    const bare = u.v.replace(/\{\{\{?[\s\S]*?\}\}\}?/g, ' ');
    if (!bare.trim()) t.attrs.add('*');
    for (const a of bare.replace(/=(["'])[\s\S]*?\1/g, '= ').matchAll(/[\w:-]+(?==|\s|$)/g)) t.attrs.add(a[0].toLowerCase());
    const m = /(?:^|[\s}])(class|id)=(["'])/.exec(u.v);
    if (!m) continue;
    let stop = m.index + m[0].length;
    const start = stop;
    while (stop < u.v.length && u.v[stop] !== m[2]) stop = u.v.startsWith('{{', stop) ? mustacheEnd(u.v, stop) : stop + 1;
    m[3] = u.v.slice(start, stop);
    const sure = /^(class|id)=/.test(u.v);
    if (m[1] === 'id') {
      if (sure && !m[3].includes('{{')) t.id = m[3];
      continue;
    }
    let depth = 0;
    let word = '';
    let hole = false;
    const flush = () => {
      if (hole) {
        const body = word.split('\0').map(x => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('[\\w-]*');
        t.patterns.push(new RegExp('^' + body + '$'));
      } else if (word) (depth || !sure ? t.maybe : t.classes).push(word);
      word = '';
      hole = false;
    };
    const s = m[3];
    for (let i = 0; i < s.length; ) {
      if (s.startsWith('{{', i)) {
        const e = mustacheEnd(s, i);
        const v = s.slice(i, e);
        const k = kindOf(v);
        if (k === 'open' || k === 'close' || k === 'else') {
          // `a{{#if x}}-b{{/if}}`: either form is possible
          if (word && !hole && k === 'open' && !WS.test(s[e] || ' ')) t.patterns.push(new RegExp('^' + word.replace(/[^\w-]/g, '') + '[\\w-]*$'));
          flush();
          depth += k === 'open' ? 1 : k === 'close' ? -1 : 0;
        } else if (!/^\{\{~?\s*(post_class|body_class|link_class)\b/.test(v)) {
          word += '\0';
          hole = true;
        }
        i = e;
      } else if (WS.test(s[i])) {
        flush();
        i++;
      } else word += s[i++];
    }
    flush();
  }
};

// ---------------------------------------------------------------- the tree

const gap = () => ({ ws: false, nl: 0 });

// Items with the gaps around them: gaps[i] stands before items[i].
const sequence = () => ({ items: [], gaps: [gap()] });
const add = (seq, item) => {
  seq.items.push(item);
  seq.gaps.push(gap());
};

const build = src => {
  const toks = lex(src);
  let i = 0;
  const seqOf = top => {
    const flat = sequence();
    for (; i < toks.length; i++) {
      const t = toks[i];
      if (t.t === 'text') {
        const bits = t.v.split(/([ \t\r\n\f]+)/);
        for (const b of bits) {
          if (!b) continue;
          if (WS.test(b[0])) {
            const g = flat.gaps[flat.gaps.length - 1];
            g.ws = true;
            g.nl += b.split('\n').length - 1;
          } else add(flat, { t: 'word', v: b });
        }
      } else if (t.t === 'open') {
        i++;
        const node = { t: 'block', loop: LOOPS.test(t.v), arms: [{ tag: t, seq: null }] };
        for (;;) {
          node.arms[node.arms.length - 1].seq = seqOf(false);
          const e = toks[i];
          if (!e) throw Error('an open block ' + t.v);
          if (e.t === 'else') {
            node.arms.push({ tag: e, seq: null });
            i++;
          } else {
            node.close = e;
            break;
          }
        }
        add(flat, node);
      } else if (t.t === 'close' || t.t === 'else') {
        if (top) throw Error('a stray ' + t.v);
        break;
      } else add(flat, t);
    }
    return nest(flat);
  };
  return seqOf(true);
};

// Tags become elements where they open and close in the same place.
const nest = flat => {
  const root = { seq: sequence() };
  const stack = [root];
  const top = () => stack[stack.length - 1];
  const setGap = g => {
    const s = top().seq;
    s.gaps[s.gaps.length - 1] = g;
  };
  const spill = f => {
    // Never closed here: the tag stands alone and its content follows it.
    const to = top().seq;
    f.open.t = 'loose';
    add(to, f.open);
    f.seq.items.forEach((x, k) => {
      to.gaps[to.gaps.length - 1] = f.seq.gaps[k];
      add(to, x);
    });
    to.gaps[to.gaps.length - 1] = f.seq.gaps[f.seq.gaps.length - 1];
  };
  flat.items.forEach((x, k) => {
    setGap(flat.gaps[k]);
    if (x.t === 'tag' && !x.closed && !VOID.has(x.name)) stack.push({ open: x, seq: sequence() });
    else if (x.t === 'end') {
      let d = stack.length - 1;
      while (d > 0 && stack[d].open.name !== x.name) d--;
      if (!d) add(top().seq, { ...x, t: 'loose', end_: true });
      else {
        while (stack.length - 1 > d) {
          const f = stack.pop();
          spill(f);
        }
        const f = stack.pop();
        add(top().seq, { t: 'el', open: f.open, seq: f.seq, close: x });
      }
    } else add(top().seq, x);
  });
  setGap(flat.gaps[flat.gaps.length - 1]);
  while (stack.length > 1) spill(stack.pop());
  return root.seq;
};

// ---------------------------------------------------------------- where a space shows

// The partial an item draws: {{> "name"}}, and {{navigation}} and {{pagination}},
// which draw the theme's partial of that name.
const callee = x => {
  if (x.t === 'partial') return (/^\{\{~?>\s*["']?([\w./-]+)["']?/.exec(x.v) || [])[1] || null;
  if (x.t === 'expr') return (/^\{\{\{?~?\s*(navigation|pagination)\b/.exec(x.v) || [])[1] || null;
  return null;
};
const calls = x => x.t === 'partial' || (x.t === 'expr' && callee(x));

const PAGE = () => ({ kind: 'N', left: new Set('B'), right: new Set('B'), frozen: false });
const OUT = () => ({ kind: 'N', left: new Set('I'), right: new Set('I'), frozen: false });

export class Theme {
  constructor(dir, facts) {
    this.dir = dir;
    this.facts = facts;
    this.edges = new Map();
    this.around = new Map();
  }

  // Reads all templates once to learn what stands around each partial's calls.
  learn(files) {
    const trees = [];
    const known = new Set();
    this.parents = new Map();
    const stands = (name, up) => {
      if (!this.parents.has(name)) this.parents.set(name, new Set());
      this.parents.get(name).add(up);
    };
    for (const f of files) {
      let seq;
      try {
        seq = build(fs.readFileSync(f, 'utf8'));
      } catch {
        continue;
      }
      const key = this.key(f);
      this.mark(seq, null, key, stands, known);
      const m = /[\\/]partials[\\/](.+)\.hbs$/.exec(f.slice(this.dir.length));
      trees.push({ seq, name: m && m[1], page: !m });
    }
    this.facts.known = known;
    for (let round = 0; round < 12; round++) {
      this.grew = false;
      for (const t of trees) {
        const ctx = t.page ? PAGE() : t.name ? this.around.get(t.name) : OUT();
        if (ctx) this.weigh(t.seq, ctx);
      }
      if (!this.grew) break;
    }
    this.learned = true;
  }

  // Pages stand where default.hbs writes {{{body}}}, partials where they are called.
  key(f) {
    const at = f.slice(this.dir.length).replace(/^[\\/]/, '');
    const m = /^partials[\\/](.+)\.hbs$/.exec(at);
    if (m) return m[1];
    return /^builder[\\/]/.test(at) ? '?' : at === 'default.hbs' ? '!' : '*body*';
  }

  ups(key) {
    if (key === '!') return [];
    if (key === '?' || !this.parents || !this.parents.has(key) || this.dynamic) return [null];
    return [...this.parents.get(key)].flatMap(u => (u.root ? this.ups(u.root) : [u]));
  }

  // A partial is called here.
  called(x, left, right, ctx) {
    const name = callee(x);
    const names = name ? [name] : null;
    const note = name => {
      let a = this.around.get(name);
      if (!a) this.around.set(name, (a = { left: new Set(), right: new Set(), kind: ctx.kind, frozen: false }));
      const size = a.left.size + a.right.size + a.kind + a.frozen;
      left.forEach(k => a.left.add(k));
      right.forEach(k => a.right.add(k));
      if (a.kind !== ctx.kind) a.kind = 'N';
      if (ctx.frozen) a.frozen = true;
      if (size !== a.left.size + a.right.size + a.kind + a.frozen) this.grew = true;
    };
    if (names) names.forEach(note);
    else this.dynamic = true;
  }

  context(f) {
    const m = /[\\/]partials[\\/](.+)\.hbs$/.exec(f.slice(this.dir.length));
    if (!m) return PAGE();
    const a = this.around.get(m[1]);
    return a && !this.dynamic ? a : OUT();
  }

  partial(name) {
    if (!name) return null;
    if (this.edges.has(name)) return this.edges.get(name);
    const f = path.join(this.dir, 'partials', name + '.hbs');
    const unknown = { left: new Set('T'), right: new Set('T') };
    this.edges.set(name, unknown);
    if (!fs.existsSync(f)) return unknown;
    const seq = build(fs.readFileSync(f, 'utf8'));
    this.mark(seq, null, name);
    const e = { left: this.first(seq, 1), right: this.first(seq, -1) };
    this.edges.set(name, e);
    return e;
  }

  // Links every tag to the one around it, and notes loose tags.
  mark(seq, up, key, stands, known) {
    let loose = false;
    const set = t => {
      t.up = up;
      if (known) [...(t.classes || []), ...(t.maybe || [])].forEach(c => known.add(c));
      if (!up) t.ups = () => this.ups(key);
    };
    for (const x of seq.items) {
      if (x.t === 'loose') loose = true;
      if (x.units) set(x);
      if (stands && calls(x)) {
        const m = callee(x);
        if (m) stands(m, up || { root: key });
        else this.dynamic = true;
      }
      if (stands && x.t === 'expr' && /^\{\{\{\s*body\s*\}\}\}$/.test(x.v)) stands('*body*', up || { root: key });
      if (x.t === 'el') {
        set(x.open);
        this.mark(x.seq, x.open, key, stands, known);
      }
      if (x.t === 'block') for (const a of x.arms) if (this.mark(a.seq, up, key, stands, known)) loose = true;
    }
    if (loose && up) up.loose = true;
    return loose;
  }

  // What may stand at one end of an item: B a block, I an inline box, T text, W a space, E nothing.
  edge(x, dir) {
    switch (x.t) {
      case 'word':
      case 'expr':
        // a page is blocks from end to end
        return new Set(/^\{\{\{\s*body\s*\}\}\}$/.test(x.v) ? 'B' : 'T');
      case 'note':
      case 'doctype':
        return new Set('E');
      case 'partial': {
        const e = this.partial(callee(x));
        return e ? (dir > 0 ? e.left : e.right) : new Set('T');
      }
      case 'block': {
        const out = new Set();
        for (const a of x.arms) for (const k of this.first(a.seq, dir)) out.add(k);
        const last = x.arms[x.arms.length - 1].tag;
        if (!/^\{\{~?\s*(else|\^)\s*~?\}\}$/.test(last.v)) out.add('E');
        return out;
      }
      case 'loose':
        return new Set(BLOCK.has(x.name) ? 'B' : 'I');
      case 'el':
        return NOTHING.has(x.open.name) ? new Set('E') : new Set(this.facts.look(x.open).outer);
      default:
        if (x.name === 'br' || x.name === 'hr') return new Set('B');
        return NOTHING.has(x.name) ? new Set('E') : new Set(this.facts.look(x).outer);
    }
  }

  first(seq, dir) {
    const out = new Set();
    const n = seq.items.length;
    for (let k = 0; k < n; k++) {
      const i = dir > 0 ? k : n - 1 - k;
      const g = seq.gaps[dir > 0 ? i : i + 1];
      if (g.ws && !g.nl) {
        out.add('W');
        return out;
      }
      const e = this.edge(seq.items[i], dir);
      for (const x of e) if (x !== 'E') out.add(x);
      if (!e.has('E')) return out;
    }
    out.add('E');
    return out;
  }

  // Marks every gap: can a space there be seen?
  weigh(seq, ctx) {
    const n = seq.items.length;
    const L = [];
    const R = [];
    let cur = new Set(ctx.left);
    for (let i = 0; i <= n; i++) {
      L[i] = cur;
      if (i === n) break;
      const e = this.edge(seq.items[i], -1);
      const next = new Set([...e].filter(x => x !== 'E'));
      if (e.has('E')) for (const x of cur) next.add(x);
      cur = next;
    }
    cur = new Set(ctx.right);
    for (let i = n; i >= 0; i--) {
      R[i] = cur;
      if (!i) break;
      const e = this.edge(seq.items[i - 1], 1);
      const next = new Set([...e].filter(x => x !== 'E'));
      if (e.has('E')) for (const x of cur) next.add(x);
      cur = next;
    }
    const quiet = s => [...s].every(x => x === 'B' || x === 'W');
    seq.gaps.forEach((g, i) => {
      g.free = !ctx.frozen && (ctx.kind === 'S' || quiet(L[i]) || quiet(R[i]) || (ctx.kind === 'F' && !(L[i].has('T') && R[i].has('T'))));
    });
    seq.items.forEach((x, i) => {
      if (calls(x)) {
        if (!this.learned) this.called(x, L[i], R[i + 1], ctx);
      } else if (x.t === 'block') {
        for (const a of x.arms) {
          const left = new Set(L[i]);
          const right = new Set(R[i + 1]);
          if (x.loop) {
            for (const k of this.first(a.seq, -1)) if (k !== 'E') left.add(k);
            for (const k of this.first(a.seq, 1)) if (k !== 'E') right.add(k);
          }
          this.weigh(a.seq, { ...ctx, left, right });
        }
      } else if (x.t === 'el') {
        const o = x.open;
        const b = this.facts.look(o);
        const inline = b.open && !(b.outer === 'B');
        const all = new Set('B');
        let kind = b.flex && !o.loose ? 'F' : 'N';
        if (/^(head|select|optgroup|table|thead|tbody|tr|video|audio|object|svg|g|defs|symbol|clippath|mask|lineargradient|radialgradient|filter|pattern|marker)$/.test(o.name)) kind = 'S';
        const frozen = ctx.frozen || b.pre || b.empty || /^(text|tspan|textpath|option)$/.test(o.name);
        x.frozen = frozen && !ctx.frozen;
        const left = b.before ? new Set('I') : inline ? L[i] : all;
        const right = b.after ? new Set('I') : inline ? R[i + 1] : all;
        this.weigh(x.seq, { kind, frozen, left, right });
      }
    });
  }
}

// ---------------------------------------------------------------- printing

const lines = s => s.split('\n');
const lastWidth = s => s.length - (s.lastIndexOf('\n') + 1);

class Printer {
  constructor(src, nice) {
    this.src = src;
    this.nice = nice;
    this.out = '';
  }

  get col() {
    return lastWidth(this.out);
  }

  put(s) {
    this.out += s;
  }

  line(ind, blank) {
    this.out = this.out.replace(/[ \t]+$/, '');
    this.out += (blank ? '\n\n' : '\n') + '  '.repeat(ind);
  }

  // ---- one line

  tagLine(t) {
    return '<' + t.raw + t.units.map(u => (u.glued ? '' : ' ') + u.v).join('') + (t.closed ? ' />' : '>');
  }

  // The item on one line; null when it cannot or should not be.
  flat(x) {
    switch (x.t) {
      case 'word':
      case 'expr':
      case 'partial':
      case 'doctype':
        return x.v;
      case 'note':
        return x.v.includes('\n') ? null : x.v;
      case 'raw': {
        const s = this.tagLine(x) + x.body + x.tail;
        return s.includes('\n') || (s.length > WIDTH && this.nice.has(x.body)) ? null : s;
      }
      case 'el': {
        const o = this.tagLine(x.open);
        const s = x.frozen ? this.src.slice(x.open.end, x.close.at) : this.flatSeq(x.seq);
        return s === null || o.includes('\n') || s.includes('\n') ? null : o + s + x.close.v;
      }
      case 'block': {
        let s = '';
        for (const a of x.arms) {
          const k = this.flatSeq(a.seq);
          if (k === null) return null;
          s += a.tag.v + k;
        }
        return s + x.close.v;
      }
      default: {
        const s = x.end_ ? x.v : this.tagLine(x);
        return s.includes('\n') ? null : s;
      }
    }
  }

  flatSeq(seq) {
    let s = '';
    for (let i = 0; i < seq.gaps.length; i++) {
      const g = seq.gaps[i];
      if (g.nl) {
        const a = seq.items[i - 1];
        const b = seq.items[i];
        const run = y => y && /^(word|expr)$/.test(y.t);
        if (!(run(a) && run(b))) return null;
      }
      if (g.ws) s += ' ';
      if (i < seq.items.length) {
        const f = this.flat(seq.items[i]);
        if (f === null) return null;
        s += f;
      }
    }
    return s;
  }

  // Small enough to be read on one line?
  simple(x) {
    if (x.t === 'el') return weight(x.seq) <= 2 && !crowded(x.seq);
    if (x.t === 'block') return x.arms.every(a => weight(a.seq) <= 2 && !crowded(a.seq)) && x.arms.length < 3;
    return true;
  }

  // ---- many lines

  tag(t, ind, tight) {
    const s = this.tagLine(t);
    const long = this.col + s.length > WIDTH || (tight && s.length > 50);
    if ((!long || t.units.filter(u => !u.glued).length < 2) && !s.includes('\n')) return this.put(s);
    if (!long && s.includes('\n')) return this.put(shift(s, ind, this.src, t.at));
    this.put('<' + t.raw);
    const vals = t.units;
    vals.forEach(u => {
      if (u.glued) this.put(u.v);
      else {
        this.line(ind + 1);
        this.put(u.v.includes('\n') ? settle(u.v, ind + 2) : u.v);
      }
    });
    this.line(ind);
    this.put(t.closed ? '/>' : '>');
  }

  mustache(x, ind) {
    const { open, list, close } = x.p;
    // Vuuut's theme checker looks for `@custom.…` line by line, so such a tag stays whole.
    if (this.col + x.v.length <= WIDTH || list.length < 3 || x.v.includes('@')) return this.put(x.v);
    this.put(open + list[0]);
    let rest = list.slice(1);
    if (!/=/.test(rest[0]) && !rest[0].startsWith('as |')) {
      this.put(' ' + rest[0]);
      rest = rest.slice(1);
    }
    for (const r of rest) {
      this.line(ind + 1);
      this.put(r);
    }
    this.line(ind);
    this.put(close);
  }

  item(x, ind, tail = 0) {
    const f = this.flat(x);
    const fits = f !== null && this.col + f.length + tail <= WIDTH;
    if (fits && this.simple(x)) return this.put(f);
    switch (x.t) {
      case 'word':
      case 'doctype':
        return this.put(x.v);
      case 'expr':
      case 'partial':
        return this.mustache(x, ind);
      case 'note':
        return this.put(shift(x.v, ind, this.src, x.at));
      case 'raw': {
        this.tag(x, ind);
        if (/^(pre|textarea)$/.test(x.name) || !x.body.trim() || (!this.nice.has(x.body) && (!x.body.includes('\n') || /`/.test(x.body)))) return this.put(x.body + x.tail);
        const body = lines((this.nice.get(x.body) || x.body).replace(/^\s*\n/, '').replace(/\s+$/, ''));
        const base = Math.min(...body.filter(l => l.trim()).map(l => l.length - l.trimStart().length));
        for (const l of body) {
          const own = l.slice(base);
          const deep = own.length - own.trimStart().length;
          this.line(0);
          if (own.trim()) this.put('  '.repeat(ind + 1) + ' '.repeat(x.half ? Math.ceil(deep / 2) : deep) + own.trim());
        }
        this.line(ind);
        return this.put(x.tail);
      }
      case 'block': {
        x.arms.forEach(a => {
          this.mustache(a.tag, ind);
          this.seq(a.seq, ind);
        });
        return this.put(x.close.v);
      }
      case 'el': {
        const first = x.seq.gaps[0];
        const stuck = f !== null && !fits && !first.ws && !first.free;
        this.tag(x.open, ind, stuck);
        if (x.frozen) this.put(this.src.slice(x.open.end, x.close.at));
        else this.seq(x.seq, ind);
        return this.put(x.close.v);
      }
      default:
        return x.end_ ? this.put(x.v) : this.tag(x, ind);
    }
  }

  // The content of a tag or block that stands at `ind`; ends where its closing tag goes.
  seq(seq, ind, root) {
    const n = seq.items.length;
    const inner = root ? ind : ind + 1;
    if (!n) return this.put(seq.gaps[0].ws ? ' ' : '');
    for (let i = 0; i <= n; i++) {
      const g = seq.gaps[i];
      const a = seq.items[i - 1];
      const b = seq.items[i];
      const blank = g.nl > 1 && i > 0 && i < n;
      const to = i === n ? ind : inner;
      if (root && (i === 0 || i === n)) {
        // the ends of the file are settled by the caller
      } else if (g.hold) {
        if (g.nl) this.line(to, blank);
        else if (g.ws) this.put(' ');
      } else if (!g.ws && !g.free) {
        // these touch
      } else if (i === n && !g.nl && !g.ws && seq.gaps[0].free === false && !seq.gaps[0].ws && seq.items.every(quietItem)) {
        // it began on the tag's own line and ends there
      } else if (i === 0 || i === n) {
        this.line(to);
      } else if (g.free && !g.ws && b.t === 'tag' && b.name === 'br') {
        // a line break stays with the words before it
      } else if (g.free || g.nl || tall(this, a) || tall(this, b)) {
        this.line(to, blank || (g.free && section(a) && section(b)));
      } else {
        const w = this.reach(seq, i);
        if (this.col + 1 + w > WIDTH) this.line(to);
        else this.put(' ');
      }
      if (i < n) {
        const t = i + 1 < seq.gaps.length ? this.after(seq, i + 1) : 0;
        this.item(b, inner, t);
      }
    }
  }

  // How far the words from item i run until the line may break.
  reach(seq, i) {
    let w = 0;
    for (let k = i; k < seq.items.length; k++) {
      const f = this.flat(seq.items[k]);
      if (f === null) return w;
      w += f.length;
      const g = seq.gaps[k + 1];
      if (g.ws || g.free) return w;
    }
    return w;
  }

  // What is stuck to the end of item i - 1.
  after(seq, i) {
    const g = seq.gaps[i];
    if (g.ws || g.free || i >= seq.items.length) return 0;
    const b = seq.items[i];
    return /^(word|expr)$/.test(b.t) ? b.v.length + this.after(seq, i + 1) : 0;
  }
}

const quietItem = x => inline(x) || x.t === 'partial' || ((x.t === 'el' || x.t === 'tag') && !BLOCK.has(x.t === 'el' ? x.open.name : x.name)) || (x.t === 'block' && x.arms.every(a => a.seq.items.every(quietItem)));
const inline = x => /^(word|expr)$/.test(x.t);
const tall = (p, x) => {
  if (inline(x)) return false;
  if (x.t === 'note') return true;
  const f = p.flat(x);
  if (x.t === 'el') return BLOCK.has(x.open.name) || f === null;
  if (x.t === 'block') return f === null || f.length > 60 || !p.simple(x);
  return x.t === 'partial' ? false : f === null;
};
const section = x => x.t === 'el' && /^(section|article|header|footer|main|nav|aside)$/.test(x.open.name) && x.seq.items.length > 1;

// Elements and blocks in a sequence, however deep.
const weight = seq => {
  let n = 0;
  for (const x of seq.items) {
    if (x.t === 'el') n += 1 + weight(x.seq);
    else if (x.t === 'tag' || x.t === 'raw' || x.t === 'loose') n += 1;
    else if (x.t === 'partial') n += 0.5;
    else if (x.t === 'block') n += x.arms.reduce((s, a) => s + weight(a.seq), 0) + (x.arms.some(a => weight(a.seq)) ? 0.5 : 0);
  }
  return n;
};
// Blocks side by side, or a list inside something else.
const crowded = seq => {
  const kids = seq.items.filter(x => x.t === 'el' || x.t === 'block');
  const big = kids.filter(x => (x.t === 'el' ? BLOCK.has(x.open.name) : x.arms.some(a => weight(a.seq) >= 1)));
  return big.length > 1 || (big.length === 1 && big[0].t === 'el' && /^(ul|ol|dl|section|article|nav|form|table|figure)$/.test(big[0].open.name));
};

// The later lines of a long attribute value, set at one depth.
const settle = (v, ind) => {
  if (!/^(srcset|sizes|style|class|d|points|media|content)=/.test(v)) return v;
  const [head, ...rest] = lines(v);
  const base = Math.min(...rest.filter(l => l.trim()).map(l => l.length - l.trimStart().length));
  return [head.trimEnd(), ...rest.map(l => (/^\s*["']$/.test(l) ? '  '.repeat(ind - 1) + l.trim() : l.trim() ? '  '.repeat(ind) + ' '.repeat(l.length - l.trimStart().length - base) + l.trim() : ''))].join('\n');
};

// Moves the later lines of something written over many lines along with its first.
const shift = (s, ind, src, at) => {
  if (!s.includes('\n')) return s;
  const from = at - (src.lastIndexOf('\n', at - 1) + 1);
  const was = /^[ \t]*/.exec(src.slice(at - from, at))[0].length;
  const by = ind * 2 - was;
  if (!by) return s;
  return lines(s)
    .map((l, i) => {
      if (!i || !l.trim()) return i ? l.trimEnd() : l;
      const own = l.length - l.trimStart().length;
      return ' '.repeat(Math.max(0, own + by)) + l.trimStart();
    })
    .join('\n');
};

// ---------------------------------------------------------------- proving it

// Every piece of the file in order, with the space that is left before it once
// Handlebars has taken out the lines on which only a block tag stands.
const pieces = src => {
  const out = [];
  const toks = lex(src);
  let text = '';
  const raw = [];
  for (const t of toks) {
    if (t.t === 'text') {
      for (const b of t.v.split(/([ \t\r\n\f]+)/)) {
        if (!b) continue;
        if (WS.test(b[0])) text += b;
        else {
          raw.push({ s: text, v: b, alone: false });
          text = '';
        }
      }
    } else {
      const v = t.units ? sign(t) : t.t === 'note' ? t.v.replace(/\s+/g, ' ') : t.v || '';
      raw.push({ s: text, v, alone: /^(open|close|else|partial|note)$/.test(t.t) && t.v.startsWith('{{') });
      text = '';
    }
  }
  raw.push({ s: text, v: '', alone: false });
  raw.forEach((r, i) => (r.eff = r.s));
  for (let i = 0; i < raw.length - 1; i++) {
    if (!raw[i].alone) continue;
    const before = raw[i].s;
    const after = raw[i + 1].s;
    const head = i === 0 ? true : before.includes('\n');
    const tail = after.includes('\n') || i === raw.length - 2;
    if (!head || !tail) continue;
    raw[i].eff = raw[i].eff.replace(/[ \t]*$/, '');
    raw[i + 1].eff = raw[i + 1].eff.replace(/^[ \t\r]*\n/, '');
  }
  for (const r of raw) out.push({ v: r.v, ws: WSRUN.test(r.eff), nl: r.s.includes('\n'), had: WSRUN.test(r.s) });
  return out;
};
const squeeze = s => s.replace(/\s+/g, ' ');
const sign = t => squeeze('<' + t.raw + t.units.map(u => (u.glued ? '' : ' ') + u.v).join('') + (t.closed ? '/>' : '>')) + (t.t === 'raw' ? body(t) + t.tail : '');
const body = t => (/^(script|style)$/.test(t.name) ? '' : /^(pre|textarea)$/.test(t.name) ? t.body : lines(t.body).map(l => l.trim()).filter(Boolean).join('\n'));

// The gaps of a tree in the order of its pieces.
const gapsOf = (seq, out = []) => {
  const walk = s => {
    s.items.forEach((x, i) => {
      out.push(s.gaps[i]);
      if (x.t === 'el') {
        walk(x.seq);
        out.push(s_last(x.seq));
      } else if (x.t === 'block') {
        x.arms.forEach((a, k) => {
          walk(a.seq);
          out.push(s_last(a.seq));
        });
      }
    });
  };
  walk(seq);
  out.push(s_last(seq));
  return out;
};
const s_last = s => s.gaps[s.gaps.length - 1];

// For every gap: does a space stand somewhere on every way to it from the last
// thing drawn, or on every way from it to the next?
const ways = (seq, theme, eff) => {
  const L = new Map();
  const R = new Map();
  const go = (seq, state, dir, map) => {
    const n = seq.items.length;
    for (let k = 0; k <= n; k++) {
      const g = seq.gaps[dir > 0 ? k : n - k];
      map.set(g, state && (map.has(g) ? map.get(g) : true));
      state = state || eff(g);
      if (k === n) break;
      const x = seq.items[dir > 0 ? k : n - 1 - k];
      if (x.t === 'block') {
        const outs = x.arms.map(a => {
          const o = go(a.seq, state, dir, map);
          return x.loop && !o ? go(a.seq, false, dir, map) : o;
        });
        const all = outs.every(Boolean);
        const last = x.arms[x.arms.length - 1].tag;
        state = all && (state || /^\{\{~?\s*(else|\^)\s*~?\}\}$/.test(last.v));
      } else {
        if (x.t === 'el') go(x.seq, false, dir, map);
        const e = theme.edge(x, 1);
        if (!(e.size === 1 && e.has('E'))) state = false;
      }
    }
    return state;
  };
  go(seq, false, 1, L);
  go(seq, false, -1, R);
  return { L, R };
};

// The styles and scripts written into a template.
export const embedded = src => lex(src).filter(t => t.t === 'raw' && /^(script|style)$/.test(t.name) && t.body.trim());

export const format = (src, theme, file, nice = new Map()) => {
  if (/\{\{\{\{|\\\{\{/.test(src)) throw Error('raw blocks are not read');
  const seq = build(src);
  theme.mark(seq, null, theme.key(file));
  const ctx = theme.context(file);
  theme.weigh(seq, ctx);
  const gaps = gapsOf(seq);
  const old = pieces(src);
  const at = new Map(gaps.map((g, i) => [g, i]));
  const was = ways(seq, theme, g => old[at.get(g)].ws);
  if (gaps.length !== old.length) throw Error(`lost count: ${gaps.length} gaps, ${old.length} pieces`);
  let text;
  for (let round = 0; round < 8; round++) {
    const p = new Printer(src, nice);
    p.seq(seq, 0, true);
    const end = s_last(seq);
    text = p.out.replace(/[ \t]+$/gm, m => m && '').trimEnd() + (end.ws || end.free ? '\n' : '');
    const now = pieces(text);
    if (now.length !== old.length) throw Error(`pieces: ${old.length} before, ${now.length} after`);
    let wrong = 0;
    const is = ways(seq, theme, g => now[at.get(g)].ws);
    const fine = g => g.free || old[at.get(g)].ws === now[at.get(g)].ws || (was.L.get(g) && is.L.get(g)) || (was.R.get(g) && is.R.get(g));
    for (let i = 0; i < old.length; i++) {
      if (old[i].v !== now[i].v) throw Error(`changed: ${old[i].v.slice(0, 80)} -> ${now[i].v.slice(0, 80)}`);
      if (fine(gaps[i])) continue;
      wrong++;
      for (const k of [i - 1, i, i + 1]) if (gaps[k]) gaps[k].hold = true;
    }
    if (!wrong) return text;
    var last = old.map((x, i) => (!fine(gaps[i]) ? `${x.ws ? 'lost' : 'new'} space before ${x.v.slice(0, 50)} after ${(old[i - 1] || { v: '^' }).v.slice(0, 40)}` : '')).filter(Boolean);
  }
  throw Error('a space would show: ' + last.slice(0, 2).join(' && '));
};
