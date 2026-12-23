// The pictures of Bellhop's sample tutorials: screens of a made-up booking
// system, drawn as HTML and photographed.
//
//   node tools/demos/bellhop-pictures.mjs PLAYWRIGHT_DIR OUT_DIR
//
// PLAYWRIGHT_DIR is a node_modules folder with playwright. Needs Chrome and cwebp.
import { execFileSync } from 'child_process';
import { mkdtempSync, readFileSync } from 'fs';
import { tmpdir } from 'os';
import { join } from 'path';

const [, , mods, out] = process.argv;
const { chromium } = await import(join(mods, 'playwright/index.mjs'));
const font = readFileSync(join(out, '../fonts/onest.woff2')).toString('base64');
const C = { blue: '#1f4fd1', ink: '#171a21', soft: '#5b6373', line: '#e5e8ed' };

const css = `@font-face{font-family:O;font-weight:100 900;src:url(data:font/woff2;base64,${font})}
*{box-sizing:border-box;margin:0}body{width:1600px;height:900px;overflow:hidden;font:500 22px/1.35 O;color:${C.ink};position:relative}
.p{position:absolute;background:#fff;border-radius:26px;box-shadow:0 40px 90px -30px rgb(23 26 33/.35),0 2px 6px rgb(23 26 33/.08);overflow:hidden}
.h{display:flex;align-items:center;justify-content:space-between;padding:30px 38px;border-bottom:2px solid ${C.line};font-size:32px;font-weight:640;letter-spacing:-.02em}
.b{padding:12px 24px;border-radius:12px;background:${C.blue};color:#fff;font-size:22px;font-weight:600;letter-spacing:0}.g{color:${C.soft};font-weight:500}
.bar{position:absolute;height:56px;border-radius:13px;padding:0 20px;display:flex;align-items:center;font-size:21px;font-weight:600;white-space:nowrap}
.chip{padding:9px 20px;border-radius:11px;font-size:20px;font-weight:600}`;

const rooms = ['Garden 1', 'Garden 2', 'Sea view 3', 'Sea view 4', 'Family 5', 'Attic 6'];
const calendar = () => {
  const x0 = 210, w = 158, y0 = 92, h = 92, days = ['Thu 10', 'Fri 11', 'Sat 12', 'Sun 13', 'Mon 14', 'Tue 15', 'Wed 16', 'Thu 17'];
  const T = { b: ['#dfe7fb', '#1b44b4'], g: ['#dcf0e3', '#17663a'], o: ['#fbe9d3', '#8a5108'], f: [C.blue, '#fff'] };
  const s = [[0, 0, 3, 'Ana Ruiz', 'b'], [0, 4, 3, 'M. Okafor', 'g'], [1, 1, 2, 'Lind family', 'o'], [1, 4, 4, 'Jonas Beck', 'b'], [2, 0.5, 2.5, 'P. Moreau', 'g'], [2, 3.5, 4, 'Wedding, 3 rooms', 'f'], [3, 3.5, 4, 'Wedding, 3 rooms', 'f'], [4, 1, 2, 'Sato family', 'b'], [4, 3.5, 4, 'Wedding, 3 rooms', 'f'], [5, 0, 2, 'E. Novak', 'o'], [5, 3, 2.5, 'Ida Holm', 'g']];
  return `<div class="p" style="left:120px;top:90px;width:1520px;height:900px"><div class="h">September<span class="b">New booking</span></div><div style="position:relative;height:800px">
  ${days.map((d, i) => `<div style="position:absolute;left:${x0 + i * w}px;top:0;width:${w}px;height:800px;border-left:2px solid ${C.line};padding:28px 0 0 18px;font-size:21px;${i === 2 || i === 3 ? 'background:#f6f7f9;' : ''}" class="g">${d}</div>`).join('')}
  ${rooms.map((r, i) => `<div style="position:absolute;left:0;right:0;top:${y0 + i * h}px;height:${h}px;border-top:2px solid ${C.line};padding:30px 0 0 38px">${r}</div>`).join('')}
  ${s.map(([r, a, n, t, k]) => `<div class="bar" style="left:${x0 + a * w + 8}px;top:${y0 + r * h + 18}px;width:${n * w - 16}px;background:${T[k][0]};color:${T[k][1]}">${t}</div>`).join('')}</div></div>`;
};
const prices = () => {
  const cells = Array.from({ length: 35 }, (_, i) => { const d = i - 1, on = d >= 11 && d <= 24, we = i % 7 > 4; return `<div style="border-top:2px solid ${C.line};border-left:${i % 7 ? '2px' : 0} solid ${C.line};padding:16px 20px;height:118px;${on ? 'background:#e6ecfb;' : ''}">${d > 0 && d < 32 ? `<div class="g" style="font-size:20px">${d}</div><div style="margin-top:12px;font-size:27px;font-weight:640;${on ? `color:${C.blue}` : ''}">$${on ? (we ? 185 : 165) : we ? 148 : 132}</div>` : ''}</div>`; }).join('');
  return `<div class="p" style="left:130px;top:80px;width:1010px"><div class="h">July<span class="g" style="font-size:24px">Double room</span></div><div style="display:grid;grid-template-columns:repeat(7,1fr)">${cells}</div></div>
  <div class="p" style="left:1010px;top:250px;width:470px;padding:38px"><div style="font-size:30px;font-weight:640;letter-spacing:-.02em">Summer season</div>${[['Dates', '11 July to 24 July'], ['Change', '+25%'], ['Shortest stay', '3 nights']].map(([a, b]) => `<div style="margin-top:26px"><div class="g" style="font-size:20px">${a}</div><div style="margin-top:8px;padding:16px 20px;border:2px solid ${C.line};border-radius:13px">${b}</div></div>`).join('')}<div class="b" style="margin-top:32px;text-align:center;padding:18px">Save season</div></div>`;
};
const phone = () => `<div class="p" style="left:585px;top:70px;width:430px;height:900px;border:12px solid ${C.ink};border-radius:64px"><div style="padding:62px 34px"><div class="g" style="font-size:20px">Sea View House</div><div style="margin-top:8px;font-size:36px;font-weight:660;line-height:1.15;letter-spacing:-.025em">Check in before you arrive</div>
  <div style="display:flex;gap:8px;margin-top:28px">${[1, 1, 0].map(o => `<i style="flex:1;height:8px;border-radius:4px;background:${o ? C.blue : C.line}"></i>`).join('')}</div>
  ${[['Full name', 'Ana Ruiz'], ['Address', '14 Harbour Road'], ['Time of arrival', '4:30 p.m.']].map(([a, b]) => `<div style="margin-top:26px"><div class="g" style="font-size:19px">${a}</div><div style="margin-top:8px;padding:15px 18px;border:2px solid ${C.line};border-radius:13px">${b}</div></div>`).join('')}<div class="b" style="margin-top:32px;text-align:center;padding:18px">Continue</div></div></div>
  ${[[190, 270, 'Arriving on Friday', '6 guests'], [1090, 470, 'Details complete', '4 of 6']].map(([x, y, a, b]) => `<div class="p" style="left:${x}px;top:${y}px;width:320px;padding:30px 34px"><div class="g">${a}</div><div style="margin-top:6px;font-size:42px;font-weight:660;letter-spacing:-.025em">${b}</div></div>`).join('')}`;
const message = () => { const v = t => `<span style="padding:3px 11px;border-radius:8px;background:#e6ecfb;color:${C.blue};font-weight:600">${t}</span>`; return `<div class="p" style="left:120px;top:110px;width:400px;height:900px"><div class="h">Automatic</div>${[['Directions', '2 days before', 1], ['Welcome', 'On arrival', 0], ['Wi-Fi and breakfast', 'First evening', 0], ['Thank you', '1 day after', 0]].map(([a, b, o]) => `<div style="padding:27px 38px;border-bottom:2px solid ${C.line};${o ? 'background:#eef2fc;' : ''}"><div style="font-weight:620;font-size:24px">${a}</div><div class="g" style="margin-top:3px;font-size:20px">${b}</div></div>`).join('')}</div>
  <div class="p" style="left:560px;top:110px;width:920px;height:900px"><div class="h">Directions<span class="b">Save</span></div><div style="padding:40px 44px;font-size:28px;line-height:1.75"><div style="padding-bottom:24px;margin-bottom:30px;border-bottom:2px solid ${C.line};font-size:24px"><span class="g">Subject</span>&ensp; Your stay at ${v('house')}</div>Hello ${v('first_name')},<br>we look forward to seeing you on ${v('arrival')}.<br>You can check in from ${v('check_in_time')}. Parking is behind the house, and the code for the gate is ${v('gate_code')}.<br><br>See you soon,<br>${v('your_name')}</div></div>`; };
const report = () => { const v = [46, 52, 61, 70, 78, 88, 96, 93, 80, 66, 50, 58], m = 'JFMAMJJASOND'; return `<div class="p" style="left:120px;top:90px;width:1360px;height:900px"><div class="h">Occupancy by month<span class="g" style="font-size:24px">2026</span></div><div style="display:flex;gap:60px;padding:32px 38px 0">${[['Occupancy', '70%'], ['Average price', '$148'], ['Income per room', '$104']].map(([a, b]) => `<div><div class="g">${a}</div><div style="font-size:46px;font-weight:660;letter-spacing:-.03em">${b}</div></div>`).join('')}</div>
  <div style="position:relative;display:flex;align-items:flex-end;gap:30px;height:510px;margin:20px 38px 0;border-bottom:2px solid ${C.line}">${v.map((n, i) => `<div style="flex:1;height:${n * 4.6}px;border-radius:12px 12px 0 0;background:${i === 6 ? C.blue : '#c9d6f7'};text-align:center;padding-top:14px;font-size:20px;font-weight:620;color:${i === 6 ? '#fff' : '#1b44b4'}">${n}</div>`).join('')}</div><div style="display:flex;gap:30px;margin:12px 38px" class="g">${[...m].map(x => `<div style="flex:1;text-align:center">${x}</div>`).join('')}</div></div>`; };
const rooms2 = () => `<div class="p" style="left:230px;top:80px;width:1140px;height:900px"><div class="h">Rooms today<span class="g" style="font-size:24px">3 of 7 ready</span></div>${[['Sea view 3', 'Arrival at 2 p.m.', 'Clean first', '#fbe9d3', '#8a5108'], ['Family 5', 'Arrival at 4 p.m.', 'In progress', '#dfe7fb', '#1b44b4'], ['Garden 1', 'Departure, linen', 'Waiting', '#eceef2', '#4a5160'], ['Garden 2', 'Guest stays, towels', 'Ready', '#dcf0e3', '#17663a'], ['Sea view 4', 'Arrival at 6 p.m.', 'Ready', '#dcf0e3', '#17663a'], ['Attic 6', 'Free', 'Ready', '#dcf0e3', '#17663a'], ['Attic 7', 'Departure', 'Waiting', '#eceef2', '#4a5160']].map(([a, b, c, d, e]) => `<div style="display:flex;align-items:center;gap:30px;padding:25px 38px;border-bottom:2px solid ${C.line}"><b style="width:250px;font-weight:640;font-size:26px">${a}</b><span class="g" style="flex:1;font-size:24px">${b}</span><span class="chip" style="background:${d};color:${e}">${c}</span></div>`).join('')}</div>`;

const shots = { calendar: ['#e3eafa', calendar], prices: ['#e8eef0', prices], 'check-in': ['#dfe8e4', phone], messages: ['#e9e8f3', message], report: ['#e6ebf3', report], rooms: ['#f0e9df', rooms2] };
const dir = mkdtempSync(join(tmpdir(), 'bellhop-'));
const b = await chromium.launch({ executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' });
const p = await b.newPage({ viewport: { width: 1600, height: 900 } });
for (const [name, [bg, draw]] of Object.entries(shots)) {
  await p.setContent(`<style>${css}</style><body style="background:${bg}">${draw()}`);
  await p.evaluate(() => document.fonts.ready);
  const png = join(dir, name + '.png');
  await p.screenshot({ path: png });
  execFileSync('cwebp', ['-quiet', '-q', '86', png, '-o', join(out, `tutorial-${name}.webp`)]);
  console.log(name);
}
await Promise.race([b.close(), new Promise(r => setTimeout(r, 3000))]);
process.exit(0);
