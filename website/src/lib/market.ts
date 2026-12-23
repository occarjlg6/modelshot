// The list of shared benchmarks. The marketplace server has the current one.
// The copy in the repository stands in when the server does not answer.
import { api } from '../../site.config.mjs';
import bundled from '../../../catalog/index.json' with { type: 'json' };

export interface Listing {
  name: string;
  version: string;
  title: string;
  summary: string;
  author: string;
  language: string;
  tags: string[];
  license: string;
  questions: number;
  /** Easy, medium and hard questions. */
  levels: [number, number, number];
  grading: string[];
  fixed: boolean;
  skills: string[];
  sample: string;
  added: string;
  bytes: number;
  community?: Community;
}
/** What the server counts. The copy in the repository has none of it. */
export interface Community {
  /** The GitHub account, which the server has verified. The author is any text. */
  publisher: string;
  /** Of all time and all versions. */
  downloads: number;
  ratings: number;
  /** The sum of all ratings, of 1 to 5 stars each. */
  stars: number;
  /** The day of the first version. */
  since?: string;
  /** The downloads of each day until `until`, the oldest first, and none from before `since`. */
  days?: number[];
  until?: string;
}
export interface Rating {
  /** Missing when the account no longer exists. */
  login?: string | null;
  stars: number;
  text?: string | null;
  written_ms?: number;
}
export interface Opinions {
  ratings: Rating[];
  /** How many gave 1, 2, 3, 4 and 5 stars. */
  counts?: number[];
}
export interface Market {
  listings: Listing[];
  /** All versions, for the page of one benchmark. */
  versions: Map<string, { version: string; added: string }[]>;
  /** Whether the server answered. Otherwise this is the copy in the repository. */
  live: boolean;
}

/** The shared benchmarks of the repository. The one that the application contains is not on the server. */
export const copy = bundled.entries.filter((entry) => entry.name !== 'BBEH-Modelshot-30');

const text = (value: unknown, limit: number): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= limit;
const count = (value: unknown): value is number => Number.isSafeInteger(value) && (value as number) >= 0;
const DAY = 86_400_000;
const date = (value: unknown): value is string =>
  typeof value === 'string' && /^\d{4}-\d\d-\d\d$/.test(value) &&
  // The 30th of February would become a day in March.
  !Number.isNaN(Date.parse(value)) && new Date(value).toISOString().startsWith(value);

/** A damaged or newer entry is left out instead of breaking the page. */
function usable(entry: unknown): entry is Listing {
  const e = entry as Listing;
  return (
    !!e && typeof e === 'object' &&
    text(e.name, 64) && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(e.name) &&
    text(e.version, 64) && text(e.title, 200) && text(e.summary, 1000) && text(e.author, 2000) &&
    text(e.language, 3) && text(e.license, 40) && text(e.sample, 8000) && date(e.added) &&
    Array.isArray(e.tags) && e.tags.every((t) => text(t, 24)) &&
    Array.isArray(e.grading) && e.grading.every((t) => text(t, 40)) &&
    Array.isArray(e.levels) && e.levels.length === 3 && e.levels.every(count) &&
    (e.skills === undefined || (Array.isArray(e.skills) && e.skills.every((s) => text(s, 100)))) &&
    count(e.questions) && count(e.bytes) &&
    // These two addresses are pages of the site.
    !/^(terms|privacy)$/i.test(e.name)
  );
}

/** How many days of downloads a reader sees. */
export const RECENT = 30;
/** Fewer ratings than these have no average. See crates/modelshot-core/src/listing.rs. */
export const ENOUGH = 5;

/** What the server counted, without the parts that are damaged. */
function counted(value: unknown): Community | undefined {
  const c = value as Community;
  if (
    !c || typeof c !== 'object' ||
    typeof c.publisher !== 'string' || !/^[A-Za-z0-9_-]{1,39}$/.test(c.publisher) ||
    !count(c.downloads) || !count(c.ratings) || !count(c.stars) || c.stars < c.ratings || c.stars > 5 * c.ratings
  ) return undefined;
  const { publisher, downloads, ratings, stars, until, days } = c;
  const since = date(c.since) ? c.since : undefined;
  // The days since the first version, both ends included. A shorter history would move the day of publication.
  const passed = since && date(until) ? (Date.parse(until) - Date.parse(since)) / DAY + 1 : undefined;
  const history =
    date(until) && Array.isArray(days) && days.length > 0 && days.length <= 400 && days.every(count) &&
    (passed === undefined || (days.length <= passed && days.length >= Math.min(RECENT, passed)));
  return { publisher, downloads, ratings, stars, ...(since && { since }), ...(history && { until, days }) };
}

/** The downloads of the last 30 days. The app draws the same, see struct Recent in crates/modelshot-engine/src/catalog.rs. */
export interface Recent {
  /** The oldest first. A younger benchmark has fewer than 30. */
  days: number[];
  /** How many of the 30 days passed before the benchmark was public. */
  before: number;
  until: string;
  sum: number;
  peak: number;
}

/** Nothing where only the total is known. */
export function recent(community: Community | undefined): Recent | undefined {
  if (!community?.until || !community.days?.length) return undefined;
  const days = community.days.slice(-RECENT);
  return {
    days,
    before: RECENT - days.length,
    until: community.until,
    sum: Math.min(days.reduce((sum, n) => sum + n, 0), Number.MAX_SAFE_INTEGER),
    peak: Math.max(...days),
  };
}

/** The date of one of the 30 days, also of one before the benchmark was public. */
export function dated(recent: Recent, place: number): string {
  return new Date(Date.parse(recent.until) - (RECENT - 1 - place) * DAY).toISOString().slice(0, 10);
}

/** The end of a scale: 20, 50, 100, 200 and so on. Below 20, the first download would be a bar of full height. */
export function round(value: number): number {
  for (let unit = 10; ; unit *= 10) {
    for (const step of [2, 5, 10]) if (unit * step >= value) return unit * step;
  }
}

/**
 * One scale for the charts of a whole list, so that they can be compared. The
 * usual day of the most downloaded ones sets it: neither a first day far above
 * it nor one benchmark far above ten others may flatten the rest.
 */
export function common(all: Recent[]): number {
  const ascending = (a: number, b: number) => a - b;
  const usual = all
    .filter((r) => r.days.length >= 7)
    .map((r) => r.days.toSorted(ascending)[Math.floor(r.days.length / 2)]!)
    .sort(ascending);
  if (!usual.length) return round(Math.max(0, ...all.map((r) => r.peak)));
  const middle = usual[Math.ceil(((usual.length - 1) * 9) / 10)]!;
  return round(middle + Math.floor(middle / 2));
}

/** The pieces of a version, in the order of `numbered` in crates/modelshot-engine/src/catalog.rs. */
function pieces(version: string): [number, bigint | string][] {
  const parts = version.toLowerCase().match(/[0-9]+|[a-z]+/g) ?? [];
  // A word comes before the end and the end before a number: 2.0-beta, 2.0, 2.0.1.
  return [...parts.map((p): [number, bigint | string] => (/^\d/.test(p) ? [2, BigInt(p)] : [0, p])), [1, '']];
}

/** Versions in the order of their numbers, `1.10` after `1.9`. */
export function compare(a: string, b: string): number {
  const [x, y] = [pieces(a), pieces(b)];
  for (let i = 0; i < Math.min(x.length, y.length); i++) {
    const [p, q] = [x[i]!, y[i]!];
    if (p[0] !== q[0]) return p[0] - q[0];
    if (p[1] !== q[1]) return p[1] < q[1] ? -1 : 1;
  }
  return 0;
}

/** Whether the author and the account have the same name. The author can be any text, and the account is verified. */
export function sameName(item: Listing): boolean {
  return item.author.toLowerCase() === item.community?.publisher.toLowerCase();
}

export function arrange(entries: unknown[], live: boolean): Market {
  const byName = new Map<string, Listing[]>();
  for (const entry of entries.filter(usable)) {
    const key = entry.name.toLowerCase();
    byName.set(key, [...(byName.get(key) ?? []), { ...entry, community: counted(entry.community) }]);
  }
  const versions = new Map<string, { version: string; added: string }[]>();
  const listings: Listing[] = [];
  for (const [key, all] of byName) {
    all.sort((a, b) => compare(b.version, a.version) || b.added.localeCompare(a.added));
    listings.push(all[0]!);
    versions.set(key, all.map(({ version, added }) => ({ version, added })));
  }
  listings.sort((a, b) => b.added.localeCompare(a.added) || a.title.localeCompare(b.title));
  return { listings, versions, live };
}

async function ask(path: string): Promise<unknown> {
  const response = await fetch(`${api}${path}`, {
    headers: { accept: 'application/json' },
    signal: AbortSignal.timeout(2500),
    // Cloudflare keeps the answer for a few minutes. Other runtimes ignore it.
    cf: { cacheTtl: 300, cacheEverything: true },
  } as RequestInit);
  if (!response.ok) throw new Error(`The marketplace answered ${response.status}`);
  return response.json();
}

export async function market(): Promise<Market> {
  try {
    const list = (await ask('/v1/index.json')) as { schema?: number; entries?: unknown[] };
    if (list?.schema !== 1 || !Array.isArray(list.entries)) throw new Error('Unknown list');
    return arrange(list.entries, true);
  } catch {
    return arrange(copy, false);
  }
}

/** The opinions about a benchmark, or nothing while the server is away. */
export async function opinions(name: string): Promise<Opinions> {
  try {
    const { ratings, counts } = (await ask(`/v1/ratings/${encodeURIComponent(name)}`)) as Opinions;
    return {
      ratings: ratings.filter((r) => Number.isInteger(r?.stars) && r.stars >= 1 && r.stars <= 5).slice(0, 50)
        .map((r) => (Number.isNaN(new Date(r.written_ms ?? 0).getTime()) ? { ...r, written_ms: undefined } : r)),
      counts: Array.isArray(counts) && counts.length === 5 && counts.every(count) ? counts : undefined,
    };
  } catch {
    return { ratings: [] };
  }
}

/** The number and the sum of the ratings. The list learns of new ones some minutes later than their counts. */
export function rated(community: Community, counts?: number[]): Pick<Community, 'ratings' | 'stars'> {
  if (!counts) return community;
  return { ratings: counts.reduce((sum, n) => sum + n, 0), stars: counts.reduce((sum, n, i) => sum + n * (i + 1), 0) };
}

const LETTERS = ['api', 'css', 'csv', 'html', 'json', 'sql', 'xml'];

/**
 * Skill keys as words, without the first word that all of them share: a
 * benchmark about SQL need not say so each time. As apart() and readable() in
 * crates/modelshot-engine/src/names.rs.
 */
export function skillNames(keys: string[]): string[] {
  const start = `${keys[0]?.split('-')[0]}-`;
  const shared = keys.length > 1 && keys.every((key) => key.startsWith(start));
  return keys.map((key) => {
    const words = (shared ? key.slice(start.length) : key).split(/[-_ ]/);
    const named = words.map((word) => (LETTERS.includes(word) ? word.toUpperCase() : word)).join(' ');
    return named.charAt(0).toUpperCase() + named.slice(1);
  });
}

/** Rounds as Rust does with an f32, so that the app and the command line show the same average. */
const tenths = new Intl.NumberFormat('en', { maximumFractionDigits: 1, roundingMode: 'halfEven' });

/** The average with one decimal, or nothing while it would say little. */
export function average(c: Pick<Community, 'ratings' | 'stars'> | undefined): number | undefined {
  return c && c.ratings >= ENOUGH ? Number(tenths.format(Math.fround(c.stars / c.ratings))) : undefined;
}

/**
 * The place in the order by rating, as Order::Rating in
 * crates/modelshot-core/src/listing.rs. Those without an average come last,
 * and few ratings move a benchmark less than many.
 */
function standing(c: Community | undefined): number {
  if (!c) return 0;
  return c.ratings < ENOUGH ? c.ratings : Math.floor((1000 * (c.stars + 15)) / (c.ratings + 5));
}

export interface Query {
  text: string;
  language: string;
  tag: string;
  sort: string;
}

const plain = (value: string) => value.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

export function search(listings: Listing[], query: Query): Listing[] {
  const words = plain(query.text).split(/\s+/).filter(Boolean);
  const found = listings.filter((l) => {
    if (query.language && l.language !== query.language) return false;
    if (query.tag && !l.tags.includes(query.tag)) return false;
    const all = plain([l.name, l.title, l.summary, l.author, l.community?.publisher ?? '', ...l.tags].join(' '));
    return words.every((w) => all.includes(w));
  });
  // Equal ones stay in the order of the list, the newest first.
  const by = (value: (c: Community | undefined) => number) => found.sort((a, b) => value(b.community) - value(a.community));
  if (query.sort === 'lately') {
    by((c) => recent(c)?.sum ?? 0);
  } else if (query.sort === 'downloads') {
    by((c) => c?.downloads ?? 0);
  } else if (query.sort === 'rating') {
    by(standing);
  } else if (query.sort === 'title') {
    found.sort((a, b) => a.title.localeCompare(b.title));
  }
  return found;
}
