import { languages } from '../../site.config.mjs';
import en from '../i18n/en.json';

export type Texts = typeof en;
const files = import.meta.glob<{ default: Partial<Texts> }>('../i18n/*.json', { eager: true });

type Tree = { [key: string]: unknown };
/** Missing texts fall back to English. A test lists what is missing. */
function complete(base: Tree, over: Tree | undefined): Tree {
  if (!over) return base;
  return Object.fromEntries(
    Object.entries(base).map(([key, value]) => {
      const other = over[key];
      if (value && typeof value === 'object' && !Array.isArray(value)) {
        return [key, complete(value as Tree, other as Tree | undefined)];
      }
      return [key, other ?? value];
    }),
  );
}

const texts = new Map(
  languages.map(({ code }) => [
    code,
    complete(en as Tree, files[`../i18n/${code}.json`]?.default as Tree | undefined) as unknown as Texts,
  ]),
);

export type Language = (typeof languages)[number]['code'];

/** The language of an address, whose first part is empty for English. */
export function language(prefix: string | undefined): Language | undefined {
  if (!prefix) return 'en';
  return languages.find((l) => l.code === prefix && l.code !== 'en')?.code;
}

export function use(code: string): Texts {
  return texts.get(code) ?? (en as Texts);
}

/** The address of a page in a language: `path('es', '/docs/')` is `/es/docs/`. */
export function path(code: string, page = '/'): string {
  return code === 'en' ? page : `/${code}${page}`;
}

/** The text of a link, which says when it leads to a page in English. */
export function marked(code: string, title: string, english = true): string {
  return english ? fill(use(code).docs.inEnglish, { title }) : title;
}

/** The text of a link to a page of the manual, which some languages do not have yet. */
export function guide(code: string, title: string): string {
  return marked(code, title, code !== 'en' && !(import.meta.env.MANUALS as string[]).includes(code));
}

/** Fills `{name}` in a text. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (whole, key: string) => String(values[key] ?? whole));
}

export function tag(code: string): string {
  return languages.find((l) => l.code === code)?.tag ?? 'en';
}

/** A number with its noun, such as `1 download` or `1,234 downloads`. */
export function plural(code: string, count: number, single: string, many: string): string {
  return count === 1 ? single : fill(many, { count: new Intl.NumberFormat(tag(code)).format(count) });
}

/** What the bars of the last 30 days show, in words. */
export function lastDays(code: string, { sum, peak }: { sum: number; peak: number }): string {
  const t = use(code).market;
  return sum ? fill(plural(code, sum, t.recent1, t.recent), { most: new Intl.NumberFormat(tag(code)).format(peak) }) : t.recent0;
}

/** The name of a language in the language of the page. It stands alone, so it starts with a capital. */
export function spoken(code: string, language: string): string {
  const own = tag(code);
  const names = new Intl.DisplayNames([own], { type: 'language' });
  let name = language;
  try { name = names.of(language) ?? language; } catch { /* Not a code. The page shows it as it is. */ }
  return name.charAt(0).toLocaleUpperCase(own) + name.slice(1);
}

/** A topic of the marketplace. Publishers write their own, as `time-zones`, and the address keeps what they wrote. */
export function topicName(code: string, name: string): string {
  const known: Record<string, string> = use(code).market.topics;
  const words = name.charAt(0).toUpperCase() + name.slice(1).replaceAll('-', ' ');
  return Object.hasOwn(known, name) ? known[name]! : words;
}

/** A short date without numbers for the month, such as `22. Dez. 2026`. The ends of a chart need no year. */
export function day(code: string, value: string | number, year = true): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return String(value);
  const text = new Intl.DateTimeFormat(tag(code), { day: 'numeric', month: 'short', year: year ? 'numeric' : undefined, timeZone: 'UTC' }).format(date);
  // Portuguese adds "de" twice, which the application leaves out.
  return code === 'pt' ? text.replaceAll(' de ', ' ') : text;
}

/** The size of a file. French counts in octets, so it writes Ko and Mo. */
export function size(code: string, bytes: number): string {
  const large = bytes >= 1e6;
  const number = new Intl.NumberFormat(tag(code), { maximumFractionDigits: 1 }).format(large ? bytes / 1e6 : Math.ceil(bytes / 1e3));
  return `${number}\u00a0${large ? 'M' : 'K'}${code === 'fr' ? 'o' : 'B'}`;
}

export const prefixes = languages.map(({ code }) => ({
  params: { lang: code === 'en' ? undefined : code },
  props: { code },
}));
