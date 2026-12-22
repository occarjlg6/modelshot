import { getCollection, type CollectionEntry } from 'astro:content';
import { chapters } from '../../docs.config';
import { path, use } from './i18n';
import { split } from './manual';
import manual from '../../../docs/MANUAL.md?raw';

export type Doc = CollectionEntry<'docs'>;
/** `lang` marks a title that is not translated yet, and `english` a page with a text in English behind a translated title. */
export interface Topic { slug: string; title: string; lang?: string; pages: { href: string; title: string; lang?: string; english: boolean; description: string }[] }

const translated = import.meta.glob<string>('../../../docs/manual/*.md', { eager: true, query: '?raw', import: 'default' });
const english = split(manual);

/** Whether the application of the manual has accounts, so that it can publish, rate and report. */
export const accounts = chapters.some((chapter) => chapter.slug === 'share');

/** Titles of pages with several sections come from the texts of the site. */
export function title(doc: Doc, code: string): string {
  const own = doc.data.title;
  return own.startsWith('@') ? use(code).docs.pages[own.slice(1) as keyof ReturnType<typeof use>['docs']['pages']] : own;
}

export const address = (doc: Doc, code: string) => path(code, `/docs/${doc.data.chapter}/${doc.data.slug}/`);

export async function pages(code: string): Promise<Doc[]> {
  const all = await getCollection('docs', (d) => d.data.language === code);
  return all.sort((a, b) => a.data.order - b.data.order);
}

/** English for a title that comes from a page without translation. */
export const titleLanguage = (doc: Doc) => (doc.data.untranslated && !doc.data.title.startsWith('@') ? 'en' : undefined);

/** The menu of the documentation: chapters in the order of docs.config.ts. */
export async function topics(code: string): Promise<Topic[]> {
  const own = translated[`../../../docs/manual/${code}.md`];
  const groups = own ? split(own) : english;
  const all = await pages(code);
  return chapters.map((chapter) => ({
    slug: chapter.slug,
    title: chapter.group
      ? groups[english.findIndex((g) => g.title === chapter.group)]!.title
      : use(code).docs.chapters[chapter.slug as keyof ReturnType<typeof use>['docs']['chapters']],
    lang: chapter.group && !own && code !== 'en' ? 'en' : undefined,
    pages: all
      .filter((d) => d.data.chapter === chapter.slug)
      .map((d) => ({ href: address(d, code), title: title(d, code), lang: titleLanguage(d), english: d.data.untranslated, description: d.data.description })),
  }));
}
