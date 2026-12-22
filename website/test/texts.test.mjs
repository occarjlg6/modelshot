// Every language has every text, with the same places to fill in, links,
// commands and headings as the English one. Run: npm test
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';
import { languages } from '../site.config.mjs';

const root = new URL('../src/', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8').replaceAll('\r\n', '\n');
const flat = (value, at = '') =>
  typeof value === 'string' ? [[at, value]] : Object.entries(value).flatMap(([k, v]) => flat(v, at ? `${at}.${k}` : k));
const sorted = (text, pattern) => (text.match(pattern) ?? []).sort();
const holes = (text) => sorted(text, /\{\w+\}/g);

const blocks = (text) => (text.match(/^ *```[\s\S]*?^ *```$/gm) ?? []).map((b) => b.split('\n').filter((l) => !/^\s*#/.test(l)).join('\n'));
const outline = (text) => sorted(text.replace(/^ *```[\s\S]*?^ *```$/gm, ''), /^#{2,4} /gm).join('');
const links = (text) => sorted(text, /\]\([^)]+\)/g);
const shape = (text) => (text.replace(/^ *```[\s\S]*?^ *```$/gm, '').match(/^ *(?:[-*]|\d+\.|\|.*\||>)(?= |$)/gm) ?? []).length;

const english = Object.fromEntries(flat(JSON.parse(read('i18n/en.json'))));
for (const { code } of languages.filter((l) => l.code !== 'en')) {
  test(`${code}: texts of the pages`, () => {
    const own = Object.fromEntries(flat(JSON.parse(read(`i18n/${code}.json`))));
    assert.deepEqual(Object.keys(own), Object.keys(english), 'the same keys in the same order');
    for (const [key, text] of Object.entries(own)) {
      assert.ok(text.trim() === text && text.length > 0, `${key} is empty or has spaces around it`);
      assert.deepEqual(holes(text), holes(english[key]), `${key} has other places to fill in`);
      assert.ok(!/"|\.\.\./.test(text), `${key} has straight quotes or three points`);
    }
  });
  for (const folder of ['docs', 'legal']) {
    for (const file of readdirSync(new URL(`${folder}/en/`, root))) {
      test(`${code}: ${folder}/${file}`, () => {
        assert.ok(existsSync(new URL(`${folder}/${code}/${file}`, root)), 'the file is missing');
        const [from, to] = [read(`${folder}/en/${file}`), read(`${folder}/${code}/${file}`)];
        assert.equal(outline(to), outline(from), 'other headings');
        assert.deepEqual(blocks(to), blocks(from), 'other commands');
        assert.deepEqual(links(to), links(from), 'other links');
        assert.equal(shape(to), shape(from), 'another number of points, steps or rows');
        assert.deepEqual(holes(to), holes(from), 'other places to fill in');
        if (folder === 'legal') assert.equal(/^version: .+$/m.exec(to)?.[0], /^version: .+$/m.exec(from)[0], 'another version');
      });
    }
  }
}
