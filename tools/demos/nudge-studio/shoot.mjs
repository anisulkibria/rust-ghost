/* node shoot.mjs WORK OUT PLAYWRIGHT SAMPLES WIDTH name:view:WxH …
   WORK holds node_modules/three (0.188), studio.html and the two fonts. */
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { pathToFileURL } from 'node:url';
const [work, out, pw, samples, ...jobs] = process.argv.slice(2);
const { chromium } = await import(pathToFileURL(pw)).then(m => m.default ?? m);
const TYPE = { '.html': 'text/html', '.js': 'text/javascript', '.woff2': 'font/woff2' };
const server = http.createServer((q, s) => { const f = path.join(work, decodeURIComponent(q.url.split('?')[0])); fs.readFile(f, (e, d) => { s.writeHead(e ? 404 : 200, { 'content-type': TYPE[path.extname(f)] ?? 'application/octet-stream' }); s.end(d); }); }).listen(0);
await new Promise(r => server.on('listening', r));
const b = await chromium.launch({ channel: 'chrome', args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'] }), p = await b.newPage();
p.on('console', m => ['error', 'warning'].includes(m.type()) && console.log(m.text().slice(0, 300))); p.on('pageerror', e => console.log('ERR', e.message));
await p.goto(`http://localhost:${server.address().port}/studio.html`); await p.waitForFunction(() => window.ready && window.shoot); await p.evaluate(() => window.ready);
for (const j of jobs) { const [n, v, s] = j.split(':'), [w, h] = s.split('x').map(Number), t = Date.now(); const u = await p.evaluate(a => window.shoot(...a), [n, v, w, h, +samples]); fs.writeFileSync(path.join(out, `${n}-${v}.png`), Buffer.from(u.split(',')[1], 'base64')); console.log(n, v, Date.now() - t, 'ms'); }
await b.close(); server.close();
