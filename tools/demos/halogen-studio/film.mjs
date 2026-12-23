// Record the demo's short product films: one slow turn on a colored backdrop.
//   node film.mjs WORK_DIR OUT_DIR PLAYWRIGHT_INDEX
// WORK_DIR holds node_modules/three and a copy of studio.html named
// glasses.html (render.py puts both there). Writes name.mp4 and name.webp.
import http from 'http';
import fs from 'fs';
import path from 'path';

const [, , work, out, pw] = process.argv;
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
const THIN = { rim: 1, top: 0, end: 0, depth: 2.2, thin: true, pads: true };
const films = [
    ['velo', { shape: 'shield', frame: 'white', lens: 'fire', rim: 2.4, wrap: 0.0036 }, ['#2f97a8', '#0c4754'], 700],
    ['transit', { ...THIN, shape: 'aviator', frame: 'gold', lens: 'green', double: true, dbl: 15, tip: 'tortoise' }, ['#4a4d52', '#121315'], 720],
    ['solstice', { shape: 'cat', frame: 'tortoise', lens: 'brown', rim: 3.4, bridge: 4, lift: 0.6, bh: 6 }, ['#d5e21f', '#8f9a00'], 700],
];
fs.mkdirSync(out, { recursive: true });
for (const [name, o, bg, dist] of films) {
    const r = await p.evaluate(async ({ o, bg, dist }) => {
        const N = 96, FPS = 24, W = 648, H = 1108, frames = [];
        for (let i = 0; i < N; i++) { window.shoot(o, { n: 20, el: 0.22, dist, az: -0.62 - i / N * Math.PI * 2 }); frames.push(await createImageBitmap(window.picture)); }
        const c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d');
        const draw = i => { const g = x.createRadialGradient(W / 2, H * 0.46, 40, W / 2, H * 0.5, H * 0.62); g.addColorStop(0, bg[0]); g.addColorStop(1, bg[1]); x.fillStyle = g; x.fillRect(0, 0, W, H); const w = 860; x.drawImage(frames[i % N], (W - w) / 2, H * 0.47 - w * 0.375, w, w * 0.75); };
        draw(0); const poster = c.toDataURL('image/webp', 0.85);
        const type = ['video/mp4;codecs=avc1', 'video/mp4', 'video/webm;codecs=vp9'].find(t => MediaRecorder.isTypeSupported(t));
        const rec = new MediaRecorder(c.captureStream(FPS), { mimeType: type, videoBitsPerSecond: 1500000 }), parts = [];
        rec.ondataavailable = e => parts.push(e.data);
        const done = new Promise(res => { rec.onstop = res; });
        rec.start(); const t0 = performance.now();
        await new Promise(res => { const step = () => { const i = Math.floor((performance.now() - t0) / 1000 * FPS); if (i >= N) return res(); draw(i); requestAnimationFrame(step); }; step(); });
        rec.stop(); await done;
        const blob = new Blob(parts, { type }), url = await new Promise(res => { const f = new FileReader(); f.onload = () => res(f.result); f.readAsDataURL(blob); });
        return { type, url, poster };
    }, { o, bg, dist });
    const ext = r.type.startsWith('video/mp4') ? 'mp4' : 'webm';
    const data = Buffer.from(r.url.split(',').pop(), 'base64');
    fs.writeFileSync(path.join(out, `${name}.${ext}`), data);
    fs.writeFileSync(path.join(out, `${name}.webp`), Buffer.from(r.poster.split(',')[1], 'base64'));
    console.log(name, r.type, Math.round(data.length / 1024), 'KB');
}
await b.close();
srv.close();
process.exit(0);
