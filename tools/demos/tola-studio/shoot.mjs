// Take the pictures of JOBS.json with studio.html in Chrome.
//   node shoot.mjs WORK_DIR JOBS.json OUT_DIR PLAYWRIGHT_INDEX OIDN [PORT]
// WORK_DIR holds node_modules with three 0.180, three-gpu-pathtracer 0.0.23
// and three-mesh-bvh 0.7.8, after patch.py. OIDN is the program oidnDenoise of
// Open Image Denoise 2.3; it takes the grain out. A finished picture is not taken again.
import http from 'http';
import fs from 'fs';
import os from 'os';
import path from 'path';
import { execFileSync } from 'child_process';
const [, , work, list, out, pw, oidn, port = '1979'] = process.argv;
const { chromium } = await import(pw);
const here = path.dirname(new URL(import.meta.url).pathname);
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'tola-'));
const srv = http.createServer((q, s) => {
    if (q.url.startsWith('/raw')) {
        const a = new URL(q.url, 'http://x').searchParams, parts = [];
        q.on('data', d => parts.push(d)).on('end', () => {
            fs.writeFileSync(path.join(tmp, 'a.pfm'), Buffer.concat([Buffer.from(`PF\n${a.get('w')} ${a.get('h')}\n-1.0\n`), ...parts]));
            execFileSync(oidn, ['--hdr', path.join(tmp, 'a.pfm'), '-o', path.join(tmp, 'b.pfm')], { stdio: 'ignore' });
            s.end('ok');
        });
        return;
    }
    if (q.url === '/clean') { const b = fs.readFileSync(path.join(tmp, 'b.pfm')); let at = 0; for (let n = 0; n < 3; at++) if (b[at] === 10) n++; return s.end(b.subarray(at)); }
    const u = decodeURIComponent(q.url.split('?')[0]), f = u === '/studio.html' ? path.join(here, 'studio.html') : path.join(work, u);
    if (!fs.existsSync(f)) { s.writeHead(404); return s.end(); }
    s.writeHead(200, { 'Content-Type': f.endsWith('.js') ? 'text/javascript' : 'text/html' });
    fs.createReadStream(f).pipe(s);
}).listen(+port);
const b = await chromium.launch({ channel: 'chrome', args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'] });
const p = await b.newPage({ viewport: { width: 800, height: 600 } });
p.on('pageerror', e => console.log('ERR', e.message));
p.on('console', m => m.type() === 'error' && console.log('LOG', m.text().slice(0, 600)));
await p.goto(`http://localhost:${port}/studio.html`);
await p.waitForFunction('window.ready', null, { timeout: 30000 });
for (const j of JSON.parse(fs.readFileSync(list, 'utf8'))) {
    const f = path.join(out, j.name + '.png');
    if (fs.existsSync(f)) continue;
    const u = await p.evaluate(o => window.shoot(o), j);
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, Buffer.from((await p.evaluate(o => window.grade(o), j)).split(',')[1], 'base64'));
    console.log(j.name, u.spp, 'samples', u.ms, 'ms');
}
await b.close(); srv.close(); fs.rmSync(tmp, { recursive: true }); process.exit(0);
