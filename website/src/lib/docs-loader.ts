// Reads the manual of the application and the pages written for the site, and
// turns them into one collection with an entry for each page and language.
import type { Loader, LoaderContext } from 'astro/loaders';
import { existsSync, readFileSync } from 'node:fs';
import { chapters, type Page } from '../../docs.config';
import { contact, languages, operator, repo, site } from '../../site.config.mjs';
import { align, split, summary, type Group, type Section } from './manual';
import { anchor } from './manual';
import texts from '../i18n/en.json';

const root = new URL('../../../', import.meta.url);
const written = new URL('../docs/', import.meta.url);

interface Entry {
  chapter: string;
  slug: string;
  title: string;
  body: string;
  sections: { id: string; title: string }[];
  untranslated: boolean;
  source: string;
  description: string;
}

function read(url: URL): string | undefined {
  return existsSync(url) ? readFileSync(url, 'utf8') : undefined;
}

/** `title: …` lines between two `---`, which is all the pages need. */
function front(text: string, name: string): { title: string; description: string; body: string } {
  const match = /^---\n([\s\S]*?)\n---\n([\s\S]*)$/.exec(text.replaceAll('\r\n', '\n'));
  const field = (key: string) =>
    new RegExp(`^${key}: (.+)$`, 'm').exec(match?.[1] ?? '')?.[1]?.trim();
  const title = field('title');
  const description = field('description');
  if (!match || !title || !description) {
    throw new Error(`${name} must start with a title and a description between --- lines`);
  }
  return { title, description, body: match[2]!.trim() };
}

/** Which page holds each section of the manual, from the English text. */
export function places(groups: Group[]): Map<string, { page: string; alone: boolean }> {
  const found = new Map<string, { page: string; alone: boolean }>();
  for (const chapter of chapters) {
    if (!chapter.group) continue;
    const group = groups.find((g) => g.title === chapter.group);
    if (!group) throw new Error(`docs.config.ts names the group "${chapter.group}", which the manual does not have`);
    // A link to a whole group opens its first page.
    found.set(group.id, { page: `${chapter.slug}/${chapter.pages[0]!.slug}`, alone: true });
    for (const { page, sections } of pages(chapter.pages, group.sections, chapter.group)) {
      for (const section of sections) {
        found.set(section.id, { page: `${chapter.slug}/${page.slug}`, alone: sections.length === 1 });
      }
    }
  }
  for (const group of groups) {
    if (!chapters.some((c) => c.group === group.title)) {
      throw new Error(`The manual has the group "${group.title}". Give it a chapter in docs.config.ts.`);
    }
  }
  return found;
}

function pages(list: Page[], sections: Section[], group: string) {
  const starts = list
    .filter((page) => page.from)
    .map((page) => {
      const at = sections.findIndex((s) => s.id === anchor(page.from!));
      if (at < 0) throw new Error(`docs.config.ts starts a page at "${page.from}", which "${group}" of the manual does not have`);
      return { page, at };
    });
  if (starts[0]?.at !== 0) {
    throw new Error(`The first page of "${group}" in docs.config.ts must start at "${sections[0]?.title}"`);
  }
  return starts.map(({ page, at }, i) => {
    const end = starts[i + 1]?.at ?? sections.length;
    if (end <= at) throw new Error(`The pages of "${group}" in docs.config.ts are not in the order of the manual`);
    return { page, sections: sections.slice(at, end) };
  });
}

export function assemble(language: string): Entry[] {
  const english = split(read(new URL('docs/MANUAL.md', root)) ?? '');
  const where = places(english);
  const translation = language === 'en' ? undefined : read(new URL(`docs/manual/${language}.md`, root));
  const groups = translation ? align(english, split(translation), `docs/manual/${language}.md`) : english;
  const prefix = language === 'en' ? '/docs/' : `/${language}/docs/`;
  const files = new Map(
    chapters.flatMap((c) => c.pages.filter((p) => p.file).map((p) => [p.file!, `${c.slug}/${p.slug}`])),
  );

  const link = (body: string, from: string) =>
    body
      .replaceAll('{site}', site)
      .replaceAll('{repo}', repo)
      // [text](#section) of the manual, also from pages written for the site.
      .replace(/\]\(#([^)\s]+)\)/g, (_, id: string) => {
        const place = where.get(id);
        if (!place) throw new Error(`${from} links to #${id}, which the manual does not have`);
        return `](${prefix}${place.page}/${place.alone ? '' : `#${id}`})`;
      })
      // [text](page:setup-linux#updates) between pages written for the site.
      .replace(/\]\(page:([a-z-]+)(#[^)\s]+)?\)/g, (_, file: string, hash = '') => {
        const page = files.get(file);
        if (!page) throw new Error(`${from} links to the page ${file}, which docs.config.ts does not have`);
        return `](${prefix}${page}/${hash})`;
      })
      .replace(/\]\(\/(?!\/)/g, language === 'en' ? '](/' : `](/${language}/`)
      .replaceAll(`](/${language}/${language}/`, `](/${language}/`);

  const all: Entry[] = [];
  for (const chapter of chapters) {
    const at = english.findIndex((g) => g.title === chapter.group);
    const parts = chapter.group
      ? pages(chapter.pages, english[at]!.sections, chapter.group).map(({ page, sections }) => ({
          page,
          sections: sections.map((s) => groups[at]!.sections.find((t) => t.id === s.id)!),
        }))
      : [];
    for (const page of chapter.pages) {
      if (page.file) {
        const own = read(new URL(`${language}/${page.file}.md`, written));
        const name = `website/src/docs/${own ? language : 'en'}/${page.file}.md`;
        const text = own ?? read(new URL(`en/${page.file}.md`, written));
        if (!text) throw new Error(`${name} is missing`);
        const { title, description, body } = front(text, name);
        all.push({
          chapter: chapter.slug, slug: page.slug, title, description,
          body: link(body, name), sections: [], untranslated: !own, source: name,
        });
        continue;
      }
      const { sections } = parts.find((p) => p.page === page)!;
      if (sections.length > 1 && !page.title) {
        throw new Error(
          `The page docs/${chapter.slug}/${page.slug} now has ${sections.length} sections: ` +
            `${sections.map((s) => s.title).join(', ')}. Start a new page or give it a title in docs.config.ts.`,
        );
      }
      if (page.title && !(page.title in texts.docs.pages)) {
        throw new Error(`docs.pages.${page.title} is missing in src/i18n/en.json`);
      }
      const name = translation ? `docs/manual/${language}.md` : 'docs/MANUAL.md';
      const alone = sections.length === 1;
      all.push({
        chapter: chapter.slug,
        slug: page.slug,
        // The page fills in the title of `page.title` in the language of the reader.
        title: alone ? sections[0]!.title : `@${page.title}`,
        description: summary(sections[0]!.body),
        body: link(
          alone ? sections[0]!.body : sections.map((s) => `## ${s.title}\n\n${s.body}`).join('\n\n'),
          name,
        ),
        sections: alone ? [] : sections.map(({ id, title }) => ({ id, title })),
        untranslated: language !== 'en' && !translation,
        source: name,
      });
    }
  }
  return all;
}

/** Wide tables scroll on their own, and each heading links to itself. */
export function finish(html: string): string {
  return html
    // Lets a path in a narrow column or a long command break after a slash.
    .replace(/<td>[\s\S]*?<\/td>|<pre[\s\S]*?<\/pre>/g, (part) => part.replace(/<code[^>]*>[^<]*<\/code>/g, (code) =>
      code.replace(/(?<!<)([/\\])(?=[^<\s])/g, '$1<wbr>')))
    .replaceAll('<table>', '<div class="table" tabindex="0"><table>')
    .replaceAll('</table>', '</table></div>')
    // An address on the reader's own computer is an example, not a link.
    .replace(/<a href="http:\/\/(?:127\.0\.0\.1|localhost)[^"]*">([\s\S]*?)<\/a>/g, '$1')
    .replace(/<(h[23]) id="([^"]+)">([\s\S]*?)<\/\1>/g, '<$1 id="$2"><a class="anchor" href="#$2">$3</a></$1>');
}

export function docs(): Loader {
  return {
    name: 'modelshot-docs',
    async load({ store, parseData, renderMarkdown, generateDigest, watcher }: LoaderContext) {
      const fill = async () => {
        // The old pages stay until all the new ones are ready.
        const ready: Parameters<typeof store.set>[0][] = [];
        const english = new Map<string, string[]>();
        for (const { code } of languages) {
          const all = assemble(code);
          for (const [order, { body, ...data }] of all.entries()) {
            const id = `${code}/${data.chapter}/${data.slug}`;
            const rendered = await renderMarkdown(body);
            // Headings keep the anchors of the English manual in every language.
            const headings = (rendered.metadata?.headings ?? []).filter((h) => h.depth === 2);
            if (data.sections.length) {
              let at = 0;
              rendered.html = rendered.html.replace(/<h2 id="[^"]*"/g, (found) => {
                const section = data.sections[at++];
                return section ? `<h2 id="${section.id}"` : found;
              });
              if (at !== data.sections.length) throw new Error(`${id} rendered ${at} headings, not ${data.sections.length}`);
            } else {
              data.sections = headings.map((h) => ({ id: h.slug, title: h.text }));
            }
            // The headings of a translated page take the English anchors by position.
            const place = `${data.chapter}/${data.slug}`;
            const anchors = [...rendered.html.matchAll(/<h([2-4]) id="([^"]*)"/g)].map((m) => `${m[1]} ${m[2]}`);
            if (code === 'en') english.set(place, anchors);
            const wanted = english.get(place)!;
            if (anchors.map((a) => a[0]).join() !== wanted.map((a) => a[0]).join()) {
              throw new Error(`${data.source} does not have the headings of the English page ${place}`);
            }
            const names = new Map(anchors.map((a, i) => [a.slice(2), wanted[i]!.slice(2)]));
            rendered.html = rendered.html.replace(/<(h[2-4]) id="([^"]*)"/g, (_, tag, id) => `<${tag} id="${names.get(id)}"`);
            data.sections = data.sections.map((s) => ({ ...s, id: names.get(s.id) ?? s.id }));
            rendered.html = finish(rendered.html);
            ready.push({
              id,
              data: await parseData({ id, data: { ...data, language: code, order } }),
              body,
              rendered,
              digest: generateDigest({ body, title: data.title }),
            });
          }
        }
        store.clear();
        for (const entry of ready) store.set(entry);
      };
      await fill();
      watcher?.on('change', (path) => {
        if (/docs[\\/].*\.md$/.test(path)) void fill();
      });
    },
  };
}

/** The terms and the privacy notice of the marketplace, from src/legal. */
export function legal(): Loader {
  return {
    name: 'modelshot-legal',
    async load({ store, parseData, renderMarkdown, generateDigest, watcher }: LoaderContext) {
      const fill = async () => {
        for (const page of ['terms', 'privacy']) {
          for (const { code } of languages) {
            const own = read(new URL(`../legal/${code}/${page}.md`, import.meta.url));
            const text = (own ?? read(new URL(`../legal/en/${page}.md`, import.meta.url))!)
              // Visible in the page, and refused by scripts/deploy.mjs before a deployment.
              .replaceAll('{operator}', operator || '[OPERATOR]')
              .replaceAll('{contact}', contact);
            const match = /^---\ntitle: (.+)\nversion: "(.+)"\n---\n([\s\S]*)$/.exec(text);
            if (!match) throw new Error(`src/legal/${code}/${page}.md must start with a title and a version`);
            const [, title, version, body] = match as unknown as [string, string, string, string];
            const id = `${code}/${page}`;
            const rendered = await renderMarkdown(body);
            store.set({
              id,
              data: await parseData({ id, data: { language: code, title, version, untranslated: code !== 'en' && !own } }),
              body,
              rendered: { ...rendered, html: finish(rendered.html) },
              digest: generateDigest(text),
            });
          }
        }
      };
      store.clear();
      await fill();
      watcher?.on('change', (path) => {
        if (/legal[\\/].*\.md$/.test(path)) void fill();
      });
    },
  };
}
