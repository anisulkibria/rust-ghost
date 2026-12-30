// format.mjs [--check] THEME_FOLDER...
//
// Lays out a theme's code: two spaces, 120 columns (see the repository's
// .editorconfig). CSS, JS and JSON go through Prettier. Templates go through
// hbs.mjs, which keeps every space that can be seen. Nothing is written when
// the result is not the same code. With --check it only names the files.
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import * as esbuild from 'esbuild';
import * as prettier from 'prettier';
import { Facts } from './facts.mjs';
import { Theme, embedded, format } from './hbs.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const CRATES = path.join(HERE, '..', '..', 'crates');
const STYLE = { printWidth: 120, tabWidth: 2, singleQuote: true, trailingComma: 'none', arrowParens: 'avoid' };

const walk = dir =>
  fs.readdirSync(dir, { withFileTypes: true }).flatMap(e => {
    const p = path.join(dir, e.name);
    return e.isDirectory() ? walk(p) : [p];
  });

// ---- the same code?

const mini = async (code, loader) =>
  (await esbuild.transform(code, { loader, minifySyntax: true, minifyWhitespace: true, legalComments: 'none' })).code;
const plain = s =>
  s
    .replace(/\s+/g, '')
    .replace(/'/g, '"')
    .replace(/(^|[^\d.])0+\./g, '$1.')
    .replace(/(\.\d*?)0+(?=\D|$)/g, '$1')
    .replace(/\.(?=\D|$)/g, '')
    .toLowerCase();
const same = async (a, b, loader) => {
  if (loader === 'json') {
    const flat = s => JSON.stringify(JSON.parse(s));
    return flat(a) === flat(b);
  }
  const [x, y] = [await mini(a, loader), await mini(b, loader)];
  return x === y || (loader === 'css' && plain(x) === plain(y));
};

// ---- blank lines Prettier leaves out

const indent = l => l.length - l.trimStart().length;

const airCss = css => {
  const out = [];
  let comment = false;
  css.split('\n').forEach((l, i) => {
    const prev = out[out.length - 1] || '';
    const starts = !comment && l.trim() && !l.trimStart().startsWith('}');
    const closed = /^\s*\}$/.test(prev) && indent(prev) === indent(l);
    const note = i && l.trimStart().startsWith('/*') && prev.trim() && !/[{;]$/.test(prev.trimEnd());
    if (starts && (closed || note)) out.push('');
    out.push(l);
    const rest = l.replace(/\/\*.*?\*\//g, '');
    if (rest.includes('/*')) comment = true;
    else if (rest.includes('*/')) comment = false;
  });
  return out.join('\n');
};

const airJs = js => {
  const out = [];
  const fn = /^\s*(async )?function \w/;
  for (const l of js.split('\n')) {
    const prev = out[out.length - 1] || '';
    if (/^\s*\}[;,)]*$/.test(prev) && indent(prev) === indent(l) && l.trim()) {
      if (fn.test(l)) out.push('');
      else if (/^\s*\}$/.test(prev) && !/^\s*(\}|else|catch|finally)/.test(l)) {
        const opened = out.slice(0, -1).reverse().find(x => x.trim() && indent(x) === indent(l));
        if (opened && fn.test(opened)) out.push('');
      }
    }
    out.push(l);
  }
  return out.join('\n');
};

// ---- files

const code = async (src, ext, name) => {
  // package.json as npm writes it, with every list open
  const parser = name === 'package.json' ? 'json-stringify' : { css: 'css', js: 'babel', json: 'json' }[ext];
  const base = await prettier.format(src, { ...STYLE, parser, singleQuote: ext === 'js' });
  if (!(await same(src, base, ext))) throw Error('Prettier changed the code');
  if (ext === 'json') return base;
  const airy = (ext === 'css' ? airCss : airJs)(base);
  const done = await prettier.format(airy, { ...STYLE, parser, singleQuote: ext === 'js' });
  return (await same(src, done, ext)) ? done : base;
};

// The <style> and <script> written into a template, laid out one by one.
const inside = async src => {
  const out = new Map();
  for (const t of embedded(src)) {
    if (out.has(t.body)) continue;
    const type = (t.units.find(u => /^type=/.test(u.v)) || { v: '' }).v;
    const ext = t.name === 'style' ? 'css' : /json/.test(type) ? 'json' : !type || /module|text\/javascript/.test(type) ? 'js' : null;
    if (!ext) continue;
    const held = [];
    const hidden = t.body.replace(/\{\{\{?[\s\S]*?\}\}\}?/g, v => `HOLD${held.push(v) - 1}X`);
    try {
      const parser = { css: 'css', js: 'babel', json: 'json' }[ext];
      const o = await prettier.format(hidden, { ...STYLE, parser, singleQuote: ext === 'js', printWidth: 110 });
      if (!(await same(hidden, o, ext))) continue;
      if (o.split('`').some((x, i) => i % 2 && x.includes('\n'))) continue;
      const back = o.trimEnd().replace(/HOLD(\d+)X/g, (_, i) => held[i]);
      if (back.split('{{').length === t.body.split('{{').length) out.set(t.body, back);
    } catch {
      // Handlebars blocks inside it: it stays as it was written.
    }
  }
  return out;
};

const args = process.argv.slice(2);
const check = args.includes('--check');
const dirs = args.filter(a => a !== '--check').map(a => a.replace(/[\\/]+$/, ''));
if (!dirs.length) {
  console.error('usage: node format.mjs [--check] THEME_FOLDER...');
  process.exit(2);
}
const apps = ['vuuut-front', 'vuuut-api'].flatMap(c => {
  const d = path.join(CRATES, c, 'assets');
  return fs.readdirSync(d).filter(f => f.endsWith('.css')).map(f => path.join(d, f));
});
const shared = new Facts(apps);
let changed = 0;
let refused = 0;

for (const dir of dirs) {
  const files = walk(dir).filter(f => !/[\\/]node_modules[\\/]|\.min\./.test(f));
  const settle = (f, was, now) => {
    if (was === now) return;
    changed++;
    if (check) console.log(f);
    else fs.writeFileSync(f, now);
  };
  const attempt = async (f, make) => {
    const src = fs.readFileSync(f, 'utf8');
    try {
      settle(f, src, await make(src));
    } catch (e) {
      refused++;
      console.log(`left as it is: ${f}: ${e.message.split('\n')[0]}`);
    }
  };
  for (const f of files) {
    const ext = path.extname(f).slice(1);
    if (/^(css|js|json)$/.test(ext)) await attempt(f, s => code(s, ext, path.basename(f)));
  }
  const templates = files.filter(f => f.endsWith('.hbs'));
  const theme = new Theme(dir, new Facts(files.filter(f => f.endsWith('.css')), shared));
  theme.learn(templates);
  for (const f of templates)
    await attempt(f, async src => {
      let now = src;
      for (let i = 0; i < 4; i++) {
        const next = format(now, theme, f, await inside(now));
        if (next === now) break;
        now = next;
      }
      return now;
    });
}
console.log(`${changed} file(s) ${check ? 'to format' : 'formatted'}, ${refused} left as they are`);
if (check && changed) process.exit(1);
