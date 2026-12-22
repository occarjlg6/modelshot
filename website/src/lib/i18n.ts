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

/** Fills `{name}` in a text. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (whole, key: string) => String(values[key] ?? whole));
}

export function tag(code: string): string {
  return languages.find((l) => l.code === code)?.tag ?? 'en';
}

export const prefixes = languages.map(({ code }) => ({
  params: { lang: code === 'en' ? undefined : code },
  props: { code },
}));
