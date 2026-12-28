/* node shoot.mjs FONT_ROOT OUT PLAYWRIGHT [project:view …]
   Draws the pictures of the Pegboard demo, several at a time. FONT_ROOT is the
   vuuut-themes folder, whose fonts the made-up brands borrow. */
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath, pathToFileURL } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), [themes, out, pw, ...only] = process.argv.slice(2);
const { chromium } = await import(pathToFileURL(pw)).then(m => m.default ?? m);
const NAMES = ['ovalen', 'relaystack', 'keyhouse', 'switchback', 'latchkey', 'tallybook', 'halden', 'nightshift', 'morrow'], VIEWS = ['cover', '1', '2', '3', '4', '5', 'board'];
const jobs = only.length ? only : NAMES.flatMap(n => VIEWS.map(v => `${n}:${v}`));
const font = (t, f) => { const own = path.join(themes, t, 'assets/fonts', f); if (t !== '_') return own; for (const d of fs.readdirSync(themes)) { const p = path.join(themes, d, 'assets/fonts', f); if (fs.existsSync(p)) return p; } return own; };
const server = http.createServer((q, s) => { const u = q.url.split('?')[0], f = u.startsWith('/fonts/') ? font(...u.slice(7).split('/').map(x => path.basename(x))) : path.join(here, 'studio.html'); fs.readFile(f, (e, d) => { s.writeHead(e ? 404 : 200, { 'content-type': f.endsWith('html') ? 'text/html' : 'font/woff2' }); s.end(d); }); }).listen(0);
await new Promise(r => server.on('listening', r));
const b = await chromium.launch({ channel: 'chrome' }), c = await b.newContext({ viewport: { width: 1660, height: 1240 } }); fs.mkdirSync(out, { recursive: true });
await Promise.all(Array.from({ length: 4 }, async () => {
  const p = await c.newPage(); p.on('pageerror', e => console.log('ERR', e.message)); await p.goto(`http://localhost:${server.address().port}/`);
  for (let j; (j = jobs.shift());) {
    const [n, v] = j.split(':'), [width, height] = await p.evaluate(a => window.draw(...a), [n, v]);
    const lost = await p.evaluate(async () => { await document.fonts.ready; const u = [...new Set([...document.querySelectorAll('.ph')].map(e => (e.style.backgroundImage.match(/url\("?(.*?)"?\)/) || [])[1]).filter(Boolean))]; const r = await Promise.all(u.map(s => new Promise(d => { const i = new Image(); i.onload = () => d(0); i.onerror = () => d(s); i.src = s; setTimeout(() => d('slow ' + s), 12000); }))); return r.filter(Boolean); });
    if (lost.length) console.log(j, lost.join(' '));
    await p.screenshot({ path: path.join(out, `${n}-${v}.png`), clip: { x: 0, y: 0, width, height } });
  }
}));
await b.close(); server.close();
