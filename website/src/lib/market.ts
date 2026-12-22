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
  community?: { publisher: string; downloads: number; ratings: number; stars: number };
}
export interface Rating {
  /** Missing when the account no longer exists. */
  login?: string | null;
  stars: number;
  text?: string | null;
  written_ms?: number;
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

/** A damaged or newer entry is left out instead of breaking the page. */
function usable(entry: unknown): entry is Listing {
  const e = entry as Listing;
  return (
    !!e && typeof e === 'object' &&
    text(e.name, 64) && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(e.name) &&
    text(e.version, 64) && text(e.title, 200) && text(e.summary, 1000) && text(e.author, 2000) &&
    text(e.language, 3) && text(e.license, 40) && text(e.sample, 8000) && text(e.added, 10) &&
    Array.isArray(e.tags) && e.tags.every((t) => text(t, 24)) &&
    Array.isArray(e.grading) && e.grading.every((t) => text(t, 40)) &&
    Array.isArray(e.levels) && e.levels.length === 3 && e.levels.every(count) &&
    (e.skills === undefined || (Array.isArray(e.skills) && e.skills.every((s) => text(s, 100)))) &&
    count(e.questions) && count(e.bytes) &&
    // These two addresses are pages of the site.
    !/^(terms|privacy)$/i.test(e.name)
  );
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

export function arrange(entries: unknown[], live: boolean): Market {
  const byName = new Map<string, Listing[]>();
  for (const entry of entries.filter(usable)) {
    const key = entry.name.toLowerCase();
    byName.set(key, [...(byName.get(key) ?? []), entry]);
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
export async function ratings(name: string): Promise<Rating[]> {
  try {
    const { ratings: list } = (await ask(`/v1/ratings/${encodeURIComponent(name)}`)) as { ratings: Rating[] };
    return list.filter((r) => Number.isInteger(r?.stars) && r.stars >= 1 && r.stars <= 5).slice(0, 50)
      .map((r) => (Number.isNaN(new Date(r.written_ms ?? 0).getTime()) ? { ...r, written_ms: undefined } : r));
  } catch {
    return [];
  }
}

/** The average with one decimal, or nothing without ratings. */
export function average(listing: Listing): number | undefined {
  const c = listing.community;
  return c && c.ratings > 0 ? Math.round((c.stars / c.ratings) * 10) / 10 : undefined;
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
  if (query.sort === 'downloads') {
    found.sort((a, b) => (b.community?.downloads ?? 0) - (a.community?.downloads ?? 0));
  } else if (query.sort === 'rating') {
    found.sort((a, b) => (average(b) ?? 0) - (average(a) ?? 0) || (b.community?.ratings ?? 0) - (a.community?.ratings ?? 0));
  } else if (query.sort === 'title') {
    found.sort((a, b) => a.title.localeCompare(b.title));
  }
  return found;
}
