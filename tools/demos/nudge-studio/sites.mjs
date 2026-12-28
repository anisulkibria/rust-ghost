import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { pathToFileURL } from 'node:url';
const [work, pw, ...names] = process.argv.slice(2), { chromium } = await import(pathToFileURL(pw)).then(m => m.default ?? m);
const server = http.createServer((q, s) => fs.readFile(path.join(work, q.url), (e, d) => { s.writeHead(e ? 404 : 200, { 'content-type': q.url.endsWith('html') ? 'text/html' : 'application/octet-stream' }); s.end(d); })).listen(0); await new Promise(r => server.on('listening', r));
const b = await chromium.launch({ channel: 'chrome' });
await Promise.all(names.map(async n => { const p = await b.newPage({ viewport: { width: 1600, height: 1060 } }); await p.goto(`http://localhost:${server.address().port}/sites.html#${n}`, { waitUntil: 'networkidle' }); await p.evaluate(() => document.fonts.ready); await p.screenshot({ path: `${work}/out/${n}-site.png` }); }));
await b.close(); server.close();
