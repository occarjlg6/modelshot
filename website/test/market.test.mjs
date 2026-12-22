// The list of shared benchmarks as the pages read it. Run: npm test
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { arrange, average, compare, market, search } from '../src/lib/market.ts';

const { entries } = JSON.parse(readFileSync(new URL('../../catalog/index.json', import.meta.url), 'utf8'));
const one = entries[0];

test('versions follow the order of the application', () => {
  // The same cases as in crates/modelshot-engine/src/catalog.rs, oldest first.
  const order = ['0.9', '1.0-beta.2', '1.0-beta.10', '1.0-rc1', '1.0', '1.0.1', '1.9', '1.10', '2.0'];
  for (let i = 1; i < order.length; i++) {
    assert.ok(compare(order[i - 1], order[i]) < 0, `${order[i - 1]} comes before ${order[i]}`);
    assert.ok(compare(order[i], order[i - 1]) > 0);
  }
  assert.equal(compare('v1.0', 'V1.0'), 0);
  assert.ok(compare('9'.repeat(60), `1${'0'.repeat(60)}`) < 0);
});
test('each benchmark is listed once, with its newest version', () => {
  const { listings, versions } = arrange([{ ...one, version: '1.9' }, { ...one, version: '1.10' }, { ...one, name: one.name.toUpperCase(), version: '1.2' }], true);
  assert.deepEqual(listings.map((l) => l.version), ['1.10']);
  assert.deepEqual(versions.get(one.name.toLowerCase()).map((v) => v.version), ['1.10', '1.9', '1.2']);
});
test('every listing of the repository can be shown', () => {
  const names = new Set(entries.map((e) => e.name.toLowerCase()));
  assert.equal(arrange(entries, false).listings.length, names.size);
});
test('a damaged entry is left out and the others stay', () => {
  const bad = [null, 7, {}, { ...one, name: '../etc' }, { ...one, title: 3 }, { ...one, levels: [1, 2] }, { ...one, tags: 'python' }];
  assert.equal(arrange([...bad, one], true).listings.length, 1);
});
test('the search ignores accents and capitals and needs every word', () => {
  const { listings } = arrange([{ ...one, title: 'Lógica básica', tags: ['lógica'], language: 'es' }], true);
  const ask = (more) => search(listings, { text: '', language: '', tag: '', sort: '', ...more }).length;
  assert.equal(ask({ text: 'LOGICA basica' }), 1);
  assert.equal(ask({ text: 'logica química' }), 0);
  assert.equal(ask({ language: 'es' }), 1);
  assert.equal(ask({ language: 'en' }), 0);
  assert.equal(ask({ tag: 'lógica' }), 1);
});
test('the average has one decimal and needs a rating', () => {
  assert.equal(average({ ...one, community: { publisher: 'a', downloads: 0, ratings: 3, stars: 13 } }), 4.3);
  assert.equal(average({ ...one, community: { publisher: 'a', downloads: 0, ratings: 0, stars: 0 } }), undefined);
  assert.equal(average(one), undefined);
});
test('the copy of the repository stands in while the server is away', async (t) => {
  t.mock.method(globalThis, 'fetch', async () => { throw new Error('away'); });
  const { live, listings } = await market();
  assert.equal(live, false);
  assert.ok(listings.length > 0);
});
test('an answer in another form counts as no answer', async (t) => {
  t.mock.method(globalThis, 'fetch', async () => Response.json({ schema: 2, entries: [] }));
  assert.equal((await market()).live, false);
});
