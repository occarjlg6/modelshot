// Reads the built site as a visitor's browser would. Run it after a build:
// npm run build && npm run test:site
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { languages, site } from '../site.config.mjs';

const root = fileURLToPath(new URL('../dist/client/', import.meta.url));
const pages = new Map(
  readdirSync(root, { recursive: true, encoding: 'utf8' })
    .map((f) => f.replaceAll('\\', '/'))
    .filter((f) => f.endsWith('.html') && !f.startsWith('pagefind/'))
    .map((f) => [`/${f.replace(/index\.html$/, '')}`, readFileSync(root + f, 'utf8')]),
);
const all = (html, pattern) => [...html.matchAll(pattern)].map((m) => m[1].replaceAll('&amp;', '&').replaceAll('&#38;', '&'));
const ids = new Map([...pages].map(([at, html]) => [at, new Set(all(html, /\sid="([^"]+)"/g))]));
const prefixes = languages.map(({ code }) => (code === 'en' ? '' : `/${code}`));
// Made when someone asks for them, because the list of benchmarks changes.
const live = (path) => prefixes.some((p) => path === `${p}/marketplace/` || (path.startsWith(`${p}/marketplace/`) && /^[A-Za-z0-9._-]+\/$/.test(path.slice(p.length + 13))));

test('every language has the same pages', () => {
  const english = [...pages.keys()].filter((p) => !prefixes.some((x) => x && p.startsWith(`${x}/`)));
  assert.ok(english.length > 40, `only ${english.length} pages`);
  for (const prefix of prefixes) for (const page of english) assert.ok(pages.has(prefix + page), `${prefix + page} is missing`);
  assert.equal(pages.size, english.length * prefixes.length);
});
test('every link leads to a page or file of the site, and to a heading in it', () => {
  const broken = [];
  for (const [at, html] of pages) {
    for (const link of new Set(all(html, /\s(?:href|src|data-copy-from)="([^"]*)"/g))) {
      const to = new URL(link, site + at);
      if (to.origin !== site) continue;
      const path = decodeURIComponent(to.pathname);
      if (live(path) && !pages.has(path)) continue;
      const found = pages.has(path) || (existsSync(root + path) && statSync(root + path).isFile());
      if (!found || (to.hash && pages.has(path) && !ids.get(path).has(decodeURIComponent(to.hash.slice(1))))) broken.push(`${at} -> ${link}`);
    }
  }
  assert.deepEqual(broken, []);
});
// The frame of the page calls its own parts site-…, because a heading of the manual can have any other name.
test('every name in a page is there once', () => {
  const twice = [];
  for (const [at, html] of pages) {
    const names = all(html, /<[^>]*\sid="([^"]+)"/g);
    for (const name of new Set(names)) if (names.indexOf(name) !== names.lastIndexOf(name)) twice.push(`${at}#${name}`);
  }
  assert.deepEqual(twice, []);
});
test('links to other places use HTTPS or mail', () => {
  const other = [...pages.values()].flatMap((html) => all(html, /\shref="([a-z]+:[^"]*)"/g));
  assert.deepEqual([...new Set(other)].filter((l) => !/^(https|mailto):/.test(l)), []);
});
test('nothing in a page needs what the policy forbids', () => {
  for (const [at, html] of pages) {
    assert.match(html, /<meta http-equiv="content-security-policy"/i, `${at} has no policy`);
    assert.doesNotMatch(html, /<[^>]+\sstyle="/, `${at} has an inline style`);
    assert.doesNotMatch(html, /<[^>]+\son[a-z]+="/, `${at} has an inline handler`);
  }
  for (const f of readdirSync(`${root}_astro`)) if (f.endsWith('.css')) assert.ok(!/url\(["']?(data:font|https?:)/.test(readFileSync(`${root}_astro/${f}`, 'utf8')), `${f} has a font that the policy blocks`);
});
test('each page says its name, purpose, language and the same page in the others', () => {
  for (const [at, html] of pages) {
    const own = languages.find(({ code }) => at.startsWith(`/${code}/`)) ?? languages[0];
    assert.match(html, new RegExp(`<html[^>]+lang="${own.tag}"`), `${at} has another language`);
    assert.equal(all(html, /<h1[\s>]()/g).length, 1, `${at} needs one main heading`);
    assert.equal(all(html, /<main[\s>]()/g).length, 1, `${at} needs one main part`);
    const [name] = all(html, /<title>([^<]+)<\/title>/g);
    assert.ok(name?.length > 3 && name.length <= 100, `${at} has the title ${name}`);
    assert.ok(all(html, /<meta name="description" content="([^"]+)"/g)[0]?.length > 20, `${at} has no description`);
    assert.ok(!/undefined|\bNaN\b|\[object|\{[a-z]+\}/.test(html.replace(/<(script|style|pre|code)[\s\S]*?<\/\1>/g, '').replace(/<[^>]+>/g, ' ')), `${at} shows a place that was not filled in`);
    for (const other of all(html, /<link rel="alternate" hreflang="[^"]+" href="([^"]+)"/g)) assert.ok(pages.has(new URL(other).pathname) || live(new URL(other).pathname), `${at} names ${other}`);
  }
});
test('code, tables and lists are closed where they end', () => {
  for (const [at, html] of pages) {
    for (const tag of ['code', 'pre', 'table', 'td', 'ul', 'ol', 'a']) {
      assert.equal(all(html, new RegExp(`<${tag}[\\s>]()`, 'g')).length, all(html, new RegExp(`</${tag}>()`, 'g')).length, `${at} has a broken ${tag}`);
    }
  }
});
test('an option such as --out keeps its two hyphens', () => {
  const options = new Set([...pages.values()].flatMap((html) => all(html, /<span class="whole">--([a-z][\w-]*)<\/span>/g)));
  const wrong = new RegExp(`[–—](?:${[...options].join('|')})(?![\\w-])`);
  assert.ok(options.size > 5);
  for (const [at, html] of pages) assert.doesNotMatch(html.replace(/<[^>]+>/g, ''), wrong, `${at} turned hyphens into a dash`);
});
test('every command has its own address', () => {
  const file = new URL('../../docs/COMMANDS.md', import.meta.url);
  const commands = existsSync(file) ? [...readFileSync(file, 'utf8').matchAll(/^### (.+)$/gm)].map((m) => m[1].trim().replaceAll(' ', '-')) : [];
  for (const prefix of prefixes) for (const id of commands) assert.ok(ids.get(`${prefix}/docs/command-line/reference/`)?.has(id), `${prefix} has no #${id}`);
});
test('pictures have a text or are marked as decoration', () => {
  for (const [at, html] of pages) for (const img of html.match(/<img\b[^>]*>/g) ?? []) assert.match(img, /\salt(=|\s|>)/, `${at}: ${img}`);
});
test('the map names every page once', () => {
  const listed = all(readFileSync(`${root}sitemap.xml`, 'utf8'), /<loc>([^<]+)<\/loc>/g).map((l) => new URL(l).pathname);
  assert.equal(new Set(listed).size, listed.length);
  for (const path of listed) assert.ok(pages.has(path) || live(path), `${path} is not a page`);
});
test('before the first release every page with the install command says so', () => {
  if (JSON.parse(readFileSync(new URL('../src/data/release.json', import.meta.url), 'utf8'))) return;
  let seen = 0;
  for (const [path, html] of pages) {
    if (!/install\.(sh|ps1) \| /.test(html.replace(/<[^>]+>/g, ''))) continue;
    const { code } = languages.find((l) => path.startsWith(`/${l.code}/`)) ?? { code: 'en' };
    const { heading } = JSON.parse(readFileSync(new URL(`../src/i18n/${code}.json`, import.meta.url), 'utf8')).download.none;
    assert.ok(html.includes(heading), `${path} promises packages that do not exist yet`);
    seen += 1;
  }
  assert.ok(seen >= languages.length * 5, `only ${seen} pages have the command`);
});
test('the licenses of the code and typefaces that the site serves are with them', () => {
  const text = readFileSync(`${root}licenses.txt`, 'utf8');
  const { pagefind } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')).devDependencies;
  // A new version can bring other code: read its licenses before changing the number.
  assert.ok(text.includes(`Pagefind ${pagefind} `), `licenses.txt does not speak of Pagefind ${pagefind}`);
  assert.ok(text.includes(readFileSync(new URL('../../examples/BBEH-APACHE-2.0.txt', import.meta.url), 'utf8').trim()));
  for (const [path, html] of pages) assert.ok(html.includes('href="/licenses.txt"'), `${path} does not link the licenses`);
});
test('the installers point at this site', () => {
  for (const f of ['install.sh', 'install.ps1']) {
    const text = readFileSync(root + f, 'utf8');
    assert.ok(text.includes(`${site}/`));
    assert.doesNotMatch(text, /\{(site|repo|icon)\}/);
  }
});
