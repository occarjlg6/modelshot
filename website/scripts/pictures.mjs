// Draws the icons and the picture for shared links from the site itself:
//   npx astro dev --port 4331 &  node scripts/pictures.mjs http://127.0.0.1:4331
// It needs Playwright, which the site does not install.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const out = (name) => new URL(`../public/${name}`, import.meta.url).pathname;
const browser = await chromium.launch();

const icon = readFileSync(out('icon.svg'), 'utf8').replace(/width="\d+" height="\d+"/, 'width="100%" height="100%"');
const sizes = {};
for (const size of [16, 32, 180]) {
  const page = await browser.newPage({ viewport: { width: size, height: size } });
  await page.setContent(`<body style="margin:0;${size === 180 ? 'background:#e6f3ec;padding:14px;box-sizing:border-box;height:100vh' : ''}">${icon}`);
  sizes[size] = await page.screenshot({ omitBackground: size !== 180 });
}
writeFileSync(out('apple-touch-icon.png'), sizes[180]);
// An .ico file is a small list followed by the PNG files.
const list = [16, 32];
const head = Buffer.alloc(6 + 16 * list.length);
head.writeUInt16LE(1, 2);
head.writeUInt16LE(list.length, 4);
let at = head.length;
for (const [i, size] of list.entries()) {
  const entry = 6 + 16 * i;
  head.writeUInt8(size, entry);
  head.writeUInt8(size, entry + 1);
  head.writeUInt16LE(1, entry + 4);
  head.writeUInt16LE(32, entry + 6);
  head.writeUInt32LE(sizes[size].length, entry + 8);
  head.writeUInt32LE(at, entry + 12);
  at += sizes[size].length;
}
writeFileSync(out('favicon.ico'), Buffer.concat([head, ...list.map((s) => sizes[s])]));

const page = await browser.newPage({ bypassCSP: true, viewport: { width: 1200, height: 630 }, colorScheme: 'light', locale: 'en-US', reducedMotion: 'reduce' });
// The server can load the page again after a change, which would undo the styles.
await page.goto(process.argv[2], { waitUntil: 'networkidle' });
await page.addStyleTag({ content: `
  .window, .actions, .under { display: none !important; }
  /* Hidden and not removed, because the logo takes its colors from it. */
  header.top { position: absolute !important; opacity: 0; }
  .hero { height: 630px; padding: 0 !important; display: grid; align-items: center; }
  .hero .wrap { width: 1080px !important; grid-template-columns: 500px 1fr !important; }
  .hero h1 { font-size: 62px !important; }
  .hero .lead { font-size: 24px !important; }
  .axon { translate: 0 6px; }` });
await page.evaluate(() => {
  const brand = document.querySelector('.brand').cloneNode(true);
  brand.style.cssText = 'display:flex;align-items:center;gap:14px;margin-bottom:34px;font-size:30px;font-weight:660';
  brand.querySelector('svg').setAttribute('width', '44');
  brand.querySelector('svg').setAttribute('height', '44');
  document.querySelector('.hero .words').prepend(brand);
});
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: out('social.png') });
await browser.close();
