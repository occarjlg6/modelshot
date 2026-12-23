// The list of shared benchmarks as the pages read it. Run: npm test
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { arrange, average, common, compare, dated, market, opinions, rated, recent, round, search, skillNames } from '../src/lib/market.ts';

const { entries } = JSON.parse(readFileSync(new URL('../../catalog/index.json', import.meta.url), 'utf8'));
const one = entries[0];
const counts = { publisher: 'a', downloads: 0, ratings: 0, stars: 0 };
/** What a page gets of an entry with these counts. */
const read = (community) => arrange([{ ...one, community }], true).listings[0].community;
const last = (days, until = '2027-03-22') => recent({ ...counts, days, until });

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
  const bad = [null, 7, {}, { ...one, name: '../etc' }, { ...one, title: 3 }, { ...one, levels: [1, 2] }, { ...one, tags: 'python' }, { ...one, added: '<b>x</b>' }, { ...one, added: '2026-02-30' }];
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
test('an average needs five ratings and has one decimal', () => {
  assert.equal(average({ ratings: 7, stars: 30 }), 4.3);
  assert.equal(average({ ratings: 5, stars: 25 }), 5);
  // 4.25 and 4.35 as an f32, which Rust rounds to 4.2 and 4.3.
  assert.equal(average({ ratings: 8, stars: 34 }), 4.2);
  assert.equal(average({ ratings: 20, stars: 87 }), 4.3);
  assert.equal(average({ ratings: 4, stars: 20 }), undefined);
  assert.equal(average({ ratings: 0, stars: 0 }), undefined);
  assert.equal(average(undefined), undefined);
});
test('the newest counts of the stars replace those of the list', () => {
  assert.deepEqual(rated(counts, [2, 3, 12, 44, 151]), { ratings: 212, stars: 975 });
  assert.equal(rated(counts, undefined), counts);
});
test('a damaged history is left out and the benchmark stays', () => {
  const good = { ...counts, since: '2027-03-20', until: '2027-03-22', days: [3, 0, 2] };
  assert.deepEqual(read(good), good);
  // One number for each day since the first version, or for the last 30 of them.
  for (const days of [[1, 3, 0, 2], [3, 0], [], [1.5], [-1], ['3'], [null], [2 ** 53], Array(401).fill(1), 'many', undefined]) {
    assert.deepEqual(read({ ...good, days }), { ...counts, since: good.since }, JSON.stringify(days)?.slice(0, 40));
  }
  for (const until of ['2027-02-30', '22 March 2027', '2027-3-22', 20270322, '2027-03-19', null, undefined]) {
    assert.deepEqual(read({ ...good, until }), { ...counts, since: good.since }, String(until));
  }
  for (const [length, kept] of [[29, false], [30, true], [31, true], [81, true], [82, false]]) {
    assert.equal(!!read({ ...good, since: '2027-01-01', days: Array(length).fill(1) }).days, kept, `${length} days`);
  }
  assert.deepEqual(read({ ...good, since: 'yesterday' }), { ...counts, until: good.until, days: good.days });
  assert.equal(read({ ...good, since: undefined, days: Array(400).fill(1) }).days.length, 400);
});
test('counts that cannot be right are left out and the benchmark stays', () => {
  for (const bad of [{ publisher: 'a/../b' }, { publisher: ['a'] }, { downloads: -1 }, { downloads: '5' }, { ratings: 2, stars: 11 }, { ratings: 2, stars: 1 }]) {
    assert.equal(read({ ...counts, ...bad }), undefined, JSON.stringify(bad));
  }
  for (const none of [undefined, null, 7, 'a']) assert.equal(read(none), undefined);
});
test('a chart has the last 30 days, and a younger benchmark has fewer', () => {
  const old = last(Array.from({ length: 40 }, (_, i) => i));
  assert.deepEqual([old.days.length, old.days[0], old.before, old.peak, old.sum], [30, 10, 0, 39, 735]);
  assert.deepEqual([dated(old, 0), dated(old, 29)], ['2027-02-21', '2027-03-22']);
  const young = last([5], '2026-12-22');
  assert.deepEqual([young.before, young.peak, dated(young, 29), dated(young, 0)], [29, 5, '2026-12-22', '2026-11-23']);
  for (const none of [undefined, counts, { ...counts, days: [1] }, { ...counts, until: '2027-03-22', days: [] }]) assert.equal(recent(none), undefined);
});
test('a scale ends at 20, 50, 100 and so on, and never below 20', () => {
  // The same as fn round in crates/modelshot-engine/src/catalog.rs.
  const ends = [[0, 20], [1, 20], [20, 20], [21, 50], [50, 50], [51, 100], [101, 200], [500, 500], [501, 1000], [1_234_567, 2_000_000]];
  for (const [value, end] of ends) assert.equal(round(value), end, `${value}`);
  assert.ok(round(Number.MAX_SAFE_INTEGER) >= Number.MAX_SAFE_INTEGER);
});
test('the common scale follows the usual day of the most downloaded ones', () => {
  const week = (n) => last(Array(7).fill(n));
  assert.equal(common([]), 20);
  // With none that is a week old, the highest day.
  assert.equal(common([last([1]), last([60, 3])]), 100);
  // One day far above the others does not count, and neither does a young one.
  assert.equal(common([last([500, 10, 10, 10, 10, 10, 10]), last([900])]), 20);
  // The higher of the two days in the middle, and half of it more: 14 and 7.
  assert.equal(common([last([1, 1, 1, 1, 14, 14, 14, 14])]), 50);
  // Of 11 the tenth, so that one far above the others does not flatten them.
  assert.equal(common([...Array(9).fill(week(4)), week(60), week(9000)]), 100);
  assert.equal(common([...Array(10).fill(week(10)), week(5000)]), 20);
  // In a shorter list the usual day of the highest one counts.
  assert.equal(common([week(45), week(9)]), 100);
  assert.equal(common([...Array(7).fill(week(9)), week(45)]), 100);
});
test('each order puts first what its name says', () => {
  const entry = (name, added, community) => ({ ...one, name, title: name, added, community: { ...counts, ...community } });
  const history = (n) => ({ until: '2027-03-22', days: Array(30).fill(n) });
  const { listings } = arrange([
    entry('one-of-five', '2027-03-04', { ratings: 1, stars: 5 }),
    entry('many-good', '2027-03-03', { ratings: 200, stars: 900, downloads: 900, ...history(2) }),
    entry('few-perfect', '2027-03-02', { ratings: 5, stars: 25, downloads: 5000, ...history(1) }),
    entry('bad', '2027-03-01', { ratings: 9, stars: 9, downloads: 80, ...history(0) }),
    entry('four', '2027-02-01', { ratings: 4, stars: 20 }),
    entry('nothing', '2027-02-02', {}),
  ], true);
  const order = (sort) => search(listings, { text: '', language: '', tag: '', sort }).map((l) => l.name);
  assert.deepEqual(order(''), ['one-of-five', 'many-good', 'few-perfect', 'bad', 'nothing', 'four']);
  assert.deepEqual(order('lately').slice(0, 2), ['many-good', 'few-perfect']);
  assert.deepEqual(order('downloads').slice(0, 3), ['few-perfect', 'many-good', 'bad']);
  // Few ratings weigh less, and those without an average come last.
  assert.deepEqual(order('rating'), ['many-good', 'few-perfect', 'bad', 'four', 'one-of-five', 'nothing']);
  assert.deepEqual(order('title').slice(0, 2), ['bad', 'few-perfect']);
});
test('the ratings of a benchmark can come without the counts', async (t) => {
  const answer = (body) => t.mock.method(globalThis, 'fetch', async () => Response.json(body));
  answer({ ratings: [{ stars: 4 }, { stars: 9 }, null], counts: [0, 0, 0, 1, 0] });
  assert.deepEqual(await opinions('a'), { ratings: [{ stars: 4 }], counts: [0, 0, 0, 1, 0] });
  for (const damaged of [undefined, [1, 2, 3], [0, 0, 0, 0, -1], 'five']) {
    answer({ ratings: [], counts: damaged });
    assert.deepEqual(await opinions('a'), { ratings: [], counts: undefined });
  }
});
test('skills leave out the word that all of them share', () => {
  assert.deepEqual(skillNames(['sql-join', 'sql-left_join']), ['Join', 'Left join']);
  assert.deepEqual(skillNames(['sql-join', 'json-keys']), ['SQL join', 'JSON keys']);
  assert.deepEqual(skillNames(['sql-join', 'sqlite']), ['SQL join', 'Sqlite']);
  assert.deepEqual(skillNames(['sql-join']), ['SQL join']);
  assert.deepEqual(skillNames([]), []);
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
