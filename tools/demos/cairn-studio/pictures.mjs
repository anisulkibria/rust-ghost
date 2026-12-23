/* The pictures in Cairn's sample pages, drawn by the theme's own map.

     node tools/demos/cairn-studio/pictures.mjs THEME_DIR OUT_DIR PLAYWRIGHT_INDEX

   OUT_DIR gets PNG files; save them as WebP in the theme's assets/images. */
import fs from 'fs';
const [, , theme, out, playwright] = process.argv, { chromium } = await import(playwright);
const css = fs.readFileSync(theme + '/assets/css/screen.css', 'utf8'), js = fs.readFileSync(theme + '/assets/js/terrain.js', 'utf8');
const b = await chromium.launch({ executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', args: ['--use-angle=metal'] });
async function shot(name, w, h, html, run) { const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 2 }); await p.setContent(`<style>${css}body{margin:0}canvas,svg{position:absolute;inset:0;width:100%;height:100%}.p{position:relative;overflow:hidden}</style>${html}`); await p.addScriptTag({ content: js }); await p.evaluate(run); await p.waitForTimeout(300); await p.screenshot({ path: `${out}/${name}.png` }); await p.close(); }
const DRAW = `window.draw=(el,seed,peaks,o={})=>{const T=CairnTerrain,w=el.clientWidth,h=el.clientHeight,land=T.make({seed,sections:peaks.map(count=>({count})),aspect:w/h,area:o.area||[.2,.2,.8,.8],base:()=>o.base??.02});const c=document.createElement('canvas');el.append(c);T.painter(c,land,{gap:o.gap||.05,keep:1}).draw();if(o.route){const s=document.createElementNS('http://www.w3.org/2000/svg','svg');s.innerHTML=T.trail(land).map(l=>'<path d="'+T.curve(l,w,h)+'" fill="none" stroke="var(--halo)" stroke-width="8" stroke-linecap="round" opacity=".7"/><path d="'+T.curve(l,w,h)+'" fill="none" stroke="var(--trail)" stroke-width="4" stroke-linecap="round"/>').join('')+land.peaks.map(q=>'<circle cx="'+q.x*w+'" cy="'+q.y*h+'" r="8" fill="var(--paper)" stroke="var(--trail)" stroke-width="4"/>').join('');el.append(s)}}`;
const four = ['Alpine', 'Desert', 'Polar', 'Volcanic'];
await shot('styles', 1200, 420, `<div style="display:grid;grid-template-columns:repeat(4,1fr);height:420px;gap:6px;background:#fff">${four.map(n => `<div class="p" data-land="${n}"></div>`).join('')}</div>`, `${DRAW};document.querySelectorAll('.p').forEach(e=>draw(e,'glacier 7',[5,3],{base:-.04,gap:.045,area:[.25,.2,.75,.75]}))`);
for (const s of ['light', 'dark']) await shot('route-' + s, 1200, 520, `<div class="p" style="height:520px"></div>`, `document.documentElement.setAttribute('data-scheme','${s}');${DRAW};draw(document.querySelector('.p'),'gornergrat 4',[2,5,3],{route:1,gap:.04,area:[.12,.25,.88,.78]})`);
await b.close();
