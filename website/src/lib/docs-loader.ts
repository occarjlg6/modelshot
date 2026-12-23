// Reads the manual of the application and the pages written for the site, and
// turns them into one collection with an entry for each page and language.
import type { Loader, LoaderContext } from 'astro/loaders';
import { existsSync, readFileSync } from 'node:fs';
import { chapters, type Page } from '../../docs.config';
import { contact, languages, operator, repo, site } from '../../site.config.mjs';
import { blocks } from './commands';
import { use, type Language } from './i18n';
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
  englishOnly: boolean;
  source?: string;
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

/** The page fills in this title in the language of the reader. */
function named(page: Page): string {
  if (!page.title || !(page.title in texts.docs.pages)) {
    throw new Error(`docs.pages.${page.title} is missing in src/i18n/en.json`);
  }
  return `@${page.title}`;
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

/** The sections of docs/PARITY.md under the title of their group of the manual. */
export function byGroup(markdown: string, groups: Group[]): string {
  const [intro, ...sections] = markdown.split(/^(?=## )/m);
  const found = sections.map((text) => {
    const id = /^## \[.+\]\(MANUAL\.md#([^)]+)\)$/m.exec(text)?.[1];
    return { text, group: groups.find((g) => g.sections.some((s) => s.id === id)) };
  });
  if (!found.length || found.some((f) => !f.group)) return markdown;
  const parts = groups.flatMap((group) => {
    const own = found.filter((f) => f.group === group);
    return own.length ? [`## ${group.title}\n\n`, ...own.map((f) => `#${f.text}`)] : [];
  });
  return intro + parts.join('');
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

  const documents = new Map(
    chapters.flatMap((c) => c.pages.filter((p) => p.doc).map((p) => [p.doc!, { page: `${c.slug}/${p.slug}`, text: read(new URL(`docs/${p.doc}`, root)) }])),
  );

  const link = (body: string, from: string) =>
    body
      .replaceAll('{site}', site)
      .replaceAll('{repo}', repo)
      // [text](COMMANDS.md#modelshot-snapshot) between files of docs/.
      .replace(/\[([^\]]*)\]\((?:\.\.\/)?([A-Z_]+\.md)(#[^)\s]+)?\)/g, (_, text: string, file: string, hash = '') => {
        if (file === 'MANUAL.md') return `[${text}](${hash || prefix})`;
        const page = documents.get(file);
        if (!page) throw new Error(`${from} links to docs/${file}, which has no page in docs.config.ts`);
        // Without its file there is no page yet, so the words stay without a link.
        return page.text ? `[${text}](${prefix}${page.page}/${hash})` : text;
      })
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
          body: link(body, name), sections: [], untranslated: !own, englishOnly: false, source: name,
        });
        continue;
      }
      if (page.doc) {
        const { text } = documents.get(page.doc)!;
        if (!text) continue;
        const place = `${chapter.slug}/${page.slug}`;
        const body = byGroup(
          text
            .replaceAll('\r\n', '\n')
            // Comments are for who changes the file.
            .replace(/^[ \t]*<!--[\s\S]*?-->[ \t]*\n/gm, '')
            .replace(/<!--[\s\S]*?-->/g, '')
            .trim()
            // The page has its own title.
            .replace(/^# .+\n+/, ''),
          english,
        ).replaceAll('](#', `](${prefix}${place}/#`);
        all.push({
          chapter: chapter.slug, slug: page.slug, title: named(page), description: summary(body),
          body: link(body, `docs/${page.doc}`), sections: [], untranslated: language !== 'en', englishOnly: true,
          source: page.generated ? undefined : `docs/${page.doc}`,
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
      const name = translation ? `docs/manual/${language}.md` : 'docs/MANUAL.md';
      const alone = sections.length === 1;
      all.push({
        chapter: chapter.slug,
        slug: page.slug,
        title: page.title ? named(page) : sections[0]!.title,
        description: summary(sections[0]!.body),
        body: link(
          alone ? sections[0]!.body : sections.map((s) => `## ${s.title}\n\n${s.body}`).join('\n\n'),
          name,
        ),
        sections: alone ? [] : sections.map(({ id, title }) => ({ id, title })),
        untranslated: language !== 'en' && !translation,
        englishOnly: false,
        source: name,
      });
    }
  }
  return all;
}

/** Wide tables scroll on their own, and each heading links to itself. */
export function finish(html: string, code: Language): string {
  return blocks(html
    // A line never ends between the hyphens of an option and its name.
    .replace(/(<code[^>]*>)([^<]*)(?=<\/code>)/g, (_, tag, text) =>
      tag + text.replace(/(?<![\w-])--[a-z][\w-]*/g, '<span class="whole">$&</span>'))
    // Lets a path in a narrow column break after a slash.
    .replace(/<td[^>]*>[\s\S]*?<\/td>/g, (part) => part.replace(/<code[^>]*>[\s\S]*?<\/code>/g, (code) =>
      code.replace(/(?<!<)([/\\])(?=[^<\s])/g, '$1<wbr>')))
    .replace(/<table(?=[\s>])/g, '<div class="table"><table')
    .replaceAll('</table>', '</table></div>')
    // An address on the reader's own computer is an example, not a link.
    .replace(/<a href="http:\/\/(?:127\.0\.0\.1|localhost)[^"]*">([\s\S]*?)<\/a>/g, '$1')
    .replace(/<(h[23]) id="([^"]+)">([\s\S]*?)<\/\1>/g, (heading, tag, id, text) =>
      text.includes('<a ') ? heading : `<${tag} id="${id}"><a class="anchor" href="#${id}">${text}</a></${tag}>`), use(code).site);
}

/**
 * Lets the rows of a table become blocks on a phone. They keep their roles,
 * because browsers forget them when the display changes, and the cells in the
 * middle say the name of their column.
 */
export function stack(html: string): string {
  return html.replace(/<table>[\s\S]*?<\/table>/g, (table) => {
    const names = [...table.matchAll(/<th[^>]*>([\s\S]*?)<\/th>/g)].map((m) => m[1]!.replace(/<[^>]+>/g, ''));
    let at = 0;
    return table
      .replace('<table>', '<table class="stack" role="table">')
      .replace(/<(thead|tbody)>/g, '<$1 role="rowgroup">')
      .replace(/<th(?=[\s>])/g, '<th role="columnheader"')
      .replace(/<tr>|<td(?=[\s>])/g, (tag) => {
        if (tag === '<tr>') {
          at = 0;
          return '<tr role="row">';
        }
        const name = names[at++];
        return at > 1 && at < names.length ? `<td role="cell" data-label="${name}"` : '<td role="cell"';
      });
  });
}

/** Every command under its group, before the first one. */
export function index(headings: { depth: number; slug: string; text: string }[]): string {
  const groups = headings.filter((h) => h.depth === 2).map((h) => ({ ...h, commands: [] as typeof headings }));
  let group = -1;
  for (const h of headings) {
    if (h.depth === 2) group++;
    // `modelshot key` only holds others, such as `modelshot key list`.
    else if (h.depth === 3 && !headings.some((o) => o.text.startsWith(`${h.text} `))) groups[group]!.commands.push(h);
  }
  const link = (h: { slug: string }, text: string) => `<a href="#${h.slug}">${text}</a>`;
  const rows = groups.map((g) => `<li>${link(g, g.text)}<ul role="list">${g.commands
    .map((c) => `<li>${link(c, `<code>${c.text.replace(/^\S+ /, '')}</code>`)}</li>`).join('')}</ul></li>`);
  return `<nav class="commands" aria-label="${texts.docs.pages.commands}"><ul role="list">${rows.join('')}</ul></nav>\n`;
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
            rendered.html = finish(data.englishOnly || data.chapter === 'command-line' ? stack(rendered.html) : rendered.html, code);
            if (data.englishOnly && !data.source) {
              rendered.html = rendered.html.replace('<h2 ', () => `${index(rendered.metadata!.headings!)}<h2 `);
            }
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
              rendered: { ...rendered, html: finish(rendered.html, code) },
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
