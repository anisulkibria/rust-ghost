// Take the pictures listed in JOBS.json with studio.html in Chrome.
//   node shoot.mjs WORK_DIR JOBS.json OUT_DIR PLAYWRIGHT_INDEX
// WORK_DIR holds node_modules/three and a copy of studio.html named
// glasses.html. A job is {name, o: the pair, v: the view}; writes name.png.
import http from 'http';
import fs from 'fs';
import path from 'path';

const [, , work, list, out, pw] = process.argv;
const { chromium } = await import(pw);
const srv = http.createServer((q, s) => {
    const f = path.join(work, decodeURIComponent(q.url.split('?')[0]));
    if (!f.startsWith(work) || !fs.existsSync(f)) { s.writeHead(404); return s.end(); }
    s.writeHead(200, { 'Content-Type': f.endsWith('.js') ? 'text/javascript' : 'text/html' });
    fs.createReadStream(f).pipe(s);
}).listen(1979);
const b = await chromium.launch({ executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'] });
const p = await b.newPage({ viewport: { width: 1200, height: 900 } });
p.on('pageerror', e => console.log('ERR', e.message));
await p.goto('http://localhost:1979/glasses.html');
await p.waitForFunction('window.ready', null, { timeout: 30000 });
const jobs = JSON.parse(fs.readFileSync(list, 'utf8'));
for (const j of jobs) {
    const u = await p.evaluate(([o, v]) => window.shoot(o, v), [j.o, j.v || {}]), f = path.join(out, j.name + '.png');
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, Buffer.from(u.split(',')[1], 'base64'));
}
console.log(jobs.length, 'pictures');
await b.close();
srv.close();
process.exit(0);
