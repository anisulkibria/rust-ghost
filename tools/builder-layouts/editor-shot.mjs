// Open a layout in the page-builder editor on a scratch site, click the
// canvas element holding some text, and screenshot the editor with its
// sidebar. Shows what an editor sees when they pick that section.
//
//   node editor-shot.mjs PORT POST_ID OUT_PREFIX "text to click" ["more text" …]
//   (text "" = no click, just the canvas)
// Playwright: `npm install playwright` in this repo, or set PLAYWRIGHT to the
// path of an installed copy's index.mjs.
const { chromium } = await import(process.env.PLAYWRIGHT ?? 'playwright');

const [port, postId, out, ...targets] = process.argv.slice(2);
const base = `http://localhost:${port}`;
// Playwright's own browser (`npx playwright install chromium`), or the
// browser at CHROME_PATH.
const executablePath = process.env.CHROME_PATH || undefined;
const browser = await chromium.launch({ executablePath });
const ctx = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const page = await ctx.newPage();
const login = await page.request.post(`${base}/vuuut/api/admin/session/`, {
  headers: { Origin: base, 'Content-Type': 'application/json' },
  data: { email: 'owner@scratch.test', password: 'scratch-pass-2026!' },
});
if (!login.ok()) { console.error('login', login.status()); process.exit(1); }
page.on('pageerror', (e) => console.log('PAGE ERROR', e.message));
await page.goto(`${base}/vuuut/posts/${postId}/builder/`, { waitUntil: 'networkidle' });
await page.waitForTimeout(2500);
const frame = page.frames().find((f) => f !== page.mainFrame()) || page.mainFrame();
let i = 0;
for (const t of targets) {
  i++;
  if (t) {
    const loc = frame.getByText(t, { exact: false }).first();
    try {
      await loc.scrollIntoViewIfNeeded({ timeout: 4000 });
      await loc.click({ timeout: 4000 });
      await page.waitForTimeout(900);
    } catch (e) { console.log('could not click', t, e.message.split('\n')[0]); }
  }
  await page.screenshot({ path: `${out}-${i}.png` });
  const side = await page.evaluate(() => {
    const p = document.querySelector('.vbe-side, .vbe-panel, aside');
    return p ? p.innerText.slice(0, 600) : '';
  });
  console.log(`== ${t}\n${side.replace(/\n+/g, ' | ')}`);
}
await browser.close();
